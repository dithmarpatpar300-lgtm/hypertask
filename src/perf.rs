//! The Performance page: every device at once in a grid, each with its last minute as a large chart. A panel opens to
//! full width with details on click and closes on a second click or Esc. Built only while the page is open.

use std::collections::HashMap;
use std::sync::Arc;

use gpui_kit::component::chart::AreaChart;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::{Device, TaskManager, device_color, device_label, devices};
use crate::chart::flow::Drawing;
use crate::chart::sparkline::{PathCache, Series, Shape, columns, sparkline};
use crate::empty::{self, Body};
use crate::format;
use crate::history::{Histories, RETAINED, Reading};
use crate::win::hwinfo::Hardware;
use crate::look::Look;
use crate::snapshot::Snapshot;
use crate::text;

actions!(performance, [Collapse]);

pub const CONTEXT: &str = "Performance";

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", Collapse, Some(CONTEXT))]);
}

pub struct PerfState<'a> {
    /// Each device's minute, built once per sample: the charts flow at up to 60 frames a second.
    pub readings: &'a HashMap<Device, Reading>,
    pub drawing: Drawing,
    /// Each panel chart's built paths, kept between frames.
    pub caches: &'a HashMap<Device, PathCache>,
    pub hardware: Option<&'a Hardware>,
    pub snap: Option<&'a Snapshot>,
    pub expanded: Option<Device>,
    /// The opened panel's span choice from its `1 minute` / `1 hour` toggle: false draws the minute.
    pub use_hour: bool,
    /// Each logical processor's retained load, for the opened CPU panel's per-core mini charts.
    pub cores: &'a [crate::history::History],
    /// How the wait for the first snapshot looks (`empty::layout`): nothing yet, a skeleton, or a stall.
    pub first_data: Body,
    /// Where the skeleton's sheen is, `None` with animations off.
    pub sheen: Option<f32>,
    /// The opened panel's hour, built once per sample by `Hour::of`.
    pub hour: Option<&'a Hour>,
}

/// An opened panel's retained hour (issue 10 of the chart history): the line thinned to the chart's width, each drawn
/// point standing for `bucket` seconds, and every second kept for the tooltip. Built once per sample for the one open
/// panel, so a frame of the flowing chart copies nothing.
pub struct Hour {
    pub device: Device,
    pub series: Arc<Series>,
    pub seconds: Arc<Vec<f32>>,
}

impl Hour {
    pub fn of(histories: &Histories, device: Device) -> Option<Hour> {
        let (values, top) = histories.hour(device)?;
        let (drawn, bucket) = decimated(&values, PANEL_WIDTH_PX);
        Some(Hour {
            device,
            series: Arc::new(Series { values: drawn, max: top, span: RETAINED, bucket }),
            seconds: Arc::new(values),
        })
    }
}

struct Panel {
    device: Device,
    label: String,
    value: String,
    color: Hsla,
    /// The minute and the chart's top, or an opened panel's hour thinned to the chart's width; `None` while the
    /// device has no data: the panel says so instead of drawing an empty chart.
    chart: Option<Arc<Series>>,
    /// Every second behind a thinned chart, for the tooltip; `None` when the chart's own values are every second.
    seconds: Option<Arc<Vec<f32>>>,
    cache: PathCache,
    fmt: fn(f32) -> String,
    /// The device's own name under the label ("AMD Ryzen 5 5600G", "Ethernet"), as Task Manager heads its charts.
    subtitle: Option<String>,
    /// A quieter second line under the subtitle with the figures the overview chart's number leaves out
    /// (CPU/MHz, disk rates, network direction); `None` for Memory/Gpu and while the data is not there.
    subline: Option<String>,
    /// A health pill next to the label, text and its colour: only a disk whose drive reports its health gets one.
    badge: Option<(String, Hsla)>,
    /// Live figures from the snapshot and hardware facts from HWInfo, kept apart so the opened panel can
    /// column them. Memory/Gpu still render them joined in one wrapped row, as before.
    live_details: Vec<String>,
    hw_details: Vec<String>,
}

pub(crate) fn subtitle(device: Device, hw: &Hardware) -> Option<String> {
    match device {
        Device::Cpu => hw.cpu.name.clone(),
        Device::Memory => hw.memory.installed.map(format::bytes),
        Device::Disk(n) => hw.disks.iter().find(|d| d.number == n).and_then(|d| d.model.clone()),
        Device::Network => hw.network.as_ref().map(|n| n.name.clone()),
        Device::Gpu => (!hw.gpus.is_empty()).then(|| hw.gpus.iter().map(|g| g.name.as_str()).collect::<Vec<_>>().join(", ")),
    }
}

