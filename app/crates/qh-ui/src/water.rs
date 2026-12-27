use leptos::prelude::*;
use leptos::task::spawn_local_scoped_with_cancellation as spawn_local;
use qh_core::models::WaterEntry;

use crate::{api::{self, SafeSet}, refresh, time, Ctx};

#[component]
pub fn WaterPanel() -> impl IntoView {
    let ctx = use_context::<Ctx>().unwrap();
    let ounces = RwSignal::new(String::new());
    let at = RwSignal::new(time::now_local_input());

    let log = move |oz: f64, at_v: String| {
        spawn_local(async move {
            let args = serde_json::json!({ "ounces": oz, "at": at_v });
            match api::call::<_, WaterEntry>("add_water", &args).await {
                Ok(_) => refresh(ctx),
                Err(e) => ctx.toast.sset(Some(e)),
            }
        });
    };

    let quick = move |oz: f64| {
        let at_v = jiff::Timestamp::now().to_string();
        log(oz, at_v);
    };

    let submit = move |_| {
        let oz: f64 = match ounces.get().trim().parse::<f64>() {
            Ok(v) if v > 0.0 => ctx.units.get().water_from_display(v),
            _ => {
                ctx.toast.sset(Some("Enter an amount".into()));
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
        ounces.sset(String::new());
        log(oz, at_v);
    };

    let today_total = move || {
        ctx.waters
            .get()
            .iter()
            .filter(|w| time::is_today(&w.at))
            .map(|w| w.ounces)
            .sum::<f64>()
    };

    view! {
        <section class="panel">
            <h2>{move || format!("Today: {:.0} {}", ctx.units.get().water_to_display(today_total()), ctx.units.get().water_label())}</h2>
            <div class="quick">
                {[8.0_f64, 12.0, 16.0, 24.0]
                    .map(|oz| {
                        view! {
                            <button class="quick-btn" on:click=move |_| quick(oz)>
                                {format!(
                                    "{:.0} {}",
                                    ctx.units.get().water_to_display(oz),
                                    ctx.units.get().water_label(),
                                )}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
            <div class="form-grid">
                <label>
                    {move || format!("Amount ({})", ctx.units.get().water_label())}
                    <input type="number" step="1" min="0" bind:value=ounces />
                </label>
                <label>
                    "When"
                    <input type="datetime-local" bind:value=at />
                </label>
                <button on:click=submit>"Add"</button>
            </div>
        </section>
        <section class="panel">
            <h2>"Recent"</h2>
            <Show
                when=move || ctx.loaded.get()
                fallback=|| view! { <p class="dim">"Loading…"</p> }
            >
                <Show
                    when=move || !ctx.waters.get().is_empty()
                    fallback=|| view! { <p class="dim">"Nothing logged yet."</p> }
                >
                    <table>
                        <tbody>
                            <For
                                each=move || ctx.waters.get()
                                key=|w: &WaterEntry| w.id.unwrap_or(0)
                                let:entry
                            >
                                <tr>
                                    <td>{time::fmt_local(&entry.at)}</td>
                                    <td>
                                        {format!(
                                            "{:.0} {}",
                                            ctx.units.get().water_to_display(entry.ounces),
                                            ctx.units.get().water_label(),
                                        )}
                                    </td>
                                    <td class="row-del-cell">
                                        {crate::del_btn(ctx, "water_entries", entry.id.unwrap_or(0))}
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
