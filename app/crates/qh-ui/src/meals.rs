use leptos::prelude::*;
use leptos::task::spawn_local_scoped_with_cancellation as spawn_local;
use qh_core::models::Recipe;

use crate::{api::{self, SafeSet, SafeUpdate}, time, Ctx};

/// The import returns a draft to review before anything is saved. Fields
/// are strings because they live in inputs until Save.
#[derive(Clone)]
struct DraftState {
    /// Set when editing a saved recipe; save calls update instead of add.
    id: Option<i64>,
    /// Whether the draft started with an image - tells update to clear it
    /// when the user hit Remove.
    had_image: bool,
    name: RwSignal<String>,
    yields: String,
    site_nutrients: bool,
    source_url: Option<String>,
    image_b64: RwSignal<Option<String>>,
    image_mime: RwSignal<Option<String>>,
    ingredients_text: RwSignal<String>,
    instructions_text: RwSignal<String>,
    kcal: RwSignal<String>,
    protein: RwSignal<String>,
    carbs: RwSignal<String>,
    fat: RwSignal<String>,
    sugar: RwSignal<String>,
    sodium: RwSignal<String>,
    fiber: RwSignal<String>,
}

#[derive(serde::Deserialize)]
struct DraftResp {
    recipe: Recipe,
    image_b64: Option<String>,
    image_mime: Option<String>,
}

impl DraftState {
    fn from_resp(d: DraftResp) -> Self {
        let r = d.recipe;
        DraftState {
            id: r.id,
            had_image: d.image_b64.is_some(),
            name: RwSignal::new(r.name),
            yields: r.yields,
            site_nutrients: r.site_nutrients,
            source_url: r.source_url,
            image_b64: RwSignal::new(d.image_b64),
            image_mime: RwSignal::new(d.image_mime),
            ingredients_text: RwSignal::new(r.ingredients.join("\n")),
            instructions_text: RwSignal::new(r.instructions.join("\n")),
            kcal: RwSignal::new(num_or_blank(r.calories)),
            protein: RwSignal::new(num_or_blank(r.protein_g)),
            carbs: RwSignal::new(num_or_blank(r.carbs_g)),
            fat: RwSignal::new(num_or_blank(r.fat_g)),
            sugar: RwSignal::new(num_or_blank(r.sugar_g)),
            sodium: RwSignal::new(num_or_blank(r.sodium_mg)),
            fiber: RwSignal::new(num_or_blank(r.fiber_g)),
        }
    }
}

/// A saved recipe back into draft shape for editing. Image bytes come over
/// as a data URL; split back into mime + b64 for the save call.
fn draft_from_recipe(r: Recipe, data_url: Option<String>) -> DraftState {
    let (mime, b64) = data_url
        .and_then(|u| {
            let (head, tail) = u.split_once(";base64,")?;
            Some((head.trim_start_matches("data:").to_string(), tail.to_string()))
        })
        .unzip();
    let had_image = b64.is_some();
    DraftState {
        id: r.id,
        had_image,
        name: RwSignal::new(r.name),
        yields: r.yields,
        site_nutrients: r.site_nutrients,
        source_url: r.source_url,
        image_b64: RwSignal::new(b64),
        image_mime: RwSignal::new(mime),
        ingredients_text: RwSignal::new(r.ingredients.join("\n")),
        instructions_text: RwSignal::new(r.instructions.join("\n")),
        kcal: RwSignal::new(num_or_blank(r.calories)),
        protein: RwSignal::new(num_or_blank(r.protein_g)),
        carbs: RwSignal::new(num_or_blank(r.carbs_g)),
        fat: RwSignal::new(num_or_blank(r.fat_g)),
        sugar: RwSignal::new(num_or_blank(r.sugar_g)),
        sodium: RwSignal::new(num_or_blank(r.sodium_mg)),
        fiber: RwSignal::new(num_or_blank(r.fiber_g)),
    }
}

