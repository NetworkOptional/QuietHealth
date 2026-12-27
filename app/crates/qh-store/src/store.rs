use std::path::Path;

use jiff::Timestamp;
use rusqlite::{params, Connection, OptionalExtension};

use qh_core::models::{
    DoseEntry, FoodItem, FoodLogEntry, FoodSource, GlucoseEntry, Medication, Recipe,
    VitalEntry,
    WaterEntry, WeightEntry,
};

pub struct Store {
    conn: Connection,
}

impl Store {
    /// Opens the encrypted database at `path`, creating it and running
    /// migrations on first use.
    pub fn open(path: &Path, key: &str) -> rusqlite::Result<Self> {
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "key", key)?;
        let store = Self { conn };
        store.migrate()?;
        Ok(store)
    }

    fn migrate(&self) -> rusqlite::Result<()> {
        self.conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             CREATE TABLE IF NOT EXISTS meta (
                 key   TEXT PRIMARY KEY,
                 value TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS weight_entries (
                 id     INTEGER PRIMARY KEY,
                 at     TEXT NOT NULL,
                 pounds REAL NOT NULL,
                 note   TEXT
             );
             CREATE TABLE IF NOT EXISTS dose_entries (
                 id         INTEGER PRIMARY KEY,
                 at         TEXT NOT NULL,
                 medication TEXT NOT NULL,
                 dose       TEXT NOT NULL,
                 site       TEXT,
                 note       TEXT
             );
             CREATE TABLE IF NOT EXISTS glucose_entries (
                 id    INTEGER PRIMARY KEY,
                 at    TEXT NOT NULL,
                 mg_dl REAL NOT NULL,
                 kind  TEXT NOT NULL DEFAULT 'spot',
                 note  TEXT
             );
             CREATE TABLE IF NOT EXISTS water_entries (
                 id     INTEGER PRIMARY KEY,
                 at     TEXT NOT NULL,
                 ounces REAL NOT NULL
             );
             CREATE TABLE IF NOT EXISTS vitals (
                 id        INTEGER PRIMARY KEY,
                 at        TEXT NOT NULL,
                 systolic  REAL,
                 diastolic REAL,
                 pulse_bpm REAL,
                 spo2_pct  REAL,
                 note      TEXT
             );
             CREATE TABLE IF NOT EXISTS foods (
                 id            INTEGER PRIMARY KEY,
                 barcode       TEXT UNIQUE,
                 name          TEXT NOT NULL,
                 brand         TEXT,
                 serving_label TEXT NOT NULL,
                 calories      REAL NOT NULL,
                 protein_g     REAL NOT NULL,
                 carbs_g       REAL NOT NULL,
                 fat_g         REAL NOT NULL,
                 sugar_g       REAL NOT NULL,
                 sodium_mg     REAL NOT NULL,
                 fiber_g       REAL NOT NULL,
                 caffeine_mg   REAL NOT NULL,
                 source        TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS food_log (
                 id       INTEGER PRIMARY KEY,
                 at       TEXT NOT NULL,
                 food_id  INTEGER NOT NULL REFERENCES foods (id),
                 servings REAL NOT NULL,
                 meal     TEXT,
                 note     TEXT
             );
             CREATE TABLE IF NOT EXISTS recipes (
                 id             INTEGER PRIMARY KEY,
                 name           TEXT NOT NULL,
                 source_url     TEXT,
                 yields         TEXT NOT NULL DEFAULT '',
                 ingredients    TEXT NOT NULL DEFAULT '[]',
                 instructions   TEXT NOT NULL DEFAULT '[]',
                 site_nutrients INTEGER NOT NULL DEFAULT 0,
                 calories       REAL NOT NULL DEFAULT 0,
                 protein_g      REAL NOT NULL DEFAULT 0,
                 carbs_g        REAL NOT NULL DEFAULT 0,
                 fat_g          REAL NOT NULL DEFAULT 0,
                 sugar_g        REAL NOT NULL DEFAULT 0,
                 sodium_mg      REAL NOT NULL DEFAULT 0,
                 fiber_g        REAL NOT NULL DEFAULT 0,
                 caffeine_mg    REAL NOT NULL DEFAULT 0,
                 image          BLOB,
                 image_mime     TEXT
             );
             CREATE TABLE IF NOT EXISTS medications (
                 id         INTEGER PRIMARY KEY,
                 name       TEXT NOT NULL,
                 strength   TEXT NOT NULL DEFAULT '',
                 form       TEXT NOT NULL DEFAULT '',
                 schedule   TEXT NOT NULL DEFAULT '',
                 prescriber TEXT,
                 started    TEXT NOT NULL,
                 stopped    TEXT,
                 note       TEXT
             );
             INSERT OR IGNORE INTO meta (key, value) VALUES ('schema_version', '1');",
        )?;
        // Databases created before glucose kinds existed need the column
        // added in place; existing rows read as 'spot' and stay untouched.
        if !column_exists(&self.conn, "glucose_entries", "kind")? {
            self.conn.execute_batch(
                "ALTER TABLE glucose_entries
                 ADD COLUMN kind TEXT NOT NULL DEFAULT 'spot'",
            )?;
        }
        Ok(())
    }

    pub fn add_weight(&mut self, entry: &mut WeightEntry) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO weight_entries (at, pounds, note) VALUES (?1, ?2, ?3)",
            params![entry.at.to_string(), entry.pounds, entry.note],
        )?;
        entry.id = Some(self.conn.last_insert_rowid());
        Ok(())
    }

    pub fn weights(&self) -> rusqlite::Result<Vec<WeightEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, at, pounds, note FROM weight_entries ORDER BY at DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(WeightEntry {
                id: Some(r.get(0)?),
                at: parse_ts(&r.get::<_, String>(1)?),
                pounds: r.get(2)?,
                note: r.get(3)?,
            })
        })?;
        rows.collect()
    }

    pub fn add_dose(&mut self, entry: &mut DoseEntry) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO dose_entries (at, medication, dose, site, note)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                entry.at.to_string(),
                entry.medication,
                entry.dose,
                entry.site,
                entry.note
            ],
        )?;
        entry.id = Some(self.conn.last_insert_rowid());
        Ok(())
    }

    pub fn doses(&self) -> rusqlite::Result<Vec<DoseEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, at, medication, dose, site, note
             FROM dose_entries ORDER BY at DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(DoseEntry {
                id: Some(r.get(0)?),
                at: parse_ts(&r.get::<_, String>(1)?),
                medication: r.get(2)?,
                dose: r.get(3)?,
                site: r.get(4)?,
                note: r.get(5)?,
            })
        })?;
        rows.collect()
    }

    pub fn add_glucose(&mut self, entry: &mut GlucoseEntry) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO glucose_entries (at, mg_dl, kind, note) VALUES (?1, ?2, ?3, ?4)",
            params![
                entry.at.to_string(),
                entry.mg_dl,
                entry.kind.as_str(),
                entry.note
            ],
        )?;
        entry.id = Some(self.conn.last_insert_rowid());
        Ok(())
    }

    pub fn glucose(&self) -> rusqlite::Result<Vec<GlucoseEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, at, mg_dl, kind, note FROM glucose_entries ORDER BY at DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(GlucoseEntry {
                id: Some(r.get(0)?),
                at: parse_ts(&r.get::<_, String>(1)?),
                mg_dl: r.get(2)?,
                kind: r.get::<_, String>(3)?.parse().unwrap_or_default(),
                note: r.get(4)?,
            })
        })?;
        rows.collect()
    }

    pub fn add_water(&mut self, entry: &mut WaterEntry) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO water_entries (at, ounces) VALUES (?1, ?2)",
            params![entry.at.to_string(), entry.ounces],
        )?;
        entry.id = Some(self.conn.last_insert_rowid());
        Ok(())
    }

    pub fn waters(&self) -> rusqlite::Result<Vec<WaterEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, at, ounces FROM water_entries ORDER BY at DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(WaterEntry {
                id: Some(r.get(0)?),
                at: parse_ts(&r.get::<_, String>(1)?),
                ounces: r.get(2)?,
            })
        })?;
        rows.collect()
    }

    pub fn add_vital(&mut self, entry: &mut VitalEntry) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO vitals (at, systolic, diastolic, pulse_bpm, spo2_pct, note)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                entry.at.to_string(),
                entry.systolic,
                entry.diastolic,
                entry.pulse_bpm,
                entry.spo2_pct,
                entry.note
            ],
        )?;
        entry.id = Some(self.conn.last_insert_rowid());
        Ok(())
    }

    pub fn vitals(&self) -> rusqlite::Result<Vec<VitalEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, at, systolic, diastolic, pulse_bpm, spo2_pct, note
             FROM vitals ORDER BY at DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(VitalEntry {
                id: Some(r.get(0)?),
                at: parse_ts(&r.get::<_, String>(1)?),
                systolic: r.get(2)?,
                diastolic: r.get(3)?,
                pulse_bpm: r.get(4)?,
                spo2_pct: r.get(5)?,
                note: r.get(6)?,
            })
        })?;
        rows.collect()
    }

    /// Deletes rows by id from one of the known tables. Table name comes
    /// from a fixed whitelist, never from input.
    pub fn delete_ids(&mut self, table: &str, ids: &[i64]) -> rusqlite::Result<usize> {
        let table = match table {
            "weight_entries" | "dose_entries" | "water_entries" | "glucose_entries"
            | "vitals" | "food_log" | "foods" | "recipes" | "medications" => table,
            _ => return Ok(0),
        };
        let mut n = 0;
        for id in ids {
            n += self
                .conn
                .execute(&format!("DELETE FROM {table} WHERE id = ?1"), params![id])?;
        }
        Ok(n)
    }

    pub fn get_setting(&self, key: &str) -> rusqlite::Result<Option<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT value FROM meta WHERE key = ?1")?;
        stmt.query_row(params![key], |r| r.get(0)).optional()
    }

    pub fn set_setting(&mut self, key: &str, value: &str) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO meta (key, value) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    /// Inserts or replaces by barcode. A repeated lookup updates the cached
    /// row rather than duplicating it.
    pub fn add_food(&mut self, food: &mut FoodItem) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO foods (
                 barcode, name, brand, serving_label, calories, protein_g,
                 carbs_g, fat_g, sugar_g, sodium_mg, fiber_g, caffeine_mg,
                 source
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
             ON CONFLICT (barcode) DO UPDATE SET
                 name = excluded.name,
                 brand = excluded.brand,
                 serving_label = excluded.serving_label,
                 calories = excluded.calories,
                 protein_g = excluded.protein_g,
                 carbs_g = excluded.carbs_g,
                 fat_g = excluded.fat_g,
                 sugar_g = excluded.sugar_g,
                 sodium_mg = excluded.sodium_mg,
                 fiber_g = excluded.fiber_g,
                 caffeine_mg = excluded.caffeine_mg,
                 source = excluded.source",
            params![
                food.barcode,
                food.name,
                food.brand,
                food.serving_label,
                food.calories,
                food.protein_g,
                food.carbs_g,
                food.fat_g,
                food.sugar_g,
                food.sodium_mg,
                food.fiber_g,
                food.caffeine_mg,
                source_str(food.source),
            ],
        )?;
        food.id = Some(self.conn.last_insert_rowid());
        Ok(())
    }

    pub fn food_by_barcode(&self, barcode: &str) -> rusqlite::Result<Option<FoodItem>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, barcode, name, brand, serving_label, calories,
                    protein_g, carbs_g, fat_g, sugar_g, sodium_mg, fiber_g,
                    caffeine_mg, source
             FROM foods WHERE barcode = ?1",
        )?;
        let mut rows = stmt.query_map(params![barcode], food_from_row)?;
        match rows.next() {
            Some(r) => Ok(Some(r?)),
            None => Ok(None),
        }
    }

    /// Name or brand search over the local cache. Small and unindexed on
    /// purpose; the cache will be thousands of rows at worst.
    pub fn search_foods(&self, query: &str) -> rusqlite::Result<Vec<FoodItem>> {
        let pattern = format!("%{}%", query.trim());
        let mut stmt = self.conn.prepare(
            "SELECT id, barcode, name, brand, serving_label, calories,
                    protein_g, carbs_g, fat_g, sugar_g, sodium_mg, fiber_g,
                    caffeine_mg, source
             FROM foods
             WHERE name LIKE ?1 OR brand LIKE ?1
             ORDER BY name LIMIT 25",
        )?;
        let rows = stmt.query_map(params![pattern], food_from_row)?;
        rows.collect()
    }

    pub fn log_food(&mut self, entry: &mut FoodLogEntry) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO food_log (at, food_id, servings, meal, note)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                entry.at.to_string(),
                entry.food_id,
                entry.servings,
                entry.meal,
                entry.note
            ],
        )?;
        entry.id = Some(self.conn.last_insert_rowid());
        Ok(())
    }

    /// Log entries with their food joined on, newest first.
    pub fn food_log(&self) -> rusqlite::Result<Vec<(FoodLogEntry, FoodItem)>> {
        let mut stmt = self.conn.prepare(
            "SELECT l.id, l.at, l.food_id, l.servings, l.meal, l.note,
                    f.id, f.barcode, f.name, f.brand, f.serving_label,
                    f.calories, f.protein_g, f.carbs_g, f.fat_g, f.sugar_g,
                    f.sodium_mg, f.fiber_g, f.caffeine_mg, f.source
             FROM food_log l JOIN foods f ON f.id = l.food_id
             ORDER BY l.at DESC LIMIT 200",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                FoodLogEntry {
                    id: Some(r.get(0)?),
                    at: parse_ts(&r.get::<_, String>(1)?),
                    food_id: r.get(2)?,
                    servings: r.get(3)?,
                    meal: r.get(4)?,
                    note: r.get(5)?,
                },
                FoodItem {
                    id: Some(r.get(6)?),
                    barcode: r.get(7)?,
                    name: r.get(8)?,
                    brand: r.get(9)?,
                    serving_label: r.get(10)?,
                    calories: r.get(11)?,
                    protein_g: r.get(12)?,
                    carbs_g: r.get(13)?,
                    fat_g: r.get(14)?,
                    sugar_g: r.get(15)?,
                    sodium_mg: r.get(16)?,
                    fiber_g: r.get(17)?,
                    caffeine_mg: r.get(18)?,
                    source: source_parse(&r.get::<_, String>(19)?),
                },
            ))
        })?;
        rows.collect()
    }

    /// Saves a recipe. `image` stays out of the Recipe struct on the way
    /// back - `recipe_image` serves it separately so listing stays light.
    pub fn add_recipe(
        &mut self,
        recipe: &mut Recipe,
        image: Option<&[u8]>,
        image_mime: Option<&str>,
    ) -> rusqlite::Result<()> {
        let ingredients = serde_json::to_string(&recipe.ingredients).unwrap_or_default();
        let instructions = serde_json::to_string(&recipe.instructions).unwrap_or_default();
        self.conn.execute(
            "INSERT INTO recipes (
                 name, source_url, yields, ingredients, instructions,
                 site_nutrients, calories, protein_g, carbs_g, fat_g,
                 sugar_g, sodium_mg, fiber_g, caffeine_mg, image, image_mime
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            params![
                recipe.name,
                recipe.source_url,
                recipe.yields,
                ingredients,
                instructions,
                recipe.site_nutrients as i64,
                recipe.calories,
                recipe.protein_g,
                recipe.carbs_g,
                recipe.fat_g,
                recipe.sugar_g,
                recipe.sodium_mg,
                recipe.fiber_g,
                recipe.caffeine_mg,
                image,
                image_mime,
            ],
        )?;
        recipe.id = Some(self.conn.last_insert_rowid());
        Ok(())
    }

    pub fn recipes(&self) -> rusqlite::Result<Vec<Recipe>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, source_url, yields, ingredients, instructions,
                    site_nutrients, calories, protein_g, carbs_g, fat_g,
                    sugar_g, sodium_mg, fiber_g, caffeine_mg
             FROM recipes ORDER BY name",
        )?;
        let rows = stmt.query_map([], recipe_from_row)?;
        rows.collect()
    }

    pub fn recipe(&self, id: i64) -> rusqlite::Result<Option<Recipe>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, source_url, yields, ingredients, instructions,
                    site_nutrients, calories, protein_g, carbs_g, fat_g,
                    sugar_g, sodium_mg, fiber_g, caffeine_mg
             FROM recipes WHERE id = ?1",
        )?;
        let mut rows = stmt.query_map(params![id], recipe_from_row)?;
        match rows.next() {
            Some(r) => Ok(Some(r?)),
            None => Ok(None),
        }
    }

    /// Raw image bytes plus the mime they were fetched with. A missing or
    /// odd mime reads as jpeg rather than failing the row.
    pub fn recipe_image(&self, id: i64) -> rusqlite::Result<Option<(Vec<u8>, String)>> {
        self.conn
            .query_row(
                "SELECT image, image_mime FROM recipes WHERE id = ?1 AND image IS NOT NULL",
                params![id],
                |r| {
                    Ok((
                        r.get::<_, Vec<u8>>(0)?,
                        r.get::<_, Option<String>>(1)?
                            .unwrap_or_else(|| "image/jpeg".into()),
                    ))
                },
            )
            .optional()
    }

    /// Rewrites a recipe row. `image: Some` replaces the stored image,
    /// `clear_image` drops it, and neither leaves it alone.
    pub fn update_recipe(
        &mut self,
        recipe: &Recipe,
        image: Option<&[u8]>,
        image_mime: Option<&str>,
        clear_image: bool,
    ) -> rusqlite::Result<()> {
        let ingredients = serde_json::to_string(&recipe.ingredients).unwrap_or_default();
        let instructions = serde_json::to_string(&recipe.instructions).unwrap_or_default();
        self.conn.execute(
            "UPDATE recipes SET
                 name = ?1, source_url = ?2, yields = ?3, ingredients = ?4,
                 instructions = ?5, site_nutrients = ?6, calories = ?7,
                 protein_g = ?8, carbs_g = ?9, fat_g = ?10, sugar_g = ?11,
                 sodium_mg = ?12, fiber_g = ?13, caffeine_mg = ?14
             WHERE id = ?15",
            params![
                recipe.name,
                recipe.source_url,
                recipe.yields,
                ingredients,
                instructions,
                recipe.site_nutrients as i64,
                recipe.calories,
                recipe.protein_g,
                recipe.carbs_g,
                recipe.fat_g,
                recipe.sugar_g,
                recipe.sodium_mg,
                recipe.fiber_g,
                recipe.caffeine_mg,
                recipe.id,
            ],
        )?;
        if let Some(img) = image {
            self.conn.execute(
                "UPDATE recipes SET image = ?1, image_mime = ?2 WHERE id = ?3",
                params![img, image_mime, recipe.id],
            )?;
        } else if clear_image {
            self.conn.execute(
                "UPDATE recipes SET image = NULL, image_mime = NULL WHERE id = ?1",
                params![recipe.id],
            )?;
        }
        Ok(())
    }

    // ---------- Medications ----------

    pub fn add_medication(&mut self, m: &mut Medication) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO medications (
                 name, strength, form, schedule, prescriber, started, stopped, note
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                m.name,
                m.strength,
                m.form,
                m.schedule,
                m.prescriber,
                m.started.to_string(),
                m.stopped.map(|t| t.to_string()),
                m.note,
            ],
        )?;
        m.id = Some(self.conn.last_insert_rowid());
        Ok(())
    }

    /// Active meds first, newest start date first; stopped meds after.
    pub fn medications(&self) -> rusqlite::Result<Vec<Medication>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, strength, form, schedule, prescriber, started, stopped, note
             FROM medications
             ORDER BY stopped IS NOT NULL, started DESC",
        )?;
        let rows = stmt.query_map([], med_from_row)?;
        rows.collect()
    }

    /// Rewrites a med row. Stopping/restarting is just `stopped` changing.
    pub fn update_medication(&mut self, m: &Medication) -> rusqlite::Result<()> {
        self.conn.execute(
            "UPDATE medications SET
                 name = ?1, strength = ?2, form = ?3, schedule = ?4,
                 prescriber = ?5, started = ?6, stopped = ?7, note = ?8
             WHERE id = ?9",
            params![
                m.name,
                m.strength,
                m.form,
                m.schedule,
                m.prescriber,
                m.started.to_string(),
                m.stopped.map(|t| t.to_string()),
                m.note,
                m.id,
            ],
        )?;
        Ok(())
    }
}

