//! Minimal SVG charts. No chart library - a polyline and a few rects do
//! the job and keep the CSP clean.

use jiff::{tz::TimeZone, Timestamp};
use leptos::prelude::*;

/// Points as (x, y) SVG coordinates for a 320x90 viewBox, oldest on the left.
/// Returns (polyline points, circles as (cx, cy)).
pub fn trend(entries: &[(Timestamp, f64)]) -> Option<(String, Vec<(f64, f64)>)> {
    if entries.is_empty() {
        return None;
    }
    let mut pts: Vec<(f64, f64)> = entries
        .iter()
        .map(|(t, v)| (t.as_second() as f64, *v))
        .collect();
    pts.sort_by(|a, b| a.0.total_cmp(&b.0));

    let (min_x, max_x) = (pts.first().unwrap().0, pts.last().unwrap().0);
    let (mut min_y, mut max_y) = (
        pts.iter().map(|p| p.1).fold(f64::INFINITY, f64::min),
        pts.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max),
    );
    if (max_y - min_y).abs() < f64::EPSILON {
        max_y += 1.0;
        min_y -= 1.0;
    }
    let pad_y = (max_y - min_y) * 0.12;
    min_y -= pad_y;
    max_y += pad_y;

    let span_x = (max_x - min_x).max(1.0);
    let map = |(x, y): (f64, f64)| {
        (
            8.0 + (x - min_x) / span_x * 304.0,
            82.0 - (y - min_y) / (max_y - min_y) * 74.0,
        )
    };

    // A single entry gets a flat centered dot rather than a degenerate line.
    if pts.len() == 1 {
        let c = map((min_x, pts[0].1));
        return Some((format!("{},{}", c.0, c.1), vec![c]));
    }

    let mapped: Vec<(f64, f64)> = pts.into_iter().map(map).collect();
    let polyline = mapped
        .iter()
        .map(|(x, y)| format!("{x:.1},{y:.1}"))
        .collect::<Vec<_>>()
        .join(" ");
    Some((polyline, mapped))
}

/// Local midnight that started today, as a Timestamp.
pub fn today_start() -> Timestamp {
    let tz = TimeZone::system();
    Timestamp::now()
        .to_zoned_datetime(tz.clone())
        .date()
        .at(0, 0, 0, 0)
        .to_zoned_datetime(tz)
        .unwrap()
        .timestamp()
}

/// Daily totals for the last `days` local days, oldest first:
/// (weekday label, total).
pub fn daily_totals(entries: &[(Timestamp, f64)], days: i64) -> Vec<(String, f64)> {
    let tz = TimeZone::system();
    let today_start = today_start();

    (0..days)
        .rev()
        .map(|back| {
            let start_ts = Timestamp::from_second(today_start.as_second() - back * 86400)
                .unwrap();
            let end_ts = Timestamp::from_second(start_ts.as_second() + 86400).unwrap();
            let total: f64 = entries
                .iter()
                .filter(|(t, _)| *t >= start_ts && *t < end_ts)
                .map(|(_, v)| *v)
                .sum();
            let label = start_ts
                .to_zoned_datetime(tz.clone())
                .strftime("%a")
                .to_string();
            (label, total)
        })
        .collect()
}

#[component]
pub fn TrendChart(entries: Vec<(Timestamp, f64)>, label: String) -> impl IntoView {
    match trend(&entries) {
        Some((line, dots)) => view! {
            <div class="trend">
                <svg viewBox="0 0 320 90" preserveAspectRatio="none">
                    <polyline points=line fill="none" stroke="var(--accent)" stroke-width="2"/>
                    {dots
                        .iter()
                        .map(|(x, y)| {
                            view! {
                                <circle cx=format!("{x:.1}") cy=format!("{y:.1}") r="3" fill="var(--accent)"/>
                            }
                        })
                        .collect_view()}
                </svg>
                <p class="dim">{label}</p>
            </div>
        }
        .into_any(),
        None => view! { <p class="dim">{format!("No {label} data yet")}</p> }.into_any(),
    }
}

/// Trailing 7-day buckets, oldest first: (start label, total). The newest
/// bucket ends tomorrow, so today always counts in the current week.
pub fn weekly_totals(entries: &[(Timestamp, f64)], weeks: i64) -> Vec<(String, f64)> {
    let tz = TimeZone::system();
    let today_start = today_start();
    (0..weeks)
        .rev()
        .map(|back| {
            let start_ts = Timestamp::from_second(
                today_start.as_second() - (back * 7 + 6) * 86400,
            )
            .unwrap();
            let end_ts = Timestamp::from_second(start_ts.as_second() + 7 * 86400).unwrap();
            let total: f64 = entries
                .iter()
                .filter(|(t, _)| *t >= start_ts && *t < end_ts)
                .map(|(_, v)| *v)
                .sum();
            let label = start_ts
                .to_zoned_datetime(tz.clone())
                .strftime("%m/%d")
                .to_string();
            (label, total)
        })
        .collect()
}

