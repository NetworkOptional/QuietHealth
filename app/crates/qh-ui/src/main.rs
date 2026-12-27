use crate::api::{SafeSet};
mod api;
mod chart;
mod charts;
mod dashboard;
mod doses;
mod food;
mod glucose;
mod help;
mod icons;
mod meals;
mod meds;
mod quotes;
mod settings;
mod time;
mod vitals;
mod water;
mod weight;
mod welcome;

use leptos::prelude::*;
use leptos::task::spawn_local_scoped_with_cancellation as spawn_local;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use qh_core::models::{
    DoseEntry, FoodItem, FoodLogEntry, GlucoseEntry, Units, VitalEntry, WaterEntry, WeightEntry,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Panel {
    Home,
    Food,
    Meals,
    Exercise,
    Water,
    Weight,
    Vitals,
    Glucose,
    Doses,
    Meds,
    Charts,
    Reports,
    Settings,
    Help,
}

impl Panel {
    /// Sidebar order. Group label is shown above each block; the first
    /// group has no label so Home sits alone at the top.
    const GROUPS: [(&'static str, &'static [Panel]); 4] = [
        ("", &[Panel::Home]),
        (
            "Log",
            &[
                Panel::Food,
                Panel::Meals,
                Panel::Exercise,
                Panel::Water,
                Panel::Weight,
                Panel::Vitals,
                Panel::Glucose,
                Panel::Doses,
                Panel::Meds,
            ],
        ),
        ("Review", &[Panel::Charts, Panel::Reports]),
        ("App", &[Panel::Settings, Panel::Help]),
    ];

    fn label(self) -> &'static str {
        match self {
            Panel::Home => "Home",
            Panel::Food => "Food",
            Panel::Meals => "Meals",
            Panel::Exercise => "Exercise",
            Panel::Water => "Water",
            Panel::Weight => "Weight",
            Panel::Vitals => "Vitals",
            Panel::Glucose => "Glucose",
            Panel::Doses => "Doses",
            Panel::Meds => "Meds",
            Panel::Charts => "Charts",
            Panel::Reports => "Reports",
            Panel::Settings => "Settings",
            Panel::Help => "Help",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Panel::Home => "dashboard",
            Panel::Food => "food",
            Panel::Meals => "meals",
            Panel::Exercise => "exercise",
            Panel::Water => "water",
            Panel::Weight => "weight",
            Panel::Vitals => "vitals",
            Panel::Glucose => "glucose",
            Panel::Doses => "dose",
            Panel::Meds => "pills",
            Panel::Charts => "charts",
            Panel::Reports => "reports",
            Panel::Settings => "settings",
            Panel::Help => "help",
        }
    }
}

/// Everything the panels share. All fields are signals, so the struct is Copy.
#[derive(Clone, Copy)]
pub struct Ctx {
    pub panel: RwSignal<Panel>,
    pub weights: RwSignal<Vec<WeightEntry>>,
    pub doses: RwSignal<Vec<DoseEntry>>,
    pub waters: RwSignal<Vec<WaterEntry>>,
    pub glucose: RwSignal<Vec<GlucoseEntry>>,
    pub vitals: RwSignal<Vec<VitalEntry>>,
    pub food_log: RwSignal<Vec<(FoodLogEntry, FoodItem)>>,
    pub units: RwSignal<Units>,
    pub profile: RwSignal<Option<qh_core::models::UserProfile>>,
    /// "light", "dark", or "system"; resolved before it lands on
    /// <body data-theme>.
    pub theme: RwSignal<String>,
    /// Display name from the welcome screen or Settings (meta.name).
    pub name: RwSignal<String>,
    /// True until meta.onboarded is set; shows the first-run overlay.
    pub welcome: RwSignal<bool>,
    pub loaded: RwSignal<bool>,
    pub toast: RwSignal<Option<String>>,
    /// The newest published release when it differs from the running build.
    pub update_latest: RwSignal<Option<String>>,
}

