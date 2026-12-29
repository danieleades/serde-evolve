//! Data can be read back, and the layout doesn't change by accident.

#![allow(missing_docs)]

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_evolve::Versioned;
use std::{collections::BTreeMap, fmt::Debug};

/// Fields that are easily lost when the version isn't read first.
#[derive(Serialize, Deserialize)]
struct RecordV2 {
    name: String,
    note: Option<String>,
    number_keys: BTreeMap<u32, String>,
    large: u128,
}

#[derive(Debug, Versioned)]
#[versioned(2 = RecordV2)]
pub struct Record {
    name: String,
    note: Option<String>,
    number_keys: BTreeMap<u32, String>,
    large: u128,
}

impl PartialEq for Record {
    fn eq(&self, other: &Self) -> bool {
        (&self.name, &self.note, &self.number_keys, self.large)
            == (&other.name, &other.note, &other.number_keys, other.large)
    }
}

impl From<RecordV2> for Record {
    fn from(v2: RecordV2) -> Self {
        Self {
            name: v2.name,
            note: v2.note,
            number_keys: v2.number_keys,
            large: v2.large,
        }
    }
}

impl From<&Record> for RecordV2 {
    fn from(record: &Record) -> Self {
        Self {
            name: record.name.clone(),
            note: record.note.clone(),
            number_keys: record.number_keys.clone(),
            large: record.large,
        }
    }
}

#[derive(Serialize, Deserialize)]
enum EventV1 {
    Renamed { to: String },
    Deleted,
}

#[derive(Debug, PartialEq, Eq, Versioned)]
#[versioned(1 = EventV1)]
pub enum Event {
    Renamed(String),
    Deleted,
}

impl From<EventV1> for Event {
    fn from(v1: EventV1) -> Self {
        match v1 {
            EventV1::Renamed { to } => Self::Renamed(to),
            EventV1::Deleted => Self::Deleted,
        }
    }
}

impl From<&Event> for EventV1 {
    fn from(event: &Event) -> Self {
        match event {
            Event::Renamed(to) => Self::Renamed { to: to.clone() },
            Event::Deleted => Self::Deleted,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct NameV1(String);

#[derive(Debug, PartialEq, Eq, Versioned)]
#[versioned(1 = NameV1)]
pub struct Name(String);

impl From<NameV1> for Name {
    fn from(v1: NameV1) -> Self {
        Self(v1.0)
    }
}

impl From<&Name> for NameV1 {
    fn from(name: &Name) -> Self {
        Self(name.0.clone())
    }
}

fn record() -> Record {
    Record {
        name: "Alice".to_owned(),
        note: None,
        number_keys: BTreeMap::from([(7, "seven".to_owned())]),
        large: u128::MAX,
    }
}

fn assert_round_trips<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: &T) {
    let json = serde_json::to_string(value).unwrap();
    assert_eq!(&serde_json::from_str::<T>(&json).unwrap(), value, "JSON");

    let toml = toml::to_string(value).unwrap();
    assert_eq!(&toml::from_str::<T>(&toml).unwrap(), value, "TOML");

    let mut cbor = Vec::new();
    ciborium::into_writer(value, &mut cbor).unwrap();
    let read: T = ciborium::from_reader(cbor.as_slice()).unwrap();
    assert_eq!(&read, value, "CBOR");

    let msgpack = rmp_serde::to_vec(value).unwrap();
    let read: T = rmp_serde::from_slice(&msgpack).unwrap();
    assert_eq!(&read, value, "MessagePack");

    let postcard = postcard::to_stdvec(value).unwrap();
    let read: T = postcard::from_bytes(&postcard).unwrap();
    assert_eq!(&read, value, "postcard");
}

#[test]
fn round_trips_in_every_format() {
    assert_round_trips(&record());
    assert_round_trips(&Event::Renamed("Alice".to_owned()));
    assert_round_trips(&Event::Deleted);
    assert_round_trips(&Name("Alice".to_owned()));
}

#[test]
fn round_trips_inside_another_type() {
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Page {
        records: Vec<Record>,
        last: Option<Event>,
    }

    assert_round_trips(&Page {
        records: vec![record(), record()],
        last: Some(Event::Deleted),
    });
}

/// Changing any of this makes existing data unreadable.
#[test]
fn layout_is_stable() {
    let name = Name("Alice".to_owned());
    assert_eq!(serde_json::to_string(&name).unwrap(), r#"{"v1":"Alice"}"#);
    assert_eq!(postcard::to_stdvec(&name).unwrap(), b"\x01\x05Alice");

    let json = serde_json::to_string(&record()).unwrap();
    assert!(json.starts_with(r#"{"v2":{"name":"Alice","#), "{json}");
}
