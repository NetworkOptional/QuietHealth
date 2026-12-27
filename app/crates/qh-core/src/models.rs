//! The things QuietHealth tracks. Plain data, no behavior beyond serde.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// A body weight entry, stored internally in pounds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeightEntry {
    pub id: Option<i64>,
    pub at: Timestamp,
    pub pounds: f64,
    pub note: Option<String>,
}

/// A GLP-1 (or related injectable) dose. `medication` is free text on purpose:
/// the UI offers the known brands but the list changes faster than the schema
/// should have to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DoseEntry {
    pub id: Option<i64>,
    pub at: Timestamp,
    pub medication: String,
    pub dose: String,
    pub site: Option<String>,
    pub note: Option<String>,
}

/// A medication the user takes or took - the list a doctor would ask for.
/// `started`/`stopped` are dates parked at noon like other date-only
/// entries; `stopped` of None means it is still being taken.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Medication {
    pub id: Option<i64>,
    pub name: String,
    /// Free text: "500 mg", "81 mg chewable", "10 mg/mL pen".
    pub strength: String,
    /// "tablet", "injection" - free text, display only.
    pub form: String,
    /// Free text: "once daily", "with dinner", "as needed".
    pub schedule: String,
    pub prescriber: Option<String>,
    pub started: Timestamp,
    pub stopped: Option<Timestamp>,
    pub note: Option<String>,
}

/// A blood glucose reading, stored in mg/dL. Manual entry for now; a CGM CSV
/// import writes the same rows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GlucoseEntry {
    pub id: Option<i64>,
    pub at: Timestamp,
    pub mg_dl: f64,
    /// Spot readings carry a clock time; daily averages carry only a date and
    /// are parked at noon so they still sort into the day they describe.
    #[serde(default)]
    pub kind: GlucoseKind,
    pub note: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum GlucoseKind {
    /// A reading tied to a clock time: fasting, post-meal, spot check.
    #[default]
    Spot,
    /// One number that describes a whole day, like a CGM daily average.
    DailyAverage,
}

impl GlucoseKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            GlucoseKind::Spot => "spot",
            GlucoseKind::DailyAverage => "daily_avg",
        }
    }
}

/// Unknown values degrade to Spot, never to an error.
impl std::str::FromStr for GlucoseKind {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "daily_avg" => GlucoseKind::DailyAverage,
            _ => GlucoseKind::Spot,
        })
    }
}

/// A food in the local database - from a barcode lookup, label OCR, or typed
/// in by hand. `barcode` is the join key to the lookup cache.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FoodItem {
    pub id: Option<i64>,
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
    /// Fiber and water matter more than most macros on a GLP-1; they are
    /// tracked from day one, not patched in later.
    pub fiber_g: f64,
    /// Milligrams, not grams. Plenty of users are cutting back; it gets its own
    /// daily total on the dashboard.
    pub caffeine_mg: f64,
    pub source: FoodSource,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FoodSource {
    Manual,
    OpenFoodFacts,
    UsdaFdc,
    LabelOcr,
    Recipe,
}

/// A saved recipe. Imported from a page's schema.org JSON-LD or typed by
/// hand; ingredients and instructions are plain lines. The nutrient fields
/// are per serving and are estimates unless the user set them - the site
/// numbers are a starting point, not gospel.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Recipe {
    pub id: Option<i64>,
    pub name: String,
    pub source_url: Option<String>,
    /// What the site claims it makes ("Serves 6"); display only.
    pub yields: String,
    pub ingredients: Vec<String>,
    pub instructions: Vec<String>,
    /// True when the nutrients came out of the site's JSON-LD rather than
    /// being confirmed by the user or computed from ingredients.
    pub site_nutrients: bool,
    pub calories: f64,
    pub protein_g: f64,
    pub carbs_g: f64,
    pub fat_g: f64,
    pub sugar_g: f64,
    pub sodium_mg: f64,
    pub fiber_g: f64,
    pub caffeine_mg: f64,
}

