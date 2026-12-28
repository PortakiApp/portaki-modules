//! Une page réaliste tient dans le budget de calcul de la plateforme — voir `support/budget.rs`.

#[path = "../../../support/budget.rs"]
mod budget;

use portaki_test_utils::{scenarios, MockContextBuilder};
use serde_json::{json, Map, Value};

/// La fenêtre du séjour `i` : trois nuits, l'un après l'autre, ou tous aux mêmes dates.
fn dates(i: usize, same_dates: bool) -> (String, String) {
    let first = chrono::NaiveDate::from_ymd_opt(2026, 6, 16).expect("date")
        + chrono::Duration::days(if same_dates { 0 } else { 3 * i as i64 });
    (
        format!("{first}T14:00:00Z"),
        format!("{}T08:00:00Z", first + chrono::Duration::days(3)),
    )
}

fn stays(count: usize, same_dates: bool) -> Value {
    let stays: Vec<Value> = (0..count)
        .map(|i| {
            let (check_in, check_out) = dates(i, same_dates);
            json!({
                "id": format!("00000000-0000-4000-8000-{i:012}"),
                "checkIn": check_in, "checkOut": check_out,
                "guestName": "Camille Roux", "status": "UPCOMING"
            })
        })
        .collect();
    json!({
        "propertyId": "5f0c2b1e-8a4d-4c6f-9e21-3b7d9a6c4e10",
        "from": "2026-06-15T00:00:00Z", "to": "2028-06-15T00:00:00Z", "stays": stays
    })
}

fn feeds(count: usize) -> Value {
    let mut ics = String::from("BEGIN:VCALENDAR\nPRODID:-//Airbnb Inc//Hosting Calendar 1.0//EN\n");
    for i in 0..count {
        let (check_in, check_out) = dates(i, false);
        let day = |raw: &str| raw[..10].replace('-', "");
        ics.push_str(&format!(
            "BEGIN:VEVENT\nUID:1418fb94e984-{i}@airbnb.com\nDTSTART;VALUE=DATE:{}\nDTEND;VALUE=DATE:{}\nSUMMARY:Reserved\nDESCRIPTION:Reservation URL: https://www.airbnb.com/hosting/reservations/details/HMQ4XPR2ZE\\nPhone Number (Last 4 Digits): 4821\nEND:VEVENT\n",
            day(&check_in),
            day(&check_out),
        ));
    }
    ics.push_str("END:VCALENDAR\n");
    json!({ "guestLang": "fr", "feeds": [{ "id": "airbnb", "provider": "airbnb", "icsBody": ics }] })
}

/// Dix calendriers — le plafond du formulaire — et `count` séjours au dernier relevé.
fn sample(count: usize, same_dates: bool) -> MockContextBuilder {
    let calendars: Vec<Value> = (0..10)
        .map(|i| json!({ "id": format!("feed-{i}"), "url": format!("https://www.airbnb.com/calendar/ical/{i}.ics"), "label": format!("Annonce {i}"), "channel": "airbnb" }))
        .collect();
    let uids: Map<String, Value> = (0..count)
        .map(|i| {
            let (check_in, check_out) = dates(i, same_dates);
            (
                format!("seen-{i}@airbnb.com"),
                json!({ "checkInAt": check_in, "checkOutAt": check_out, "guestName": "Camille Roux", "channel": "airbnb", "hasGuestEmail": false }),
            )
        })
        .collect();
    let failures: Map<String, Value> = (0..10)
        .map(|i| {
            (
                format!("feed-{i}"),
                json!({ "since": "2026-06-01T06:30:00Z", "count": 30 }),
            )
        })
        .collect();
    let state = json!({
        "uids": uids,
        "lastSuccessAt": "2026-06-15T06:30:00Z",
        "lastRunAt": "2026-06-15T06:30:00Z",
        "feedFailures": failures
    });
    scenarios::get("normal")
        .host()
        .with_config(&json!({ "calendars": calendars }))
        .with_kv("sync_state", serde_json::to_vec(&state).unwrap())
}

fn module() -> budget::Module {
    budget::Module::build(env!("CARGO_MANIFEST_DIR"), "ical_sync")
}

/// Cinquante séjours, à la suite ou tous aux mêmes dates, et dix flux en panne.
#[test]
fn fifty_stays_fit_the_budget() {
    let module = module();
    for same_dates in [false, true] {
        for (operation, params) in [
            ("timelineTasks", stays(50, same_dates)),
            ("render_host_main", json!({})),
            ("render_host_stats", json!({})),
            ("publishReadiness", json!({})),
            ("applyFeeds", feeds(50)),
        ] {
            module
                .call(sample(50, same_dates), operation, params, "")
                .within_budget(&format!("{operation}, mêmes dates : {same_dates}"));
        }
    }
}

/// Deux cents séjours, tous aux mêmes dates ou trois par trois : une tâche par période.
#[test]
fn two_hundred_overlapping_stays_fit_the_budget() {
    let module = module();
    for (per_period, periods) in [(200, 1), (3, 67)] {
        let mut params = stays(200, false);
        for (i, stay) in params["stays"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .enumerate()
        {
            let (check_in, check_out) = dates(i / per_period, false);
            stay["checkIn"] = json!(check_in);
            stay["checkOut"] = json!(check_out);
        }
        let call = module.call(sample(200, true), "timelineTasks", params, "");
        println!("{per_period} par période : {} M", call.fuel / 1_000_000);
        let output = call.within_budget(&format!("timelineTasks, {per_period} par période"));
        let tasks = output["tasks"].to_string();
        println!("{} octets", tasks.len());
        assert_eq!(tasks.matches("\"conflict:").count(), periods);
    }
}
