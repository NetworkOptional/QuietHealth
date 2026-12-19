use leptos::prelude::*;
use leptos::task::spawn_local_scoped_with_cancellation as spawn_local;
use qh_core::models::{dose_steps_for, DoseEntry, GLP1_MEDICATIONS, INJECTION_SITES};

use crate::{api::{self, SafeSet}, refresh, time, Ctx};

const CUSTOM: &str = "__custom";

#[component]
pub fn DosesPanel() -> impl IntoView {
    let ctx = use_context::<Ctx>().unwrap();
    let medication = RwSignal::new(String::new());
    let dose_sel = RwSignal::new(String::new());
    let dose_custom = RwSignal::new(String::new());
    let site_sel = RwSignal::new(String::new());
    let site_custom = RwSignal::new(String::new());
    let note = RwSignal::new(String::new());
    let at = RwSignal::new(time::now_local_input());

    let submit = move |_| {
        let med_v = medication.get().trim().to_string();
        let dose_v = if dose_sel.get() == CUSTOM {
            dose_custom.get().trim().to_string()
        } else {
            dose_sel.get().trim().to_string()
        };
        if med_v.is_empty() || dose_v.is_empty() {
            ctx.toast.sset(Some("Medication and dose are both required".into()));
            return;
        }
        let at_v = match time::local_to_ts(&at.get()) {
            Some(t) => t,
            None => {
                ctx.toast.sset(Some("Date and time did not parse".into()));
                return;
            }
        };
        let site_v = if site_sel.get() == CUSTOM {
            site_custom.get().trim().to_string()
        } else {
            site_sel.get().trim().to_string()
        };
        let note_v = note.get().trim().to_string();
        spawn_local(async move {
            let args = serde_json::json!({
                "medication": med_v,
                "dose": dose_v,
                "at": at_v,
                "site": (!site_v.is_empty()).then_some(site_v),
                "note": (!note_v.is_empty()).then_some(note_v),
            });
            match api::call::<_, DoseEntry>("add_dose", &args).await {
                Ok(_) => {
                    dose_sel.sset(String::new());
                    dose_custom.sset(String::new());
                    site_sel.sset(String::new());
                    site_custom.sset(String::new());
                    note.sset(String::new());
                    refresh(ctx);
                }
                Err(e) => ctx.toast.sset(Some(e)),
            }
        });
    };

    view! {
        <section class="panel">
            <h2>"Log a dose"</h2>
            <div class="form-grid">
                <label>
                    "Medication"
                    <input type="text" list="med-list" bind:value=medication />
                    <datalist id="med-list">
                        {GLP1_MEDICATIONS
                            .iter()
                            .map(|m| view! { <option value=*m></option> })
                            .collect_view()}
                    </datalist>
                </label>
                <label>
                    "Dose"
                    <select bind:value=dose_sel>
                        <option value="">"-"</option>
                        {move || {
                            dose_steps_for(&medication.get())
                                .iter()
                                .map(|d| {
                                    view! { <option value=*d>{*d}</option> }
                                })
                                .collect_view()
                        }}
                        <option value=CUSTOM>"Custom…"</option>
                    </select>
                    <Show when=move || dose_sel.get() == CUSTOM>
                        <input
                            type="text"
                            placeholder="e.g. 3.5 mg"
                            bind:value=dose_custom
                        />
                    </Show>
                </label>
                <label>
                    "When"
                    <input type="datetime-local" bind:value=at />
                </label>
                <label>
                    "Site (optional)"
                    <select bind:value=site_sel>
                        <option value="">"-"</option>
                        {INJECTION_SITES
                            .iter()
                            .map(|s| view! { <option value=*s>{*s}</option> })
                            .collect_view()}
                        <option value=CUSTOM>"Custom…"</option>
                    </select>
                    <Show when=move || site_sel.get() == CUSTOM>
                        <input
                            type="text"
                            placeholder="e.g. hip"
                            bind:value=site_custom
                        />
                    </Show>
                </label>
                <label>
                    "Note (optional)"
                    <input type="text" bind:value=note />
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
                    when=move || !ctx.doses.get().is_empty()
                    fallback=|| view! { <p class="dim">"No doses logged yet."</p> }
                >
                    <table>
                        <tbody>
                            <For
                                each=move || ctx.doses.get()
                                key=|d: &DoseEntry| d.id.unwrap_or(0)
                                let:entry
                            >
                                <tr>
                                    <td>{time::fmt_local(&entry.at)}</td>
                                    <td>{entry.medication.clone()}</td>
                                    <td>{entry.dose.clone()}</td>
                                    <td class="dim">
                                        {entry
                                            .site
                                            .clone()
                                            .or(entry.note.clone())
                                            .unwrap_or_default()}
                                    </td>
                                    <td class="row-del-cell">
                                        {crate::del_btn(ctx, "dose_entries", entry.id.unwrap_or(0))}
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
