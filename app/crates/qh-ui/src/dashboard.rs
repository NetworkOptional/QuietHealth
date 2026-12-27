use leptos::prelude::*;
use qh_core::models::{daily_targets, DoseEntry, FoodItem, FoodLogEntry, GlucoseEntry, VitalEntry, WaterEntry, WeightEntry};

use crate::{api::{SafeSet}, chart, icons::Icon, time, Ctx, Panel};

enum Activity {
    Weight(WeightEntry),
    Dose(DoseEntry),
    Water(WaterEntry),
    Food(FoodLogEntry, FoodItem),
    Glucose(GlucoseEntry),
    Vital(VitalEntry),
}

impl Activity {
    fn at(&self) -> &jiff::Timestamp {
        match self {
            Activity::Weight(w) => &w.at,
            Activity::Dose(d) => &d.at,
            Activity::Water(w) => &w.at,
            Activity::Food(e, _) => &e.at,
            Activity::Glucose(g) => &g.at,
            Activity::Vital(v) => &v.at,
        }
    }

    /// The table and row id a delete button should hit.
    fn delete_target(&self) -> (&'static str, i64) {
        match self {
            Activity::Weight(w) => ("weight_entries", w.id.unwrap_or(0)),
            Activity::Dose(d) => ("dose_entries", d.id.unwrap_or(0)),
            Activity::Water(w) => ("water_entries", w.id.unwrap_or(0)),
            Activity::Food(e, _) => ("food_log", e.id.unwrap_or(0)),
            Activity::Glucose(g) => ("glucose_entries", g.id.unwrap_or(0)),
            Activity::Vital(v) => ("vitals", v.id.unwrap_or(0)),
        }
    }
}

#[component]
fn TrendChart(entries: Vec<(jiff::Timestamp, f64)>, label: String) -> impl IntoView {
    view! { <chart::TrendChart entries=entries label=label/> }
}

/// Zone color for a progress fraction. Ceilings flip to red once passed.
fn zone_color(pct: f64, ceiling: bool) -> &'static str {
    if ceiling && pct > 1.0 {
        "var(--red)"
    } else if pct >= 1.0 {
        "#7fd495"
    } else if pct >= 0.5 {
        "var(--accent)"
    } else {
        "var(--amber)"
    }
}

/// One row in the Today card: name, a thin fill bar, actual / target
/// numbers, and the percent. Clicks through to the owning panel.
#[component]
fn TargetRow(
    icon: &'static str,
    title: &'static str,
    #[prop(into)] actual: Signal<f64>,
    #[prop(into)] target: Signal<Option<f64>>,
    #[prop(into)] unit: Signal<String>,
    ceiling: bool,
    panel: Panel,
) -> impl IntoView {
    let ctx = use_context::<Ctx>().unwrap();
    view! {
        <div class="trow" on:click=move |_| ctx.panel.sset(panel)>
            <span class="trow-name">
                <Icon name=icon/> {title}
            </span>
            {move || match target.get() {
                Some(t) if t > 0.0 => {
                    let a = actual.get();
                    let pct = a / t;
                    let color = zone_color(pct, ceiling);
                    view! {
                        <div class="trow-bar">
                            <div
                                class="trow-fill"
                                style:width=format!("{:.0}%", pct.clamp(0.0, 1.0) * 100.0)
                                style:background=color
                            ></div>
                        </div>
                        <span class="trow-nums">{format!("{a:.0} / {t:.0} {}", unit.get())}</span>
                        <span class="trow-pct" style:color=color>
                            {if ceiling && pct > 1.0 {
                                format!("+{:.0}%", (pct - 1.0) * 100.0)
                            } else {
                                format!("{:.0}%", pct * 100.0)
                            }}
                        </span>
                    }
                        .into_any()
                }
                _ => view! {
                    <div class="trow-bar"></div>
                    <span class="trow-nums">{format!("{:.0} {}", actual.get(), unit.get())}</span>
                    <span class="trow-pct dim">"no target"</span>
                }
                    .into_any(),
            }}
        </div>
    }
}