/// Pulls every log fresh from the store. Cheap at this scale; revisit if lists
/// ever get long enough to matter.
///
/// Deliberately NOT the scoped spawn: callers invoke this from inside other
/// task continuations, and a scoped task here would inherit that task's owner
/// and get cancelled the moment it ends - before the reload ever runs. Every
/// write is sset-guarded, so an unscoped task is safe.
#[derive(serde::Deserialize)]
struct UpdateStatePeek {
    latest: Option<String>,
    newer: bool,
}

pub fn refresh(ctx: Ctx) {
    leptos::task::spawn_local(async move {
        if let Ok(u) = api::call::<_, UpdateStatePeek>("get_update_state", &serde_json::json!({})).await {
            ctx.update_latest.sset(if u.newer { u.latest } else { None });
        }
        if let Ok(v) = api::call::<_, Vec<WeightEntry>>("list_weights", &serde_json::json!({})).await {
            ctx.weights.sset(v);
        }
        if let Ok(v) = api::call::<_, Vec<DoseEntry>>("list_doses", &serde_json::json!({})).await {
            ctx.doses.sset(v);
        }
        if let Ok(v) = api::call::<_, Vec<WaterEntry>>("list_water", &serde_json::json!({})).await {
            ctx.waters.sset(v);
        }
        if let Ok(v) = api::call::<_, Vec<GlucoseEntry>>("list_glucose", &serde_json::json!({})).await {
            ctx.glucose.sset(v);
        }
        if let Ok(v) = api::call::<_, Vec<VitalEntry>>("list_vitals", &serde_json::json!({})).await {
            ctx.vitals.sset(v);
        }
        if let Ok(v) =
            api::call::<_, Vec<(FoodLogEntry, FoodItem)>>("list_food_log", &serde_json::json!({}))
                .await
        {
            ctx.food_log.sset(v);
        }
        if let Ok(v) =
            api::call::<_, Option<String>>("get_setting", &serde_json::json!({"key": "units"}))
                .await
        {
            ctx.units.sset(Units::from_setting(&v.unwrap_or_default()));
        }
        if let Ok(v) =
            api::call::<_, Option<String>>("get_setting", &serde_json::json!({"key": "profile"}))
                .await
        {
            ctx.profile.sset(
                v.and_then(|j| serde_json::from_str::<qh_core::models::UserProfile>(&j).ok()),
            );
        }
        if let Ok(v) =
            api::call::<_, Option<String>>("get_setting", &serde_json::json!({"key": "theme"}))
                .await
        {
            if let Some(t) = v {
                ctx.theme.sset(t);
            }
        }
        if let Ok(v) =
            api::call::<_, Option<String>>("get_setting", &serde_json::json!({"key": "name"}))
                .await
        {
            ctx.name.sset(v.unwrap_or_default());
        }
        if let Ok(v) =
            api::call::<_, Option<String>>("get_setting", &serde_json::json!({"key": "onboarded"}))
                .await
        {
            ctx.welcome.sset(v.as_deref() != Some("1"));
        }
        ctx.loaded.sset(true);
    });
}

/// A small x button that deletes one entry row, then refreshes so every
/// total, card, gauge, and chart recalculates.
pub fn del_btn(ctx: Ctx, table: &'static str, id: i64) -> impl IntoView {
    view! {
        <button
            class="row-del"
            title="Delete this entry"
            on:click=move |_| {
                spawn_local(async move {
                    match api::call::<_, usize>(
                        "delete_entry",
                        &serde_json::json!({ "table": table, "id": id }),
                    )
                    .await
                    {
                        Ok(_) => refresh(ctx),
                        Err(e) => ctx.toast.sset(Some(e)),
                    }
                });
            }
        >
            "×"
        </button>
    }
}

/// Placeholder for a page on the map that is not built yet. The blurb says
/// what it will do when it lands.
#[component]
fn ComingSoon(icon: &'static str, title: &'static str, blurb: &'static str) -> impl IntoView {
    view! {
        <div class="panel soon">
            <div class="soon-icon">
                <icons::Icon name=icon/>
            </div>
            <span class="soon-tag">"Coming soon"</span>
            <h2>{title}</h2>
            <p>{blurb}</p>
        </div>
    }
}