/// One logged serving of a food.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FoodLogEntry {
    pub id: Option<i64>,
    pub at: Timestamp,
    pub food_id: i64,
    pub servings: f64,
    /// "breakfast" / "lunch" / "dinner" / "snack", free text again.
    pub meal: Option<String>,
    pub note: Option<String>,
}

/// A glass of water, stored in ounces. US-first app; the display can metric it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WaterEntry {
    pub id: Option<i64>,
    pub at: Timestamp,
    pub ounces: f64,
}

/// A spot-check of vitals. All four fields are optional because people take
/// these in whatever combination their cuff gives them: blood pressure in
/// mmHg, pulse in bpm, SpO2 in percent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VitalEntry {
    pub id: Option<i64>,
    pub at: Timestamp,
    pub systolic: Option<f64>,
    pub diastolic: Option<f64>,
    pub pulse_bpm: Option<f64>,
    pub spo2_pct: Option<f64>,
    pub note: Option<String>,
}

/// The GLP-1 and adjacent injectables on the market as of late 2026, offered
/// in the UI as suggestions - the field itself stays free text because the
/// market moves faster than this list will.
pub const GLP1_MEDICATIONS: &[&str] = &[
    "Semaglutide (Ozempic)",
    "Semaglutide (Wegovy)",
    "Semaglutide (Rybelsus)",
    "Tirzepatide (Mounjaro)",
    "Tirzepatide (Zepbound)",
    "Liraglutide (Saxenda)",
    "Liraglutide (Victoza)",
    "Dulaglutide (Trulicity)",
];

/// Standard titration steps per compound, keyed by the family name that
/// appears inside GLP1_MEDICATIONS. "Custom" is always an option in the UI;
/// this list only covers the labeled schedules.
pub static GLP1_DOSE_STEPS: &[(&str, &[&str])] = &[
    ("Semaglutide", &["0.25 mg", "0.5 mg", "1 mg", "1.7 mg", "2.4 mg"]),
    ("Tirzepatide", &["2.5 mg", "5 mg", "7.5 mg", "10 mg", "12.5 mg", "15 mg"]),
    ("Liraglutide", &["0.6 mg", "1.2 mg", "1.8 mg", "2.4 mg", "3 mg"]),
    ("Dulaglutide", &["0.75 mg", "1.5 mg", "3 mg", "4.5 mg"]),
];

/// Dose options for a medication name; empty for anything off-list.
pub fn dose_steps_for(medication: &str) -> &'static [&'static str] {
    GLP1_DOSE_STEPS
        .iter()
        .find(|(fam, _)| medication.contains(fam))
        .map(|(_, steps)| *steps)
        .unwrap_or(&[])
}

/// Display units. Storage stays imperial (lb / fl oz); metric is a
/// display-and-input conversion, never a second storage format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Units {
    Imperial,
    Metric,
}

impl Units {
    pub fn from_setting(s: &str) -> Units {
        if s == "metric" { Units::Metric } else { Units::Imperial }
    }
    pub fn weight_label(self) -> &'static str {
        match self { Units::Imperial => "lb", Units::Metric => "kg" }
    }
    pub fn water_label(self) -> &'static str {
        match self { Units::Imperial => "oz", Units::Metric => "ml" }
    }
    /// Stored pounds -> display number.
    pub fn weight_to_display(self, lb: f64) -> f64 {
        match self { Units::Imperial => lb, Units::Metric => lb * 0.45359237 }
    }
    /// Typed-in number -> stored pounds.
    pub fn weight_from_display(self, v: f64) -> f64 {
        match self { Units::Imperial => v, Units::Metric => v / 0.45359237 }
    }
    /// Stored ounces -> display number.
    pub fn water_to_display(self, oz: f64) -> f64 {
        match self { Units::Imperial => oz, Units::Metric => oz * 29.5735 }
    }
    /// Typed-in number -> stored ounces.
    pub fn water_from_display(self, v: f64) -> f64 {
        match self { Units::Imperial => v, Units::Metric => v / 29.5735 }
    }
}

