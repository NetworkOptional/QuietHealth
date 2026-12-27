use leptos::prelude::*;
use leptos::task::spawn_local_scoped_with_cancellation as spawn_local;
use qh_core::models::{ActivityLevel, Sex, UserProfile};
use serde::Deserialize;

use crate::api::{self, SafeSet};

pub const GITHUB: &str = "https://github.com/NetworkOptional/QuietHealth";
pub const WEBSITE: &str = "https://networkoptional.com/quiethealth/";

#[derive(Deserialize, Clone)]
struct UpdateState {
    latest: Option<String>,
    checked_at: i64,
    newer: bool,
    error: Option<String>,
}

#[derive(Deserialize, Clone)]
struct AppInfo {
    name: String,
    version: String,
    data_dir: String,
}

#[component]
pub fn SettingsPanel() -> impl IntoView {
    let ctx = use_context::<crate::Ctx>().unwrap();
    let info = RwSignal::new(Option::<AppInfo>::None);
    let fdc_key = RwSignal::new(String::new());
    let key_saved = RwSignal::new(false);
    let units_sel = RwSignal::new("imperial".to_string());
    let p_age = RwSignal::new(String::new());
    let p_sex = RwSignal::new("male".to_string());
    let p_height = RwSignal::new(String::new());
    let p_activity = RwSignal::new("sedentary".to_string());
    let p_goal = RwSignal::new(String::new());
    let p_rate = RwSignal::new("0".to_string());
    let profile_saved = RwSignal::new(false);
    let net_on = RwSignal::new(false);
    let update_state = RwSignal::new(Option::<UpdateState>::None);
    let update_consent = RwSignal::new(Option::<Option<bool>>::None);
    let update_interval = RwSignal::new(0u32);
    let update_checking = RwSignal::new(false);
    spawn_local(async move {
        if let Ok(v) = api::call::<_, AppInfo>("app_info", &serde_json::json!({})).await {
            info.sset(Some(v));
        }
        if let Ok(Some(k)) =
            api::call::<_, Option<String>>("get_setting", &serde_json::json!({"key": "fdc_api_key"}))
                .await
        {
            fdc_key.sset(k);
        }
        if let Ok(Some(u)) =
            api::call::<_, Option<String>>("get_setting", &serde_json::json!({"key": "units"}))
                .await
        {
            units_sel.sset(if u == "metric" { "metric".into() } else { "imperial".into() });
        }
        if let Ok(v) =
            api::call::<_, Option<String>>("get_setting", &serde_json::json!({"key": "net_consent"}))
                .await
        {
            net_on.sset(v.as_deref() == Some("1"));
        }
        if let Ok(u) = api::call::<_, UpdateState>("get_update_state", &serde_json::json!({})).await {
            update_state.sset(Some(u));
        }
        if let Ok(c) = api::call::<_, Option<bool>>("get_update_consent", &serde_json::json!({})).await {
            update_consent.sset(Some(c));
        }
        if let Ok(i) = api::call::<_, u32>("get_update_check_interval", &serde_json::json!({})).await {
            update_interval.sset(i);
        }
        if let Ok(Some(j)) =
            api::call::<_, Option<String>>("get_setting", &serde_json::json!({"key": "profile"}))
                .await
        {
            if let Ok(p) = serde_json::from_str::<UserProfile>(&j) {
                p_age.sset(p.age_years.to_string());
                p_sex.sset(match p.sex {
                    Sex::Male => "male".into(),
                    Sex::Female => "female".into(),
                });
                p_height.sset(format!("{}", p.height_in));
                p_activity.sset(match p.activity {
                    ActivityLevel::Sedentary => "sedentary".into(),
                    ActivityLevel::Light => "light".into(),
                    ActivityLevel::Moderate => "moderate".into(),
                    ActivityLevel::Active => "active".into(),
                });
                if p.goal_weight_lb > 0.0 {
                    p_goal.sset(format!("{}", p.goal_weight_lb));
                }
                p_rate.sset(match p.loss_rate_lb_week {
                    r if r >= 1.75 => "2".into(),
                    r if r >= 1.25 => "1.5".into(),
                    r if r >= 0.75 => "1".into(),
                    r if r >= 0.25 => "0.5".into(),
                    _ => "0".into(),
                });
            }
        }
    });

    let save_key = move |_| {
        let k = fdc_key.get().trim().to_string();
        spawn_local(async move {
            match api::call::<_, ()>(
                "set_setting",
                &serde_json::json!({ "key": "fdc_api_key", "value": k }),
            )
            .await
            {
                Ok(_) => key_saved.sset(true),
                Err(e) => ctx.toast.sset(Some(e)),
            }
        });
    };

    view! {
        <section class="panel">
            <h2>"About"</h2>
            {move || match info.get() {
                Some(i) => view! {
                    <p>{format!("{} v{}", i.name, i.version)}</p>
                    <p class="dim">{format!("Your data: {}", i.data_dir)}</p>
                }.into_any(),
                None => view! { <p class="dim">"…"</p> }.into_any(),
            }}
            <p class="dim">"Alpha release. Features and the data format may change. Data lives in an encrypted database on this machine. No account, no cloud."</p>
            <div class="about-actions">
                <button title=GITHUB on:click=move |_| {
                    spawn_local(async move {
                        if let Err(e) = api::open_link(GITHUB).await {
                            ctx.toast.sset(Some(format!("Could not open the GitHub page: {e}")));
                        }
                    })
                }>"Open the GitHub page"</button>
                <button title=WEBSITE on:click=move |_| {
                    spawn_local(async move {
                        if let Err(e) = api::open_link(WEBSITE).await {
                            ctx.toast.sset(Some(format!("Could not open the website: {e}")));
                        }
                    })
                }>"Open the website"</button>
            </div>
        </section>
        <section class="panel">
            <h2>"Appearance"</h2>
            <div class="form-grid">
                <label>
                    "Theme"
                    <select bind:value=ctx.theme on:change=move |_| {
                        let t = ctx.theme.get();
                        spawn_local(async move {
                            if let Err(e) = api::call::<_, ()>(
                                "set_setting",
                                &serde_json::json!({ "key": "theme", "value": t }),
                            )
                            .await
                            {
                                ctx.toast.sset(Some(e));
                            }
                        });
                    }>
                        <option value="light">"Light"</option>
                        <option value="dark">"Dark"</option>
                        <option value="system">"System"</option>
                    </select>
                </label>
            </div>
        </section>
        <section class="panel">
            <h2>"Units"</h2>
            <p class="dim">
                "Display preference only - weight and water stay stored in pounds and ounces and
                convert at the edges."
            </p>
            <div class="form-grid">
                <label>
                    "Weight & water"
                    <select bind:value=units_sel>
                        <option value="imperial">"Imperial (lb, oz)"</option>
                        <option value="metric">"Metric (kg, ml)"</option>
                    </select>
                </label>
                <button on:click=move |_| {
                    let u = units_sel.get();
                    spawn_local(async move {
                        match api::call::<_, ()>(
                            "set_setting",
                            &serde_json::json!({ "key": "units", "value": u.clone() }),
                        )
                        .await
                        {
                            Ok(_) => {
                                ctx.units.sset(qh_core::models::Units::from_setting(&u));
                                ctx.toast.sset(Some("Units saved".into()));
                            }
                            Err(e) => ctx.toast.sset(Some(e)),
                        }
                    });
                }>"Save"</button>
            </div>
        </section>
        <section class="panel">
            <h2>"Profile"</h2>
            <p class="dim">
                "Used to compute reference targets (calorie estimate, protein, fiber, water, and
                ceilings for sodium, added sugar, caffeine) from published USDA/IOM/FDA figures.
                Stays in the encrypted database on this machine like everything else."
            </p>
            <div class="form-grid">
                <label>
                    "Name"
                    <input bind:value=ctx.name placeholder="Optional"/>
                </label>
                <label>
                    "Age"
                    <input type="number" min="1" bind:value=p_age />
                </label>
                <label>
                    "Sex"
                    <select bind:value=p_sex>
                        <option value="male">"Male"</option>
                        <option value="female">"Female"</option>
                    </select>
                </label>
                <label>
                    {move || {
                        if ctx.units.get() == qh_core::models::Units::Metric {
                            "Height (cm)"
                        } else {
                            "Height (in)"
                        }
                    }}
                    <input type="number" step="0.5" bind:value=p_height />
                </label>
                <label>
                    "Activity"
                    <select bind:value=p_activity>
                        <option value="sedentary">{ActivityLevel::Sedentary.label()}</option>
                        <option value="light">{ActivityLevel::Light.label()}</option>
                        <option value="moderate">{ActivityLevel::Moderate.label()}</option>
                        <option value="active">{ActivityLevel::Active.label()}</option>
                    </select>
                </label>
                <label>
                    {move || {
                        if ctx.units.get() == qh_core::models::Units::Metric {
                            "Goal weight (kg)"
                        } else {
                            "Goal weight (lb)"
                        }
                    }}
                    <input type="number" step="0.5" bind:value=p_goal />
                </label>
                <label>
                    "Weekly change"
                    <select bind:value=p_rate>
                        <option value="0">"Maintain"</option>
                        <option value="0.5">"Lose 0.5 lb/week"</option>
                        <option value="1">"Lose 1 lb/week"</option>
                        <option value="1.5">"Lose 1.5 lb/week"</option>
                        <option value="2">"Lose 2 lb/week"</option>
                    </select>
                </label>
                <button on:click=move |_| {
                    let metric = ctx.units.get() == qh_core::models::Units::Metric;
                    let raw_h: f64 = p_height.get().parse().unwrap_or(0.0);
                    let raw_g: f64 = p_goal.get().parse().unwrap_or(0.0);
                    let profile = UserProfile {
                        age_years: p_age.get().parse().unwrap_or(0),
                        sex: if p_sex.get() == "female" { Sex::Female } else { Sex::Male },
                        height_in: if metric { raw_h / 2.54 } else { raw_h },
                        activity: match p_activity.get().as_str() {
                            "light" => ActivityLevel::Light,
                            "moderate" => ActivityLevel::Moderate,
                            "active" => ActivityLevel::Active,
                            _ => ActivityLevel::Sedentary,
                        },
                        goal_weight_lb: if metric { raw_g * 2.20462 } else { raw_g },
                        loss_rate_lb_week: p_rate.get().parse().unwrap_or(0.0),
                    };
                    let json = serde_json::to_string(&profile).unwrap_or_default();
                    let name = ctx.name.get().trim().to_string();
                    spawn_local(async move {
                        let _ = api::call::<_, ()>(
                            "set_setting",
                            &serde_json::json!({ "key": "name", "value": name }),
                        )
                        .await;
                        match api::call::<_, ()>(
                            "set_setting",
                            &serde_json::json!({ "key": "profile", "value": json }),
                        )
                        .await
                        {
                            Ok(_) => {
                                ctx.profile.sset(Some(profile));
                                profile_saved.sset(true);
                                ctx.toast.sset(Some("Profile saved".into()));
                            }
                            Err(e) => ctx.toast.sset(Some(e)),
                        }
                    });
                }>"Save"</button>
            </div>
            <Show when=move || profile_saved.get()>
                <p class="dim">"Saved. Targets now show on the dashboard and Charts."</p>
            </Show>
        </section>
        <section class="panel">
            <h2>"USDA FoodData Central"</h2>
            <p class="dim">
                "Optional fallback when Open Food Facts doesn't know a barcode. Free key from
                fdc.nal.usda.gov - stored in the encrypted DB on this machine only."
            </p>
            <div class="form-grid">
                <label>
                    "FDC API key"
                    <input type="password" autocomplete="off" bind:value=fdc_key />
                </label>
                <button on:click=save_key>"Save"</button>
            </div>
            <Show when=move || key_saved.get()>
                <p class="dim">"Saved. Barcode lookups will try FDC when OFF misses."</p>
            </Show>
        </section>
        <section class="panel">
            <h2>"Network access"</h2>
            <p class="dim">
                "Food lookups send only the barcode digits to Open Food Facts, plus your USDA
                FoodData Central key if you saved one. Recipe imports fetch only the page you
                paste and its image. Nothing else uses the network except the update check
                below, and only when you turn it on. Turn this off and the app will ask again
                before the next network action."
            </p>
            <div class="form-grid">
                <p>
                    {move || {
                        if net_on.get() { "Currently: allowed" } else { "Currently: ask each time" }
                    }}
                </p>
                <button on:click=move |_| {
                    let v = if net_on.get() { "0" } else { "1" };
                    spawn_local(async move {
                        match api::call::<_, ()>(
                            "set_setting",
                            &serde_json::json!({ "key": "net_consent", "value": v }),
                        )
                        .await
                        {
                            Ok(_) => net_on.sset(v == "1"),
                            Err(e) => ctx.toast.sset(Some(e)),
                        }
                    });
                }>
                    {move || if net_on.get() { "Turn off" } else { "Turn on" }}
                </button>
            </div>
        </section>
        <section class="panel">
            <h2>"App updates"</h2>
            <p class="dim">
                "QuietHealth can tell you when a newer release exists. The check asks GitHub
                for the public release listing and nothing more: it never downloads, never
                installs and sends nothing about you. Downloading, verifying the checksums and
                installing stay manual and deliberate, because an update channel that fetches
                code on its own is exactly how supply chain attacks succeed."
            </p>
            <div class="form-grid">
                <p>
                    {move || match update_consent.get().flatten() {
                        Some(true) => "Currently: on",
                        Some(false) => "Currently: off",
                        None => "Currently: not set yet",
                    }}
                </p>
                <button on:click=move |_| {
                    let allow = update_consent.get().flatten() != Some(true);
                    spawn_local(async move {
                        match api::call::<_, ()>("set_update_consent", &serde_json::json!({"approved": allow})).await {
                            Ok(_) => {
                                update_consent.sset(Some(Some(allow)));
                                if !allow {
                                    update_interval.sset(0);
                                }
                            }
                            Err(e) => ctx.toast.sset(Some(e)),
                        }
                    });
                }>
                    {move || if update_consent.get().flatten() == Some(true) { "Turn off" } else { "Turn on" }}
                </button>
            </div>
            <Show when=move || update_consent.get().flatten() == Some(true)>
                <div class="form-grid">
                    <label>
                        "Automatic checks"
                        <select prop:value=move || update_interval.get().to_string() on:change=move |ev| {
                            let v = event_target_value(&ev).parse::<u32>().unwrap_or(0);
                            spawn_local(async move {
                                match api::call::<_, ()>("set_update_check_interval", &serde_json::json!({"minutes": v})).await {
                                    Ok(_) => update_interval.sset(v),
                                    Err(e) => ctx.toast.sset(Some(e)),
                                }
                            });
                        }>
                            <option value="0">"Off, manual only"</option>
                            <option value="1440">"Once a day"</option>
                            <option value="10080">"Once a week"</option>
                        </select>
                    </label>
                    <button disabled=move || update_checking.get() on:click=move |_| {
                        update_checking.sset(true);
                        spawn_local(async move {
                            match api::call::<_, UpdateState>("check_updates_now", &serde_json::json!({})).await {
                                Ok(u) => update_state.sset(Some(u)),
                                Err(e) => ctx.toast.sset(Some(e)),
                            }
                            update_checking.sset(false);
                        });
                    }>
                        {move || if update_checking.get() { "Checking" } else { "Check now" }}
                    </button>
                </div>
                {move || update_state.get().map(|u| view! {
                    <p class="dim">
                        {match (u.newer, u.latest.clone(), u.error.clone()) {
                            (true, Some(latest), _) => format!("Version {latest} is available on the GitHub releases page. Download it there and verify it the usual way."),
                            (_, _, Some(e)) => format!("The last check did not complete: {e}"),
                            (_, Some(latest), _) if u.checked_at > 0 => format!("You run the current release, {latest}."),
                            _ => "Not checked yet.".to_string(),
                        }}
                    </p>
                })}
            </Show>
        </section>
        <section class="panel">
            <h2>"Demo data"</h2>
            <p class="dim">
                "Loads about five weeks of plausible sample entries so you can see how the
                dashboard, charts, and weekly rollups look with real volume. Clearing removes
                exactly those rows; your own entries are never touched."
            </p>
            <div class="form-grid">
                <button on:click=move |_| {
                    spawn_local(async move {
                        match api::call::<_, String>("seed_demo", &serde_json::json!({})).await {
                            Ok(m) => {
                                ctx.toast.sset(Some(m));
                                crate::refresh(ctx);
                            }
                            Err(e) => ctx.toast.sset(Some(e)),
                        }
                    });
                }>"Load demo data"</button>
                <button on:click=move |_| {
                    spawn_local(async move {
                        match api::call::<_, String>("clear_demo", &serde_json::json!({})).await {
                            Ok(m) => {
                                ctx.toast.sset(Some(m));
                                crate::refresh(ctx);
                            }
                            Err(e) => ctx.toast.sset(Some(e)),
                        }
                    });
                }>"Clear demo data"</button>
            </div>
        </section>
        <section class="panel">
            <h2>"What this app can touch"</h2>
            <table>
                <tbody>
                    <tr>
                        <td>"Camera"</td>
                        <td class="dim">"Not used in this alpha"</td>
                    </tr>
                    <tr>
                        <td>"Filesystem"</td>
                        <td class="dim">"Images you attach to recipes"</td>
                    </tr>
                    <tr>
                        <td>"Network"</td>
                        <td class="dim">
                            "Food lookups and recipe imports you start yourself, plus the update
                            check if you turn it on in App updates. No telemetry."
                        </td>
                    </tr>
                </tbody>
            </table>
            <p class="dim">
                "The webview itself loads no remote content. Network requests are made by the app
                core only after consent."
            </p>
        </section>
        <section class="panel">
            <h2>"Not medical advice"</h2>
            <p class="dim">
                "A notebook that graphs. Bring the numbers to your doctor; let them do the
                interpreting."
            </p>
        </section>
    }
}