#[component]
fn App() -> impl IntoView {
    let ctx = Ctx {
        panel: RwSignal::new(Panel::Home),
        weights: RwSignal::new(vec![]),
        doses: RwSignal::new(vec![]),
        waters: RwSignal::new(vec![]),
        glucose: RwSignal::new(vec![]),
        vitals: RwSignal::new(vec![]),
        food_log: RwSignal::new(vec![]),
        units: RwSignal::new(Units::Imperial),
        profile: RwSignal::new(None),
        theme: RwSignal::new("light".to_string()),
        name: RwSignal::new(String::new()),
        welcome: RwSignal::new(false),
        loaded: RwSignal::new(false),
        toast: RwSignal::new(None),
        update_latest: RwSignal::new(None),
    };
    provide_context(ctx);
    refresh(ctx);

    // A panic in the previous run left a record in localStorage (see the
    // hook in main). Surface it once so the crash report reaches the user
    // instead of dying silently.
    if let Some(w) = web_sys::window() {
        if let Ok(Some(s)) = w.local_storage() {
            if let Ok(Some(p)) = s.get_item("qh_last_panic") {
                let _ = s.remove_item("qh_last_panic");
                ctx.toast.sset(Some(format!("Last session hit an internal error: {p}")));
            }
        }
    }

    // Keep <body data-theme> in step with the setting so every var flip is
    // instant, including the first paint after load. "system" resolves
    // through prefers-color-scheme and follows it live.
    let os_dark = RwSignal::new(false);
    if let Some(mq) = web_sys::window().and_then(|w| {
        w.match_media("(prefers-color-scheme: dark)").ok().flatten()
    }) {
        os_dark.sset(mq.matches());
        let cb = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
            if let Some(mq) = web_sys::window().and_then(|w| {
                w.match_media("(prefers-color-scheme: dark)").ok().flatten()
            }) {
                os_dark.sset(mq.matches());
            }
        });
        let _ = mq.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref());
        cb.forget();
    }
    Effect::new(move || {
        let theme = match ctx.theme.get().as_str() {
            "dark" => "dark",
            "system" => {
                if os_dark.get() {
                    "dark"
                } else {
                    "light"
                }
            }
            _ => "light",
        };
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Some(body) = doc.body() {
                let _ = body.set_attribute("data-theme", theme);
            }
        }
    });

    view! {
        <div class="shell">
            <aside class="rail">
                <div class="brand">
                    <icons::LogoMark/>
                    <div>
                        <h1>"QuietHealth"</h1>
                        <span class="dim">"On this machine, nowhere else."</span>
                    </div>
                </div>
                <nav>
                    {Panel::GROUPS
                        .iter()
                        .map(|(group, panels)| {
                            view! {
                                <div class="nav-group">
                                    {(!group.is_empty()).then(|| {
                                        view! { <div class="nav-label">{*group}</div> }
                                    })}
                                    {panels
                                        .iter()
                                        .map(|p| {
                                            let p = *p;
                                            view! {
                                                <button
                                                    class:active=move || ctx.panel.get() == p
                                                    on:click=move |_| ctx.panel.sset(p)
                                                >
                                                    <icons::Icon name=p.icon()/>
                                                    {p.label()}
                                                </button>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            }
                        })
                        .collect_view()}
                </nav>
                <div class="rail-foot">
                    <span class="dim">{concat!("v", env!("CARGO_PKG_VERSION"))}</span>
                    {move || ctx.update_latest.get().map(|latest| view! {
                        <button class="update-badge" title="A newer release exists. Open Settings, App updates for details."
                            on:click=move |_| ctx.panel.sset(Panel::Settings)>
                            {format!("Update {latest} available")}
                        </button>
                    })}
                    <span class="dim">"private by design"</span>
                </div>
            </aside>
            {move || {
                ctx.toast
                    .get()
                    .map(|t| {
                        // Auto-dismiss after 6s, but only if this exact
                        // message is still the one showing (a newer toast
                        // owns its own timer).
                        let msg = t.clone();
                        leptos::leptos_dom::helpers::set_timeout(
                            move || {
                                if ctx.toast.get().as_deref() == Some(msg.as_str()) {
                                    ctx.toast.sset(None);
                                }
                            },
                            std::time::Duration::from_secs(6),
                        );
                        view! {
                            <div class="toast" on:click=move |_| ctx.toast.sset(None)>
                                <span>{t}</span>
                                <button class="toast-x" aria-label="Dismiss">
                                    "×"
                                </button>
                            </div>
                        }
                    })
            }}
            <main>
                {move || match ctx.panel.get() {
                    Panel::Home => view! { <dashboard::Dashboard/> }.into_any(),
                    Panel::Food => view! { <food::FoodPanel/> }.into_any(),
                    Panel::Meals => view! { <meals::MealsPanel/> }.into_any(),
                    Panel::Exercise => view! {
                        <ComingSoon
                            icon="exercise"
                            title="Exercise"
                            blurb="Walking in steps, running in miles or kilometers. Daily and weekly totals like the food diary. Nothing fancier yet."
                        />
                    }
                    .into_any(),
                    Panel::Water => view! { <water::WaterPanel/> }.into_any(),
                    Panel::Weight => view! { <weight::WeightPanel/> }.into_any(),
                    Panel::Vitals => view! { <vitals::VitalsPanel/> }.into_any(),
                    Panel::Glucose => view! { <glucose::GlucosePanel/> }.into_any(),
                    Panel::Doses => view! { <doses::DosesPanel/> }.into_any(),
                    Panel::Meds => view! { <meds::MedsPanel/> }.into_any(),
                    Panel::Charts => view! { <charts::ChartsPanel/> }.into_any(),
                    Panel::Reports => view! {
                        <ComingSoon
                            icon="reports"
                            title="Reports"
                            blurb="Printable summaries and CSV exports for doctor visits. The data leaves this machine only when you carry it out."
                        />
                    }
                    .into_any(),
                    Panel::Settings => view! { <settings::SettingsPanel/> }.into_any(),
                    Panel::Help => view! { <help::HelpPanel/> }.into_any(),
                }}
            </main>
            <Show when=move || ctx.welcome.get()>
                <welcome::WelcomeOverlay/>
            </Show>
        </div>
    }
}

fn main() {
    // A panic in a render or event path can poison the reactive runtime:
    // the page stays painted but every handler throws, which looks exactly
    // like a hang. Record it and paint a raw-DOM banner so the failure is
    // visible even when the reactive system is dead.
    std::panic::set_hook(Box::new(|info| {
        // The panic message only names the line inside reactive_graph that
        // threw - the JS stack carries the real call site.
        let stack = js_sys::Reflect::get(
            &js_sys::Error::new("panic").into(),
            &"stack".into(),
        )
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_default();
        let msg = format!("{info}\n{stack}");
        let short = info.to_string();
        if let Some(w) = web_sys::window() {
            web_sys::console::error_1(&format!("quiethealth panic: {msg}").into());
            if let Ok(Some(s)) = w.local_storage() {
                let _ = s.set_item("qh_last_panic", &msg);
            }
            if let Some(doc) = w.document() {
                if let (Ok(el), Some(body)) = (doc.create_element("div"), doc.body()) {
                    let _ = el.set_attribute(
                        "style",
                        "position:fixed;left:0;right:0;bottom:0;z-index:2147483647;\
                         background:#8b1a1a;color:#fff;padding:12px 16px;\
                         font:13px/1.5 ui-monospace,monospace;",
                    );
                    el.set_text_content(Some(&format!(
                        "QuietHealth hit an internal error and may stop responding. \
                         Restart the app. Detail: {short}"
                    )));
                    let _ = body.append_child(&el);
                }
            }
        }
    }));
    leptos::mount::mount_to_body(App);
}
