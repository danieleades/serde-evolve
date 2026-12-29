//! The generated code works in a crate without `std`.

#![no_std]
#![allow(missing_docs)]

use serde::{Deserialize, Serialize};
use serde_evolve::Versioned;

#[derive(Serialize, Deserialize)]
struct ReadingV1(i16);

#[derive(Serialize, Deserialize)]
struct ReadingV2 {
    celsius: i16,
    battery: Option<u8>,
}

#[derive(Debug, PartialEq, Eq, Versioned)]
#[versioned(1 = ReadingV1, 2 = ReadingV2)]
pub struct Reading {
    celsius: i16,
    battery: Option<u8>,
}

impl From<ReadingV1> for ReadingV2 {
    fn from(v1: ReadingV1) -> Self {
        Self {
            celsius: v1.0,
            battery: None,
        }
    }
}

impl From<ReadingV2> for Reading {
    fn from(v2: ReadingV2) -> Self {
        Self {
            celsius: v2.celsius,
            battery: v2.battery,
        }
    }
}

impl From<&Reading> for ReadingV2 {
    fn from(reading: &Reading) -> Self {
        Self {
            celsius: reading.celsius,
            battery: reading.battery,
        }
    }
}

#[test]
fn saves_and_loads_without_allocating() {
    let reading = Reading {
        celsius: -5,
        battery: Some(80),
    };
    let mut buffer = [0; 8];
    let saved = postcard::to_slice(&reading, &mut buffer).unwrap();
    assert_eq!(saved, [2, 9, 1, 80]);
    assert_eq!(postcard::from_bytes(saved), Ok(reading));

    let migrated = Reading {
        celsius: -5,
        battery: None,
    };
    assert_eq!(postcard::from_bytes(&[1, 9]), Ok(migrated));
}