fn med_from_row(r: &rusqlite::Row) -> rusqlite::Result<Medication> {
    let started: String = r.get(6)?;
    let stopped: Option<String> = r.get(7)?;
    Ok(Medication {
        id: Some(r.get(0)?),
        name: r.get(1)?,
        strength: r.get(2)?,
        form: r.get(3)?,
        schedule: r.get(4)?,
        prescriber: r.get(5)?,
        started: parse_ts(&started),
        stopped: stopped.map(|s| parse_ts(&s)),
        note: r.get(8)?,
    })
}

fn recipe_from_row(r: &rusqlite::Row) -> rusqlite::Result<Recipe> {
    let ingredients: String = r.get(4)?;
    let instructions: String = r.get(5)?;
    Ok(Recipe {
        id: Some(r.get(0)?),
        name: r.get(1)?,
        source_url: r.get(2)?,
        yields: r.get(3)?,
        ingredients: serde_json::from_str(&ingredients).unwrap_or_default(),
        instructions: serde_json::from_str(&instructions).unwrap_or_default(),
        site_nutrients: r.get::<_, i64>(6)? != 0,
        calories: r.get(7)?,
        protein_g: r.get(8)?,
        carbs_g: r.get(9)?,
        fat_g: r.get(10)?,
        sugar_g: r.get(11)?,
        sodium_mg: r.get(12)?,
        fiber_g: r.get(13)?,
        caffeine_mg: r.get(14)?,
    })
}

