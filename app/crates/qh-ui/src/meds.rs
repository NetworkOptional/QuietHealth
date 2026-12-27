use leptos::prelude::*;
use leptos::task::spawn_local_scoped_with_cancellation as spawn_local;
use qh_core::models::Medication;

use crate::{api::{self, SafeSet}, time, Ctx};

#[component]
pub fn MedsPanel() -> impl IntoView {
    let ctx = use_context::<Ctx>().unwrap();
    let meds = RwSignal::new(Vec::<Medication>::new());

    let m_name = RwSignal::new(String::new());
    let m_strength = RwSignal::new(String::new());
    let m_form = RwSignal::new("tablet".to_string());
    let m_schedule = RwSignal::new(String::new());
    let m_prescriber = RwSignal::new(String::new());
    let m_started = RwSignal::new(time::today_date_input());
    let m_note = RwSignal::new(String::new());

    let load = move || {
        spawn_local(async move {
            match api::call::<_, Vec<Medication>>("list_medications", &serde_json::json!({})).await {
                Ok(v) => meds.sset(v),
                Err(e) => ctx.toast.sset(Some(e)),
            }
        });
    };
    load();
    let reload: Callback<()> = Callback::new(move |_: ()| load());

    let save = move |_| {
        if m_name.get().trim().is_empty() {
            ctx.toast.sset(Some("A name is required".into()));
            return;
        }
        let started = match time::date_to_noon_ts(&m_started.get()) {
            Some(t) => t,
            None => {
                ctx.toast.sset(Some("Start date did not parse".into()));
                return;
            }
        };
        let opt = |s: String| {
            let v = s.trim().to_string();
            (!v.is_empty()).then_some(v)
        };
        let med = Medication {
            id: None,
            name: m_name.get(),
            strength: m_strength.get().trim().to_string(),
            form: m_form.get(),
            schedule: m_schedule.get().trim().to_string(),
            prescriber: opt(m_prescriber.get()),
            started: started.parse().unwrap_or_else(|_| jiff::Timestamp::now()),
            stopped: None,
            note: opt(m_note.get()),
        };
        spawn_local(async move {
            match api::call::<_, Medication>(
                "add_medication",
                &serde_json::json!({ "med": med }),
            )
            .await
            {
                Ok(_) => {
                    m_name.sset(String::new());
                    m_strength.sset(String::new());
                    m_schedule.sset(String::new());
                    m_prescriber.sset(String::new());
                    m_note.sset(String::new());
                    ctx.toast.sset(Some("Medication added".into()));
                    let _ = reload.try_run(());
                }
                Err(e) => ctx.toast.sset(Some(e)),
            }
        });
    };

    let set_stopped = move |id: i64, stop: bool| {
        let med = meds.get_untracked().into_iter().find(|m| m.id == Some(id));
        let Some(mut med) = med else { return };
        med.stopped = if stop {
            time::date_to_noon_ts(&time::today_date_input())
                .and_then(|t| t.parse().ok())
        } else {
            None
        };
        spawn_local(async move {
            match api::call::<_, ()>(
                "update_medication",
                &serde_json::json!({ "med": med }),
            )
            .await
            {
                Ok(_) => { let _ = reload.try_run(()); },
                Err(e) => ctx.toast.sset(Some(e)),
            }
        });
    };

    view! {
        {move || {
            let active: Vec<String> = meds
                .get()
                .iter()
                .filter(|m| m.stopped.is_none())
                .map(|m| m.name.clone())
                .collect();
            let flags = qh_core::interactions::flags(&active);
            if flags.is_empty() {
                return view! {}.into_any();
            }
            view! {
                <section class="panel flags">
                    <h2>"Worth asking about"</h2>
                    {flags
                        .into_iter()
                        .map(|f| view! { <p class="flag-line">{f}</p> })
                        .collect_view()}
                    <p class="dim">
                        "This is a short fixed list of known-risk pairs, not a real interaction
                        check - it only matches the pairs built into the app and says nothing
                        about anything else. Bring these up with your doctor or pharmacist
                        before changing anything."
                    </p>
                </section>
            }
            .into_any()
        }}

        <section class="panel">
            <h2>"Add a medication"</h2>
            <div class="form-grid">
                <label>
                    "Name"
                    <input type="text" placeholder="Metformin" bind:value=m_name />
                </label>
                <label>
                    "Strength"
                    <input type="text" placeholder="500 mg" bind:value=m_strength />
                </label>
                <label>
                    "Form"
                    <select bind:value=m_form>
                        <option value="tablet">"Tablet"</option>
                        <option value="capsule">"Capsule"</option>
                        <option value="injection">"Injection"</option>
                        <option value="patch">"Patch"</option>
                        <option value="liquid">"Liquid"</option>
                        <option value="drops">"Drops"</option>
                        <option value="inhaler">"Inhaler"</option>
                        <option value="other">"Other"</option>
                    </select>
                </label>
                <label>
                    "Schedule"
                    <input type="text" placeholder="once daily" bind:value=m_schedule />
                </label>
                <label>
                    "Prescriber (optional)"
                    <input type="text" bind:value=m_prescriber />
                </label>
                <label>
                    "Started"
                    <input type="date" bind:value=m_started />
                </label>
                <label>
                    "Note (optional)"
                    <input type="text" bind:value=m_note />
                </label>
                <button on:click=save>"Add"</button>
            </div>
        </section>

        <section class="panel">
            <h2>"Current"</h2>
            {move || {
                let active: Vec<Medication> = meds
                    .get()
                    .into_iter()
                    .filter(|m| m.stopped.is_none())
                    .collect();
                if active.is_empty() {
                    return view! { <p class="dim">"Nothing on the list yet."</p> }.into_any();
                }
                active
                    .into_iter()
                    .map(|m| view! { <MedRow m=m ctx=ctx on_toggle=set_stopped reload=reload/> })
                    .collect_view()
                    .into_any()
            }}
        </section>

        {move || {
            let stopped: Vec<Medication> = meds
                .get()
                .into_iter()
                .filter(|m| m.stopped.is_some())
                .collect();
            if stopped.is_empty() {
                return view! {}.into_any();
            }
            view! {
                <section class="panel">
                    <h2>"Stopped"</h2>
                    {stopped
                        .into_iter()
                        .map(|m| view! { <MedRow m=m ctx=ctx on_toggle=set_stopped reload=reload/> })
                        .collect_view()}
                </section>
            }
            .into_any()
        }}
    }
}

