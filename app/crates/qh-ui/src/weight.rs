use leptos::prelude::*;
use leptos::task::spawn_local_scoped_with_cancellation as spawn_local;
use qh_core::models::{daily_targets, WeightEntry};

use crate::{api::{self, SafeSet}, refresh, time, Ctx};

#[component]
pub fn WeightPanel() -> impl IntoView {
    let ctx = use_context::<Ctx>().unwrap();
    let pounds = RwSignal::new(String::new());
    let at = RwSignal::new(time::now_local_input());
    let note = RwSignal::new(String::new());

    let submit = move |_| {
        let pounds_v: f64 = match pounds.get().trim().parse::<f64>() {
            Ok(v) if v > 0.0 => ctx.units.get().weight_from_display(v),
            _ => {
                ctx.toast.sset(Some("Enter a weight".into()));
                return;
            }
        };
        let at_v = match time::local_to_ts(&at.get()) {
            Some(t) => t,
            None => {
                ctx.toast.sset(Some("Date and time did not parse".into()));
                return;
            }
        };
        let note_v = note.get().trim().to_string();
        spawn_local(async move {
            let args = serde_json::json!({
                "pounds": pounds_v,
                "at": at_v,
                "note": (!note_v.is_empty()).then_some(note_v),
            });
            match api::call::<_, WeightEntry>("add_weight", &args).await {
                Ok(_) => {
                    pounds.sset(String::new());
                    note.sset(String::new());
                    refresh(ctx);
                }
                Err(e) => ctx.toast.sset(Some(e)),
            }
        });
    };

    view! {
        <section class="panel">
            <h2>"Log weight"</h2>
            <div class="form-grid">
                <label>
                    {move || format!("Weight ({})", ctx.units.get().weight_label())}
                    <input type="number" step="0.1" min="0" bind:value=pounds />
                </label>
                <label>
                    "When"
                    <input type="datetime-local" bind:value=at />
                </label>
                <label>
                    "Note (optional)"
                    <input type="text" bind:value=note />
                </label>
                <button on:click=submit>"Add"</button>
            </div>
        </section>
        {move || goal_card(ctx)}
        <section class="panel">
            <h2>"Recent"</h2>
            <Show
                when=move || ctx.loaded.get()
                fallback=|| view! { <p class="dim">"Loading…"</p> }
            >
                <Show
                    when=move || !ctx.weights.get().is_empty()
                    fallback=|| view! { <p class="dim">"No entries yet."</p> }
                >
                    <table>
                        <tbody>
                            <For
                                each=move || ctx.weights.get()
                                key=|w: &WeightEntry| w.id.unwrap_or(0)
                                let:entry
                            >
                                <tr>
                                    <td>{time::fmt_local(&entry.at)}</td>
                                    <td>
                                        {format!(
                                            "{:.1} {}",
                                            ctx.units.get().weight_to_display(entry.pounds),
                                            ctx.units.get().weight_label(),
                                        )}
                                    </td>
                                    <td class="dim">{entry.note.clone().unwrap_or_default()}</td>
                                    <td class="row-del-cell">
                                        {crate::del_btn(ctx, "weight_entries", entry.id.unwrap_or(0))}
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

/// Local calendar date N days from now, "Dec 20".
fn date_in(days: f64) -> String {
    use jiff::{tz::TimeZone, SignedDuration, Timestamp};
    (Timestamp::now() + SignedDuration::from_secs((days * 86400.0) as i64))
        .to_zoned_datetime(TimeZone::system())
        .date()
        .strftime("%b %-d")
        .to_string()
}

/// The goal/projection card. Only renders when a goal weight is set and at
/// least one weight exists. All pace numbers are estimates; the realized
/// figures only count days where food was actually logged.
fn goal_card(ctx: Ctx) -> impl IntoView {
    let p = match ctx.profile.get() {
        Some(p) if p.goal_weight_lb > 0.0 => p,
        _ => {
            return view! {}.into_any();
        }
    };
    let weights = ctx.weights.get();
    if weights.is_empty() {
        return view! {}.into_any();
    }
    let cur = weights.iter().map(|w| w.at).max().unwrap();
    let cur_lb = weights
        .iter()
        .find(|w| w.at == cur)
        .map(|w| w.pounds)
        .unwrap_or(0.0);
    let units = ctx.units.get();
    let t = daily_targets(&p, cur_lb);
    let remaining = cur_lb - p.goal_weight_lb;
    let deficit = t.maintenance_kcal - t.calories_kcal;

    // Actual pace: least-squares slope over the last 28 days of weigh-ins.
    let mut pts: Vec<(f64, f64)> = weights
        .iter()
        .map(|w| (w.at.as_second() as f64 / 86400.0, w.pounds))
        .filter(|(d, _)| *d > cur.as_second() as f64 / 86400.0 - 28.0)
        .collect();
    pts.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let slope_day = if pts.len() >= 3 && pts.last().unwrap().0 - pts[0].0 >= 3.0 {
        let n = pts.len() as f64;
        let mx = pts.iter().map(|p| p.0).sum::<f64>() / n;
        let my = pts.iter().map(|p| p.1).sum::<f64>() / n;
        let mut num = 0.0;
        let mut den = 0.0;
        for (x, y) in &pts {
            num += (x - mx) * (y - my);
            den += (x - mx) * (x - mx);
        }
        (den > 0.0).then(|| num / den)
    } else {
        None
    };

    // Realized deficit: maintenance minus average logged intake, counting
    // only days with at least 300 kcal logged (partial days skew it).
    let mut eaten_days = 0usize;
    let mut eaten_sum = 0.0;
    {
        let mut by_day: std::collections::BTreeMap<jiff::civil::Date, f64> =
            std::collections::BTreeMap::new();
        let cutoff = cur.as_second() - 14 * 86400;
        for (e, f) in ctx.food_log.get() {
            if e.at.as_second() < cutoff {
                continue;
            }
            let d = e
                .at
                .to_zoned_datetime(jiff::tz::TimeZone::system())
                .date();
            *by_day.entry(d).or_default() += e.servings * f.calories;
        }
        for (_, kcal) in by_day {
            if kcal >= 300.0 {
                eaten_days += 1;
                eaten_sum += kcal;
            }
        }
    }

    view! {
        <section class="panel">
            <h2>"Goal"</h2>
            <div class="goal-grid">
                <div class="goal-stat">
                    <span class="dim">"Current"</span>
                    <strong>{format!("{:.1} {}", units.weight_to_display(cur_lb), units.weight_label())}</strong>
                </div>
                <div class="goal-stat">
                    <span class="dim">"Goal"</span>
                    <strong>{format!("{:.1} {}", units.weight_to_display(p.goal_weight_lb), units.weight_label())}</strong>
                </div>
                <div class="goal-stat">
                    <span class="dim">"To go"</span>
                    <strong>{
                        if remaining <= 0.0 {
                            "reached".to_string()
                        } else {
                            format!("{:.1} {}", units.weight_to_display(remaining), units.weight_label())
                        }
                    }</strong>
                </div>
                <div class="goal-stat">
                    <span class="dim">"Calorie target"</span>
                    <strong>{format!("{:.0} kcal", t.calories_kcal)}</strong>
                </div>
            </div>
            <div class="goal-lines">
            {
                let mut lines_v: Vec<String> = vec![];
                if deficit > 0.0 {
                    lines_v.push(format!("Deficit {:.0} kcal/day below maintenance ({:.0} kcal).", deficit, t.maintenance_kcal));
                }
                if t.floored {
                    lines_v.push("The requested deficit hit the safety floor - target clamped.".into());
                }
                if remaining > 0.0 && p.loss_rate_lb_week > 0.0 {
                    lines_v.push(format!(
                        "At the planned {:.1} lb/week: goal around {}.",
                        p.loss_rate_lb_week,
                        date_in(remaining / p.loss_rate_lb_week * 7.0),
                    ));
                }
                match slope_day {
                    Some(s) if s < -0.02 && remaining > 0.0 => lines_v.push(format!(
                        "Recent trend {:.2} lb/week - on that pace, around {}.",
                        -s * 7.0,
                        date_in(remaining / (-s * 7.0) * 7.0),
                    )),
                    Some(_) if remaining > 0.0 => lines_v.push(
                        "Recent weigh-ins are not trending toward the goal.".into(),
                    ),
                    _ => {}
                }
                if eaten_days >= 3 {
                    let avg = eaten_sum / eaten_days as f64;
                    let realized = t.maintenance_kcal - avg;
                    let mut s = format!(
                        "Logged intake averages {:.0} kcal/day over {} days",
                        avg, eaten_days
                    );
                    if realized > 0.0 {
                        s.push_str(&format!(" - a realized deficit of {:.0}/day.", realized));
                    } else {
                        s.push_str(&format!(" - a realized surplus of {:.0}/day.", -realized));
                    }
                    lines_v.push(s);
                    if avg < t.calories_kcal * 0.75 {
                        lines_v.push(
                            "Logged intake is running far under target - check you are eating enough.".into(),
                        );
                    }
                }
                lines_v
                    .into_iter()
                    .map(|l| view! { <p class="dim goal-line">{l}</p> })
                    .collect_view()
            }
            </div>
        </section>
    }
    .into_any()
}