/// Who the data is about. Used only to compute reference targets locally;
/// the profile itself stays in the encrypted database like everything else.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UserProfile {
    pub age_years: u32,
    pub sex: Sex,
    /// Stored in inches; the units setting governs display.
    pub height_in: f64,
    pub activity: ActivityLevel,
    /// Weight the user wants to reach, in pounds. 0 = no goal set.
    #[serde(default)]
    pub goal_weight_lb: f64,
    /// Planned loss rate in lb/week (0.5-2.0). 0 = maintain weight.
    #[serde(default)]
    pub loss_rate_lb_week: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sex {
    Male,
    Female,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ActivityLevel {
    Sedentary,
    Light,
    Moderate,
    Active,
}

impl ActivityLevel {
    /// The usual PAL multipliers paired with Mifflin-St Jeor.
    fn factor(self) -> f64 {
        match self {
            Self::Sedentary => 1.2,
            Self::Light => 1.375,
            Self::Moderate => 1.55,
            Self::Active => 1.725,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Sedentary => "Mostly sitting",
            Self::Light => "Lightly active",
            Self::Moderate => "Moderately active",
            Self::Active => "Very active",
        }
    }
}

/// Reference daily values derived from published guidance, not the app's
/// opinion. Everything here is an estimate meant for comparison.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DailyTargets {
    /// Maintenance estimate minus the chosen loss rate, floored at the
    /// commonly cited minimums (1500 male / 1200 female).
    pub calories_kcal: f64,
    /// Maintenance calories before the deficit - needed to show the gap.
    pub maintenance_kcal: f64,
    /// True when the deficit ran into the safety floor.
    pub floored: bool,
    /// IOM RDA: 0.8 g per kg of body weight.
    pub protein_g: f64,
    /// IOM adequate intake, age and sex adjusted.
    pub fiber_g: f64,
    /// IOM adequate intake for total water (includes food moisture).
    pub water_oz: f64,
    /// Chronic disease risk reduction intake - a ceiling, not a goal.
    pub sodium_mg: f64,
    /// FDA reference for healthy adults - a ceiling.
    pub caffeine_mg: f64,
    /// DGA 2020-2025: added sugars under 10% of calories - a ceiling.
    pub added_sugar_g: f64,
}

pub fn daily_targets(p: &UserProfile, weight_lb: f64) -> DailyTargets {
    let kg = weight_lb * 0.45359237;
    let cm = p.height_in * 2.54;
    let bmr = 10.0 * kg + 6.25 * cm - 5.0 * f64::from(p.age_years)
        + match p.sex {
            Sex::Male => 5.0,
            Sex::Female => -161.0,
        };
    let maintenance_kcal = bmr * p.activity.factor();
    // 1 lb of fat is roughly 3500 kcal, so 1 lb/week costs 500 kcal/day.
    let floor: f64 = match p.sex {
        Sex::Male => 1500.0,
        Sex::Female => 1200.0,
    };
    let deficit = p.loss_rate_lb_week.clamp(0.0, 2.0) * 500.0;
    let calories_kcal = (maintenance_kcal - deficit).max(floor.min(maintenance_kcal));
    let floored = maintenance_kcal - deficit < floor && floor < maintenance_kcal;
    let (fiber_g, water_oz) = match p.sex {
        Sex::Male => (
            if p.age_years < 50 { 38.0 } else { 30.0 },
            125.0,
        ),
        Sex::Female => (
            if p.age_years < 50 { 25.0 } else { 21.0 },
            91.0,
        ),
    };
    DailyTargets {
        calories_kcal,
        maintenance_kcal,
        floored,
        protein_g: 0.8 * kg,
        fiber_g,
        water_oz,
        sodium_mg: 2300.0,
        caffeine_mg: 400.0,
        added_sugar_g: calories_kcal * 0.10 / 4.0,
    }
}

/// The usual SQ injection sites, written the way people actually log them.
/// Custom entry stays available for anything else.
pub const INJECTION_SITES: &[&str] = &[
    "Abdomen - left",
    "Abdomen - right",
    "Thigh - left",
    "Thigh - right",
    "Upper arm - left",
    "Upper arm - right",
];
