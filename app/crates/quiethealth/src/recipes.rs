//! Recipe imports from recipe pages. Most recipe sites embed a schema.org
//! Recipe object as JSON-LD for search engines; we pull that structured
//! block rather than guessing at the page HTML. The fetch only ever runs
//! because a user pasted a link and pressed the button.

use qh_core::models::Recipe;
use serde_json::Value;

/// A parsed recipe draft plus the fetched image, ready to review and save.
pub struct Draft {
    pub recipe: Recipe,
    pub image: Option<(Vec<u8>, String)>,
}

/// Fetches the page, finds its Recipe JSON-LD, and fetches the main image.
/// `Err` means the network or the page let us down; a page with no Recipe
/// block is its own error so the UI can say so plainly.
pub fn fetch(url: &str) -> Result<Draft, String> {
    let url = url.trim();
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err("That does not look like a web address".into());
    }
    let mut resp = ureq::get(url)
        .config()
        .timeout_global(Some(std::time::Duration::from_secs(20)))
        .build()
        .header(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
        )
        .header("Accept", "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8")
        .header("Accept-Language", "en-US,en;q=0.9")
        .call()
        .map_err(|e| format!("The site refused the request ({e}). Open the page in your browser, view source, and paste it below instead."))?;
    let body = resp
        .body_mut()
        .with_config()
        .limit(8 * 1024 * 1024)
        .read_to_string()
        .map_err(|e| format!("Could not read the page: {e}"))?;
    parse(&body, Some(url))
}

/// Parses a page's HTML for Recipe JSON-LD and fetches the image. Used for
/// pasted page source, the path that works on sites which block fetches.
pub fn parse(html: &str, source_url: Option<&str>) -> Result<Draft, String> {
    let blocks = ld_json_blocks(html);
    let recipe_json = blocks
        .iter()
        .find_map(|b| find_type(b, "Recipe").cloned())
        .ok_or_else(|| "No recipe data found in that source. Look for recipe structured data or enter it by hand.".to_string())?;
    let mut recipe = parse_recipe(&recipe_json, source_url.unwrap_or(""));
    // Some sites publish directions as a separate HowTo node instead of
    // recipeInstructions on the Recipe.
    if recipe.instructions.is_empty() {
        recipe.instructions = blocks.iter().find_map(howto_steps).unwrap_or_default();
    }
    let image = image_url(&recipe_json).and_then(|u| fetch_image(&u, source_url));
    recipe.source_url = source_url.map(|s| s.to_string());
    Ok(Draft { recipe, image })
}

/// Pulls every parseable application/ld+json block out of the HTML.
fn ld_json_blocks(html: &str) -> Vec<Value> {
    let lower = html.to_lowercase();
    let tag = "<script type=\"application/ld+json\"";
    let mut out = vec![];
    let mut at = 0usize;
    while let Some(off) = lower[at..].find(tag) {
        let open_end = match lower[at + off..].find('>') {
            Some(e) => at + off + e + 1,
            None => break,
        };
        let close = match lower[open_end..].find("</script") {
            Some(c) => open_end + c,
            None => break,
        };
        if let Ok(v) = serde_json::from_str::<Value>(html[open_end..close].trim()) {
            out.push(v);
        }
        at = close;
    }
    out
}

/// JSON-LD nodes show up as an object, an array, or an object with @graph.
/// The @type field can be a string or an array of strings.
fn find_type<'a>(v: &'a Value, ty: &str) -> Option<&'a Value> {
    match v {
        Value::Object(map) => {
            let hit = match map.get("@type") {
                Some(Value::String(s)) => s == ty,
                Some(Value::Array(ts)) => ts.iter().any(|t| t.as_str() == Some(ty)),
                _ => false,
            };
            if hit {
                return Some(v);
            }
            map.get("@graph").and_then(|g| find_type(g, ty))
        }
        Value::Array(items) => items.iter().find_map(|i| find_type(i, ty)),
        _ => None,
    }
}

