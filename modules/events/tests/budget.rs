//! Une page réaliste tient dans le budget de calcul de la plateforme — voir `support/budget.rs`.

#[path = "../../../support/budget.rs"]
mod budget;

use portaki_sdk::capability;
use portaki_test_utils::{scenarios, MockContextBuilder};
use serde_json::{json, Value};

/// L'agenda d'un hôte : une date, un marché de deux jours par semaine ou un rendez-vous mensuel,
/// deux langues, un conseil. `placed` : le lieu est posé sur la carte ; sans lui, chaque ligne
/// porte son erreur.
fn events(count: usize, placed: bool) -> Value {
    let recurrences = ["none", "weekly", "monthly"];
    (0..count)
        .map(|i| {
            let mut event = json!({
                "id": format!("event-{i}"),
                "title": { "fr": format!("Marché des artisans {i}"), "en": format!("Craft market {i}") },
                "place": { "fr": "Place du village", "en": "Village square" },
                "date": format!("2026-06-{:02}", 16 + i % 14),
                "start_time": "18:00",
                "end_time": "22:00",
                "recurrence": recurrences[i % 3],
                "weekdays": if i % 3 == 1 { json!(["tue", "sat"]) } else { json!([]) },
                "note": { "fr": "Une vingtaine d'exposants, producteurs et créateurs du pays.", "en": "Some twenty stalls, local growers and makers." },
                "tips": { "fr": "Venez tôt\nParking derrière la mairie", "en": "Come early\nPark behind the town hall" },
                "price": "Gratuit",
                "url": "https://www.cannes.com/fr/agenda.html"
            });
            if placed {
                event["lat"] = json!(43.5528);
                event["lng"] = json!(7.0171);
            }
            event
        })
        .collect()
}

/// Les cent événements qu'OpenAgenda rend en un appel.
fn nearby() -> String {
    let events: Vec<Value> = (0..100)
        .map(|i| {
            json!({
                "uid": 56_158_955 + i,
                "title": format!("Festival du port {i}"),
                "location": { "name": "Quai Saint-Pierre", "city": "Cannes", "latitude": 43.55, "longitude": 7.01 },
                "nextTiming": { "begin": format!("2026-06-{:02}T17:00:00.000Z", 16 + i % 14) },
                "canonicalUrl": "https://openagenda.com/events/festival-du-port"
            })
        })
        .collect();
    json!({ "total": 100, "events": events }).to_string()
}

fn sample(guest: bool, count: usize, placed: bool) -> MockContextBuilder {
    let stay = scenarios::get("normal");
    if guest { stay.guest() } else { stay.host() }
        .with_extra_capability_ids(&[capability::external::OPEN_AGENDA_POOL.as_str()])
        .with_connector_response("open-agenda", "nearby_events", nearby())
        .with_config(&json!({
            "events": events(count, placed),
            "nearby_enabled": true,
            "radius_km": 20
        }))
}

fn module() -> budget::Module {
    budget::Module::build(env!("CARGO_MANIFEST_DIR"), "events")
}

/// Cinquante événements — le plafond du formulaire — sur chaque page, placés ou non.
#[test]
fn fifty_events_fit_the_budget() {
    let module = module();
    for (operation, guest) in [
        ("render_home_card", true),
        ("render_explore_detail", true),
        ("render_explore_item", true),
        ("mapMarkers", true),
        ("render_host_main", false),
        ("render_host_calendar", false),
        ("publishReadiness", false),
    ] {
        for placed in [true, false] {
            let call = module.call(
                sample(guest, 50, placed),
                operation,
                json!({ "eventId": "event-1" }),
                "",
            );
            call.within_budget(&format!("{operation}, placés : {placed}"));
        }
    }
}

/// Cinquante marchés quotidiens : chaque jour de la semaine se nomme, dans chaque ligne.
#[test]
fn fifty_daily_events_fit_the_budget() {
    let module = module();
    let mut daily = events(50, true);
    for event in daily.as_array_mut().unwrap() {
        event["recurrence"] = json!("weekly");
        event["weekdays"] = json!(["mon", "tue", "wed", "thu", "fri", "sat", "sun"]);
    }
    for (operation, guest) in [
        ("render_home_card", true),
        ("render_explore_detail", true),
        ("render_host_main", false),
    ] {
        let sample = sample(guest, 1, true).with_config(&json!({ "events": daily }));
        module
            .call(sample, operation, json!({}), "")
            .within_budget(operation);
    }
}