#[component]
pub fn MealsPanel() -> impl IntoView {
    let ctx = use_context::<Ctx>().unwrap();
    let recipes = RwSignal::new(Vec::<Recipe>::new());
    let url = RwSignal::new(String::new());
    let draft = RwSignal::new(Option::<DraftState>::None);
    let importing = RwSignal::new(false);
    let show_consent = RwSignal::new(false);
    let show_source = RwSignal::new(false);
    let source_html = RwSignal::new(String::new());
    let pending = RwSignal::new("".to_string());

    let load = move || {
        spawn_local(async move {
            match api::call::<_, Vec<Recipe>>("list_recipes", &serde_json::json!({})).await {
                Ok(v) => recipes.sset(v),
                Err(e) => ctx.toast.sset(Some(e)),
            }
        });
    };
    load();
    // Children call this after save/delete so the list below updates in
    // place instead of needing a page reload.
    let reload: Callback<()> = Callback::new(move |_: ()| load());

    let do_import = move |u: String| {
        importing.sset(true);
        spawn_local(async move {
            match api::call::<_, DraftResp>("import_recipe", &serde_json::json!({ "url": u })).await {
                Ok(d) => draft.sset(Some(DraftState::from_resp(d))),
                Err(e) => {
                    ctx.toast.sset(Some(e));
                    show_source.sset(true);
                }
            }
            importing.sset(false);
        });
    };

    let do_parse = move |html: String, u: String| {
        importing.sset(true);
        spawn_local(async move {
            match api::call::<_, DraftResp>(
                "parse_recipe_html",
                &serde_json::json!({ "html": html, "url": u }),
            )
            .await
            {
                Ok(d) => {
                    // The raw source is noise once the draft exists.
                    source_html.sset(String::new());
                    show_source.sset(false);
                    draft.sset(Some(DraftState::from_resp(d)));
                }
                Err(e) => ctx.toast.sset(Some(e)),
            }
            importing.sset(false);
        });
    };

    let import = move |_| {
        let u = url.get().trim().to_string();
        if u.is_empty() {
            ctx.toast.sset(Some("Paste a recipe link".into()));
            return;
        }
        spawn_local(async move {
            let consent = api::call::<_, Option<String>>(
                "get_setting",
                &serde_json::json!({"key": "net_consent"}),
            )
            .await;
            match consent {
                Ok(Some(v)) if v == "1" => do_import(u),
                _ => {
                    pending.sset(u);
                    show_consent.sset(true);
                }
            }
        });
    };

    let parse = move |_| {
        let html = source_html.get();
        if html.trim().len() < 200 {
            ctx.toast.sset(Some("Paste the full page source".into()));
            return;
        }
        let u = url.get().trim().to_string();
        spawn_local(async move {
            let consent = api::call::<_, Option<String>>(
                "get_setting",
                &serde_json::json!({"key": "net_consent"}),
            )
            .await;
            match consent {
                Ok(Some(v)) if v == "1" => do_parse(html, u),
                _ => {
                    pending.sset(html);
                    show_consent.sset(true);
                }
            }
        });
    };

    let allow_net = move |_| {
        let p = pending.get();
        let u = url.get().trim().to_string();
        spawn_local(async move {
            match api::call::<_, ()>(
                "set_setting",
                &serde_json::json!({ "key": "net_consent", "value": "1" }),
            )
            .await
            {
                Ok(_) => {
                    show_consent.sset(false);
                    if p.len() > 200 {
                        do_parse(p, u);
                    } else if !p.is_empty() {
                        do_import(p);
                    }
                }
                Err(e) => ctx.toast.sset(Some(e)),
            }
        });
    };

    let blank_draft = move |_| {
        draft.sset(Some(DraftState {
            id: None,
            had_image: false,
            name: RwSignal::new(String::new()),
            yields: String::new(),
            site_nutrients: false,
            source_url: None,
            image_b64: RwSignal::new(None),
            image_mime: RwSignal::new(None),
            ingredients_text: RwSignal::new(String::new()),
            instructions_text: RwSignal::new(String::new()),
            kcal: RwSignal::new(String::new()),
            protein: RwSignal::new(String::new()),
            carbs: RwSignal::new(String::new()),
            fat: RwSignal::new(String::new()),
            sugar: RwSignal::new(String::new()),
            sodium: RwSignal::new(String::new()),
            fiber: RwSignal::new(String::new()),
        }));
    };

    view! {
        <section class="panel">
            <h2>"Recipes"</h2>
            <p class="dim">
                "Paste a recipe link and the page's recipe data comes back as a draft you can fix
                before saving. The page and its image are fetched only on your say-so; after that
                the recipe lives in the encrypted database here. Site nutrition is a starting estimate - check it, edit
                it, or leave it."
            </p>
            <p class="dim">
                "Big recipe sites often block direct fetches. If Import comes back refused, open
                the page in your browser, view source (Ctrl+U), copy all of it, and use the paste
                box below - that always works."
            </p>
            <div class="pick-list">
                <input bind:value=url placeholder="https://..."/>
                <button on:click=import disabled=move || importing.get()>
                    {move || if importing.get() { "Importing..." } else { "Import" }}
                </button>
                <button class="ghost" on:click=blank_draft>"By hand"</button>
            </div>
            <Show when=move || show_consent.get()>
                <div class="consent">
                    <p>
                        "Importing makes one web request to the page you linked, plus one for its
                        image. Some sites refuse automated requests; if that happens, use the
                        paste-source box below instead - it only ever fetches the image."
                    </p>
                    <button on:click=allow_net>"Allow and continue"</button>
                </div>
            </Show>
            <details class="source-paste" prop:open=move || show_source.get()>
                <summary on:click=move |e| {
                    e.prevent_default();
                    show_source.supdate(|s| *s = !*s);
                }>
                    "Paste page source instead"
                </summary>
                <p class="dim">
                    "On the recipe page: Ctrl+U, Ctrl+A, Ctrl+C, then paste here. The source never
                    leaves this machine; the only request is fetching the recipe's image."
                </p>
                <textarea rows="8" bind:value=source_html
                    placeholder="<html>... page source ..."></textarea>
                <button on:click=parse disabled=move || importing.get()>
                    "Parse source"
                </button>
            </details>
            <Show when=move || draft.get().is_some()>
                {move || draft.get().map(|d| view! { <DraftEditor d=d draft=draft reload=reload/> })}
            </Show>
        </section>

        <section class="panel">
            <h2>"Saved recipes"</h2>
            {move || {
                if recipes.get().is_empty() {
                    view! { <p class="dim">"No recipes yet. Import one above or add one by hand."</p> }.into_any()
                } else {
                    recipes
                        .get()
                        .into_iter()
                        .map(|r| view! { <RecipeCard recipe=r draft=draft reload=reload/> })
                        .collect_view()
                        .into_any()
                }
            }}
        </section>
    }
}