/// A vitals row: latest reading with a reference-band label instead of a
/// percent-of-target. Same click-through behavior.
#[component]
fn BandRow(
    icon: &'static str,
    title: &'static str,
    /// (bar fill fraction, color, numbers text, band label)
    #[prop(into)]
    reading: Signal<Option<(f64, &'static str, String, &'static str)>>,
    panel: Panel,
) -> impl IntoView {
    let ctx = use_context::<Ctx>().unwrap();
    view! {
        <div class="trow" on:click=move |_| ctx.panel.sset(panel)>
            <span class="trow-name">
                <Icon name=icon/> {title}
            </span>
            {move || match reading.get() {
                Some((pct, color, nums, label)) => view! {
                    <div class="trow-bar">
                        <div
                            class="trow-fill"
                            style:width=format!("{:.0}%", pct * 100.0)
                            style:background=color
                        ></div>
                    </div>
                    <span class="trow-nums">{nums}</span>
                    <span class="trow-pct" style:color=color>{label}</span>
                }
                    .into_any(),
                None => view! {
                    <div class="trow-bar"></div>
                    <span class="trow-nums dim">"no readings"</span>
                    <span class="trow-pct"></span>
                }
                    .into_any(),
            }}
        </div>
    }
}

#[component]
pub fn Dashboard() -> impl IntoView {
    let ctx = use_context::<Ctx>().unwrap();

    let latest_weight = move || ctx.weights.get().first().cloned();
    let weight_delta = move || {
        let ws = ctx.weights.get();
        match (ws.first(), ws.get(1)) {
            (Some(a), Some(b)) => Some(a.pounds - b.pounds),
            _ => None,
        }
    };
    let water_today = move || {
        ctx.waters
            .get()
            .iter()
            .filter(|w| time::is_today(&w.at))
            .map(|w| w.ounces)
            .sum::<f64>()
    };
    let latest_dose = move || ctx.doses.get().first().cloned();
    let latest_glucose = move || ctx.glucose.get().first().cloned();
    // (kcal, protein, carbs, fat, fiber, sugar, sodium, caffeine)
    let food_today = move || {
        ctx.food_log
            .get()
            .iter()
            .filter(|(e, _)| time::is_today(&e.at))
            .fold(
                (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
                |(cal, pro, cb, fat, fib, sug, na, caf), (e, f)| {
                    (
                        cal + e.servings * f.calories,
                        pro + e.servings * f.protein_g,
                        cb + e.servings * f.carbs_g,
                        fat + e.servings * f.fat_g,
                        fib + e.servings * f.fiber_g,
                        sug + e.servings * f.sugar_g,
                        na + e.servings * f.sodium_mg,
                        caf + e.servings * f.caffeine_mg,
                    )
                },
            )
    };
    let targets = move || {
        ctx.profile
            .get()
            .and_then(|p| latest_weight().map(|w| daily_targets(&p, w.pounds)))
    };

    let recent = move || {
        let mut items: Vec<Activity> = Vec::new();
        items.extend(ctx.weights.get().into_iter().map(Activity::Weight));
        items.extend(ctx.doses.get().into_iter().map(Activity::Dose));
        items.extend(ctx.waters.get().into_iter().map(Activity::Water));
        items.extend(
            ctx.food_log
                .get()
                .into_iter()
                .map(|(e, f)| Activity::Food(e, f)),
        );
        items.extend(ctx.glucose.get().into_iter().map(Activity::Glucose));
        items.extend(ctx.vitals.get().into_iter().map(Activity::Vital));
        items.sort_by(|a, b| b.at().cmp(a.at()));
        items.truncate(10);
        items
    };

    view! {
        <section class="panel today">
            <div class="today-head">
                <h2>"Today"</h2>
                <span class="dim">{time::today_long()}</span>
            </div>
            <div class="today-grid">
                <div class="today-ring" on:click=move |_| ctx.panel.sset(Panel::Food)>
                    {move || {
                        let a = food_today().0;
                        match targets().map(|t| t.calories_kcal) {
                            Some(t) if t > 0.0 => {
                                let pct = a / t;
                                let color = zone_color(pct, true);
                                view! {
                                    <chart::Gauge
                                        pct=Signal::derive(move || a / t)
                                        ceiling=true
                                        center=Signal::derive(move || format!("{a:.0}"))
                                    />
                                    <p class="ring-sub">{format!("of {t:.0} kcal")}</p>
                                    <p class="ring-cap" style:color=color>
                                        {if pct > 1.0 {
                                            format!("{:.0}% - over the ceiling", pct * 100.0)
                                        } else if pct >= 1.0 {
                                            "target met".to_string()
                                        } else {
                                            format!("{:.0}% of target", pct * 100.0)
                                        }}
                                    </p>
                                }
                                    .into_any()
                            }
                            _ => view! {
                                <chart::Gauge
                                    pct=Signal::derive(|| 0.0)
                                    ceiling=false
                                    center=Signal::derive(move || format!("{a:.0}"))
                                />
                                <p class="ring-sub">"kcal so far"</p>
                                <p class="ring-cap dim">"set a profile in Settings for a target"</p>
                            }
                                .into_any(),
                        }
                    }}
                </div>
                <div class="today-rows">
                    <TargetRow
                        icon="water"
                        title="Water"
                        actual=Signal::derive(move || {
                            ctx.units.get().water_to_display(water_today())
                        })
                        target=Signal::derive(move || {
                            targets().map(|t| ctx.units.get().water_to_display(t.water_oz))
                        })
                        unit=Signal::derive(move || ctx.units.get().water_label().to_string())
                        ceiling=false
                        panel=Panel::Water
                    />
                    <TargetRow
                        icon="food"
                        title="Protein"
                        actual=Signal::derive(move || food_today().1)
                        target=Signal::derive(move || targets().map(|t| t.protein_g))
                        unit=Signal::derive(|| "g".to_string())
                        ceiling=false
                        panel=Panel::Food
                    />
                    <TargetRow
                        icon="food"
                        title="Fiber"
                        actual=Signal::derive(move || food_today().4)
                        target=Signal::derive(move || targets().map(|t| t.fiber_g))
                        unit=Signal::derive(|| "g".to_string())
                        ceiling=false
                        panel=Panel::Food
                    />
                    <TargetRow
                        icon="food"
                        title="Sodium"
                        actual=Signal::derive(move || food_today().6)
                        target=Signal::derive(move || targets().map(|t| t.sodium_mg))
                        unit=Signal::derive(|| "mg".to_string())
                        ceiling=true
                        panel=Panel::Food
                    />
                    <TargetRow
                        icon="food"
                        title="Caffeine"
                        actual=Signal::derive(move || food_today().7)
                        target=Signal::derive(move || targets().map(|t| t.caffeine_mg))
                        unit=Signal::derive(|| "mg".to_string())
                        ceiling=true
                        panel=Panel::Food
                    />
                    <BandRow
                        icon="vitals"
                        title="Blood pressure"
                        reading=Signal::derive(move || {
                            ctx.vitals.get().iter().find_map(|v| {
                                let s = v.systolic?;
                                // Scale 70-170 mmHg. AHA-ish bands on systolic.
                                let pct = ((s - 70.0) / 100.0).clamp(0.0, 1.0);
                                let (color, label) = if s < 120.0 {
                                    ("#4fae6b", "normal")
                                } else if s < 130.0 {
                                    ("var(--amber)", "elevated")
                                } else if s < 140.0 {
                                    ("#d98541", "high")
                                } else {
                                    ("var(--red)", "very high")
                                };
                                let text = match v.diastolic {
                                    Some(d) => format!("{s:.0}/{d:.0} mmHg"),
                                    None => format!("{s:.0} sys"),
                                };
                                Some((pct, color, text, label))
                            })
                        })
                        panel=Panel::Vitals
                    />
                    <BandRow
                        icon="vitals"
                        title="SpO2"
                        reading=Signal::derive(move || {
                            ctx.vitals.get().iter().find_map(|v| {
                                let o = v.spo2_pct?;
                                // Scale 85-100%. Clinical reference bands.
                                let pct = ((o - 85.0) / 15.0).clamp(0.0, 1.0);
                                let (color, label) = if o >= 95.0 {
                                    ("#4fae6b", "ok")
                                } else if o >= 90.0 {
                                    ("var(--amber)", "low-normal")
                                } else {
                                    ("var(--red)", "low")
                                };
                                Some((pct, color, format!("{o:.0}%"), label))
                            })
                        })
                        panel=Panel::Vitals
                    />
                </div>
            </div>
            {move || {
                let (line, by) = crate::quotes::today();
                view! {
                    <p class="motto">
                        {line}
                        {(!by.is_empty()).then(|| view! { <span class="motto-by">{" - "}{by}</span> })}
                    </p>
                }
            }}
        </section>
        <div class="stats">
            <div class="panel stat">
                <h3><crate::icons::Icon name="weight"/> " Weight"</h3>
                {move || match latest_weight() {
                    Some(w) => view! {
                        <p class="big">
                            {format!(
                                "{:.1} {}",
                                ctx.units.get().weight_to_display(w.pounds),
                                ctx.units.get().weight_label(),
                            )}
                        </p>
                        <p class="dim">
                            {match weight_delta() {
                                Some(d) if d.abs() < 0.05 => "no change".to_string(),
                                Some(d) => format!(
                                    "{}{:.1} {} from last",
                                    if d > 0.0 { "up " } else { "down " },
                                    ctx.units.get().weight_to_display(d.abs()),
                                    ctx.units.get().weight_label(),
                                ),
                                None => "first entry".to_string(),
                            }}
                        </p>
                    }
                        .into_any(),
                    None => view! { <p class="dim">"No entries yet"</p> }.into_any(),
                }}
            </div>
            <div class="panel stat">
                <h3><crate::icons::Icon name="water"/> " Water today"</h3>
                <p class="big">{move || format!("{:.0} {}", ctx.units.get().water_to_display(water_today()), ctx.units.get().water_label())}</p>
                <p class="dim">"GLP-1 rule of thumb: keep it coming"</p>
            </div>
            <div class="panel stat">
                <h3><crate::icons::Icon name="food"/> " Food today"</h3>
                <p class="big">{move || format!("{:.0} kcal", food_today().0)}</p>
                <p class="dim">
                    {move || {
                        let f = food_today();
                        format!("{:.0}g protein · {:.0}g fiber", f.1, f.4)
                    }}
                </p>
            </div>
            <div class="panel stat">
                <h3><crate::icons::Icon name="glucose"/> " Last glucose"</h3>
                {move || match latest_glucose() {
                    Some(g) => view! {
                        <p class="big">{format!("{:.0}", g.mg_dl)}</p>
                        <p class="dim">{format!("mg/dL · {}", time::fmt_local(&g.at))}</p>
                    }
                        .into_any(),
                    None => view! { <p class="dim">"No readings"</p> }.into_any(),
                }}
            </div>
            <div class="panel stat">
                <h3><crate::icons::Icon name="dose"/> " Last dose"</h3>
                {move || match latest_dose() {
                    Some(d) => view! {
                        <p class="big">{d.dose.clone()}</p>
                        <p class="dim">{format!("{} · {}", d.medication, time::fmt_local(&d.at))}</p>
                    }
                        .into_any(),
                    None => view! { <p class="dim">"No doses logged"</p> }.into_any(),
                }}
            </div>
            <div class="panel stat">
                <h3><crate::icons::Icon name="vitals"/> " Blood pressure"</h3>
                {move || match ctx.vitals.get().iter().find_map(|v| {
                    match (v.systolic, v.diastolic) {
                        (Some(s), Some(d)) => Some((s, d, v.at)),
                        _ => None,
                    }
                }) {
                    Some((s, d, at)) => view! {
                        <p class="big">{format!("{s:.0}/{d:.0}")}</p>
                        <p class="dim">{format!("mmHg · {}", time::fmt_local(&at))}</p>
                    }
                        .into_any(),
                    None => view! { <p class="dim">"No readings"</p> }.into_any(),
                }}
            </div>
            <div class="panel stat">
                <h3><crate::icons::Icon name="pulse"/> " Pulse"</h3>
                {move || match ctx
                    .vitals
                    .get()
                    .iter()
                    .find_map(|v| v.pulse_bpm.map(|p| (p, v.at)))
                {
                    Some((p, at)) => view! {
                        <p class="big">{format!("{p:.0}")}</p>
                        <p class="dim">{format!("bpm · {}", time::fmt_local(&at))}</p>
                    }
                        .into_any(),
                    None => view! { <p class="dim">"No readings"</p> }.into_any(),
                }}
            </div>
            <div class="panel stat">
                <h3><crate::icons::Icon name="o2"/> " SpO2"</h3>
                {move || match ctx
                    .vitals
                    .get()
                    .iter()
                    .find_map(|v| v.spo2_pct.map(|s| (s, v.at)))
                {
                    Some((s, at)) => view! {
                        <p class="big">{format!("{s:.0}%")}</p>
                        <p class="dim">{time::fmt_local(&at)}</p>
                    }
                        .into_any(),
                    None => view! { <p class="dim">"No readings"</p> }.into_any(),
                }}
            </div>
        </div>
        <section class="panel">
            <h2>"Trends"</h2>
            <div class="trends">
                <div>
                    <h4>"Weight"</h4>
                    {move || {
                        view! {
                            <TrendChart
                                entries=ctx
                                    .weights
                                    .get()
                                    .iter()
                                    .map(|w| {
                                        (w.at, ctx.units.get().weight_to_display(w.pounds))
                                    })
                                    .collect()
                                label=format!(
                                    "over time ({})",
                                    ctx.units.get().weight_label(),
                                )
                            />
                        }
                    }}
                </div>
                <div>
                    <h4>"Glucose"</h4>
                    {move || {
                        view! {
                            <TrendChart
                                entries=ctx
                                    .glucose
                                    .get()
                                    .iter()
                                    .map(|g| (g.at, g.mg_dl))
                                    .collect()
                                label="over time (mg/dL)".to_string()
                            />
                        }
                    }}
                </div>
            </div>
        </section>
        <section class="panel">
            <h2>"Recent activity"</h2>
            <Show
                when=move || ctx.loaded.get()
                fallback=|| view! { <p class="dim">"Loading…"</p> }
            >
                <Show
                    when=move || !recent().is_empty()
                    fallback=|| {
                        view! {
                            <p class="dim">
                                "Nothing yet. Log a weight, a dose or some water to start."
                            </p>
                        }
                    }
                >
                    <table>
                        <tbody>
                            <For
                                each=recent
                                key=|a: &Activity| a.at().to_string()
                                let:item
                            >
                                <tr>
                                    <td>{time::fmt_local(item.at())}</td>
                                    <td>
                                        {match &item {
                                            Activity::Weight(w) => {
                                                format!(
                                                    "Weight: {:.1} {}",
                                                    ctx.units.get().weight_to_display(w.pounds),
                                                    ctx.units.get().weight_label(),
                                                )
                                            }
                                            Activity::Dose(d) => {
                                                format!("{}: {}", d.medication, d.dose)
                                            }
                                            Activity::Water(w) => {
                                                format!(
                                                    "Water: {:.0} {}",
                                                    ctx.units.get().water_to_display(w.ounces),
                                                    ctx.units.get().water_label(),
                                                )
                                            }
                                            Activity::Food(e, f) => {
                                                format!(
                                                    "{}: {:.0} kcal",
                                                    f.name,
                                                    e.servings * f.calories,
                                                )
                                            }
                                            Activity::Glucose(g) => {
                                                if g.kind == qh_core::models::GlucoseKind::DailyAverage {
                                                    format!("Glucose: {:.0} mg/dL (daily avg)", g.mg_dl)
                                                } else {
                                                    format!("Glucose: {:.0} mg/dL", g.mg_dl)
                                                }
                                            }
                                            Activity::Vital(v) => {
                                                let s = crate::vitals::fmt_vital(v);
                                                format!("Vitals: {s}")
                                            }
                                        }}
                                    </td>
                                    <td class="row-del-cell">
                                        {crate::del_btn(ctx, item.delete_target().0, item.delete_target().1)}
                                    </td>
                                </tr>
                            </For>
                        </tbody>
                    </table>
                </Show>
            </Show>
        </section>
    }
}
