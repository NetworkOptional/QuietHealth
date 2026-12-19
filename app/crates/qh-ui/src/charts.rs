use leptos::prelude::*;
use qh_core::models::{FoodItem, FoodLogEntry, GlucoseEntry};

use crate::{api::{SafeSet}, chart, icons::Icon, Ctx};

#[component]
pub fn ChartsPanel() -> impl IntoView {
    let ctx = use_context::<Ctx>().unwrap();
    let weekly = RwSignal::new(false);

    view! {
        <div class="range-toggle">
            <button
                class:active=move || !weekly.get()
                on:click=move |_| weekly.sset(false)
            >
                "7 days"
            </button>
            <button
                class:active=move || weekly.get()
                on:click=move |_| weekly.sset(true)
            >
                "5 weeks"
            </button>
        </div>
        <section class="panel">
            <h2>
                <Icon name="weight"/> " Weight"
            </h2>
            {move || {
                view! {
                    <chart::TrendChart
                        entries=ctx
                            .weights
                            .get()
                            .iter()
                            .map(|w| (w.at, ctx.units.get().weight_to_display(w.pounds)))
                            .collect()
                        label=format!(
                            "over time ({})",
                            ctx.units.get().weight_label(),
                        )
                    />
                }
            }}
        </section>
        <section class="panel">
            <h2>
                <Icon name="water"/> " Water"
            </h2>
            {move || {
                view! {
                    <chart::BarChart
                        entries=ctx
                            .waters
                            .get()
                            .iter()
                            .map(|w| {
                                (w.at, ctx.units.get().water_to_display(w.ounces))
                            })
                            .collect()
                        unit=ctx.units.get().water_label().to_string()
                        weekly=Signal::derive(move || weekly.get())
                    />
                }
            }}
        </section>
        <section class="panel">
            <h2>
                <Icon name="food"/> " Calories"
            </h2>
            {move || {
                view! {
                    <chart::BarChart
                        entries=ctx
                            .food_log
                            .get()
                            .iter()
                            .map(|(e, f)| (e.at, e.servings * f.calories))
                            .collect()
                        unit="kcal".to_string()
                        weekly=Signal::derive(move || weekly.get())
                    />
                }
            }}
        </section>
        <section class="panel">
            <h2>
                <Icon name="food"/> " Macro split, today"
            </h2>
            {move || {
                let start = chart::today_start();
                let log = ctx.food_log.get();
                let sum = |f: &dyn Fn(&FoodItem) -> f64| -> f64 {
                    log.iter()
                        .filter(|(e, _)| e.at >= start)
                        .map(|(e, item)| e.servings * f(item))
                        .sum()
                };
                view! {
                    <chart::StackedBar
                        segments=vec![
                            ("Protein".to_string(), sum(&|i| i.protein_g), "#4fae6b"),
                            ("Carbs".to_string(), sum(&|i| i.carbs_g), "#d9a441"),
                            ("Fat".to_string(), sum(&|i| i.fat_g), "#6b8fae"),
                        ]
                    />
                }
            }}
        </section>
        <section class="panel">
            <h2>
                <Icon name="charts"/>
                {move || {
                    if weekly.get() { " Nutrients, weekly" } else { " Nutrients, last 7 days" }
                }}
            </h2>
            {move || {
                let t = ctx
                    .profile
                    .get()
                    .and_then(|p| {
                        ctx.weights
                            .get()
                            .first()
                            .map(|w| qh_core::models::daily_targets(&p, w.pounds))
                    });
                nutrient_table(ctx.food_log.get(), t, weekly.get())
            }}
        </section>
        <section class="panel">
            <h2>
                <Icon name="glucose"/> " Glucose"
            </h2>
            {move || {
                view! {
                    <chart::TrendChart
                        entries=ctx
                            .glucose
                            .get()
                            .iter()
                            .map(|g: &GlucoseEntry| (g.at, g.mg_dl))
                            .collect()
                        label="over time (mg/dL)".to_string()
                    />
                }
            }}
        </section>
    }
}