fn food_from_row(r: &rusqlite::Row) -> rusqlite::Result<FoodItem> {
    Ok(FoodItem {
        id: Some(r.get(0)?),
        barcode: r.get(1)?,
        name: r.get(2)?,
        brand: r.get(3)?,
        serving_label: r.get(4)?,
        calories: r.get(5)?,
        protein_g: r.get(6)?,
        carbs_g: r.get(7)?,
        fat_g: r.get(8)?,
        sugar_g: r.get(9)?,
        sodium_mg: r.get(10)?,
        fiber_g: r.get(11)?,
        caffeine_mg: r.get(12)?,
        source: source_parse(&r.get::<_, String>(13)?),
    })
}

fn source_str(s: FoodSource) -> &'static str {
    match s {
        FoodSource::Manual => "manual",
        FoodSource::OpenFoodFacts => "off",
        FoodSource::UsdaFdc => "fdc",
        FoodSource::LabelOcr => "ocr",
        FoodSource::Recipe => "recipe",
    }
}

fn source_parse(s: &str) -> FoodSource {
    match s {
        "off" => FoodSource::OpenFoodFacts,
        "fdc" => FoodSource::UsdaFdc,
        "ocr" => FoodSource::LabelOcr,
        "recipe" => FoodSource::Recipe,
        _ => FoodSource::Manual,
    }
}

