use leptos::prelude::*;
use leptos::task::spawn_local_scoped_with_cancellation as spawn_local;
use qh_core::models::{FoodItem, FoodLogEntry};

use crate::{api::{self, SafeSet, SafeUpdate}, refresh, time, Ctx};

fn parse_f(s: &str) -> f64 {
    s.trim().parse().unwrap_or(0.0)
}

/// Grams in one labeled serving when the label says so: "100 g",
/// "1 cup (240 g)", "1 steak (372 g)". Lets the log row take a weight
/// instead of a serving count. None for labels like "1 serving".
fn label_grams(label: &str) -> Option<f64> {
    let lower = label.to_lowercase();
    let mut val = None;
    for (i, _) in lower.match_indices('g') {
        let num: String = lower[..i]
            .trim_end()
            .chars()
            .rev()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        if let Ok(v) = num.parse::<f64>() {
            if v > 0.0 {
                val = Some(v);
            }
        }
    }
    val
}

/// A UPC-A starting with 2 is printed by the store's scale: the digits
/// encode the item and the price or weight, unique to that store. No
/// food database carries them.
fn is_scale_upc(code: &str) -> bool {
    code.len() == 12 && code.starts_with('2') && code.chars().all(|c| c.is_ascii_digit())
}

fn opt(signal: RwSignal<String>) -> Option<String> {
    let v = signal.get().trim().to_string();
    (!v.is_empty()).then_some(v)
}