/// Days-or-weeks x nutrients grid, oldest first, plus a target row when a
/// profile and a weight entry exist. Weekly mode buckets the last 35 days
/// into trailing 7-day windows.
fn nutrient_table(
    log: Vec<(FoodLogEntry, FoodItem)>,
    targets: Option<qh_core::models::DailyTargets>,
    weekly: bool,
) -> impl IntoView {
    let windows: Vec<(String, jiff::Timestamp, jiff::Timestamp)> = {
        let tz = jiff::tz::TimeZone::system();
        let today_start = chart::today_start();
        let mut w = Vec::new();
        if weekly {
            for back in (0..5_i64).rev() {
                let start = jiff::Timestamp::from_second(
                    today_start.as_second() - (back * 7 + 6) * 86400,
                )
                .unwrap();
                let end = jiff::Timestamp::from_second(start.as_second() + 7 * 86400)
                    .unwrap();
                let label = start
                    .to_zoned_datetime(tz.clone())
                    .strftime("w/o %m/%d")
                    .to_string();
                w.push((label, start, end));
            }
        } else {
            for back in (0..7_i64).rev() {
                let start = jiff::Timestamp::from_second(
                    today_start.as_second() - back * 86400,
                )
                .unwrap();
                let end = jiff::Timestamp::from_second(start.as_second() + 86400).unwrap();
                let label = start
                    .to_zoned_datetime(tz.clone())
                    .strftime("%a %m/%d")
                    .to_string();
                w.push((label, start, end));
            }
        }
        w
    };
    let days: Vec<_> = {
        let mut d = Vec::new();
        for (label, start, end) in windows {
            let rows: Vec<&(FoodLogEntry, FoodItem)> = log
                .iter()
                .filter(|(e, _)| e.at >= start && e.at < end)
                .collect();
            let sum = |f: &dyn Fn(&(FoodLogEntry, FoodItem)) -> f64| -> f64 {
                rows.iter().map(|r| f(r)).sum()
            };
            d.push((
                label,
                sum(&|(e, i)| e.servings * i.calories),
                sum(&|(e, i)| e.servings * i.protein_g),
                sum(&|(e, i)| e.servings * i.carbs_g),
                sum(&|(e, i)| e.servings * i.fat_g),
                sum(&|(e, i)| e.servings * i.fiber_g),
                sum(&|(e, i)| e.servings * i.sugar_g),
                sum(&|(e, i)| e.servings * i.sodium_mg),
                sum(&|(e, i)| e.servings * i.caffeine_mg),
            ));
        }
        d
    };
    view! {
        <table class="nutrients">
            <thead>
                <tr>
                    <th>{if weekly { "Week" } else { "Day" }}</th>
                    <th>"kcal"</th>
                    <th>"Protein"</th>
                    <th>"Carbs"</th>
                    <th>"Fat"</th>
                    <th>"Fiber"</th>
                    <th>"Sugar"</th>
                    <th>"Sodium"</th>
                    <th>"Caffeine"</th>
                </tr>
            </thead>
            <tbody>
                {days
                    .into_iter()
                    .rev()
                    .map(
                        |(day, kcal, p, c, f, fib, sug, na, caf)| {
                            view! {
                                <tr>
                                    <td>{day}</td>
                                    <td>{format!("{kcal:.0}")}</td>
                                    <td>{format!("{p:.0}g")}</td>
                                    <td>{format!("{c:.0}g")}</td>
                                    <td>{format!("{f:.0}g")}</td>
                                    <td>{format!("{fib:.0}g")}</td>
                                    <td>{format!("{sug:.0}g")}</td>
                                    <td>{format!("{na:.0}mg")}</td>
                                    <td>{format!("{caf:.0}mg")}</td>
                                </tr>
                            }
                        },
                    )
                    .collect_view()}
                {targets
                    .map(|t| {
                        let mult = if weekly { 7.0 } else { 1.0 };
                        view! {
                            <tr class="target-row">
                                <td>"Target"</td>
                                <td>{format!("{:.0}", t.calories_kcal * mult)}</td>
                                <td>{format!("{:.0}g", t.protein_g * mult)}</td>
                                <td>"-"</td>
                                <td>"-"</td>
                                <td>{format!("{:.0}g", t.fiber_g * mult)}</td>
                                <td>{format!("<{:.0}g", t.added_sugar_g * mult)}</td>
                                <td>{format!("<{:.0}mg", t.sodium_mg * mult)}</td>
                                <td>{format!("<{:.0}mg", t.caffeine_mg * mult)}</td>
                            </tr>
                        }
                    })}
            </tbody>
        </table>
        <p class="dim">
            "Targets come from published USDA/IOM/FDA reference figures using your Settings
            profile and latest weight. They are estimates for comparison, not medical advice.
            Protein, fiber, and water are minimums; sugar, sodium, and caffeine are ceilings."
        </p>
    }
}
