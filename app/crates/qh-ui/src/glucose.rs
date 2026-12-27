use leptos::prelude::*;
use leptos::task::spawn_local_scoped_with_cancellation as spawn_local;
use qh_core::models::{GlucoseEntry, GlucoseKind};

use crate::{api::{self, SafeSet}, refresh, time, Ctx};

#[component]
pub fn GlucosePanel() -> impl IntoView {
    let ctx = use_context::<Ctx>().unwrap();
    let kind = RwSignal::new("daily_avg".to_string());
    let mg_dl = RwSignal::new(String::new());
    let at = RwSignal::new(time::now_local_input());
    let day = RwSignal::new(time::today_date_input());
    let note = RwSignal::new(String::new());

    let submit = move |_| {
        let mg_v: f64 = match mg_dl.get().trim().parse() {
            Ok(v) if v > 0.0 => v,
            _ => {
                ctx.toast.sset(Some("Enter a reading in mg/dL".into()));
                return;
            }
        };
        let kind_v = kind.get();
        let at_v = match if kind_v == "daily_avg" {
            time::date_to_noon_ts(&day.get())
        } else {
            time::local_to_ts(&at.get())
        } {
            Some(t) => t,
            None => {
                ctx.toast.sset(Some("Date did not parse".into()));
                return;
            }
        };
        let note_v = note.get().trim().to_string();
        spawn_local(async move {
            let args = serde_json::json!({
                "mgDl": mg_v,
                "at": at_v,
                "kind": kind_v,
                "note": (!note_v.is_empty()).then_some(note_v),
            });
            match api::call::<_, GlucoseEntry>("add_glucose", &args).await {
                Ok(_) => {
                    mg_dl.sset(String::new());
                    note.sset(String::new());
                    refresh(ctx);
                }
                Err(e) => ctx.toast.sset(Some(e)),
            }
        });
    };

    view! {
        <section class="panel">
            <h2>"Log a reading"</h2>
            <div class="form-grid">
                <label>
                    "Type"
                    <select bind:value=kind>
                        <option value="daily_avg">"Daily average"</option>
                        <option value="spot">"Timed reading"</option>
                    </select>
                </label>
                <label>
                    "mg/dL"
                    <input type="number" step="1" min="0" bind:value=mg_dl />
                </label>
                {move || {
                    if kind.get() == "daily_avg" {
                        view! {
                            <label>
                                "Date"
                                <input type="date" bind:value=day />
                            </label>
                        }
                        .into_any()
                    } else {
                        view! {
                            <label>
                                "When"
                                <input type="datetime-local" bind:value=at />
                            </label>
                        }
                        .into_any()
                    }
                }}
                <label>
                    "Note (optional)"
                    <input type="text" placeholder="fasting, pre-meal..." bind:value=note />
                </label>
                <button on:click=submit>"Add"</button>
            </div>
            <p class="dim">
                "Daily average is one number for the whole day, the way a CGM reports it.
                Timed reading is for fingersticks and spot checks. Typical fasting range is
                70-99 mg/dL; the trend line lives on the dashboard."
            </p>
        </section>
        <section class="panel">
            <h2>"Recent"</h2>
            <Show
                when=move || ctx.loaded.get()
                fallback=|| view! { <p class="dim">"Loading..."</p> }
            >
                <Show
                    when=move || !ctx.glucose.get().is_empty()
                    fallback=|| view! { <p class="dim">"No readings yet."</p> }
                >
                    <table>
                        <tbody>
                            <For
                                each=move || ctx.glucose.get()
                                key=|g: &GlucoseEntry| g.id.unwrap_or(0)
                                let:entry
                            >
                                <tr>
                                    <td>
                                        {match entry.kind {
                                            GlucoseKind::DailyAverage => view! {
                                                {time::fmt_day(&entry.at)} " " <span class="tag">"avg"</span>
                                            }
                                            .into_any(),
                                            GlucoseKind::Spot => {
                                                view! { {time::fmt_local(&entry.at)} }.into_any()
                                            }
                                        }}
                                    </td>
                                    <td>{format!("{:.0} mg/dL", entry.mg_dl)}</td>
                                    <td class="dim">{entry.note.clone().unwrap_or_default()}</td>
                                    <td class="row-del-cell">
                                        {crate::del_btn(ctx, "glucose_entries", entry.id.unwrap_or(0))}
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