#[component]
pub fn FoodPanel() -> impl IntoView {
    let ctx = use_context::<Ctx>().unwrap();

    let barcode = RwSignal::new(String::new());
    let query = RwSignal::new(String::new());
    let results = RwSignal::new(Vec::<FoodItem>::new());
    let selected = RwSignal::new(Option::<FoodItem>::None);
    let looking = RwSignal::new(false);
    let show_consent = RwSignal::new(false);

    let servings = RwSignal::new("1".to_string());
    let unit = RwSignal::new("servings".to_string());
    let meal = RwSignal::new(String::new());
    let at = RwSignal::new(time::now_local_input());

    let hist_weekly = RwSignal::new(true);
    let page = RwSignal::new(0_i64);
    // Column widths shared by the Today diary and the History table so
    // every table in the panel lines up on one grid; index 1 (the food
    // name) stays flexible and fills what is left.
    let col_w = RwSignal::new([104.0_f64, 0.0, 56.0, 96.0, 34.0]);
    let drag = RwSignal::new(Option::<(usize, f64, f64)>::None);
    // These listeners live on `window`, which outlives the panel. Hold the
    // handles and remove them on cleanup - a listener that outlives its
    // owner reads disposed signals and panics. try_get is the belt to that
    // cleanup's suspenders.
    let drag_move = leptos::prelude::window_event_listener(leptos::ev::mousemove, move |e| {
        if let Some(Some((i, sx, sw))) = drag.try_get() {
            let w = (sw + f64::from(e.client_x()) - sx).clamp(48.0, 480.0);
            col_w.supdate(|cols| cols[i] = w);
        }
    });
    let drag_up = leptos::prelude::window_event_listener(leptos::ev::mouseup, move |_| {
        if drag.try_get().flatten().is_some() {
            drag.sset(None);
        }
    });
    on_cleanup(move || {
        drag_move.remove();
        drag_up.remove();
    });

    let show_manual = RwSignal::new(false);
    let m_name = RwSignal::new(String::new());
    let m_brand = RwSignal::new(String::new());
    let m_barcode = RwSignal::new(String::new());
    let m_serving = RwSignal::new(String::new());
    let m_cal = RwSignal::new(String::new());
    let m_protein = RwSignal::new(String::new());
    let m_carbs = RwSignal::new(String::new());
    let m_fat = RwSignal::new(String::new());
    let m_sugar = RwSignal::new(String::new());
    let m_sodium = RwSignal::new(String::new());
    let m_fiber = RwSignal::new(String::new());
    let m_caffeine = RwSignal::new(String::new());

    // The actual lookup, run only after the network consent check passes.
    let do_lookup = move |code: String| {
        looking.sset(true);
        spawn_local(async move {
            let args = serde_json::json!({ "barcode": code });
            match api::call::<_, Option<FoodItem>>("lookup_barcode", &args).await {
                Ok(Some(food)) => {
                    selected.sset(Some(food));
                    results.sset(vec![]);
                }
                Ok(None) => {
                    selected.sset(None);
                    m_barcode.sset(code.clone());
                    show_manual.sset(true);
                    ctx.toast.sset(Some(if is_scale_upc(&code) {
                        "Store scale label - unique to that store's scale. Add it by hand below."
                            .into()
                    } else {
                        "Not in Open Food Facts. Add it by hand below.".into()
                    }));
                }
                Err(e) => ctx.toast.sset(Some(e)),
            }
            looking.sset(false);
        });
    };

    let lookup = move |_| {
        let code = barcode.get().trim().to_string();
        if code.is_empty() {
            ctx.toast.sset(Some("Enter a barcode".into()));
            return;
        }
        spawn_local(async move {
            let consent =
                api::call::<_, Option<String>>("get_setting", &serde_json::json!({"key": "net_consent"}))
                    .await;
            match consent {
                Ok(Some(v)) if v == "1" => do_lookup(code),
                _ => show_consent.sset(true),
            }
        });
    };

    let allow_net = move |_: leptos::ev::MouseEvent| {
        let code = barcode.get().trim().to_string();
        spawn_local(async move {
            match api::call::<_, ()>(
                "set_setting",
                &serde_json::json!({ "key": "net_consent", "value": "1" }),
            )
            .await
            {
                Ok(_) => {
                    show_consent.sset(false);
                    if !code.is_empty() {
                        do_lookup(code);
                    }
                }
                Err(e) => ctx.toast.sset(Some(e)),
            }
        });
    };

    let search = move |_| {
        let q = query.get().trim().to_string();
        if q.is_empty() {
            return;
        }
        spawn_local(async move {
            let args = serde_json::json!({ "query": q });
            match api::call::<_, Vec<FoodItem>>("search_foods", &args).await {
                Ok(v) => results.sset(v),
                Err(e) => ctx.toast.sset(Some(e)),
            }
        });
    };

    let log_selected = move |_| {
        let Some(food) = selected.get() else { return };
        let raw: f64 = match servings.get().trim().parse() {
            Ok(v) if v > 0.0 => v,
            _ => {
                ctx.toast.sset(Some("Amount must be a number over zero".into()));
                return;
            }
        };
        let grams = label_grams(&food.serving_label).unwrap_or(1.0);
        let sv = match unit.get().as_str() {
            "g" => raw / grams,
            "oz" => raw * 28.3495 / grams,
            _ => raw,
        };
        let at_v = match time::local_to_ts(&at.get()) {
            Some(t) => t,
            None => {
                ctx.toast.sset(Some("Date and time did not parse".into()));
                return;
            }
        };
        spawn_local(async move {
            let args = serde_json::json!({
                "foodId": food.id.unwrap_or_default(),
                "servings": sv,
                "at": at_v,
                "meal": opt(meal),
                "note": serde_json::Value::Null,
            });
            match api::call::<_, FoodLogEntry>("log_food", &args).await {
                Ok(_) => {
                    selected.sset(None);
                    servings.sset("1".into());
                    unit.sset("servings".into());
                    refresh(ctx);
                }
                Err(e) => ctx.toast.sset(Some(e)),
            }
        });
    };

    let save_manual = move |_| {
        if m_name.get().trim().is_empty() {
            ctx.toast.sset(Some("A name is required".into()));
            return;
        }
        spawn_local(async move {
            let args = serde_json::json!({
                "food": {
                    "barcode": opt(m_barcode),
                    "name": m_name.get().trim(),
                    "brand": opt(m_brand),
                    "serving_label": m_serving.get().trim(),
                    "calories": parse_f(&m_cal.get()),
                    "protein_g": parse_f(&m_protein.get()),
                    "carbs_g": parse_f(&m_carbs.get()),
                    "fat_g": parse_f(&m_fat.get()),
                    "sugar_g": parse_f(&m_sugar.get()),
                    "sodium_mg": parse_f(&m_sodium.get()),
                    "fiber_g": parse_f(&m_fiber.get()),
                    "caffeine_mg": parse_f(&m_caffeine.get()),
                }
            });
            match api::call::<_, FoodItem>("add_food", &args).await {
                Ok(food) => {
                    selected.sset(Some(food));
                    show_manual.sset(false);
                }
                Err(e) => ctx.toast.sset(Some(e)),
            }
        });
    };

    view! {
        <section class="panel">
            <h2>"Find a food"</h2>
            <div class="form-grid">
                <label>
                    "Barcode"
                    <input
                        type="text"
                        inputmode="numeric"
                        placeholder="0038000499166"
                        bind:value=barcode
                        on:keydown=move |e| {
                            if e.key() == "Enter" {
                                e.prevent_default();
                            }
                        }
                    />
                </label>
                <button on:click=lookup disabled=move || looking.get()>
                    {move || if looking.get() { "Looking up…" } else { "Look up" }}
                </button>
            </div>
            <p class="dim">
                "Checks your local cache first. If the food is not there and network access is
                allowed, it asks Open Food Facts or USDA FoodData Central."
            </p>
            <div class="form-grid">
                <label>
                    "Or search foods you have logged before"
                    <input type="text" bind:value=query />
                </label>
                <button on:click=search>"Search"</button>
            </div>
            <Show when=move || show_consent.get()>
                <div class="panel consent">
                    <h3>"Use the network for food lookups?"</h3>
                    <p>
                        "To look this barcode up, QuietHealth makes one request to
                        world.openfoodfacts.org (and USDA FoodData Central if you saved a key).
                        It sends only the barcode digits. No name, no account, no entries,
                        nothing about you. Your IP address reaches the food database like any
                        web request does; that is all."
                    </p>
                    <p class="dim">
                        "You can turn this off anytime in Settings; turning it off means the app
                        will ask again before the next lookup."
                    </p>
                    <div class="form-grid">
                        <button on:click=allow_net>"Allow food lookups"</button>
                        <button class="link" on:click=move |_| show_consent.sset(false)>
                            "Not now"
                        </button>
                    </div>
                </div>
            </Show>
            <Show when=move || !results.get().is_empty()>
                <ul class="pick-list">
                    <For each=move || results.get() key=|f: &FoodItem| f.id.unwrap_or(0) let:food>
                        <li>
                            <button on:click={
                                let f = food.clone();
                                move |_| selected.sset(Some(f.clone()))
                            }>
                                {food.name.clone()}
                                {food
                                    .brand
                                    .clone()
                                    .map(|b| format!(" · {b}"))
                                    .unwrap_or_default()}
                                <span class="dim">{format!(" - {:.0} kcal per {}", food.calories, food.serving_label)}</span>
                            </button>
                        </li>
                    </For>
                </ul>
            </Show>
        </section>

        {move || {
            selected.get().map(|food| {
                view! {
                    <section class="panel selected">
                        <h2>{food.name.clone()}</h2>
                        <p class="dim">
                            {food.brand.clone().map(|b| format!("{b} · ")).unwrap_or_default()}
                            {food.serving_label.clone()}
                            {format!(
                                " - {:.0} kcal, {:.0}g protein, {:.0}g carbs, {:.0}g fat, {:.0}g fiber",
                                food.calories, food.protein_g, food.carbs_g, food.fat_g, food.fiber_g,
                            )}
                        </p>
                        <div class="form-grid">
                            <label>
                                {move || {
                                    if unit.get() == "servings" {
                                        "Servings".to_string()
                                    } else {
                                        format!("Amount ({})", unit.get())
                                    }
                                }}
                                <input type="number" step="0.5" min="0" bind:value=servings />
                            </label>
                            {move || {
                                label_grams(&food.serving_label).map(|_| {
                                    view! {
                                        <label>
                                            "Unit"
                                            <select bind:value=unit>
                                                <option value="servings">"Servings"</option>
                                                <option value="g">"grams"</option>
                                                <option value="oz">"ounces"</option>
                                            </select>
                                        </label>
                                    }
                                })
                            }}
                            <label>
                                "Meal"
                                <select bind:value=meal>
                                    <option value="">"-"</option>
                                    <option value="breakfast">"Breakfast"</option>
                                    <option value="lunch">"Lunch"</option>
                                    <option value="dinner">"Dinner"</option>
                                    <option value="snack">"Snack"</option>
                                </select>
                            </label>
                            <label>
                                "When"
                                <input type="datetime-local" bind:value=at />
                            </label>
                            <button on:click=log_selected>"Log it"</button>
                        </div>
                    </section>
                }
            })
        }}

        <section class="panel">
            <h2>
                <button class="link" on:click=move |_| show_manual.sset(!show_manual.get())>
                    {move || if show_manual.get() { "Hide manual entry" } else { "Add a food by hand" }}
                </button>
            </h2>
            <Show when=move || show_manual.get()>
                <div class="form-grid">
                    <label>"Name" <input type="text" bind:value=m_name /></label>
                    <label>"Brand" <input type="text" bind:value=m_brand /></label>
                    <label>"Barcode" <input type="text" bind:value=m_barcode /></label>
                    <label>
                        "Serving"
                        <input type="text" placeholder="1 cup (240 g)" bind:value=m_serving />
                    </label>
                    <p class="dim serving-hint">
                        "Anything goes: 100 g, 1 steak (372 g), 1 cup. A gram weight in the
                        label unlocks logging by grams or ounces - per-100 g entries are the
                        most reusable."
                    </p>
                    <label>"Calories" <input type="number" bind:value=m_cal /></label>
                    <label>"Protein g" <input type="number" bind:value=m_protein /></label>
                    <label>"Carbs g" <input type="number" bind:value=m_carbs /></label>
                    <label>"Fat g" <input type="number" bind:value=m_fat /></label>
                    <label>"Sugar g" <input type="number" bind:value=m_sugar /></label>
                    <label>"Sodium mg" <input type="number" bind:value=m_sodium /></label>
                    <label>"Fiber g" <input type="number" bind:value=m_fiber /></label>
                    <label>"Caffeine mg" <input type="number" bind:value=m_caffeine /></label>
                    <button on:click=save_manual>"Save food"</button>
                </div>
            </Show>
        </section>

        <section class="panel">
            {move || {
                let start = crate::chart::today_start();
                let today: Vec<_> = ctx
                    .food_log
                    .get()
                    .into_iter()
                    .filter(|(e, _)| e.at >= start)
                    .collect();
                let total: f64 = today.iter().map(|(e, i)| e.servings * i.calories).sum();
                view! {
                    <h2>
                        {format!("Today - {:.0} kcal", total)}
                    </h2>
                    {if today.is_empty() {
                        view! { <p class="dim">"Nothing logged today."</p> }.into_any()
                    } else {
                        view! {
                            <table class="log">
                                {log_head(col_w, drag)}
                                <tbody>
                                    {["breakfast", "lunch", "dinner", "snack", "other"]
                                        .into_iter()
                                        .filter_map(|meal| {
                                            let rows: Vec<_> = today
                                                .iter()
                                                .filter(|(e, _)| {
                                                    e.meal.as_deref().unwrap_or("other") == meal
                                                })
                                                .collect();
                                            if rows.is_empty() {
                                                return None;
                                            }
                                            let sub: f64 = rows
                                                .iter()
                                                .map(|(e, i)| e.servings * i.calories)
                                                .sum();
                                            Some((
                                                view! {
                                                    <tr class="meal-head">
                                                        <td colspan="5">
                                                            {format!("{meal} - {sub:.0} kcal")}
                                                        </td>
                                                    </tr>
                                                },
                                                rows
                                                    .into_iter()
                                                    .map(|(e, i)| {
                                                        view! {
                                                            <tr>
                                                                <td>{time::fmt_time(&e.at)}</td>
                                                                <td>{i.name.clone()}</td>
                                                                <td class="dim">{format!("x{}", e.servings)}</td>
                                                                <td>{format!("{:.0} kcal", e.servings * i.calories)}</td>
                                                                <td class="row-del-cell">
                                                                    {crate::del_btn(
                                                                        ctx,
                                                                        "food_log",
                                                                        e.id.unwrap_or(0),
                                                                    )}
                                                                </td>
                                                            </tr>
                                                        }
                                                    })
                                                    .collect_view(),
                                            ))
                                        })
                                        .collect_view()}
                                </tbody>
                            </table>
                        }
                        .into_any()
                    }}
                }
            }}
        </section>

        <section class="panel">
            <h2>"History"</h2>
            <div class="range-toggle">
                <button
                    class:active=move || hist_weekly.get()
                    on:click=move |_| {
                        hist_weekly.sset(true);
                        page.sset(0);
                    }
                >
                    "Week"
                </button>
                <button
                    class:active=move || !hist_weekly.get()
                    on:click=move |_| {
                        hist_weekly.sset(false);
                        page.sset(0);
                    }
                >
                    "Month"
                </button>
            </div>
            <Show
                when=move || ctx.loaded.get()
                fallback=|| view! { <p class="dim">"Loading…"</p> }
            >
                {move || {
                    let (label, start, end) = period_window(hist_weekly.get(), page.get());
                    let entries: Vec<_> = ctx
                        .food_log
                        .get()
                        .into_iter()
                        .filter(|(e, _)| e.at >= start && e.at < end)
                        .collect();
                    view! {
                        <div class="pager">
                            <button class="link" on:click=move |_| page.supdate(|p| *p += 1)>
                                "< Earlier"
                            </button>
                            <span class="dim">{label}</span>
                            <button
                                class="link"
                                disabled=move || page.get() == 0
                                on:click=move |_| page.supdate(|p| *p -= 1)
                            >
                                "Later >"
                            </button>
                        </div>
                        {if entries.is_empty() {
                            view! { <p class="dim">"Nothing logged in this period."</p> }
                                .into_any()
                        } else {
                            history_days(entries, ctx, col_w, drag).into_any()
                        }}
                    }
                }}
            </Show>
        </section>
    }
}