/// Seven-slot bar chart (viewBox 320x110) for daily totals. Bar height is
/// scaled to the biggest day; quiet days sit at the baseline.
#[component]
pub fn BarChart(
    entries: Vec<(Timestamp, f64)>,
    unit: String,
    /// false = last 7 days, true = last 5 weekly totals.
    #[prop(into)]
    weekly: Signal<bool>,
) -> impl IntoView {
    view! {
        <div class="trend">
            {move || {
                let days = if weekly.get() {
                    weekly_totals(&entries, 5)
                } else {
                    daily_totals(&entries, 7)
                };
                let slot = 304.0 / days.len() as f64;
                let max = days.iter().map(|(_, v)| *v).fold(0.0_f64, f64::max);
                if max <= 0.0 {
                    return view! { <p class="dim">"Nothing logged in this range"</p> }
                        .into_any();
                }
                let bars = days
                    .iter()
                    .enumerate()
                    .map(|(i, (label, v))| {
                        let h = v / max * 70.0;
                        let x = 8.0 + i as f64 * slot;
                        view! {
                            <rect
                                x=format!("{x:.1}")
                                y=format!("{:.1}", 80.0 - h)
                                width="36"
                                height=format!("{h:.1}")
                                rx="4"
                                fill="var(--accent)"
                                opacity={if *v > 0.0 { "1" } else { "0.15" }}
                            />
                            <text
                                x=format!("{:.1}", x + 18.0)
                                y="96"
                                text-anchor="middle"
                                class="bar-label"
                            >
                                {label.clone()}
                            </text>
                        }
                    })
                    .collect_view();
                view! {
                    <svg viewBox="0 0 320 110" preserveAspectRatio="none">{bars}</svg>
                    <p class="dim">
                        {if weekly.get() {
                            format!("weekly totals, last 5 weeks ({unit})")
                        } else {
                            format!("daily totals, last 7 days ({unit})")
                        }}
                    </p>
                }
                .into_any()
            }}
        </div>
    }
}

/// A semicircular gauge, fuel-gauge style: dim track, accent fill arc,
/// needle. `pct` is actual/target (1.0 = full sweep); when `ceiling` and
/// pct exceeds 1.0 the arc goes red and the needle pegs.
#[component]
pub fn Gauge(
    #[prop(into)] pct: Signal<f64>,
    ceiling: bool,
    /// Explicit band color wins over the built-in zone logic.
    #[prop(into, optional)]
    color: Option<String>,
    /// Big number rendered inside the arc, like the reference ring.
    #[prop(into, optional)]
    center: Option<Signal<String>>,
) -> impl IntoView {
    const LEN: f64 = std::f64::consts::PI * 44.0; // arc length, r = 44
    view! {
        <svg class="gauge" viewBox="0 0 120 72">
            {move || {
                let raw = pct.get();
                let p = raw.clamp(0.0, 1.0);
                // Zones: amber under halfway, accent approaching, brighter
                // when met. Ceilings flip to red once passed.
                let color = color.clone().unwrap_or_else(|| {
                    if ceiling && raw > 1.0 {
                        "var(--red)".to_string()
                    } else if p >= 1.0 {
                        "#7fd495".to_string()
                    } else if p >= 0.5 {
                        "var(--accent)".to_string()
                    } else {
                        "var(--amber)".to_string()
                    }
                });
                let fill = LEN * p;
                let a = std::f64::consts::PI * (1.0 - p);
                let nx = 60.0 + 30.0 * a.cos();
                let ny = 60.0 - 30.0 * a.sin();
                view! {
                    <path
                        d="M 16 60 A 44 44 0 0 1 104 60"
                        fill="none"
                        stroke="var(--gauge-track)"
                        stroke-width="10"
                        stroke-linecap="round"
                    />
                    <path
                        d="M 16 60 A 44 44 0 0 1 104 60"
                        fill="none"
                        stroke=color
                        stroke-width="10"
                        stroke-linecap="round"
                        stroke-dasharray=format!("{fill:.1} {LEN:.1}")
                    />
                    <line
                        x1="60"
                        y1="60"
                        x2=format!("{nx:.1}")
                        y2=format!("{ny:.1}")
                        stroke="var(--ink)"
                        stroke-width="2.5"
                        stroke-linecap="round"
                    />
                    <circle cx="60" cy="60" r="4.5" fill="var(--ink)"/>
                    {center.map(|c| {
                        view! {
                            <text
                                class="gauge-center"
                                x="60"
                                y="52"
                                text-anchor="middle"
                                fill="var(--ink)"
                            >
                                {move || c.get()}
                            </text>
                        }
                    })}
                }
            }}
        </svg>
    }
}

/// A single 100%-width stacked bar for a breakdown like macros.
/// Segments: (label, value, color). Values need not sum to anything; the
/// bar normalizes them.
#[component]
pub fn StackedBar(segments: Vec<(String, f64, &'static str)>) -> impl IntoView {
    let total: f64 = segments.iter().map(|(_, v, _)| *v).sum();
    if total <= 0.0 {
        return view! { <p class="dim">"Nothing logged today"</p> }.into_any();
    }
    let mut x = 0.0;
    let rects = segments
        .iter()
        .map(|(label, v, color)| {
            let w = v / total * 312.0;
            let r = view! {
                <rect
                    x=format!("{x:.1}")
                    y="0"
                    width=format!("{w:.1}")
                    height="26"
                    fill=*color
                />
            };
            x += w;
            (r, format!("{label} {:.0}g ({:.0}%)", v, v / total * 100.0), *color)
        })
        .collect::<Vec<_>>();
    let legend = rects
        .iter()
        .map(|(_, text, color)| {
            view! {
                <span class="legend-item">
                    <span class="legend-swatch" style=format!("background:{color}")></span>
                    {text.clone()}
                </span>
            }
        })
        .collect_view();
    let rects = rects.into_iter().map(|(r, _, _)| r).collect_view();
    view! {
        <div class="trend">
            <svg viewBox="0 0 320 26" preserveAspectRatio="none">
                {rects}
            </svg>
            <div class="legend">{legend}</div>
        </div>
    }
    .into_any()
}
