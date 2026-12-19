//! USDA FoodData Central lookups. Runs only when OFF misses AND a key is
//! configured - it is a fallback, not a first stop.

use qh_core::models::{FoodItem, FoodSource};

const API: &str = "https://api.nal.usda.gov/fdc/v1/foods/search";

/// Looks up a branded product by barcode (gtinUpc). `Ok(None)` when FDC has
/// nothing for it either.
pub fn fetch_barcode(barcode: &str, api_key: &str) -> Result<Option<FoodItem>, String> {
    let url = format!(
        "{API}?query={barcode}&dataType=Branded&pageSize=10&api_key={api_key}"
    );
    let mut resp = match ureq::get(&url)
        .config()
        .timeout_global(Some(std::time::Duration::from_secs(20)))
        .build()
        .call()
    {
        Ok(r) => r,
        Err(ureq::Error::StatusCode(403)) => {
            return Err("FDC API key rejected".into());
        }
        Err(ureq::Error::StatusCode(429)) => {
            return Err("FDC rate limit hit; try again in a bit".into());
        }
        Err(e) => return Err(e.to_string()),
    };
    let body: serde_json::Value = resp
        .body_mut()
        .read_json()
        .map_err(|e| e.to_string())?;

    let foods = match body.get("foods").and_then(|f| f.as_array()) {
        Some(f) if !f.is_empty() => f,
        _ => return Ok(None),
    };

    // Exact gtinUpc match first; otherwise take the top result.
    let pick = foods
        .iter()
        .find(|f| {
            f.get("gtinUpc")
                .and_then(|g| g.as_str())
                .map(|g| g.trim_start_matches('0') == barcode.trim_start_matches('0'))
                .unwrap_or(false)
        })
        .or_else(|| foods.first())
        .unwrap();

    Ok(parse_food(pick, barcode))
}

/// FDC branded foods carry labelNutrients (per labeled serving) - prefer
/// those; foodNutrients is per-100g and gets labeled accordingly.
fn parse_food(f: &serde_json::Value, barcode: &str) -> Option<FoodItem> {
    let name = f
        .get("description")
        .and_then(|x| x.as_str())
        .filter(|s| !s.trim().is_empty())?
        .trim()
        .to_string();
    let brand = f
        .get("brandOwner")
        .or_else(|| f.get("brandName"))
        .and_then(|x| x.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    if let Some(ln) = f.get("labelNutrients") {
        let val = |k: &str| {
            ln.get(k)
                .and_then(|n| n.get("value"))
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0)
        };
        let serving_label = f
            .get("householdServingFullText")
            .and_then(|x| x.as_str())
            .map(|s| format!("1 serving ({})", s.trim()))
            .or_else(|| {
                let size = f.get("servingSize").and_then(|v| v.as_f64());
                let unit = f.get("servingSizeUnit").and_then(|u| u.as_str());
                match (size, unit) {
                    (Some(s), Some(u)) => Some(format!("1 serving ({s} {u})")),
                    _ => Some("1 serving".into()),
                }
            })
            .unwrap_or_else(|| "1 serving".into());
        return Some(FoodItem {
            id: None,
            barcode: Some(barcode.to_string()),
            name,
            brand,
            serving_label,
            calories: val("calories"),
            protein_g: val("protein"),
            carbs_g: val("carbohydrates"),
            fat_g: val("fat"),
            sugar_g: val("sugars"),
            sodium_mg: val("sodium"),
            fiber_g: val("fiber"),
            caffeine_mg: 0.0,
            source: FoodSource::UsdaFdc,
        });
    }

    // Per-100g nutrient table fallback.
    let nuts = f.get("foodNutrients")?.as_array()?;
    let nut = |id: u64| -> f64 {
        nuts.iter()
            .find(|n| n.get("nutrientId").and_then(|x| x.as_u64()) == Some(id))
            .and_then(|n| n.get("value").and_then(|v| v.as_f64()))
            .unwrap_or(0.0)
    };
    Some(FoodItem {
        id: None,
        barcode: Some(barcode.to_string()),
        name,
        brand,
        serving_label: "100 g".into(),
        calories: nut(1008),
        protein_g: nut(1003),
        carbs_g: nut(1005),
        fat_g: nut(1004),
        sugar_g: nut(2000),
        sodium_mg: nut(1093),
        fiber_g: nut(1079),
        caffeine_mg: nut(1057),
        source: FoodSource::UsdaFdc,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_label_nutrients() {
        let food = serde_json::json!({
            "description": "GREEK YOGURT, PLAIN",
            "brandOwner": "Chobani, Inc.",
            "servingSize": 170.0,
            "servingSizeUnit": "g",
            "labelNutrients": {
                "calories": { "value": 100.0 },
                "protein": { "value": 17.0 },
                "carbohydrates": { "value": 6.0 },
                "fat": { "value": 0.7 },
                "sugars": { "value": 5.0 },
                "sodium": { "value": 60.0 },
                "fiber": { "value": 0.0 }
            }
        });
        let item = parse_food(&food, "0894700473161").unwrap();
        assert_eq!(item.calories, 100.0);
        assert_eq!(item.protein_g, 17.0);
        assert_eq!(item.sodium_mg, 60.0);
        assert_eq!(item.serving_label, "1 serving (170 g)");
    }

    #[test]
    fn falls_back_to_food_nutrients() {
        let food = serde_json::json!({
            "description": "OATS",
            "foodNutrients": [
                { "nutrientId": 1008, "value": 379.0 },
                { "nutrientId": 1003, "value": 13.2 }
            ]
        });
        let item = parse_food(&food, "123").unwrap();
        assert_eq!(item.calories, 379.0);
        assert_eq!(item.serving_label, "100 g");
    }
}