/// (label, start ts, end ts) for the paged history window: the Monday-Sunday
/// week or calendar month, `page` periods back from the current one.
fn period_window(weekly: bool, page: i64) -> (String, jiff::Timestamp, jiff::Timestamp) {
    let tz = jiff::tz::TimeZone::system();
    let today = jiff::Timestamp::now()
        .to_zoned_datetime(tz.clone())
        .date();
    let (start_d, end_d) = if weekly {
        let back = today.weekday().to_monday_zero_offset() as i64 + page * 7;
        let s = today
            .checked_sub(jiff::SignedDuration::from_hours(back * 24))
            .unwrap();
        let e = s.checked_add(jiff::SignedDuration::from_hours(7 * 24)).unwrap();
        (s, e)
    } else {
        let first = jiff::civil::date(today.year(), today.month(), 1);
        let s = first
            .checked_sub(jiff::Span::new().months(page))
            .unwrap();
        let e = s.checked_add(jiff::Span::new().months(1)).unwrap();
        (s, e)
    };
    let label = if weekly {
        let last = end_d
            .checked_sub(jiff::SignedDuration::from_hours(24))
            .unwrap();
        if page == 0 {
            format!("This week ({} - {})",
                start_d.strftime("%b %-d"), last.strftime("%b %-d"))
        } else {
            format!("{} - {}", start_d.strftime("%b %-d"), last.strftime("%b %-d"))
        }
    } else {
        start_d.strftime("%B %Y").to_string()
    };
    let to_ts = |d: jiff::civil::Date| {
        d.at(0, 0, 0, 0)
            .to_zoned_datetime(tz.clone())
            .unwrap()
            .timestamp()
    };
    (label, to_ts(start_d), to_ts(end_d))
}

