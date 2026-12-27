//! Commands the webview can call. Keep them small: validate, hand to the
//! store, return plain data.

use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use qh_core::models::{
    DoseEntry, FoodItem, FoodLogEntry, FoodSource, GlucoseEntry, Medication, Recipe,
    VitalEntry, WaterEntry, WeightEntry,
};
use qh_store::Store;

use crate::{fdc, off};

const FDC_KEY_SETTING: &str = "fdc_api_key";

pub type Db<'a> = State<'a, Mutex<Store>>;

#[derive(Serialize)]
pub struct AppInfo {
    pub name: &'static str,
    pub version: &'static str,
    pub data_dir: String,
}

#[tauri::command]
pub fn app_info(dir: State<PathBuf>) -> AppInfo {
    AppInfo {
        name: "QuietHealth",
        version: env!("CARGO_PKG_VERSION"),
        data_dir: dir.display().to_string(),
    }
}

/// The only pages the app will open in the browser.
const ALLOWED_LINKS: [&str; 2] = [
    "https://github.com/NetworkOptional/QuietHealth",
    "https://networkoptional.com/quiethealth/",
];

/// Opens a QuietHealth project page in the default browser. Other addresses are refused.
#[tauri::command]
pub fn open_link(app: AppHandle, url: String) -> Result<(), String> {
    if !ALLOWED_LINKS.contains(&url.as_str()) {
        return Err("Only the QuietHealth project pages can be opened".into());
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}


fn require_net_consent(db: &State<'_, Mutex<Store>>) -> Result<(), String> {
    let allowed = db
        .lock()
        .map_err(|e| e.to_string())?
        .get_setting("net_consent")
        .map_err(|e| e.to_string())?
        .is_some_and(|v| v == "1");
    if allowed {
        Ok(())
    } else {
        Err("Network access is turned off in Settings".into())
    }
}

/// `at` is an RFC 3339 timestamp; the UI sends the moment the thing happened,
/// not the moment it was typed in.
#[tauri::command]
pub fn add_weight(
    db: Db,
    pounds: f64,
    at: String,
    note: Option<String>,
) -> Result<WeightEntry, String> {
    let at = at.parse().map_err(|e: jiff::Error| e.to_string())?;
    let mut entry = WeightEntry {
        id: None,
        at,
        pounds,
        note,
    };
    db.lock()
        .map_err(|e| e.to_string())?
        .add_weight(&mut entry)
        .map_err(|e| e.to_string())?;
    Ok(entry)
}

/// Deletes a single entry row. `table` is checked against a fixed
/// whitelist inside the store, so the webview cannot name arbitrary
/// tables.
#[tauri::command]
pub fn delete_entry(db: Db, table: String, id: i64) -> Result<usize, String> {
    db.lock()
        .map_err(|e| e.to_string())?
        .delete_ids(&table, &[id])
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_weights(db: Db) -> Result<Vec<WeightEntry>, String> {
    db.lock()
        .map_err(|e| e.to_string())?
        .weights()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_dose(
    db: Db,
    medication: String,
    dose: String,
    at: String,
    site: Option<String>,
    note: Option<String>,
) -> Result<DoseEntry, String> {
    let at = at.parse().map_err(|e: jiff::Error| e.to_string())?;
    let mut entry = DoseEntry {
        id: None,
        at,
        medication,
        dose,
        site,
        note,
    };
    db.lock()
        .map_err(|e| e.to_string())?
        .add_dose(&mut entry)
        .map_err(|e| e.to_string())?;
    Ok(entry)
}

#[tauri::command]
pub fn list_doses(db: Db) -> Result<Vec<DoseEntry>, String> {
    db.lock()
        .map_err(|e| e.to_string())?
        .doses()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_glucose(
    db: Db,
    mg_dl: f64,
    at: String,
    kind: Option<String>,
    note: Option<String>,
) -> Result<GlucoseEntry, String> {
    let at = at.parse().map_err(|e: jiff::Error| e.to_string())?;
    let mut entry = GlucoseEntry {
        id: None,
        at,
        mg_dl,
        kind: kind.unwrap_or_default().parse().unwrap_or_default(),
        note,
    };
    db.lock()
        .map_err(|e| e.to_string())?
        .add_glucose(&mut entry)
        .map_err(|e| e.to_string())?;
    Ok(entry)
}

#[tauri::command]
pub fn list_glucose(db: Db) -> Result<Vec<GlucoseEntry>, String> {
    db.lock()
        .map_err(|e| e.to_string())?
        .glucose()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_water(db: Db, ounces: f64, at: String) -> Result<WaterEntry, String> {
    let at = at.parse().map_err(|e: jiff::Error| e.to_string())?;
    let mut entry = WaterEntry {
        id: None,
        at,
        ounces,
    };
    db.lock()
        .map_err(|e| e.to_string())?
        .add_water(&mut entry)
        .map_err(|e| e.to_string())?;
    Ok(entry)
}

#[tauri::command]
pub fn list_water(db: Db) -> Result<Vec<WaterEntry>, String> {
    db.lock()
        .map_err(|e| e.to_string())?
        .waters()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_vital(
    db: Db,
    at: String,
    systolic: Option<f64>,
    diastolic: Option<f64>,
    pulse_bpm: Option<f64>,
    spo2_pct: Option<f64>,
    note: Option<String>,
) -> Result<VitalEntry, String> {
    let at = at.parse().map_err(|e: jiff::Error| e.to_string())?;
    let mut entry = VitalEntry {
        id: None,
        at,
        systolic,
        diastolic,
        pulse_bpm,
        spo2_pct,
        note,
    };
    db.lock()
        .map_err(|e| e.to_string())?
        .add_vital(&mut entry)
        .map_err(|e| e.to_string())?;
    Ok(entry)
}

#[tauri::command]
pub fn list_vitals(db: Db) -> Result<Vec<VitalEntry>, String> {
    db.lock()
        .map_err(|e| e.to_string())?
        .vitals()
        .map_err(|e| e.to_string())
}

/// Cache first, Open Food Facts second. The network lookup happens only from
/// here after consent - a user pressed the button.
#[tauri::command]
pub async fn lookup_barcode(db: Db<'_>, barcode: String) -> Result<Option<FoodItem>, String> {
    let barcode = barcode.trim().to_string();
    if barcode.is_empty() {
        return Err("Barcode is empty".into());
    }
    if let Some(food) = db
        .lock()
        .map_err(|e| e.to_string())?
        .food_by_barcode(&barcode)
        .map_err(|e| e.to_string())?
    {
        return Ok(Some(food));
    }
    // UPC-A starting with 2 is printed by the store's scale and encodes
    // price/weight - no food database carries it, so do not ask one.
    if barcode.len() == 12 && barcode.starts_with('2') {
        return Ok(None);
    }
    require_net_consent(&db)?;
    // OFF first; FDC only when OFF misses and a key is configured.
    let mut found = off::fetch_barcode(&barcode)?;
    if found.is_none() {
        let key = db
            .lock()
            .map_err(|e| e.to_string())?
            .get_setting(FDC_KEY_SETTING)
            .map_err(|e| e.to_string())?
            .filter(|k| !k.trim().is_empty());
        if let Some(key) = key {
            found = fdc::fetch_barcode(&barcode, key.trim())?;
        }
    }
    match found {
        Some(mut food) => {
            db.lock()
                .map_err(|e| e.to_string())?
                .add_food(&mut food)
                .map_err(|e| e.to_string())?;
            Ok(Some(food))
        }
        None => Ok(None),
    }
}

#[tauri::command]
pub fn get_setting(db: Db, key: String) -> Result<Option<String>, String> {
    db.lock()
        .map_err(|e| e.to_string())?
        .get_setting(&key)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_setting(db: Db, key: String, value: String) -> Result<(), String> {
    db.lock()
        .map_err(|e| e.to_string())?
        .set_setting(&key, &value)
        .map_err(|e| e.to_string())
}

#[derive(Deserialize)]
pub struct NewFood {
    pub barcode: Option<String>,
    pub name: String,
    pub brand: Option<String>,
    pub serving_label: String,
    pub calories: f64,
    pub protein_g: f64,
    pub carbs_g: f64,
    pub fat_g: f64,
    pub sugar_g: f64,
    pub sodium_mg: f64,
    pub fiber_g: f64,
    pub caffeine_mg: f64,
}

#[tauri::command]
pub fn add_food(db: Db, food: NewFood) -> Result<FoodItem, String> {
    if food.name.trim().is_empty() {
        return Err("Name is required".into());
    }
    let mut item = FoodItem {
        id: None,
        barcode: food.barcode.map(|b| b.trim().to_string()).filter(|b| !b.is_empty()),
        name: food.name.trim().to_string(),
        brand: food.brand.map(|b| b.trim().to_string()).filter(|b| !b.is_empty()),
        serving_label: if food.serving_label.trim().is_empty() {
            "1 serving".into()
        } else {
            food.serving_label.trim().to_string()
        },
        calories: food.calories,
        protein_g: food.protein_g,
        carbs_g: food.carbs_g,
        fat_g: food.fat_g,
        sugar_g: food.sugar_g,
        sodium_mg: food.sodium_mg,
        fiber_g: food.fiber_g,
        caffeine_mg: food.caffeine_mg,
        source: FoodSource::Manual,
    };
    db.lock()
        .map_err(|e| e.to_string())?
        .add_food(&mut item)
        .map_err(|e| e.to_string())?;
    Ok(item)
}

#[tauri::command]
pub fn search_foods(db: Db, query: String) -> Result<Vec<FoodItem>, String> {
    if query.trim().is_empty() {
        return Ok(vec![]);
    }
    db.lock()
        .map_err(|e| e.to_string())?
        .search_foods(&query)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn log_food(
    db: Db,
    food_id: i64,
    servings: f64,
    at: String,
    meal: Option<String>,
    note: Option<String>,
) -> Result<FoodLogEntry, String> {
    if servings <= 0.0 {
        return Err("Servings must be more than zero".into());
    }
    let at = at.parse().map_err(|e: jiff::Error| e.to_string())?;
    let mut entry = FoodLogEntry {
        id: None,
        at,
        food_id,
        servings,
        meal,
        note,
    };
    db.lock()
        .map_err(|e| e.to_string())?
        .log_food(&mut entry)
        .map_err(|e| e.to_string())?;
    Ok(entry)
}

#[tauri::command]
pub fn list_food_log(db: Db) -> Result<Vec<(FoodLogEntry, FoodItem)>, String> {
    db.lock()
        .map_err(|e| e.to_string())?
        .food_log()
        .map_err(|e| e.to_string())
}

// ---------- Recipes ----------

use base64::Engine;

#[derive(Serialize)]
pub struct RecipeDraft {
    pub recipe: Recipe,
    /// Base64 of the image bytes so the draft can show a preview without
    /// the webview touching the network.
    pub image_b64: Option<String>,
    pub image_mime: Option<String>,
}

/// Fetches a recipe page's JSON-LD and its main image. Runs only when a
/// user pastes a link and asks for it.
#[tauri::command]
pub async fn import_recipe(db: Db<'_>, url: String) -> Result<RecipeDraft, String> {
    require_net_consent(&db)?;
    let draft = crate::recipes::fetch(&url)?;
    let (image_b64, image_mime) = match draft.image {
        Some((bytes, mime)) => (
            Some(base64::engine::general_purpose::STANDARD.encode(&bytes)),
            Some(mime),
        ),
        None => (None, None),
    };
    Ok(RecipeDraft {
        recipe: draft.recipe,
        image_b64,
        image_mime,
    })
}

/// Same import, fed page source the user copied from their own browser.
/// The only network here is the image fetch; the HTML itself is local.
#[tauri::command]
pub async fn parse_recipe_html(db: Db<'_>, html: String, url: Option<String>) -> Result<RecipeDraft, String> {
    require_net_consent(&db)?;
    if html.len() > 16 * 1024 * 1024 {
        return Err("That paste is too large".into());
    }
    let draft = crate::recipes::parse(&html, url.as_deref())?;
    let (image_b64, image_mime) = match draft.image {
        Some((bytes, mime)) => (
            Some(base64::engine::general_purpose::STANDARD.encode(&bytes)),
            Some(mime),
        ),
        None => (None, None),
    };
    Ok(RecipeDraft {
        recipe: draft.recipe,
        image_b64,
        image_mime,
    })
}

#[tauri::command]
pub fn add_recipe(
    db: Db,
    mut recipe: Recipe,
    image_b64: Option<String>,
    image_mime: Option<String>,
) -> Result<Recipe, String> {
    if recipe.name.trim().is_empty() {
        return Err("Name is required".into());
    }
    recipe.name = recipe.name.trim().to_string();
    let image = image_b64
        .as_deref()
        .map(|b| {
            base64::engine::general_purpose::STANDARD
                .decode(b)
                .map_err(|e| e.to_string())
        })
        .transpose()?;
    db.lock()
        .map_err(|e| e.to_string())?
        .add_recipe(&mut recipe, image.as_deref(), image_mime.as_deref())
        .map_err(|e| e.to_string())?;
    Ok(recipe)
}

#[tauri::command]
pub fn update_recipe(
    db: Db,
    mut recipe: Recipe,
    image_b64: Option<String>,
    image_mime: Option<String>,
    clear_image: bool,
) -> Result<Recipe, String> {
    if recipe.id.is_none() {
        return Err("Recipe id is missing".into());
    }
    if recipe.name.trim().is_empty() {
        return Err("Name is required".into());
    }
    recipe.name = recipe.name.trim().to_string();
    let image = image_b64
        .as_deref()
        .map(|b| {
            base64::engine::general_purpose::STANDARD
                .decode(b)
                .map_err(|e| e.to_string())
        })
        .transpose()?;
    db.lock()
        .map_err(|e| e.to_string())?
        .update_recipe(&recipe, image.as_deref(), image_mime.as_deref(), clear_image)
        .map_err(|e| e.to_string())?;
    Ok(recipe)
}

#[derive(Serialize)]
pub struct PickedImage {
    pub data: String,
    pub mime: String,
}

/// Reads a local image file the user picked in the open dialog. Bytes come
/// back base64 for the draft preview; saving stores them like an imported
/// image. Nothing about the path is kept.
#[tauri::command]
pub async fn read_image(path: String) -> Result<PickedImage, String> {
    let mime = match path.rsplit('.').next().map(|e| e.to_ascii_lowercase()) {
        Some(e) if e == "jpg" || e == "jpeg" => "image/jpeg",
        Some(e) if e == "png" => "image/png",
        Some(e) if e == "webp" => "image/webp",
        Some(e) if e == "gif" => "image/gif",
        _ => return Err("Pick a jpg, png, webp, or gif".into()),
    };
    let bytes = std::fs::read(&path).map_err(|e| format!("Could not read that file: {e}"))?;
    if bytes.len() > 16 * 1024 * 1024 {
        return Err("That image is too large".into());
    }
    Ok(PickedImage {
        data: base64::engine::general_purpose::STANDARD.encode(&bytes),
        mime: mime.into(),
    })
}

#[tauri::command]
pub fn list_recipes(db: Db) -> Result<Vec<Recipe>, String> {
    db.lock()
        .map_err(|e| e.to_string())?
        .recipes()
        .map_err(|e| e.to_string())
}

/// Image bytes come back as a data URL so the webview never fetches them.
#[tauri::command]
pub fn recipe_image(db: Db, id: i64) -> Result<Option<String>, String> {
    Ok(db
        .lock()
        .map_err(|e| e.to_string())?
        .recipe_image(id)
        .map_err(|e| e.to_string())?
        .map(|(bytes, mime)| {
            format!(
                "data:{mime};base64,{}",
                base64::engine::general_purpose::STANDARD.encode(&bytes)
            )
        }))
}

/// Logs servings of a recipe into the food diary. The recipe's per-serving
/// nutrients ride in on a FoodItem keyed `recipe:<id>` so the diary, totals,
/// and charts treat it like any other entry.
#[tauri::command]
pub fn log_recipe(
    db: Db,
    recipe_id: i64,
    servings: f64,
    at: String,
    meal: Option<String>,
) -> Result<FoodLogEntry, String> {
    if servings <= 0.0 {
        return Err("Servings must be more than zero".into());
    }
    let at: jiff::Timestamp = at.parse().map_err(|e: jiff::Error| e.to_string())?;
    let recipe = db
        .lock()
        .map_err(|e| e.to_string())?
        .recipe(recipe_id)
        .map_err(|e| e.to_string())?
        .ok_or("Recipe not found")?;
    let barcode = format!("recipe:{recipe_id}");
    let mut item = FoodItem {
        id: None,
        barcode: Some(barcode.clone()),
        name: recipe.name.clone(),
        brand: Some("Recipe".into()),
        serving_label: "1 serving".into(),
        calories: recipe.calories,
        protein_g: recipe.protein_g,
        carbs_g: recipe.carbs_g,
        fat_g: recipe.fat_g,
        sugar_g: recipe.sugar_g,
        sodium_mg: recipe.sodium_mg,
        fiber_g: recipe.fiber_g,
        caffeine_mg: recipe.caffeine_mg,
        source: FoodSource::Recipe,
    };
    {
        // Upserts so nutrient edits on the recipe reach future diary rows.
        // add_food's rowid on a conflict-update is unreliable, so the id
        // comes from a re-query.
        db.lock()
            .map_err(|e| e.to_string())?
            .add_food(&mut item)
            .map_err(|e| e.to_string())?;
    }
    let food_id = db
        .lock()
        .map_err(|e| e.to_string())?
        .food_by_barcode(&barcode)
        .map_err(|e| e.to_string())?
        .and_then(|f| f.id)
        .ok_or("Recipe food row missing")?;
    let mut entry = FoodLogEntry {
        id: None,
        at,
        food_id,
        servings,
        meal,
        note: None,
    };
    db.lock()
        .map_err(|e| e.to_string())?
        .log_food(&mut entry)
        .map_err(|e| e.to_string())?;
    Ok(entry)
}

// ---------- Medications ----------

#[tauri::command]
pub fn add_medication(db: Db, mut med: Medication) -> Result<Medication, String> {
    if med.name.trim().is_empty() {
        return Err("Name is required".into());
    }
    med.name = med.name.trim().to_string();
    db.lock()
        .map_err(|e| e.to_string())?
        .add_medication(&mut med)
        .map_err(|e| e.to_string())?;
    Ok(med)
}

#[tauri::command]
pub fn update_medication(db: Db, med: Medication) -> Result<(), String> {
    if med.id.is_none() {
        return Err("Medication id is missing".into());
    }
    db.lock()
        .map_err(|e| e.to_string())?
        .update_medication(&med)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_medications(db: Db) -> Result<Vec<Medication>, String> {
    db.lock()
        .map_err(|e| e.to_string())?
        .medications()
        .map_err(|e| e.to_string())
}

#[derive(Clone, serde::Serialize)]
pub struct UpdateState {
    pub current: String,
    pub latest: Option<String>,
    pub url: Option<String>,
    pub checked_at: i64,
    pub newer: bool,
    pub error: Option<String>,
}

impl From<crate::updates::UpdateState> for UpdateState {
    fn from(u: crate::updates::UpdateState) -> Self {
        UpdateState {
            current: u.current,
            latest: u.latest,
            url: u.url,
            checked_at: u.checked_at,
            newer: u.newer,
            error: u.error,
        }
    }
}

#[tauri::command]
pub fn get_update_state(dir: State<PathBuf>) -> UpdateState {
    crate::updates::state_from(&crate::updates::load(&dir)).into()
}

#[tauri::command]
pub fn get_update_consent(dir: State<PathBuf>) -> Option<bool> {
    crate::updates::load(&dir).consent
}

#[tauri::command]
pub fn set_update_consent(dir: State<PathBuf>, approved: bool) -> Result<(), String> {
    let mut f = crate::updates::load(&dir);
    f.consent = Some(approved);
    if !approved {
        f.interval_minutes = 0;
    }
    crate::updates::save(&dir, &f)
}

/// Runs one manual check. Manual checks need consent too: QuietHealth never contacts
/// anything without it. Async because the network call blocks: sync commands run on
/// the main event loop and a stalled call would freeze the window.
#[tauri::command]
pub async fn check_updates_now(dir: State<'_, PathBuf>) -> Result<UpdateState, String> {
    let f = crate::updates::load(&dir);
    if f.consent != Some(true) {
        return Err("update checks are off until you approve them in Settings".to_string());
    }
    let result = tauri::async_runtime::spawn_blocking(crate::updates::check_now)
        .await
        .map_err(|e| e.to_string())?;
    crate::updates::record(&dir, result);
    Ok(crate::updates::state_from(&crate::updates::load(&dir)).into())
}

#[tauri::command]
pub fn get_update_check_interval(dir: State<PathBuf>) -> u32 {
    crate::updates::load(&dir).interval_minutes
}

#[tauri::command]
pub fn set_update_check_interval(dir: State<PathBuf>, minutes: u32) -> Result<(), String> {
    if !crate::updates::INTERVALS.contains(&minutes) {
        return Err("unsupported interval".to_string());
    }
    let mut f = crate::updates::load(&dir);
    f.interval_minutes = minutes;
    crate::updates::save(&dir, &f)
}