/// What the machine is, after the live figures: the lines Task Manager lists under each chart.
pub(crate) fn hardware_details(device: Device, hw: &Hardware) -> Vec<String> {
    let mut v = Vec::new();
    let mut add = |label: &str, value: Option<String>| {
        if let Some(value) = value {
            v.push(text::detail(label, &value));
        }
    };
    match device {
        Device::Cpu => {
            let c = &hw.cpu;
            add(text::base_speed(), c.base_mhz.map(format::ghz));
            add(text::sockets(), Some(c.sockets.to_string()));
            add(text::cores(), Some(c.cores.to_string()));
            add(text::logical_processors(), Some(c.logical.to_string()));
            add(
                text::virtualization(),
                Some(if c.virtualization { text::enabled() } else { text::disabled() }.to_string()),
            );
            for (i, label) in [text::l1_cache(), text::l2_cache(), text::l3_cache()].into_iter().enumerate() {
                add(label, (c.caches[i] > 0).then(|| format::bytes(c.caches[i])));
            }
        }
        Device::Memory => {
            let m = &hw.memory;
            add(text::cpu_frequency(), m.speed.map(text::mega_transfers));
            add(
                text::slots_used(),
                m.slots_used.zip(m.slots_total).map(|(u, t)| text::of(u, t)),
            );
            add(text::form_factor(), m.form_factor.map(str::to_string));
        }
        Device::Gpu => {
            for g in &hw.gpus {
                add(text::dedicated_gpu_memory(), Some(format::bytes(g.dedicated)));
                add(text::shared_gpu_memory(), Some(format::bytes(g.shared)));
                add(text::driver_version(), g.driver.clone());
            }
        }
        Device::Network => {
            if let Some(n) = &hw.network {
                add(text::adapter(), Some(n.adapter.clone()));
                add(text::connection_type(), Some(if n.wireless { "Wi-Fi" } else { "Ethernet" }.to_string()));
                add(text::link_speed(), n.link_speed.map(format::bits));
                add(text::ipv4_address(), n.ipv4.map(|a| a.to_string()));
                add(text::ipv6_address(), n.ipv6.map(|a| a.to_string()));
            }
        }
        Device::Disk(n) => {
            if let Some(d) = hw.disks.iter().find(|d| d.number == n) {
                add(text::capacity(), d.size.map(format::bytes));
                add(text::disk_type(), d.kind.clone());
                add(text::system_disk(), Some(if d.system { text::yes() } else { text::no() }.to_string()));
                if let Some(h) = &d.health {
                    add(
                        text::disk_health(),
                        h.failing
                            .map(|f| if f { text::disk_failing() } else { text::disk_healthy() }.to_string()),
                    );
                    add(text::temperature(), h.temp_c.map(|t| format!("{t} °C")));
                    add(text::disk_wear_used(), h.wear_used_percent.map(|w| format!("{w}%")));
                    // a spare of zero on a healthy drive is a controller that does not report one;
                    // real exhaustion raises the NVMe critical warning the Health row above shows
                    add(text::disk_spare(), h.spare_percent.filter(|&s| s > 0).map(|s| format!("{s}%")));
                    add(text::disk_reallocated(), h.reallocated.filter(|&r| r > 0).map(|r| r.to_string()));
                }
            }
        }
    }
    v
}

pub(crate) fn details(device: Device, snap: &Snapshot) -> Vec<String> {
    let opt = |v: Option<String>| v.unwrap_or_else(|| text::NO_VALUE.into());
    let d = &snap.devices;
    match device {
        Device::Cpu => vec![
            text::processes_count(snap.procs.len()),
            text::threads_count(&snap.threads.to_string()),
            text::detail(text::cpu_frequency(), &opt(d.cpu_mhz.map(format::ghz))),
            text::detail(text::uptime(), &format::uptime(snap.uptime_secs)),
        ],
        Device::Memory => vec![
            text::detail(text::mem_in_use(), &format::bytes(snap.mem_used)),
            text::detail(
                text::mem_available(),
                &format::bytes(snap.mem_total.saturating_sub(snap.mem_used)),
            ),
            text::detail(
                text::mem_committed(),
                &opt(snap.mem_committed.map(|(c, l)| format::used_of_total(c, l))),
            ),
            text::detail(text::mem_cached(), &opt(snap.mem_cached.map(format::bytes))),
        ],
        Device::Disk(n) => match d.disks.iter().find(|disk| disk.number == n) {
            Some(disk) => vec![
                text::detail(text::disk_active_time(), &format::percent(disk.active)),
                text::detail(text::read_speed(), &format::rate(disk.read_bps)),
                text::detail(text::write_speed(), &format::rate(disk.write_bps)),
                text::detail(text::response_time(), &text::milliseconds(disk.response_ms)),
            ],
            None => Vec::new(),
        },
        Device::Network => vec![
            text::detail(text::net_received(), &opt(d.net_rx_bps.map(|b| format::bits(b * 8)))),
            text::detail(text::net_sent(), &opt(d.net_tx_bps.map(|b| format::bits(b * 8)))),
        ],
        Device::Gpu => Vec::new(),
    }
}