/// One table for the whole period, newest day first: a day header row
/// with the kcal total, then meal-head rows and entries under it.
fn history_days(
    entries: Vec<(FoodLogEntry, FoodItem)>,
    ctx: Ctx,
    col_w: RwSignal<[f64; 5]>,
    drag: RwSignal<Option<(usize, f64, f64)>>,
) -> impl IntoView {
    let tz = jiff::tz::TimeZone::system();
    let mut days: Vec<(String, Vec<(FoodLogEntry, FoodItem)>)> = Vec::new();
    for (e, i) in entries {
        let key = e
            .at
            .to_zoned_datetime(tz.clone())
            .date()
            .to_string();
        match days.iter_mut().find(|(k, _)| *k == key) {
            Some((_, rows)) => rows.push((e, i)),
            None => days.push((key, vec![(e, i)])),
        }
    }
    view! {
        <table class="log">
            {log_head(col_w, drag)}
            <tbody>
                {days
                    .into_iter()
                    .map(|(key, rows)| {
                        let total: f64 =
                            rows.iter().map(|(e, i)| e.servings * i.calories).sum();
                        let label = rows
                            .first()
                            .map(|(e, _)| {
                                e.at
                                    .to_zoned_datetime(tz.clone())
                                    .strftime("%a %b %-d")
                                    .to_string()
                            })
                            .unwrap_or(key);
                        (
                            view! {
                                <tr class="day-head">
                                    <td colspan="5">{format!("{label} - {total:.0} kcal")}</td>
                                </tr>
                            },
                            ["breakfast", "lunch", "dinner", "snack", "other"]
                                .into_iter()
                                .filter_map(|meal| {
                                    let meal_rows: Vec<_> = rows
                                        .iter()
                                        .filter(|(e, _)| {
                                            e.meal.as_deref().unwrap_or("other") == meal
                                        })
                                        .collect();
                                    if meal_rows.is_empty() {
                                        return None;
                                    }
                                    let sub: f64 = meal_rows
                                        .iter()
                                        .map(|(e, i)| e.servings * i.calories)
                                        .sum();
                                    Some((
                                        view! {
                                            <tr class="meal-head">
                                                <td colspan="5">
                                                    {format!("{meal} - {sub:.0} kcal")}
                                                </td>
                                            </tr>
                                        },
                                        meal_rows
                                            .into_iter()
                                            .map(|(e, i)| {
                                                view! {
                                                    <tr>
                                                        <td>{time::fmt_time(&e.at)}</td>
                                                        <td>{i.name.clone()}</td>
                                                        <td class="dim">
                                                            {format!("x{}", e.servings)}
                                                        </td>
                                                        <td>
                                                            {format!(
                                                                "{:.0} kcal",
                                                                e.servings * i.calories,
                                                            )}
                                                        </td>
                                                        <td class="row-del-cell">
                                                            {crate::del_btn(
                                                                ctx,
                                                                "food_log",
                                                                e.id.unwrap_or(0),
                                                            )}
                                                        </td>
                                                    </tr>
                                                }
                                            })
                                            .collect_view(),
                                    ))
                                })
                                .collect_view(),
                        )
                    })
                    .collect_view()}
            </tbody>
        </table>
    }
}

