//! Demo data. `seed_demo` writes ~5 weeks of plausible entries through the
//! normal store paths and remembers every row id in `meta.demo_ids`, so
//! `clear_demo` can remove exactly those rows later. Deterministic-ish
//! (a fixed LCG seed) so a seed + clear + reseed cycle is repeatable.

use jiff::{tz::TimeZone, Timestamp};
use serde::{Deserialize, Serialize};

use qh_core::models::{
    DoseEntry, FoodItem, FoodLogEntry, FoodSource, GlucoseEntry, GlucoseKind, VitalEntry,
    WaterEntry, WeightEntry,
};

use crate::commands::Db;

const DEMO_IDS_KEY: &str = "demo_ids";

/// Row ids inserted by seed_demo, per table. Stored as JSON in `meta` so a
/// clear can target exactly these rows and nothing the user logged for real.
#[derive(Default, Serialize, Deserialize)]
struct DemoIds {
    weights: Vec<i64>,
    doses: Vec<i64>,
    waters: Vec<i64>,
    glucose: Vec<i64>,
    vitals: Vec<i64>,
    food_log: Vec<i64>,
    foods: Vec<i64>,
}

/// Tiny deterministic RNG; enough to jitter demo values.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) & 0xFFFFFF) as f64 / 0xFFFFFF as f64
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + self.next() * (hi - lo)
    }
    fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[(self.next() * xs.len() as f64) as usize % xs.len()]
    }
}

fn ts(day_start: &Timestamp, seconds: i64) -> Timestamp {
    Timestamp::from_second(day_start.as_second() + seconds).unwrap()
}

