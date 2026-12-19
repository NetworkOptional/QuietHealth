use leptos::prelude::*;
use leptos::task::spawn_local_scoped_with_cancellation as spawn_local;
use qh_core::models::VitalEntry;

use crate::{api::{self, SafeSet}, refresh, time, Ctx};

fn opt_f(signal: RwSignal<String>) -> Option<f64> {
    signal.get().trim().parse().ok().filter(|v| *v > 0.0)
}

pub fn fmt_vital(v: &VitalEntry) -> String {
    let mut parts = Vec::new();
    if let (Some(s), Some(d)) = (v.systolic, v.diastolic) {
        parts.push(format!("{s:.0}/{d:.0} mmHg"));
    } else {
        if let Some(s) = v.systolic {
            parts.push(format!("{s:.0} sys"));
        }
        if let Some(d) = v.diastolic {
            parts.push(format!("{d:.0} dia"));
        }
    }
    if let Some(p) = v.pulse_bpm {
        parts.push(format!("{p:.0} bpm"));
    }
    if let Some(o) = v.spo2_pct {
        parts.push(format!("SpO2 {o:.0}%"));
    }
    parts.join(" · ")
}

#[component]
pub fn VitalsPanel() -> impl IntoView {
    let ctx = use_context::<Ctx>().unwrap();

    let sys = RwSignal::new(String::new());
    let dia = RwSignal::new(String::new());
    let pulse = RwSignal::new(String::new());
    let spo2 = RwSignal::new(String::new());
    let at = RwSignal::new(time::now_local_input());
    let note = RwSignal::new(String::new());

    let save = move |_| {
        if [opt_f(sys), opt_f(dia), opt_f(pulse), opt_f(spo2)]
            .iter()
            .all(Option::is_none)
        {
            ctx.toast.sset(Some("Enter at least one reading".into()));
            return;
        }
        let at_v = match time::local_to_ts(&at.get()) {
            Some(t) => t,
            None => {
                ctx.toast.sset(Some("Date and time did not parse".into()));
                return;
            }
        };
        let note_v = {
            let v = note.get().trim().to_string();
            (!v.is_empty()).then_some(v)
        };
        spawn_local(async move {
            let args = serde_json::json!({
                "at": at_v,
                "systolic": opt_f(sys),
                "diastolic": opt_f(dia),
                "pulseBpm": opt_f(pulse),
                "spo2Pct": opt_f(spo2),
                "note": note_v,
            });
            match api::call::<_, VitalEntry>("add_vital", &args).await {
                Ok(_) => {
                    for s in [sys, dia, pulse, spo2, note] {
                        s.sset(String::new());
                    }
                    refresh(ctx);
                }
                Err(e) => ctx.toast.sset(Some(e)),
            }
        });
    };

    view! {
        <section class="panel">
            <h2>"Log vitals"</h2>
            <p class="dim">
                "Fill in whatever your cuff or oximeter gave you - empty fields are skipped."
            </p>
            <div class="form-grid">
                <label>
                    "Systolic (mmHg)"
                    <input type="number" bind:value=sys />
                </label>
                <label>
                    "Diastolic (mmHg)"
                    <input type="number" bind:value=dia />
                </label>
                <label>
                    "Pulse (bpm)"
                    <input type="number" bind:value=pulse />
                </label>
                <label>
                    "SpO2 (%)"
                    <input type="number" step="0.1" bind:value=spo2 />
                </label>
                <label>
                    "When"
                    <input type="datetime-local" bind:value=at />
                </label>
                <label>
                    "Note"
                    <input type="text" bind:value=note />
                </label>
                <button on:click=save>"Save"</button>
            </div>
        </section>
        <section class="panel">
            <h2>"Recent"</h2>
            <Show
                when=move || ctx.loaded.get()
                fallback=|| view! { <p class="dim">"Loading…"</p> }
            >
                <Show
                    when=move || !ctx.vitals.get().is_empty()
                    fallback=|| view! { <p class="dim">"No readings yet."</p> }
                >
                    <table>
                        <tbody>
                            <For
                                each=move || ctx.vitals.get()
                                key=|v: &VitalEntry| v.id.unwrap_or(0)
                                let:v
                            >
                                <tr>
                                    <td>{time::fmt_local(&v.at)}</td>
                                    <td>{fmt_vital(&v)}</td>
                                    <td class="dim">{v.note.clone().unwrap_or_default()}</td>
                                    <td class="row-del-cell">
                                        {crate::del_btn(ctx, "vitals", v.id.unwrap_or(0))}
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
