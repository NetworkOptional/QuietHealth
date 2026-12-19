use leptos::prelude::*;
use leptos::task::spawn_local_scoped_with_cancellation as spawn_local;
use qh_core::models::{ActivityLevel, Sex, Units, UserProfile};

use crate::api::{self, SafeSet};

// Personal introduction shown on first run.
const WHY: &[&str] = &[
    "I built QuietHealth for myself. I got tired of health apps that treat your \
     data as the product: an account you never wanted, ads, a paywall on your own \
     history, and a quiet copy of all of it on someone's server.",
    "Everything here lives in an encrypted database on this machine. No account, \
     no analytics, no sync. If the data goes somewhere else, it is because you \
     carried it there.",
];

/// First-run screen. Covers the shell until `meta.onboarded` is set. Every
/// field is optional; "Skip for now" dismisses it just the same, and all of
/// this is editable later in Settings.
#[component]
pub fn WelcomeOverlay() -> impl IntoView {
    let ctx = use_context::<crate::Ctx>().unwrap();
    // Prefill from whatever is already stored so the form reflects an
    // existing profile instead of looking empty.
    let metric = ctx.units.get_untracked() == Units::Metric;
    let (p_age, p_sex, p_height, p_act) = ctx
        .profile
        .get_untracked()
        .map(|p| (p.age_years, p.sex, p.height_in, p.activity))
        .unwrap_or((0, Sex::Male, 0.0, ActivityLevel::Sedentary));
    let name = RwSignal::new(ctx.name.get_untracked());
    let age = RwSignal::new(if p_age > 0 {
        p_age.to_string()
    } else {
        String::new()
    });
    let sex = RwSignal::new(match p_sex {
        Sex::Male => "male".to_string(),
        Sex::Female => "female".to_string(),
    });
    let height = RwSignal::new(if p_height > 0.0 {
        if metric {
            format!("{:.0}", p_height * 2.54)
        } else {
            format!("{}", p_height)
        }
    } else {
        String::new()
    });
    let activity = RwSignal::new(
        match p_act {
            ActivityLevel::Sedentary => "sedentary",
            ActivityLevel::Light => "light",
            ActivityLevel::Moderate => "moderate",
            ActivityLevel::Active => "active",
        }
        .to_string(),
    );

    let finish = move || {
        spawn_local(async move {
            let _ = api::call::<_, ()>(
                "set_setting",
                &serde_json::json!({ "key": "onboarded", "value": "1" }),
            )
            .await;
            ctx.welcome.sset(false);
        });
    };

    view! {
        <div class="welcome-backdrop">
            <div class="welcome-card">
                <div class="brand">
                    <crate::icons::LogoMark/>
                    <div>
                        <h1>"QuietHealth"</h1>
                        <span class="dim">"On this machine, nowhere else."</span>
                    </div>
                </div>

                <section class="welcome-why">
                    <h2>"Why I built this"</h2>
                    {WHY.iter().map(|p| view! { <p>{*p}</p> }).collect_view()}
                </section>

                <section>
                    <h2>"A few basics, if you want"</h2>
                    <p class="dim">
                        "All optional. They set your reference targets (calories, protein, fiber,
                        water, and the ceilings for sodium and caffeine). Everything stays in the
                        encrypted database on this machine and you can change it any time in
                        Settings."
                    </p>
                    <div class="form-grid">
                        <label>
                            "Name"
                            <input bind:value=name placeholder="What should I call you?"/>
                        </label>
                        <label>
                            "Age"
                            <input type="number" min="1" bind:value=age />
                        </label>
                        <label>
                            "Sex"
                            <select bind:value=sex>
                                <option value="male">"Male"</option>
                                <option value="female">"Female"</option>
                            </select>
                        </label>
                        <label>
                            {move || {
                                if ctx.units.get() == Units::Metric {
                                    "Height (cm)"
                                } else {
                                    "Height (in)"
                                }
                            }}
                            <input type="number" step="0.5" bind:value=height />
                        </label>
                        <label>
                            "Activity"
                            <select bind:value=activity>
                                <option value="sedentary">{ActivityLevel::Sedentary.label()}</option>
                                <option value="light">{ActivityLevel::Light.label()}</option>
                                <option value="moderate">{ActivityLevel::Moderate.label()}</option>
                                <option value="active">{ActivityLevel::Active.label()}</option>
                            </select>
                        </label>
                    </div>
                </section>

                <div class="welcome-actions">
                    <button class="ghost" on:click=move |_| finish()>
                        "Skip for now"
                    </button>
                    <button on:click=move |_| {
                        let n = name.get();
                        if !n.trim().is_empty() {
                            let n = n.trim().to_string();
                            spawn_local(async move {
                                let _ = api::call::<_, ()>(
                                    "set_setting",
                                    &serde_json::json!({ "key": "name", "value": n }),
                                )
                                .await;
                            });
                        }
                        let metric = ctx.units.get() == Units::Metric;
                        let raw_h: f64 = height.get().parse().unwrap_or(0.0);
                        let age_years: u32 = age.get().parse().unwrap_or(0);
                        if age_years > 0 || raw_h > 0.0 {
                            let mut profile = ctx.profile.get_untracked()
                                .unwrap_or(UserProfile {
                                    age_years: 0,
                                    sex: Sex::Male,
                                    height_in: 0.0,
                                    activity: ActivityLevel::Sedentary,
                                    goal_weight_lb: 0.0,
                                    loss_rate_lb_week: 0.0,
                                });
                            profile.age_years = age_years;
                            profile.sex = if sex.get() == "female" { Sex::Female } else { Sex::Male };
                            profile.height_in = if metric { raw_h / 2.54 } else { raw_h };
                            profile.activity = match activity.get().as_str() {
                                "light" => ActivityLevel::Light,
                                "moderate" => ActivityLevel::Moderate,
                                "active" => ActivityLevel::Active,
                                _ => ActivityLevel::Sedentary,
                            };
                            let json = serde_json::to_string(&profile).unwrap_or_default();
                            spawn_local(async move {
                                let _ = api::call::<_, ()>(
                                    "set_setting",
                                    &serde_json::json!({ "key": "profile", "value": json }),
                                )
                                .await;
                                ctx.profile.sset(Some(profile));
                            });
                        }
                        ctx.toast.sset(Some("Welcome to QuietHealth".into()));
                        finish();
                    }>
                        "Save and start"
                    </button>
                </div>
            </div>
        </div>
    }
}
