//! The main type can be an enum, as events and messages often are.

#![allow(missing_docs)]

use serde::{Deserialize, Serialize};
use serde_evolve::Versioned;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum EventV1 {
    Created { name: String },
    Deleted,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum EventV2 {
    Created { name: String, email: Option<String> },
    Deleted,
}

impl From<EventV1> for EventV2 {
    fn from(v1: EventV1) -> Self {
        match v1 {
            EventV1::Created { name } => Self::Created { name, email: None },
            EventV1::Deleted => Self::Deleted,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Versioned)]
#[versioned(mode = "infallible", chain(EventV1, EventV2), transparent = true)]
pub enum Event {
    Created { name: String, email: Option<String> },
    Deleted,
}

impl From<EventV2> for Event {
    fn from(v2: EventV2) -> Self {
        match v2 {
            EventV2::Created { name, email } => Self::Created { name, email },
            EventV2::Deleted => Self::Deleted,
        }
    }
}

impl From<&Event> for EventV2 {
    fn from(event: &Event) -> Self {
        match event {
            Event::Created { name, email } => Self::Created {
                name: name.clone(),
                email: email.clone(),
            },
            Event::Deleted => Self::Deleted,
        }
    }
}

#[test]
fn round_trips_every_variant() {
    let created = Event::Created {
        name: "Alice".to_owned(),
        email: Some("alice@example.com".to_owned()),
    };

    for event in [created, Event::Deleted] {
        let json = serde_json::to_string(&event).unwrap();
        assert_eq!(serde_json::from_str::<Event>(&json).unwrap(), event);
    }
}

#[test]
fn migrates_an_old_version() {
    let rep = EventVersions::from(EventV1::Created {
        name: "Alice".to_owned(),
    });
    let json = serde_json::to_string(&rep).unwrap();

    assert_eq!(
        serde_json::from_str::<Event>(&json).unwrap(),
        Event::Created {
            name: "Alice".to_owned(),
            email: None,
        }
    );
}
