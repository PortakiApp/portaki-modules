//! Un formulaire plein de lignes inachevées tient dans le budget de calcul de la plateforme — voir
//! `support/budget.rs`.

#[path = "../../../support/budget.rs"]
mod budget;

use local_guide::MAX_SPOTS;
use portaki_test_utils::scenarios;
use serde_json::{json, Value};

/// Des lignes commencées et laissées là : un seul champ rempli.
fn unfinished(count: usize, field: &str) -> Value {
    (0..count)
        .map(|i| json!({ "id": format!("row-{i}"), field: { "fr": "À compléter" } }))
        .collect()
}

/// Les trois listes à la limite du formulaire : 30 adresses, 6 activités, 5 liens.
#[test]
fn a_form_full_of_unfinished_rows_fits_the_budget() {
    let module = budget::Module::build(env!("CARGO_MANIFEST_DIR"), "local_guide");
    for operation in ["render_host_main", "publishReadiness"] {
        let sample = scenarios::get("normal").host().with_config(&json!({
            "spots": unfinished(MAX_SPOTS, "note"),
            "host_activities": unfinished(6, "title"),
            "activities": unfinished(5, "label"),
            "partners_enabled": true,
        }));
        let call = module.call(sample, operation, json!({}), "");
        call.within_budget(operation);
    }
}