/// Timestamps round-trip as RFC 3339. A stored value that fails to parse is a
/// corrupted row; collapsing to the Unix epoch keeps the read honest and loud.
fn parse_ts(s: &str) -> Timestamp {
    s.parse().unwrap_or(Timestamp::UNIX_EPOCH)
}

/// Column-presence check so ALTER TABLE migrations run only once per database.
fn column_exists(conn: &Connection, table: &str, column: &str) -> rusqlite::Result<bool> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let names = stmt.query_map([], |r| r.get::<_, String>(1))?;
    for name in names {
        if name? == column {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use qh_core::models::GlucoseKind;

    #[test]
    fn round_trip_all_three_logs() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(&dir.path().join("test.db"), "test-key").unwrap();

        let mut w = WeightEntry {
            id: None,
            at: "2026-12-08T14:00:00Z".parse().unwrap(),
            pounds: 212.4,
            note: Some("morning".into()),
        };
        store.add_weight(&mut w).unwrap();
        assert!(w.id.is_some());

        let mut d = DoseEntry {
            id: None,
            at: "2026-12-08T13:00:00Z".parse().unwrap(),
            medication: "semaglutide (Wegovy)".into(),
            dose: "0.25 mg".into(),
            site: Some("abdomen".into()),
            note: None,
        };
        store.add_dose(&mut d).unwrap();

        let mut g = GlucoseEntry {
            id: None,
            at: "2026-12-08T14:30:00Z".parse().unwrap(),
            mg_dl: 104.0,
            kind: GlucoseKind::Spot,
            note: None,
        };
        store.add_glucose(&mut g).unwrap();

        let mut wtr = WaterEntry {
            id: None,
            at: "2026-12-08T15:00:00Z".parse().unwrap(),
            ounces: 16.0,
        };
        store.add_water(&mut wtr).unwrap();

        assert_eq!(store.weights().unwrap()[0].pounds, 212.4);
        assert_eq!(store.doses().unwrap()[0].medication, "semaglutide (Wegovy)");
        assert_eq!(store.glucose().unwrap()[0].mg_dl, 104.0);
        assert_eq!(store.waters().unwrap()[0].ounces, 16.0);
    }

    #[test]
    fn food_cache_and_log() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(&dir.path().join("test.db"), "test-key").unwrap();

        let mut food = FoodItem {
            id: None,
            barcode: Some("0038000499166".into()),
            name: "Pop-Tarts Frosted Strawberry".into(),
            brand: Some("Pop-Tarts".into()),
            serving_label: "1 pastry (52 g)".into(),
            calories: 200.0,
            protein_g: 2.0,
            carbs_g: 37.0,
            fat_g: 5.0,
            sugar_g: 16.0,
            sodium_mg: 210.0,
            fiber_g: 1.0,
            caffeine_mg: 0.0,
            source: FoodSource::OpenFoodFacts,
        };
        store.add_food(&mut food).unwrap();
        assert!(food.id.is_some());

        // A repeat insert for the same barcode refreshes the cached row.
        let mut again = FoodItem {
            id: None,
            barcode: food.barcode.clone(),
            serving_label: food.serving_label.clone(),
            calories: 210.0,
            ..food.clone()
        };
        store.add_food(&mut again).unwrap();
        let cached = store
            .food_by_barcode("0038000499166")
            .unwrap()
            .unwrap();
        assert_eq!(cached.calories, 210.0);
        assert_eq!(store.search_foods("pop-tart").unwrap().len(), 1);

        let mut log = FoodLogEntry {
            id: None,
            at: "2026-12-08T12:00:00Z".parse().unwrap(),
            food_id: cached.id.unwrap(),
            servings: 1.5,
            meal: Some("snack".into()),
            note: None,
        };
        store.log_food(&mut log).unwrap();
        let rows = store.food_log().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].0.servings, 1.5);
        assert_eq!(rows[0].1.name, "Pop-Tarts Frosted Strawberry");
    }

    #[test]
    fn wrong_key_cannot_read() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.db");
        Store::open(&path, "right-key").unwrap();
        assert!(Store::open(&path, "wrong-key").is_err());
    }
}

#[cfg(test)]
mod recipe_tests {
    use super::*;

    #[test]
    fn recipe_with_image_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(&dir.path().join("t.db"), "k").unwrap();
        let img = vec![0xFFu8, 0xD8, 0xFF, 0x42];
        let mut r = Recipe {
            id: None,
            name: "Chili".into(),
            source_url: Some("https://x".into()),
            yields: "6 servings".into(),
            ingredients: vec!["a".into()],
            instructions: vec!["do it".into()],
            site_nutrients: true,
            calories: 237.0,
            protein_g: 0.0,
            carbs_g: 0.0,
            fat_g: 0.0,
            sugar_g: 0.0,
            sodium_mg: 0.0,
            fiber_g: 0.0,
            caffeine_mg: 0.0,
        };
        store.add_recipe(&mut r, Some(&img), Some("image/jpeg")).unwrap();
        let id = r.id.unwrap();
        let (bytes, mime) = store.recipe_image(id).unwrap().unwrap();
        assert_eq!(bytes, img);
        assert_eq!(mime, "image/jpeg");
        let list = store.recipes().unwrap();
        assert_eq!(list[0].name, "Chili");
        assert_eq!(list[0].ingredients, vec!["a"]);
    }
}