/// Directions live on a HowTo node's step/steps/itemListElement when the
/// Recipe itself publishes none.
fn howto_steps(v: &Value) -> Option<Vec<String>> {
    let howto = find_type(v, "HowTo")?;
    let mut out = vec![];
    for key in ["step", "steps", "itemListElement"] {
        if let Some(s) = howto.get(key) {
            step_texts(s, &mut out);
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

fn parse_recipe(v: &Value, _url: &str) -> Recipe {
    let name = str_at(v, "name").unwrap_or_else(|| "Untitled recipe".into());
    let yields = match v.get("recipeYield") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => format!("Serves {n}"),
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|x| x.as_str().map(String::from).or_else(|| x.as_f64().map(|n| n.to_string())))
            .next()
            .unwrap_or_default(),
        _ => String::new(),
    };
    let ingredients: Vec<String> = match v.get("recipeIngredient") {
        Some(Value::Array(a)) => a.iter().filter_map(|x| x.as_str().map(clean)).collect(),
        Some(Value::String(s)) => vec![clean(s)],
        _ => vec![],
    };
    let nutrition = v.get("nutrition");
    Recipe {
        id: None,
        name: clean(&name),
        source_url: None,
        yields: yields.trim().to_string(),
        ingredients,
        instructions: instructions_of(v),
        site_nutrients: nutrition.is_some(),
        calories: nutrient(nutrition, &["calories"]),
        protein_g: nutrient(nutrition, &["proteinContent"]),
        carbs_g: nutrient(nutrition, &["carbohydrateContent"]),
        fat_g: nutrient(nutrition, &["fatContent"]),
        sugar_g: nutrient(nutrition, &["sugarContent"]),
        sodium_mg: nutrient(nutrition, &["sodiumContent"]),
        fiber_g: nutrient(nutrition, &["fiberContent"]),
        caffeine_mg: 0.0,
    }
}

/// recipeInstructions is the messiest field in the wild: a bare string, an
/// array of strings, HowToStep objects, or HowToSections with nested steps.
/// It all flattens to lines.
fn instructions_of(v: &Value) -> Vec<String> {
    let mut out = vec![];
    if let Some(v) = v.get("recipeInstructions") {
        step_texts(v, &mut out);
    }
    out
}

fn step_texts(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(s) => {
            for line in s.lines() {
                let l = clean(line);
                if !l.is_empty() {
                    out.push(l);
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|i| step_texts(i, out)),
        Value::Object(map) => {
            if let Some(list) = map
                .get("itemListElement")
                .or_else(|| map.get("steps"))
                .or_else(|| map.get("step"))
            {
                step_texts(list, out);
            } else if let Some(t) = map.get("text").and_then(|t| t.as_str()) {
                step_texts(&Value::String(t.to_string()), out);
            } else if let Some(n) = map.get("name").and_then(|n| n.as_str()) {
                let n = clean(n);
                if !n.is_empty() {
                    out.push(n);
                }
            }
        }
        _ => {}
    }
}

/// The image field is a URL string, an array of URLs, or an ImageObject
/// with a url inside.
fn image_url(v: &Value) -> Option<String> {
    match v.get("image") {
        Some(Value::String(s)) => Some(s.clone()),
        Some(Value::Array(a)) => a
            .first()
            .and_then(|x| x.as_str().map(String::from).or_else(|| image_url(&x.clone()))),
        Some(Value::Object(_)) => str_at(v.get("image")?, "url"),
        _ => None,
    }
    .map(|s| s.trim().to_string())
    .filter(|s| s.starts_with("http"))
}

/// Downloads the image bytes, capped at 8 MB. Failures mean no image, not
/// a failed import. Sends browser headers: protected sites that let the
/// user view the page still refuse a bot-looking image request.
fn fetch_image(url: &str, referer: Option<&str>) -> Option<(Vec<u8>, String)> {
    let mut req = ureq::get(url)
        .config()
        .timeout_global(Some(std::time::Duration::from_secs(20)))
        .build()
        .header(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
        )
        .header("Accept", "image/avif,image/webp,image/*,*/*;q=0.8");
    if let Some(r) = referer {
        if !r.is_empty() {
            req = req.header("Referer", r);
        }
    }
    let mut resp = req.call().ok()?;
    let mime = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("image/jpeg")
        .split(';')
        .next()
        .unwrap_or("image/jpeg")
        .trim()
        .to_string();
    let bytes = resp
        .body_mut()
        .with_config()
        .limit(8 * 1024 * 1024)
        .read_to_vec()
        .ok()?;
    if bytes.is_empty() {
        None
    } else {
        Some((bytes, mime))
    }
}

/// Nutrition values come as numbers or strings like "544 calories" and
/// "23 g". Take the first number in whatever arrives.
fn nutrient(nutrition: Option<&Value>, keys: &[&str]) -> f64 {
    let Some(n) = nutrition else { return 0.0 };
    for k in keys {
        match n.get(*k) {
            Some(Value::Number(num)) => return num.as_f64().unwrap_or(0.0),
            Some(Value::String(s)) => {
                if let Some(v) = first_number(s) {
                    return v;
                }
            }
            _ => {}
        }
    }
    0.0
}

fn first_number(s: &str) -> Option<f64> {
    let mut token = String::new();
    for c in s.chars() {
        if c.is_ascii_digit() || c == '.' {
            token.push(c);
        } else if !token.is_empty() {
            break;
        }
    }
    token.parse().ok()
}

fn str_at(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(|x| x.as_str()).map(|s| s.to_string())
}

fn clean(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