fn num_or_blank(v: f64) -> String {
    if v > 0.0 { format!("{}", v) } else { String::new() }
}

fn parse_f(s: &str) -> f64 {
    s.trim().parse().unwrap_or(0.0)
}

fn lines(s: &str) -> Vec<String> {
    s.lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

#[component]
fn DraftEditor(
    d: DraftState,
    draft: RwSignal<Option<DraftState>>,
    reload: Callback<()>,
) -> impl IntoView {
    let ctx = use_context::<Ctx>().unwrap();
    let editing = d.id.is_some();

    view! {
        <div class="draft">
            <h3>{move || if editing { "Edit recipe" } else { "Review before saving" }}</h3>
            {move || {
                d.image_b64.get().map(|b| {
                    let mime = d.image_mime.get().unwrap_or_else(|| "image/jpeg".into());
                    view! { <img class="draft-img" src=format!("data:{mime};base64,{b}") alt=""/> }
                })
            }}
            <div class="pick-list">
                <button class="ghost" on:click=move |_| {
                    let img_b64 = d.image_b64;
                    let img_mime = d.image_mime;
                    spawn_local(async move {
                        match api::pick_image_path().await {
                            Ok(Some(path)) => {
                                match api::call::<_, serde_json::Value>(
                                    "read_image",
                                    &serde_json::json!({ "path": path }),
                                )
                                .await
                                {
                                    Ok(v) => {
                                        img_b64.sset(v["data"].as_str().map(String::from));
                                        img_mime.sset(v["mime"].as_str().map(String::from));
                                    }
                                    Err(e) => ctx.toast.sset(Some(e)),
                                }
                            }
                            Ok(None) => {}
                            Err(e) => ctx.toast.sset(Some(e)),
                        }
                    });
                }>
                    {move || if d.image_b64.get().is_some() { "Replace photo" } else { "Attach photo" }}
                </button>
                <Show when=move || d.image_b64.get().is_some()>
                    <button class="ghost" on:click=move |_| {
                        d.image_b64.sset(None);
                        d.image_mime.sset(None);
                    }>
                        "Remove photo"
                    </button>
                </Show>
            </div>
            <div class="form-grid">
                <label>
                    "Name"
                    <input bind:value=d.name/>
                </label>
                <label>
                    "kcal per serving"
                    <input type="number" step="1" bind:value=d.kcal/>
                </label>
                <label>
                    "Protein g" <input type="number" step="0.1" bind:value=d.protein/>
                </label>
                <label>
                    "Carbs g" <input type="number" step="0.1" bind:value=d.carbs/>
                </label>
                <label>
                    "Fat g" <input type="number" step="0.1" bind:value=d.fat/>
                </label>
                <label>
                    "Sugar g" <input type="number" step="0.1" bind:value=d.sugar/>
                </label>
                <label>
                    "Sodium mg" <input type="number" step="1" bind:value=d.sodium/>
                </label>
                <label>
                    "Fiber g" <input type="number" step="0.1" bind:value=d.fiber/>
                </label>
            </div>
            <Show when=move || d.site_nutrients>
                <p class="dim est">"Numbers came from the site - adjust to what you actually made."</p>
            </Show>
            <label class="block-label">
                "Ingredients - one per line. Substitute freely."
                <textarea rows="7" bind:value=d.ingredients_text></textarea>
            </label>
            <label class="block-label">
                "Steps - one per line"
                <textarea rows="7" bind:value=d.instructions_text></textarea>
            </label>
            <div class="welcome-actions">
                <button class="ghost" on:click=move |_| draft.sset(None)>"Discard"</button>
                <button on:click=move |_| {
                    let recipe = Recipe {
                        id: d.id,
                        name: d.name.get(),
                        source_url: d.source_url.clone(),
                        yields: d.yields.clone(),
                        ingredients: lines(&d.ingredients_text.get()),
                        instructions: lines(&d.instructions_text.get()),
                        site_nutrients: d.site_nutrients,
                        calories: parse_f(&d.kcal.get()),
                        protein_g: parse_f(&d.protein.get()),
                        carbs_g: parse_f(&d.carbs.get()),
                        fat_g: parse_f(&d.fat.get()),
                        sugar_g: parse_f(&d.sugar.get()),
                        sodium_mg: parse_f(&d.sodium.get()),
                        fiber_g: parse_f(&d.fiber.get()),
                        caffeine_mg: 0.0,
                    };
                    let img_b64 = d.image_b64.get();
                    let img_mime = d.image_mime.get();
                    let clear = d.had_image && img_b64.is_none();
                    let editing = d.id.is_some();
                    spawn_local(async move {
                        let args = serde_json::json!({
                            "recipe": recipe,
                            "imageB64": img_b64,
                            "imageMime": img_mime,
                            "clearImage": clear,
                        });
                        let cmd = if editing { "update_recipe" } else { "add_recipe" };
                        match api::call::<_, Recipe>(cmd, &args).await {
                            Ok(_) => {
                                ctx.toast.sset(Some(if editing {
                                    "Recipe updated".into()
                                } else {
                                    "Recipe saved".into()
                                }));
                                draft.sset(None);
                                let _ = reload.try_run(());
                                crate::refresh(ctx);
                            }
                            Err(e) => ctx.toast.sset(Some(e)),
                        }
                    });
                }>
                    {move || if editing { "Save changes" } else { "Save recipe" }}
                </button>
            </div>
        </div>
    }
}

#[component]
fn RecipeCard(
    recipe: Recipe,
    draft: RwSignal<Option<DraftState>>,
    reload: Callback<()>,
) -> impl IntoView {
    let ctx = use_context::<Ctx>().unwrap();
    let img_src = RwSignal::new(Option::<String>::None);
    let servings = RwSignal::new("1".to_string());
    let meal = RwSignal::new("dinner".to_string());
    let open = RwSignal::new(false);
    let id = recipe.id.unwrap_or(0);

    {
        spawn_local(async move {
            match api::call::<_, Option<String>>(
                "recipe_image",
                &serde_json::json!({ "id": id }),
            )
            .await
            {
                Ok(Some(src)) => img_src.sset(Some(src)),
                Ok(None) => {}
                Err(e) => ctx.toast.sset(Some(format!("Image: {e}"))),
            }
        });
    }

    let est = recipe.site_nutrients;
    let r2 = recipe.clone();
    let r3 = recipe.clone();
    let r4 = recipe.clone();

    view! {
        <div class="recipe-card">
            <div class="recipe-head">
                {move || img_src.get().map(|s| view! { <img class="recipe-thumb" src=s alt=""/> })}
                <div class="recipe-title">
                    <h3>{recipe.name.clone()}</h3>
                    <p class="dim">
                        {move || {
                            let mut bits = vec![];
                            if !recipe.yields.is_empty() {
                                bits.push(recipe.yields.clone());
                            }
                            if let Some(u) = &recipe.source_url {
                                if let Some(host) = u.split('/').nth(2) {
                                    bits.push(host.to_string());
                                }
                            }
                            let mut s = bits.join(" - ");
                            if !s.is_empty() {
                                s.push_str(" - ");
                            }
                            s.push_str(&format!(
                                "{:.0} kcal, {:.0}g protein, {:.0}g carbs, {:.0}g fat per serving{}",
                                recipe.calories,
                                recipe.protein_g,
                                recipe.carbs_g,
                                recipe.fat_g,
                                if est { " (site estimate)" } else { "" },
                            ));
                            s
                        }}
                    </p>
                </div>
                <button
                    class="row-del"
                    title="Delete this recipe"
                    on:click=move |_| {
                        spawn_local(async move {
                            match api::call::<_, usize>(
                                "delete_entry",
                                &serde_json::json!({ "table": "recipes", "id": id }),
                            )
                            .await
                            {
                                Ok(_) => {
                                    let _ = reload.try_run(());
                                }
                                Err(e) => ctx.toast.sset(Some(e)),
                            }
                        });
                    }
                >
                    "×"
                </button>
            </div>

            <div class="recipe-log">
                <label>
                    "Servings"
                    <input type="number" step="0.5" min="0.5" bind:value=servings/>
                </label>
                <label>
                    "Meal"
                    <select bind:value=meal>
                        <option value="breakfast">"Breakfast"</option>
                        <option value="lunch">"Lunch"</option>
                        <option value="dinner">"Dinner"</option>
                        <option value="snack">"Snack"</option>
                    </select>
                </label>
                <button on:click=move |_| {
                    let sv: f64 = servings.get().parse().unwrap_or(0.0);
                    let m = meal.get();
                    spawn_local(async move {
                        match api::call::<_, serde_json::Value>(
                            "log_recipe",
                            &serde_json::json!({
                                "recipeId": id,
                                "servings": sv,
                                "at": time::local_to_ts(&time::now_local_input()).unwrap_or_default(),
                                "meal": m,
                            }),
                        )
                        .await
                        {
                            Ok(_) => {
                                ctx.toast.sset(Some("Logged to today's diary".into()));
                                crate::refresh(ctx);
                            }
                            Err(e) => ctx.toast.sset(Some(e)),
                        }
                    });
                }>
                    "Log serving"
                </button>
                <button class="ghost" on:click=move |_| open.supdate(|o| *o = !*o)>
                    {move || if open.get() { "Hide" } else { "Details" }}
                </button>
                <button class="ghost" on:click=move |_| {
                    let r = r3.clone();
                    if let Some(w) = web_sys::window() {
                        w.scroll_to_with_x_and_y(0.0, 0.0);
                    }
                    spawn_local(async move {
                        let img = api::call::<_, Option<String>>(
                            "recipe_image",
                            &serde_json::json!({ "id": id }),
                        )
                        .await
                        .ok()
                        .flatten();
                        draft.sset(Some(draft_from_recipe(r, img)));
                    });
                }>
                    "Edit"
                </button>
                <button class="ghost" on:click=move |_| {
                    let r = r4.clone();
                    if let Some(w) = web_sys::window() {
                        w.scroll_to_with_x_and_y(0.0, 0.0);
                    }
                    spawn_local(async move {
                        let img = api::call::<_, Option<String>>(
                            "recipe_image",
                            &serde_json::json!({ "id": id }),
                        )
                        .await
                        .ok()
                        .flatten();
                        let mut d = draft_from_recipe(r, img);
                        // A copy, not an edit - saving makes a new recipe and
                        // leaves the imported one untouched.
                        d.id = None;
                        draft.sset(Some(d));
                    });
                }>
                    "My version"
                </button>
            </div>

            <Show when=move || open.get()>
                <div class="recipe-body">
                    <div>
                        <h4>"Ingredients"</h4>
                        <ul>
                            {r2.ingredients
                                .iter()
                                .map(|i| view! { <li>{i.clone()}</li> })
                                .collect_view()}
                        </ul>
                    </div>
                    <div>
                        <h4>"Steps"</h4>
                        <ol>
                            {r2.instructions
                                .iter()
                                .map(|i| view! { <li>{i.clone()}</li> })
                                .collect_view()}
                        </ol>
                    </div>
                </div>
            </Show>
        </div>
    }
}
