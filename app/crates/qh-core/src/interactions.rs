//! A short, fixed list of medication pairs worth raising with a doctor or
//! pharmacist. This is not an interaction checker: it only matches the
//! pairs below, on drug classes, by name keywords. A clean result means
//! none of these pairs matched - it never means "safe".

/// Keyword groups that place a med name into a class. Matching is
/// case-insensitive substring on the whole name field, so "aspirin 81 mg
/// chewable" still lands.
const CLASSES: &[(&str, &[&str])] = &[
    (
        "nsaid",
        &[
            "ibuprofen", "advil", "motrin", "naproxen", "aleve", "diclofenac",
            "celecoxib", "celebrex", "meloxicam", "mobic", "indomethacin",
            "ketoprofen", "etodolac", "nabumetone", "aspirin",
        ],
    ),
    (
        "anticoagulant",
        &[
            "warfarin", "coumadin", "apixaban", "eliquis", "rivaroxaban",
            "xarelto", "dabigatran", "pradaxa", "edoxaban", "savaysa",
            "heparin", "enoxaparin", "lovenox",
        ],
    ),
    (
        "antiplatelet",
        &["clopidogrel", "plavix", "aspirin", "ticagrelor", "brilinta", "prasugrel"],
    ),
    (
        "ace_arb",
        &[
            "lisinopril", "enalapril", "ramipril", "benazepril", "captopril",
            "losartan", "cozaar", "valsartan", "diovan", "olmesartan",
            "irbesartan", "telmisartan", "candesartan",
        ],
    ),
    (
        "potassium",
        &[
            "spironolactone", "aldactone", "potassium", "klor-con", "k-dur",
            "triamterene", "amiloride", "eplerenone",
        ],
    ),
    (
        "ssri",
        &[
            "sertraline", "zoloft", "fluoxetine", "prozac", "escitalopram",
            "lexapro", "citalopram", "celexa", "paroxetine", "paxil",
            "fluvoxamine", "duloxetine", "cymbalta", "venlafaxine", "effexor",
        ],
    ),
    (
        "opioid",
        &[
            "codeine", "oxycodone", "oxycontin", "percocet", "hydrocodone",
            "vicodin", "norco", "morphine", "fentanyl", "methadone",
            "hydromorphone", "dilaudid", "tramadol", "ultram", "meperidine",
        ],
    ),
    (
        // Opioids that also act on serotonin - the pair that matters is
        // with SSRIs/SNRIs, not with benzos.
        "serotonergic_opioid",
        &["tramadol", "ultram", "meperidine", "demerol", "fentanyl", "methadone"],
    ),
    (
        "benzo",
        &[
            "alprazolam", "xanax", "lorazepam", "ativan", "diazepam", "valium",
            "clonazepam", "klonopin", "temazepam", "restoril", "midazolam",
            "zolpidem", "ambien", "eszopiclone", "lunesta",
        ],
    ),
    (
        "insulin",
        &[
            "insulin", "novolog", "humalog", "lantus", "levemir", "tresiba",
            "apidra", "basaglar", "novolin", "humulin",
        ],
    ),
    (
        "sulfonylurea",
        &["glipizide", "glucotrol", "glyburide", "micronase", "glimepiride", "amaryl"],
    ),
    (
        "glp1",
        &[
            "semaglutide", "ozempic", "wegovy", "rybelsus", "tirzepatide",
            "mounjaro", "zepbound", "liraglutide", "victoza", "saxenda",
            "dulaglutide", "trulicity", "exenatide", "byetta", "bydureon",
        ],
    ),
    (
        "lithium",
        &["lithium", "lithobid", "eskalith"],
    ),
    (
        "diuretic",
        &[
            "hydrochlorothiazide", "hctz", "furosemide", "lasix",
            "chlorthalidone", "bumetanide", "torsemide",
        ],
    ),
    (
        "methotrexate",
        &["methotrexate", "trexall", "rasuvo"],
    ),
    (
        "digoxin",
        &["digoxin", "lanoxin"],
    ),
];

/// (class_a, class_b, plain-language reason). Order inside a pair does not
/// matter; the flag names the actual drugs the user typed.
const PAIRS: &[(&str, &str, &str)] = &[
    ("nsaid", "anticoagulant", "bleeding risk goes up - NSAIDs irritate the stomach lining on top of the thinner"),
    ("nsaid", "antiplatelet", "bleeding risk goes up"),
    ("nsaid", "ace_arb", "can strain the kidneys and blunt the blood pressure medicine"),
    ("nsaid", "diuretic", "with a blood pressure medicine in the mix it can strain the kidneys"),
    ("nsaid", "ssri", "stomach bleeding risk goes up"),
    ("nsaid", "lithium", "NSAIDs can push lithium levels toward toxicity"),
    ("nsaid", "methotrexate", "NSAIDs can push methotrexate levels toward toxicity"),
    ("nsaid", "sulfonylurea", "can drop blood sugar lower than the pill alone"),
    ("ace_arb", "potassium", "can push potassium too high"),
    ("ace_arb", "lithium", "can raise lithium levels toward toxicity"),
    ("opioid", "benzo", "combined sedation can slow breathing dangerously"),
    ("ssri", "anticoagulant", "bleeding risk goes up"),
    ("ssri", "serotonergic_opioid", "tramadol-class opioids plus an SSRI can trigger serotonin syndrome"),
    ("insulin", "glp1", "low blood sugar risk - doses usually need adjusting together"),
    ("sulfonylurea", "glp1", "low blood sugar risk - same conversation as insulin"),
    ("insulin", "sulfonylurea", "low blood sugar risk compounds"),
    ("digoxin", "diuretic", "diuretics can drop potassium, which makes digoxin riskier"),
    ("glp1", "opioid", "both slow the gut - nausea and constipation can compound"),
];

fn classes_of(name: &str) -> Vec<&'static str> {
    let n = name.to_lowercase();
    CLASSES
        .iter()
        .filter(|(_, words)| words.iter().any(|w| n.contains(w)))
        .map(|(c, _)| *c)
        .collect()
}

/// Active med names in, flag lines out. Each line names the two drugs it
/// matched. One flag per drug pair - aspirin hits two classes but should
/// not double-report the same warning.
pub fn flags(names: &[String]) -> Vec<String> {
    let mut out = vec![];
    let class_sets: Vec<Vec<&'static str>> = names.iter().map(|n| classes_of(n)).collect();
    for i in 0..names.len() {
        for j in (i + 1)..names.len() {
            for (x, y, msg) in PAIRS {
                let hit = (class_sets[i].contains(x) && class_sets[j].contains(y))
                    || (class_sets[i].contains(y) && class_sets[j].contains(x));
                if hit {
                    out.push(format!(
                        "{} + {} - {}",
                        names[i].trim(),
                        names[j].trim(),
                        msg
                    ));
                    break;
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_known_pair() {
        let names = vec!["Warfarin 5 mg".to_string(), "Advil".to_string()];
        let f = flags(&names);
        assert_eq!(f.len(), 1);
        assert!(f[0].contains("bleeding"));
    }

    #[test]
    fn glp1_plus_insulin() {
        let names = vec!["Ozempic".to_string(), "Lantus".to_string()];
        assert_eq!(flags(&names).len(), 1);
    }

    #[test]
    fn aspirin_flags_once() {
        let names = vec!["aspirin 81 mg".to_string(), "warfarin".to_string()];
        assert_eq!(flags(&names).len(), 1);
    }

    #[test]
    fn no_flags_for_unmatched() {
        let names = vec!["metformin".to_string(), "vitamin D".to_string()];
        assert!(flags(&names).is_empty());
    }
}
