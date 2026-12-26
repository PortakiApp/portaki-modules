//! Une page réaliste tient dans le budget de calcul de la plateforme — voir `support/budget.rs`.

#[path = "../../../support/budget.rs"]
mod budget;

use portaki_test_utils::{scenarios, MockContextBuilder};
use serde_json::{json, Value};

/// Les randonnées d'un hôte, chacune sa trace. `complete` : niveau, durée et mesures saisis ; sans
/// eux, chaque ligne porte ses erreurs.
fn trails(count: usize, complete: bool) -> Value {
    (0..count)
        .map(|i| {
            let mut trail = json!({
                "id": format!("trail-{i}"),
                "title": { "fr": format!("Phare de la Garoupe {i}"), "en": format!("La Garoupe lighthouse {i}") },
                "description": { "fr": "Montée courte par le chemin du Calvaire jusqu’au phare.", "en": "A short climb up the Calvaire path to the lighthouse." },
                "tips": { "fr": "Partez tôt\nPrenez de l'eau", "en": "Start early\nBring water" },
                "address": "Chemin du Calvaire, Antibes",
                "link_url": "https://www.visorando.com/randonnee-phare-de-la-garoupe",
                "gpx_file": format!("portaki-file:00000000-0000-4000-8000-{i:012}")
            });
            if complete {
                for (key, value) in [
                    ("level", json!(["easy", "moderate", "hard"][i % 3])),
                    ("shape", json!("loop")),
                    ("duration_min", json!(60)),
                    ("distance_km", json!(2.6)),
                    ("elevation_m", json!(80)),
                    ("lat", json!(43.5612)),
                    ("lng", json!(7.1298)),
                ] {
                    trail[key] = value;
                }
            }
            trail
        })
        .collect()
}

/// Une trace de montre : un point par seconde de marche, avec son altitude.
fn gpx(points: usize) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\"?><gpx version=\"1.1\" creator=\"watch\"><trk><name>Cap</name><trkseg>\n",
    );
    for i in 0..points {
        let t = i as f64 / 900.0;
        xml.push_str(&format!(
            "<trkpt lat=\"{:.6}\" lon=\"{:.6}\"><ele>{:.1}</ele><time>2026-06-15T08:00:00Z</time></trkpt>\n",
            43.55 + t.sin() * 0.03 + (i % 7) as f64 * 1e-5,
            7.12 + t.cos() * 0.04,
            80.0 + (t * 3.0).sin() * 60.0,
        ));
    }
    xml.push_str("</trkseg></trk></gpx>");
    xml
}

fn sample(guest: bool, count: usize, complete: bool) -> MockContextBuilder {
    let stay = scenarios::get("normal");
    if guest { stay.guest() } else { stay.host() }
        .with_config(&json!({ "trails": trails(count, complete), "public_enabled": true }))
}

fn module() -> budget::Module {
    budget::Module::build(env!("CARGO_MANIFEST_DIR"), "trails")
}

/// Trente randonnées — le plafond du formulaire — et leurs traces de 2 000 points, saisies au
/// complet ou non.
#[test]
fn thirty_trails_fit_the_budget() {
    let module = module();
    let track = gpx(2_000);
    for (operation, guest) in [
        ("render_home_card", true),
        ("render_explore_detail", true),
        ("render_explore_item", true),
        ("render_property_public", true),
        ("mapMarkers", true),
        ("publishReadiness", false),
    ] {
        for complete in [true, false] {
            let call = module.call(
                sample(guest, 30, complete),
                operation,
                json!({ "trailId": "trail-0" }),
                &track,
            );
            call.within_budget(&format!("{operation}, complets : {complete}"));
        }
    }
    module
        .call(
            sample(false, 30, true),
            "render_host_main",
            json!({}),
            &track,
        )
        .within_budget("render_host_main");
}

/// Une montre sans altimètre : la page de l'hôte relit chaque trace à qui il manque une mesure.
///
/// shortcut: tient jusqu'à 2,5 Mio de traces en tout, au-delà il faut enregistrer les mesures.
#[test]
fn thirty_trails_without_elevation_fit_the_budget() {
    let mut list = trails(30, true);
    for trail in list.as_array_mut().unwrap() {
        trail.as_object_mut().unwrap().remove("elevation_m");
    }
    module()
        .call(
            sample(false, 1, true).with_config(&json!({ "trails": list })),
            "render_host_main",
            json!({}),
            &gpx(500),
        )
        .within_budget("render_host_main");
}

/// La plus grosse trace que le formulaire accepte, pour le voyageur et pour l'hôte.
#[test]
fn the_largest_track_fits_the_budget() {
    let module = module();
    let track = gpx(21_000);
    assert!((1_900_000..portaki_sdk::limits::HOST_FILE_READ_MAX_BYTES).contains(&track.len()));
    module
        .call(
            sample(true, 1, true),
            "render_explore_item",
            json!({ "trailId": "trail-0" }),
            &track,
        )
        .within_budget("render_explore_item");
    module
        .call(
            sample(false, 1, true),
            "render_host_main",
            json!({ "recomputeTrail": "trail-0" }),
            &track,
        )
        .within_budget("render_host_main");
}