/// colgroup + thead shared by every diary table so they all sit on one
/// grid. The little border strips in the header are drag handles; they
/// write the shared widths, so grabbing a border in one table resizes
/// every table in the panel at once.
fn log_head(
    col_w: RwSignal<[f64; 5]>,
    drag: RwSignal<Option<(usize, f64, f64)>>,
) -> impl IntoView {
    let handle = move |i: usize| {
        view! {
            <span
                class="col-resize"
                on:mousedown=move |e: leptos::ev::MouseEvent| {
                    e.prevent_default();
                    e.stop_propagation();
                    drag.sset(Some((i, f64::from(e.client_x()), col_w.get()[i])));
                }
            ></span>
        }
    };
    view! {
        <colgroup>
            <col style=move || format!("width:{:.0}px", col_w.get()[0])/>
            <col/>
            <col style=move || format!("width:{:.0}px", col_w.get()[2])/>
            <col style=move || format!("width:{:.0}px", col_w.get()[3])/>
            <col style=move || format!("width:{:.0}px", col_w.get()[4])/>
        </colgroup>
        <thead>
            <tr class="col-head">
                <th>"When" {handle(0)}</th>
                <th>"Food"</th>
                <th>{handle(2)}</th>
                <th>"kcal" {handle(3)}</th>
                <th>{handle(4)}</th>
            </tr>
        </thead>
    }
}