/// One med row: name, the detail line, stop/restart and delete.
#[component]
fn MedRow(
    m: Medication,
    ctx: Ctx,
    on_toggle: impl Fn(i64, bool) + Copy + 'static,
    reload: Callback<()>,
) -> impl IntoView {
    let id = m.id.unwrap_or(0);
    let active = m.stopped.is_none();
    let mut bits = vec![];
    if !m.strength.is_empty() {
        bits.push(m.strength.clone());
    }
    if !m.form.is_empty() {
        bits.push(m.form.clone());
    }
    if !m.schedule.is_empty() {
        bits.push(m.schedule.clone());
    }
    if let Some(d) = &m.prescriber {
        bits.push(format!("rx {d}"));
    }
    bits.push(format!("since {}", time::fmt_day(&m.started)));
    if let Some(s) = &m.stopped {
        bits.push(format!("stopped {}", time::fmt_day(s)));
    }
    let detail = bits.join(" - ");

    view! {
        <div class="med-row">
            <div class="med-info">
                <strong>{m.name.clone()}</strong>
                <span class="dim">{detail}</span>
                {m.note.clone().map(|n| view! { <span class="dim">{n}</span> })}
            </div>
            <div class="med-actions">
                <button class="ghost" on:click=move |_| on_toggle(id, active)>
                    {if active { "Stop" } else { "Restart" }}
                </button>
                <button
                    class="row-del"
                    title="Delete this medication"
                    on:click=move |_| {
                        spawn_local(async move {
                            match api::call::<_, usize>(
                                "delete_entry",
                                &serde_json::json!({ "table": "medications", "id": id }),
                            )
                            .await
                            {
                                Ok(_) => { let _ = reload.try_run(()); },
                                Err(e) => ctx.toast.sset(Some(e)),
                            }
                        });
                    }
                >
                    "×"
                </button>
            </div>
        </div>
    }
}