#[tauri::command]
pub fn seed_demo(db: Db) -> Result<String, String> {
    let mut store = db.lock().map_err(|e| e.to_string())?;

    if store
        .get_setting(DEMO_IDS_KEY)
        .map_err(|e| e.to_string())?
        .is_some_and(|v| !v.is_empty())
    {
        return Err("Demo data already loaded. Remove it first.".into());
    }

    let tz = TimeZone::system();
    let today_start = Timestamp::now()
        .to_zoned_datetime(tz.clone())
        .date()
        .at(0, 0, 0, 0)
        .to_zoned_datetime(tz)
        .unwrap()
        .timestamp();
    let mut ids = DemoIds::default();
    let mut rng = Rng(0x51EED);

    // Demo foods: believable per-serving labels. Upsert-on-barcode makes
    // reseeding after a clear idempotent.
    // barcode, name, serving, kcal, protein, carbs, fat, sugar, sodium, fiber, caffeine
    type DemoFood = (&'static str, &'static str, &'static str, f64, f64, f64, f64, f64, f64, f64, f64);
    let demo_foods: Vec<DemoFood> = vec![
        ("demo001", "Rolled oats", "1/2 cup dry (40 g)", 150.0, 5.0, 27.0, 3.0, 1.0, 0.0, 4.0, 0.0),
        ("demo002", "Chicken breast, grilled", "1 breast (172 g)", 284.0, 53.0, 0.0, 6.2, 0.0, 126.0, 0.0, 0.0),
        ("demo003", "Whey protein shake", "1 scoop (30 g)", 120.0, 24.0, 3.0, 1.5, 2.0, 55.0, 0.0, 0.0),
        ("demo004", "Greek salad", "1 bowl (300 g)", 220.0, 6.0, 10.0, 18.0, 6.0, 420.0, 3.0, 0.0),
        ("demo005", "Apple", "1 medium (182 g)", 95.0, 0.5, 25.0, 0.3, 19.0, 2.0, 4.4, 0.0),
        ("demo006", "Coffee, black", "1 mug (355 ml)", 2.0, 0.3, 0.0, 0.0, 0.0, 5.0, 0.0, 95.0),
        ("demo007", "Salmon, baked", "1 fillet (178 g)", 367.0, 39.0, 0.0, 22.0, 0.0, 105.0, 0.0, 0.0),
    ];
    let mut food_ids = Vec::new();
    for (bc, name, serving, kcal, pro, cb, fat, sug, na, fib, caf) in demo_foods {
        let mut food = FoodItem {
            id: None,
            barcode: Some(bc.into()),
            name: name.into(),
            brand: Some("Demo pantry".into()),
            serving_label: serving.into(),
            calories: kcal,
            protein_g: pro,
            carbs_g: cb,
            fat_g: fat,
            sugar_g: sug,
            sodium_mg: na,
            fiber_g: fib,
            caffeine_mg: caf,
            source: FoodSource::Manual,
        };
        store.add_food(&mut food).map_err(|e| e.to_string())?;
        food_ids.push(food.id.unwrap_or_default());
        ids.foods.push(food.id.unwrap_or_default());
    }

    let sites = [
        "Abdomen - left",
        "Abdomen - right",
        "Thigh - left",
        "Thigh - right",
    ];

    for back in (0..35_i64).rev() {
        let day = Timestamp::from_second(today_start.as_second() - back * 86400).unwrap();

        // Weight every ~3 days, trending down about 6 lb over the window.
        if back % 3 == 0 {
            let pounds = 206.0 + back as f64 * 0.18 + rng.range(-0.7, 0.7);
            let mut e = WeightEntry {
                id: None,
                at: ts(&day, 7 * 3600 + (rng.range(0.0, 1800.0) as i64)),
                pounds,
                note: None,
            };
            store.add_weight(&mut e).map_err(|e| e.to_string())?;
            ids.weights.push(e.id.unwrap_or_default());
        }

        // Weekly dose, ~9am.
        if back % 7 == 0 {
            let mut e = DoseEntry {
                id: None,
                at: ts(&day, 9 * 3600 + (rng.range(0.0, 900.0) as i64)),
                medication: "Tirzepatide (Zepbound)".into(),
                dose: "2.5 mg".into(),
                site: Some(sites[(back / 7) as usize % sites.len()].into()),
                note: None,
            };
            store.add_dose(&mut e).map_err(|e| e.to_string())?;
            ids.doses.push(e.id.unwrap_or_default());
        }

        // Water: 3-6 glasses across the day.
        let slots = [6, 8, 10, 12, 14, 17, 19, 21];
        let n_glasses = 3 + (rng.next() * 4.0) as usize;
        for h in slots.iter().take(n_glasses.min(6)) {
            let mut e = WaterEntry {
                id: None,
                at: ts(&day, h * 3600 + (rng.range(0.0, 2400.0) as i64)),
                ounces: *rng.pick(&[8.0, 12.0, 16.0, 16.0, 24.0]),
            };
            store.add_water(&mut e).map_err(|e| e.to_string())?;
            ids.waters.push(e.id.unwrap_or_default());
        }

        // Food: coffee most mornings, then 2-3 meals/snacks.
        let meals: &[(i64, &[usize], &str)] = &[
            (7 * 3600, &[5], "breakfast"),          // coffee
            (8 * 3600, &[0, 2], "breakfast"),       // oats or shake
            (12 * 3600, &[1, 3], "lunch"),          // chicken or salad
            (15 * 3600, &[4, 2], "snack"),          // apple or shake
            (18 * 3600, &[6, 1, 3], "dinner"),      // salmon/chicken/salad
        ];
        for &(h, choices, meal) in meals {
            if rng.next() < 0.15 {
                continue; // skipped meal happens
            }
            let options: Vec<i64> = choices.iter().map(|&i| food_ids[i]).collect();
            let food_id = *rng.pick(&options);
            let mut e = FoodLogEntry {
                id: None,
                at: ts(&day, h + (rng.range(0.0, 2700.0) as i64)),
                food_id,
                servings: if rng.next() < 0.2 { 1.5 } else { 1.0 },
                meal: Some(meal.into()),
                note: None,
            };
            store.log_food(&mut e).map_err(|e| e.to_string())?;
            ids.food_log.push(e.id.unwrap_or_default());
        }

        // Fasting glucose most days; a post-meal reading some days.
        let mut e = GlucoseEntry {
            id: None,
            at: ts(&day, 7 * 3600 + (rng.range(0.0, 1200.0) as i64)),
            mg_dl: rng.range(88.0, 108.0),
            kind: GlucoseKind::Spot,
            note: Some("fasting".into()),
        };
        store.add_glucose(&mut e).map_err(|e| e.to_string())?;
        ids.glucose.push(e.id.unwrap_or_default());
        if back % 4 == 1 {
            let mut e = GlucoseEntry {
                id: None,
                at: ts(&day, 19 * 3600 + 1800),
                mg_dl: rng.range(108.0, 138.0),
                kind: GlucoseKind::Spot,
                note: Some("post-dinner".into()),
            };
            store.add_glucose(&mut e).map_err(|e| e.to_string())?;
            ids.glucose.push(e.id.unwrap_or_default());
        }

        // Vitals every ~3 days, morning.
        if back % 3 == 1 {
            let mut e = VitalEntry {
                id: None,
                at: ts(&day, 8 * 3600 + (rng.range(0.0, 1800.0) as i64)),
                systolic: Some(rng.range(114.0, 134.0)),
                diastolic: Some(rng.range(72.0, 86.0)),
                pulse_bpm: Some(rng.range(60.0, 80.0)),
                spo2_pct: Some(rng.range(96.0, 99.0)),
                note: None,
            };
            store.add_vital(&mut e).map_err(|e| e.to_string())?;
            ids.vitals.push(e.id.unwrap_or_default());
        }
    }

    let total = ids.weights.len()
        + ids.doses.len()
        + ids.waters.len()
        + ids.glucose.len()
        + ids.vitals.len()
        + ids.food_log.len()
        + ids.foods.len();
    let json = serde_json::to_string(&ids).map_err(|e| e.to_string())?;
    store
        .set_setting(DEMO_IDS_KEY, &json)
        .map_err(|e| e.to_string())?;
    Ok(format!("Loaded {total} demo entries over 5 weeks"))
}

#[tauri::command]
pub fn clear_demo(db: Db) -> Result<String, String> {
    let mut store = db.lock().map_err(|e| e.to_string())?;
    let Some(json) = store.get_setting(DEMO_IDS_KEY).map_err(|e| e.to_string())? else {
        return Err("No demo data loaded.".into());
    };
    let ids: DemoIds = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    let mut removed = 0usize;
    for (table, rows) in [
        ("weight_entries", &ids.weights),
        ("dose_entries", &ids.doses),
        ("water_entries", &ids.waters),
        ("glucose_entries", &ids.glucose),
        ("vitals", &ids.vitals),
        ("food_log", &ids.food_log),
        ("foods", &ids.foods),
    ] {
        removed += store.delete_ids(table, rows).map_err(|e| e.to_string())?;
    }
    store
        .set_setting(DEMO_IDS_KEY, "")
        .map_err(|e| e.to_string())?;
    Ok(format!("Removed {removed} demo entries"))
}
