//! Open Food Facts barcode lookups. They only ever run because a user pressed
//! the lookup button after consent.

use qh_core::models::{FoodItem, FoodSource};

const API: &str = "https://world.openfoodfacts.org/api/v2/product";

/// Fetches one product by barcode. `Ok(None)` means OFF knows nothing about
/// it; `Err` means the network itself failed.
pub fn fetch_barcode(barcode: &str) -> Result<Option<FoodItem>, String> {
    let url = format!("{API}/{barcode}.json?fields=status,product_name,brands,serving_size,serving_quantity,nutriments");
    let mut resp = match ureq::get(&url)
        .config()
        .timeout_global(Some(std::time::Duration::from_secs(20)))
        .build()
        .call()
    {
        Ok(r) => r,
        // OFF answers a genuine 404 for barcodes it has never heard of.
        Err(ureq::Error::StatusCode(404)) => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let body: serde_json::Value = resp
        .body_mut()
        .read_json()
        .map_err(|e| e.to_string())?;
    Ok(parse_product(&body, barcode))
}

/// OFF responses vary wildly: nutriments may be numbers or strings, and the
/// per-serving values are missing as often as present. Prefer _serving, fall
/// back to _100g and label the serving honestly.
pub fn parse_product(v: &serde_json::Value, barcode: &str) -> Option<FoodItem> {
    if v.get("status")?.as_u64() != Some(1) {
        return None;
    }
    let p = v.get("product")?;
    let n = p.get("nutriments")?;

    let name = p
        .get("product_name")
        .and_then(|x| x.as_str())
        .filter(|s| !s.trim().is_empty())?
        .trim()
        .to_string();
    let brand = p
        .get("brands")
        .and_then(|x| x.as_str())
        .and_then(|s| s.split(',').next())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    // Per-serving numbers first; _100g when the serving fields are absent.
    let num = |base: &str| -> Option<f64> {
        num_at(n, &format!("{base}_serving")).or_else(|| num_at(n, &format!("{base}_100g")))
    };
    let per_serving = num_at(n, "energy-kcal_serving").is_some();

    let serving_label = if per_serving {
        // OFF's serving_size already reads like a label ("1 serving (33 g)",
        // "1 pastry (52 g)") - use it verbatim.
        p.get("serving_size")
            .and_then(|x| x.as_str())
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "1 serving".into())
    } else {
        "100 g".into()
    };

    // OFF stores sodium and salt in grams; the app stores mg. Salt converts
    // to sodium at roughly 0.4, which is close enough for a diary.
    let sodium_mg = num("sodium")
        .map(|g| g * 1000.0)
        .or_else(|| num("salt").map(|g| g * 400.0))
        .unwrap_or(0.0);

    Some(FoodItem {
        id: None,
        barcode: Some(barcode.to_string()),
        name,
        brand,
        serving_label,
        calories: num("energy-kcal").unwrap_or(0.0),
        protein_g: num("proteins").unwrap_or(0.0),
        carbs_g: num("carbohydrates").unwrap_or(0.0),
        fat_g: num("fat").unwrap_or(0.0),
        sugar_g: num("sugars").unwrap_or(0.0),
        sodium_mg,
        fiber_g: num("fiber").unwrap_or(0.0),
        caffeine_mg: num("caffeine").map(|g| g * 1000.0).unwrap_or(0.0),
        source: FoodSource::OpenFoodFacts,
    })
}

/// OFF values arrive as numbers, strings, or occasionally nothing.
fn num_at(n: &serde_json::Value, key: &str) -> Option<f64> {
    match n.get(key)? {
        serde_json::Value::Number(v) => v.as_f64(),
        serde_json::Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_normal_product() {
        let body = serde_json::json!({
            "status": 1,
            "product": {
                "product_name": "Frosted Strawberry Pop-Tarts",
                "brands": "Pop-Tarts, Kellogg's",
                "serving_size": "1 pastry (52 g)",
                "nutriments": {
                    "energy-kcal_serving": 200.0,
                    "proteins_serving": 2.0,
                    "carbohydrates_serving": 37.0,
                    "fat_serving": 5.0,
                    "sugars_serving": 16.0,
                    "sodium_serving": 0.21,
                    "fiber_serving": 1.0
                }
            }
        });
        let food = parse_product(&body, "0038000499166").unwrap();
        assert_eq!(food.name, "Frosted Strawberry Pop-Tarts");
        assert_eq!(food.brand.as_deref(), Some("Pop-Tarts"));
        assert_eq!(food.calories, 200.0);
        assert_eq!(food.sodium_mg, 210.0);
        assert_eq!(food.serving_label, "1 pastry (52 g)");
    }

    #[test]
    fn falls_back_to_100g() {
        let body = serde_json::json!({
            "status": 1,
            "product": {
                "product_name": "Plain Thing",
                "nutriments": { "energy-kcal_100g": 350.0, "proteins_100g": "10" }
            }
        });
        let food = parse_product(&body, "123").unwrap();
        assert_eq!(food.calories, 350.0);
        assert_eq!(food.protein_g, 10.0);
        assert_eq!(food.serving_label, "100 g");
    }

    #[test]
    fn missing_product_is_none() {
        let body = serde_json::json!({ "status": 0 });
        assert!(parse_product(&body, "999").is_none());
    }
}