/// Joins the parts a subline actually has; an absent figure is left out rather than shown as an invented
/// zero, the same honesty the collector keeps when a counter cannot be computed yet.
fn join_subline(parts: Vec<Option<String>>) -> Option<String> {
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// First letter lower-case, so a label written for a details row ("Read speed") sits quietly in a subline.
fn lower_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// The CPU overview subline: current speed (when the counter has one), Processes and Threads. The caller
/// passes `None` for the whole line while there is no snapshot; threads is `u32` because that is Snapshot's.
fn cpu_subline(mhz: Option<u32>, procs: usize, threads: u32) -> Option<String> {
    join_subline(vec![
        mhz.map(format::ghz),
        Some(text::processes_count(procs)),
        Some(text::threads_count(&threads.to_string())),
    ])
}

/// The disk overview subline from the snapshot's load for that disk (the caller finds it by number and
/// yields no line at all when the snapshot has none): kind, read/write rates and average response.
fn disk_subline(kind: Option<&str>, read_bps: u64, write_bps: u64, response_ms: f32) -> Option<String> {
    join_subline(vec![
        kind.map(str::to_string),
        Some(format!("{} {}", lower_first(text::read_speed()), format::rate(read_bps))),
        Some(format!("{} {}", lower_first(text::write_speed()), format::rate(write_bps))),
        Some(text::milliseconds(response_ms)),
    ])
}

/// The network overview subline: received and sent (bytes per second times eight, as in `details`), each
/// left out while its counter is missing, then the negotiated link speed from the hardware facts.
fn network_subline(received_bps: Option<u64>, sent_bps: Option<u64>, link_bps: Option<u64>) -> Option<String> {
    join_subline(vec![
        received_bps.map(|b| format!("{} {}", text::net_received(), format::bits(b.saturating_mul(8)))),
        sent_bps.map(|b| format!("{} {}", text::net_sent(), format::bits(b.saturating_mul(8)))),
        link_bps.map(|b| format!("{} {}", text::link_speed(), format::bits(b))),
    ])
}

/// The disk health pill's text and colour. The colours come in from the Look (the disk metric colour and
/// the palette's danger) so this stays a pure, testable mapping; `None` failing means the drive reported
/// nothing, so the panel shows no pill instead of guessing Healthy.
fn disk_badge(failing: Option<bool>, healthy: Hsla, danger: Hsla) -> Option<(String, Hsla)> {
    match failing {
        Some(true) => Some((text::disk_failing().to_string(), danger)),
        Some(false) => Some((text::disk_healthy().to_string(), healthy)),
        None => None,
    }
}

/// The overview subline for the devices this round covers; Memory and GPU keep their single figure.
fn subline(device: Device, snap: Option<&Snapshot>, hw: Option<&Hardware>) -> Option<String> {
    match device {
        Device::Cpu => snap.and_then(|s| cpu_subline(s.devices.cpu_mhz, s.procs.len(), s.threads)),
        Device::Disk(n) => {
            let load = snap?
                .devices
                .disks
                .iter()
                .find(|disk| disk.number == n)?;
            let kind = hw
                .and_then(|hw| hw.disks.iter().find(|disk| disk.number == n))
                .and_then(|disk| disk.kind.as_deref());
            disk_subline(kind, load.read_bps, load.write_bps, load.response_ms)
        }
        Device::Network => network_subline(
            snap.and_then(|s| s.devices.net_rx_bps),
            snap.and_then(|s| s.devices.net_tx_bps),
            hw.and_then(|hw| hw.network.as_ref()).and_then(|net| net.link_speed),
        ),
        Device::Memory | Device::Gpu => None,
    }
}

/// Whether a panel draws its retained hour instead of its minute: only the panel that is open, only when the
/// span toggle asks for the hour, and only with that same device's hour built. Pure so the choice can be
/// tested without a window.
fn chart_is_hour(expanded: bool, use_hour: bool, hour_device: Option<Device>, device: Device) -> bool {
    expanded && use_hour && hour_device == Some(device)
}

/// One logical core's last minute as a mini chart's series: a percent scale, one point a second over the
/// minute, so the cheap `columns` chart needs no cache and no thinning.
fn core_series(values: Vec<f32>) -> Series {
    Series { values, max: 100.0, span: 60, bucket: 1 }
}

fn panels(s: &PerfState, look: &Look) -> Vec<Panel> {
    devices(s.snap)
    .into_iter()
    .map(|device| {
        let r = s.readings.get(&device).cloned().unwrap_or_else(|| Reading {
            value: text::NO_VALUE.into(),
            chart: None,
            fmt: format::percent,
        });
        // The span toggle exists only on the structured panels (Cpu/Disk/Network); Memory and GPU have no
        // toggle, so they keep drawing their hour while open, exactly as they did before the toggle existed.
        let use_hour = s.use_hour || matches!(device, Device::Memory | Device::Gpu);
        let is_hour = chart_is_hour(s.expanded == Some(device), use_hour, s.hour.map(|h| h.device), device);
        Panel {
            device,
            label: device_label(device, s.snap),
            // the memory panel heads with "used / total", as Task Manager's
            value: match (device, s.snap) {
                (Device::Memory, Some(snap)) => format::used_of_total(snap.mem_used, snap.mem_total),
                _ => r.value,
            },
            color: device_color(device, &look.metrics),
            // an opened panel on its hour span shows the whole retained hour (built once per sample,
            // `Hour`); every other panel — collapsed, or on its minute span — shows the minute
            chart: match (is_hour, s.hour) {
                (true, Some(h)) => Some(h.series.clone()),
                _ => r.chart,
            },
            // the tooltip names every second behind a thinned hour; a minute chart's own values are every second
            seconds: if is_hour { s.hour.map(|h| h.seconds.clone()) } else { None },
            cache: s.caches.get(&device).cloned().unwrap_or_default(),
            fmt: r.fmt,
            subtitle: s.hardware.and_then(|hw| subtitle(device, hw)),
            subline: subline(device, s.snap, s.hardware),
            badge: match device {
                Device::Disk(n) => disk_badge(
                    s.hardware
                        .and_then(|hw| hw.disks.iter().find(|disk| disk.number == n))
                        .and_then(|disk| disk.health.as_ref())
                        .and_then(|health| health.failing),
                    look.metrics.disk,
                    look.palette.danger,
                ),
                _ => None,
            },
            live_details: s.snap.map(|snap| details(device, snap)).unwrap_or_default(),
            hw_details: s.hardware.map(|hw| hardware_details(device, hw)).unwrap_or_default(),
        }
    })
    .collect()
}

/// A second of history under the chart; `None` for the seconds before HyperTask started.
type Point = (usize, Option<f32>);

/// The chart's seconds under the last `span` points: always `span` long, padded on the left, so the newest
/// second sits at the right edge from the start, as on the sidebar cards.
fn padded(values: &[f32], span: usize) -> Vec<Point> {
    let values = if values.len() > span { &values[values.len() - span..] } else { values };
    let pad = span.saturating_sub(values.len());
    (0..span)
        .map(|i| (i, i.checked_sub(pad).and_then(|j| values.get(j).copied())))
        .collect()
}

/// How wide an opened panel's chart can be, in pixels: the window is at most about this wide. Drawing more
/// points than that only spends the glide's frames on segments no pixel can show.
const PANEL_WIDTH_PX: usize = 1400;

/// `values` thinned to at most `width` points for drawing, keeping both ends and each bucket's peak, so a
/// one-second spike still shows. The tooltip's seconds are not thinned: hover still names every second.
/// Buckets are counted from the newest point, so a new second joins the newest bucket instead of shifting
/// every boundary and making the thinned line shimmer as it glides. Returns the drawn points and how many
/// seconds each one stands for, for [`sparkline`]'s step.
fn decimated(values: &[f32], width: usize) -> (Vec<f32>, usize) {
    if values.len() <= width.max(2) {
        return (values.to_vec(), 1);
    }
    let width = width.max(2);
    let bucket = values.len().div_ceil(width);
    let mut out: Vec<f32> = values
        .rchunks(bucket)
        .map(|b| b.iter().copied().fold(f32::MIN, f32::max))
        .collect();
    out.reverse();
    out[0] = values[0];
    *out.last_mut().unwrap() = *values.last().unwrap();
    (out, bucket)
}

/// The curve is the own monotone sparkline: AreaChart's only smooth curve (natural) swings below 0 and above 100.
/// An invisible AreaChart lies on top for the hover tooltip, its points on the same x positions.
/// A scale's top without a zero fraction: "100%", "5 MB/s", "10 Mbps" (the steps are whole numbers).
pub(crate) fn whole(s: &str) -> String {
    s.replace(".0 ", " ").replace(",0 ", " ").replace(".0%", "%")
}

/// The panel's chart: a faint grid at quarters, as Task Manager draws one, the scale's top written in its corner
/// (a rate chart's scale changes with the traffic, so it has to say what the top means), the curve, and an
/// invisible AreaChart on top for the hover tooltip.
#[allow(clippy::too_many_arguments)] // a chart's whole state, laid out once per frame
fn chart(
    drawing: Drawing,
    device: Device,
    series: Arc<Series>,
    seconds: Option<Arc<Vec<f32>>>,
    cache: PathCache,
    fmt: fn(f32) -> String,
    color: Hsla,
    pal: &crate::look::palette::Palette,
) -> AnyElement {
    let (top, span) = (series.max, series.span);
    // the tooltip names every second, also where the line is drawn thinned
    let hover = AreaChart::new(padded(seconds.as_deref().map_or(&series.values[..], |v| &v[..]), span))
        .id(("perf-chart", device.id()))
        // the x labels are hidden; they name each point for the tooltip
        .x(move |d: &Point| SharedString::from(text::seconds_ago(span - 1 - d.0)))
        .y(|d: &Point| d.1.unwrap_or(0.0))
        .linear()
        .stroke(gpui_kit::transparent_black())
        .fill(gpui_kit::transparent_black())
        .y_domain(0.0, top)
        .x_axis(false)
        .grid(false)
        .appear(false)
        .tooltip_value(move |d: &Point, _, _| match d.1 {
            Some(v) => SharedString::from(fmt(v)),
            None => SharedString::from(text::NO_VALUE),
        });
    let grid = v_flex()
        .absolute()
        .inset_0()
        .border_1()
        .border_color(pal.divider)
        .children((0..4).map(|i| {
            div()
                .flex_1()
                .when(i > 0, |el| el.border_t_1().border_color(pal.divider.opacity(0.5)))
        }));
    div()
        .relative()
        .size_full()
        .child(grid)
        .child(
            div()
                .absolute()
                .inset_0()
                .child(sparkline(series, color, drawing, cache, Shape::PANEL)),
        )
        .child(
            div()
                .absolute()
                .top_1()
                .left_1p5()
                .text_xs()
                .text_color(pal.text_tertiary)
                .child(whole(&fmt(top))),
        )
        .child(div().absolute().inset_0().child(hover))
        .into_any_element()
}

fn panel(p: Panel, expanded: bool, s: &PerfState, look: &Look, cx: &mut Context<TaskManager>) -> AnyElement {
    let (drawing, first, sheen) = (s.drawing.clone(), &s.first_data, s.sheen);
    let pal = &look.palette;
    let device = p.device;
    // a missing value is muted, as on the sidebar cards
    let value_color = if p.chart.is_some() {
        p.color
    } else {
        pal.text_tertiary
    };
    let body = match p.chart {
        Some(series) => div()
            .h(px(if expanded { 200. } else { 120. }))
            .child(chart(drawing, device, series, p.seconds, p.cache, p.fmt, p.color, pal))
            .into_any_element(),
        // no minute to draw: still on its way (blocks), or this device has none (and the panel says so)
        None => div()
            .h(px(if expanded { 200. } else { 120. }))
            .child(match first {
                Body::Skeleton => crate::skeleton::plate(pal, sheen),
                Body::Blank => div().size_full().into_any_element(),
                Body::Stalled => empty::empty_state(pal, "icons/hourglass.svg", text::not_answered_yet().into(), None),
                _ => empty::empty_state(pal, "icons/chart-line.svg", text::no_data().into(), None),
            })
            .into_any_element(),
    };
    // CPU, Disk and Network open in two columns — live figures apart from hardware facts, one line each —
    // because the two change at different rhythms; Memory and GPU keep the joined wrapped row they had.
    let structured = matches!(device, Device::Cpu | Device::Disk(_) | Device::Network);
    let details_el = if expanded && (!p.live_details.is_empty() || !p.hw_details.is_empty()) {
        if structured {
            let column = |lines: &[String]| {
                v_flex()
                    .flex_1()
                    .gap_1()
                    .children(
                        lines
                            .iter()
                            .cloned()
                            .map(|line| div().text_sm().text_color(pal.text_secondary).child(line)),
                    )
                    .into_any_element()
            };
            Some(
                h_flex()
                    .items_start()
                    .flex_wrap()
                    .gap_x_6()
                    .gap_y_1()
                    .text_sm()
                    .text_color(pal.text_secondary)
                    .when(!p.live_details.is_empty(), |el| el.child(column(&p.live_details)))
                    .when(!p.hw_details.is_empty(), |el| el.child(column(&p.hw_details)))
                    .into_any_element(),
            )
        } else {
            Some(
                h_flex()
                    .flex_wrap()
                    .gap_x_6()
                    .gap_y_1()
                    .text_sm()
                    .text_color(pal.text_secondary)
                    .children(p.live_details.iter().chain(&p.hw_details).cloned())
                    .into_any_element(),
            )
        }
    } else {
        None
    };
    // The span toggle, only on a structured panel while open: the minute is what every panel drew until
    // now, and the hour is already retained, so switching spans is only a choice of series. The pills stop
    // the click from reaching the panel, which would collapse it (the strip's corner-arrow pattern).
    let span_el = if expanded && structured {
        Some(
            h_flex()
                .gap_2()
                .child(
                    div()
                        .id(("perf-span-minute", device.id()))
                        .rounded_full()
                        .px_3()
                        .py_1()
                        .border_1()
                        .border_color(pal.border)
                        .cursor_pointer()
                        .when(!s.use_hour, |el| el.bg(pal.selection))
                        .text_xs()
                        .text_color(if s.use_hour { pal.text_tertiary } else { pal.text })
                        .child(text::one_minute())
                        .on_click(cx.listener(move |this, _, _window, cx| {
                            cx.stop_propagation();
                            this.set_panel_hour(false, cx);
                        })),
                )
                .child(
                    div()
                        .id(("perf-span-hour", device.id()))
                        .rounded_full()
                        .px_3()
                        .py_1()
                        .border_1()
                        .border_color(pal.border)
                        .cursor_pointer()
                        .when(s.use_hour, |el| el.bg(pal.selection))
                        .text_xs()
                        .text_color(if s.use_hour { pal.text } else { pal.text_tertiary })
                        .child(text::one_hour())
                        .on_click(cx.listener(move |this, _, _window, cx| {
                            cx.stop_propagation();
                            this.set_panel_hour(true, cx);
                        })),
                )
                .into_any_element(),
        )
    } else {
        None
    };
    // One mini chart per logical processor on the open CPU panel, under its details: the cheap `columns`
    // chart (quads, no cache) is enough at this size, and the last minute is all a mini needs to show.
    let cores_el = if expanded && device == Device::Cpu && !s.cores.is_empty() {
        Some(
            h_flex()
                .flex_wrap()
                .gap_2()
                .children(s.cores.iter().enumerate().map(|(i, core)| {
                    let value = core.last().map_or_else(|| text::NO_VALUE.to_string(), format::percent);
                    v_flex()
                        .w(px(110.))
                        .gap_1()
                        .child(
                            h_flex()
                                .justify_between()
                                .child(div().text_xs().text_color(pal.text_secondary).child(format!("Core {i}")))
                                .child(div().text_xs().text_color(p.color).child(value)),
                        )
                        .child(div().h(px(28.)).child(columns(Arc::new(core_series(core.last_n(60))), p.color)))
                        .into_any_element()
                }))
                .into_any_element(),
        )
    } else {
        None
    };
    v_flex()
        .id(("perf-panel", device.id()))
        .gap_2()
        .p_3()
        .rounded_lg()
        // a card on the page is a light wash, as Fluent's cards on Mica: the glass or Mica shows through it
        .bg(pal.tile_bg)
        .border_1()
        .border_color(if expanded {
            pal.selection_border
        } else {
            pal.border
        })
        .cursor_pointer()
        .hover(|s| s.bg(pal.tile_hover))
        .child(
            h_flex()
                .justify_between()
                .items_end()
                .child(
                    v_flex()
                        .min_w_0()
                        .child(
                            h_flex()
                                .items_center()
                                .gap_2()
                                .child(div().text_xs().text_color(pal.text_secondary).child(p.label.to_uppercase()))
                                .when_some(p.badge, |el, (badge_text, badge_color)| {
                                    el.child(
                                        div()
                                            .text_xs()
                                            .px_2()
                                            .rounded_full()
                                            .bg(badge_color.opacity(0.2))
                                            .text_color(badge_color)
                                            .child(badge_text),
                                    )
                                }),
                        )
                        .when_some(p.subtitle, |el, name| {
                            el.child(div().text_sm().text_color(pal.text).truncate().child(name))
                        })
                        .when_some(p.subline, |el, line| {
                            el.child(div().text_xs().text_color(pal.text_tertiary).truncate().child(line))
                        }),
                )
                .child(div().text_2xl().text_color(value_color).child(p.value)),
        )
        .when_some(span_el, |el, span| el.child(span))
        .child(body)
        .when_some(details_el, |el, details| el.child(details))
        .when_some(cores_el, |el, cores| el.child(cores))
        .on_click(cx.listener(move |this, _, window, cx| this.toggle_panel(device, window, cx)))
        .into_any_element()
}

pub fn render(
    s: PerfState,
    look: &Look,
    focus: &FocusHandle,
    cx: &mut Context<TaskManager>,
) -> AnyElement {
    let expanded = s.expanded;
    let panels = panels(&s, look);
    // two columns; the GPU panel, last, takes the whole row when it would be alone in it, and an open panel does
    let odd = panels.len() % 2 == 1;
    let items = panels
        .into_iter()
        .map(|p| {
            let open = expanded == Some(p.device);
            // two columns; the GPU panel and an open panel take the whole row
            let full = open || (p.device == Device::Gpu && odd);
            div()
                .p_1()
                .w(relative(if full { 1.0 } else { 0.5 }))
                .child(panel(p, open, &s, look, cx))
                .into_any_element()
        })
        .collect::<Vec<_>>();
    div()
        .id("performance")
        .key_context(CONTEXT)
        .track_focus(focus)
        .on_action(cx.listener(|this, _: &Collapse, _, cx| this.collapse_panel(cx)))
        .size_full()
        .overflow_y_scroll()
        .p_2()
        .child(h_flex().flex_wrap().items_start().children(items))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{
        PANEL_WIDTH_PX, RETAINED, chart_is_hour, core_series, cpu_subline, decimated, disk_badge, disk_subline,
        network_subline, padded,
    };
    use crate::app::Device;
    use crate::history::POINTS;

    #[test]
    fn scale_tops_are_written_whole() {
        assert_eq!(super::whole("100.0%"), "100%");
        assert_eq!(super::whole("5.0 MB/s"), "5 MB/s");
        assert_eq!(super::whole("100,0 %"), "100 %");
        assert_eq!(super::whole("2.5 Mbps"), "2.5 Mbps");
    }

    #[test]
    fn a_short_history_is_padded_on_the_left() {
        let p = padded(&[1.0, 2.0], POINTS);
        assert_eq!(p.len(), POINTS);
        assert_eq!(p[0], (0, None));
        assert_eq!(p[POINTS - 2], (POINTS - 2, Some(1.0)));
        assert_eq!(p[POINTS - 1], (POINTS - 1, Some(2.0)));
    }

    #[test]
    fn a_full_history_is_kept_as_is() {
        let full: Vec<f32> = (0..POINTS).map(|i| i as f32).collect();
        let p = padded(&full, POINTS);
        assert!(p.iter().all(|(i, v)| *v == Some(*i as f32)));
        assert!(padded(&[], POINTS).iter().all(|(_, v)| v.is_none()));
    }

    #[test]
    fn an_hour_span_pads_to_the_hour_and_a_minute_span_keeps_the_newest() {
        let p = padded(&[1.0, 2.0], RETAINED);
        assert_eq!(p.len(), RETAINED);
        assert_eq!(p[RETAINED - 2], (RETAINED - 2, Some(1.0)));
        assert_eq!(p[RETAINED - 1], (RETAINED - 1, Some(2.0)));
        let hour: Vec<f32> = (0..70).map(|i| i as f32).collect();
        let p = padded(&hour, POINTS);
        assert_eq!(p.len(), POINTS);
        assert_eq!(p[0], (0, Some(10.0)));
    }

    #[test]
    fn the_hour_is_decimated_to_the_chart_width_keeping_its_peaks() {
        let mut hour: Vec<f32> = (0..RETAINED).map(|i| (i % 7) as f32).collect();
        hour[1000] = 99.0;
        let (d, bucket) = decimated(&hour, PANEL_WIDTH_PX);
        assert!(d.len() <= PANEL_WIDTH_PX, "{}", d.len());
        assert_eq!(bucket, RETAINED.div_ceil(PANEL_WIDTH_PX));
        assert_eq!(*d.first().unwrap(), hour[0]);
        assert_eq!(*d.last().unwrap(), *hour.last().unwrap());
        assert!(d.contains(&99.0), "the one-second spike survives thinning");
        // a minute is already narrower than its chart: drawn whole, one second a point
        let minute: Vec<f32> = (0..POINTS).map(|i| i as f32).collect();
        assert_eq!(decimated(&minute, PANEL_WIDTH_PX), (minute.clone(), 1));
    }

    #[test]
    fn buckets_are_counted_from_the_newest_point() {
        // A spike's bucket must not move when a second is appended: counted from the newest end, the
        // appended point joins the newest bucket and every earlier boundary stays put.
        let mut series: Vec<f32> = (0..100).map(|i| i as f32).collect();
        series[50] = 500.0;
        let (before, _) = decimated(&series, 10);
        series.push(100.0);
        let (after, _) = decimated(&series, 10);
        let bucket_of = |drawn: &[f32]| drawn.iter().position(|v| *v == 500.0).unwrap();
        assert_eq!(bucket_of(&before), bucket_of(&after), "the spike's bucket moved");
        assert_eq!(before.len(), after.len());
    }

    #[test]
    fn cpu_subline_carries_the_current_speed_when_it_has_one() {
        assert_eq!(
            cpu_subline(Some(3410), 270, 1234),
            Some("3.41 GHz · Processes: 270 · Threads: 1234".to_string())
        );
    }

    #[test]
    fn cpu_subline_omits_the_speed_until_the_counter_has_one() {
        assert_eq!(cpu_subline(None, 12, 34), Some("Processes: 12 · Threads: 34".to_string()));
    }

    #[test]
    fn disk_subline_carries_kind_rates_and_response() {
        assert_eq!(
            disk_subline(Some("SSD"), 3 * 1024 * 1024, 0, 1.4),
            Some("SSD · read speed 3.0 MB/s · write speed 0 MB/s · 1.4 ms".to_string())
        );
        assert_eq!(
            disk_subline(None, 3 * 1024 * 1024, 0, 1.4),
            Some("read speed 3.0 MB/s · write speed 0 MB/s · 1.4 ms".to_string())
        );
    }

    #[test]
    fn network_subline_omits_whichever_figures_are_missing() {
        assert_eq!(
            network_subline(Some(1_000_000), Some(500_000), Some(1_000_000_000)),
            Some("Received 8.0 Mbps · Sent 4.0 Mbps · Link speed 1.0 Gbps".to_string())
        );
        assert_eq!(network_subline(None, Some(500_000), None), Some("Sent 4.0 Mbps".to_string()));
        assert_eq!(network_subline(None, None, None), None);
    }

    #[test]
    fn the_hour_is_drawn_only_when_open_asked_for_and_built_for_that_device() {
        assert!(chart_is_hour(true, true, Some(Device::Cpu), Device::Cpu));
        assert!(chart_is_hour(true, true, Some(Device::Disk(2)), Device::Disk(2)));
        // the minute span, a collapsed panel, no hour built, and another device's hour all draw the minute
        assert!(!chart_is_hour(true, false, Some(Device::Cpu), Device::Cpu));
        assert!(!chart_is_hour(false, true, Some(Device::Cpu), Device::Cpu));
        assert!(!chart_is_hour(true, true, None, Device::Cpu));
        assert!(!chart_is_hour(true, true, Some(Device::Cpu), Device::Network));
    }

    #[test]
    fn a_core_series_is_one_minute_on_a_percent_scale() {
        let s = core_series(vec![0.0, 50.0, 100.0]);
        assert_eq!(s.values, vec![0.0, 50.0, 100.0]);
        assert_eq!(s.max, 100.0);
        assert_eq!(s.span, 60);
        assert_eq!(s.bucket, 1);
        assert_eq!(core_series(Vec::new()).values, Vec::<f32>::new());
    }

    #[test]
    fn disk_badge_says_healthy_failing_or_nothing() {
        use crate::look::palette::hex;

        let (healthy, danger) = (hex(0x1f9d63), hex(0xC42B1C));
        assert_eq!(disk_badge(Some(false), healthy, danger), Some(("Healthy".to_string(), healthy)));
        assert_eq!(disk_badge(Some(true), healthy, danger), Some(("Failing".to_string(), danger)));
        assert_eq!(disk_badge(None, healthy, danger), None);
    }
}
