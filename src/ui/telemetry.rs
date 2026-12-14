use serde_json::{Value, json};
use std::time::Duration;
use uuid::Uuid;

// Public ingestion token shared with website/analytics.js.
const TOKEN: &str = "phc_wcBucCNhoakvZFVE43HrJrVYWiXLmPNfXde2TkASUS8k";
const ENDPOINT: &str = "https://us.i.posthog.com/i/v0/e/";

#[derive(Default)]
pub(super) struct Session {
    id: Option<Uuid>,
    played: bool,
}

impl Session {
    pub(super) fn update(
        &mut self,
        consent: Option<bool>,
        playing: bool,
        mut capture: impl FnMut(Value),
    ) {
        if consent != Some(true) {
            self.id = None;
            self.played = false;
            return;
        }
        let id = *self.id.get_or_insert_with(|| {
            let id = Uuid::new_v4();
            capture(event(id, "editor_launched"));
            id
        });
        if playing && !self.played {
            self.played = true;
            capture(event(id, "playtest_started"));
        }
    }
}

fn event(id: Uuid, name: &str) -> Value {
    json!({
        "api_key": TOKEN,
        "distinct_id": id.to_string(),
        "event": name,
        "properties": {
            "engine_version": env!("CARGO_PKG_VERSION"),
            "$process_person_profile": false,
            "$geoip_disable": true,
            "$ip": null
        }
    })
}

pub(super) fn send(payload: Value) {
    // At most two requests per opted-in session. Never block the editor or retry.
    let _ = std::thread::Builder::new()
        .name("telemetry".into())
        .spawn(move || {
            let _ = ureq::post(ENDPOINT)
                .config()
                .timeout_global(Some(Duration::from_secs(5)))
                .max_redirects(0)
                .build()
                .content_type("application/json")
                .send(payload.to_string());
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_capture_opted_in_events_once_and_rotate_id_after_revocation() {
        let mut session = Session::default();
        let mut events = Vec::new();
        for consent in [None, Some(false)] {
            session.update(consent, true, |e| events.push(e));
        }
        assert!(events.is_empty());
        for playing in [false, false, true, true, false, true] {
            session.update(Some(true), playing, |e| events.push(e));
        }
        assert_eq!(events.len(), 2);
        let id = Uuid::parse_str(events[0]["distinct_id"].as_str().unwrap()).unwrap();
        assert_eq!(events[0], event(id, "editor_launched"));
        assert_eq!(events[1], event(id, "playtest_started"));
        session.update(Some(false), true, |_| panic!("sent while disabled"));
        session.update(Some(true), false, |e| events.push(e));
        assert_ne!(events[2]["distinct_id"], events[0]["distinct_id"]);
    }
}
