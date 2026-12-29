//! Loading old versions, and what happens when that isn't possible.

#![allow(missing_docs)]

use serde::{Deserialize, Serialize};
use serde_evolve::Versioned;

#[derive(Serialize, Deserialize)]
struct UserV1 {
    name: String,
}

#[derive(Serialize, Deserialize)]
struct UserV2 {
    full_name: String,
}

#[derive(Serialize, Deserialize)]
struct UserV3 {
    full_name: String,
    email: Option<String>,
}

// The version types are private, and `User` is public.
#[derive(Clone, Debug, PartialEq, Eq, Versioned)]
#[versioned(1 = UserV1, 2 = UserV2, 3 = UserV3)]
pub struct User {
    pub full_name: String,
    pub email: Option<String>,
}

/// The same type after version 1 was removed.
#[derive(Debug, PartialEq, Eq, Versioned)]
#[versioned(2 = UserV2, 3 = UserV3)]
pub struct WithoutV1 {
    pub full_name: String,
}

// Only this step can fail, and only this step has an error type.
#[derive(Debug)]
struct EmptyName;

impl std::fmt::Display for EmptyName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the name is empty")
    }
}

impl TryFrom<UserV1> for UserV2 {
    type Error = EmptyName;

    fn try_from(v1: UserV1) -> Result<Self, Self::Error> {
        if v1.name.is_empty() {
            return Err(EmptyName);
        }
        Ok(Self { full_name: v1.name })
    }
}

impl From<UserV2> for UserV3 {
    fn from(v2: UserV2) -> Self {
        Self {
            full_name: v2.full_name,
            email: None,
        }
    }
}

impl From<UserV3> for User {
    fn from(v3: UserV3) -> Self {
        Self {
            full_name: v3.full_name,
            email: v3.email,
        }
    }
}

impl From<&User> for UserV3 {
    fn from(user: &User) -> Self {
        Self {
            full_name: user.full_name.clone(),
            email: user.email.clone(),
        }
    }
}

impl From<UserV3> for WithoutV1 {
    fn from(v3: UserV3) -> Self {
        Self {
            full_name: v3.full_name,
        }
    }
}

impl From<&WithoutV1> for UserV3 {
    fn from(user: &WithoutV1) -> Self {
        Self {
            full_name: user.full_name.clone(),
            email: None,
        }
    }
}

fn alice(email: Option<&str>) -> User {
    User {
        full_name: "Alice".to_owned(),
        email: email.map(str::to_owned),
    }
}

fn load<T: Versioned + for<'de> Deserialize<'de>>(json: &str) -> Result<T, String> {
    serde_json::from_str(json).map_err(|e| e.to_string())
}

#[test]
fn every_version_is_migrated() {
    assert_eq!(User::VERSIONS, [1, 2, 3]);
    assert_eq!(load(r#"{"v1":{"name":"Alice"}}"#), Ok(alice(None)));
    assert_eq!(load(r#"{"v2":{"full_name":"Alice"}}"#), Ok(alice(None)));
    assert_eq!(
        load(r#"{"v3":{"full_name":"Alice","email":"a@example.com"}}"#),
        Ok(alice(Some("a@example.com")))
    );
}

#[test]
fn a_failed_migration_gives_its_own_message() {
    let error = load::<User>(r#"{"v1":{"name":""}}"#).unwrap_err();
    assert!(error.contains("the name is empty"), "{error}");
}

#[test]
fn removing_a_version_does_not_renumber_the_others() {
    let alice = WithoutV1 {
        full_name: "Alice".to_owned(),
    };
    assert_eq!(load(r#"{"v2":{"full_name":"Alice"}}"#), Ok(alice));

    let error = load::<WithoutV1>(r#"{"v1":{"name":"Alice"}}"#).unwrap_err();
    assert!(
        error.contains("unknown version `v1`, expected one of: v2, v3"),
        "{error}"
    );
}

#[test]
fn removing_a_version_does_not_renumber_the_others_in_binary() {
    // Version 2, and then the length and bytes of the name.
    let v2 = [2, 5, b'A', b'l', b'i', b'c', b'e'];
    assert_eq!(postcard::from_bytes::<User>(&v2).unwrap(), alice(None));
    assert_eq!(
        postcard::from_bytes::<WithoutV1>(&v2).unwrap().full_name,
        "Alice"
    );

    let v1 = [1, 5, b'A', b'l', b'i', b'c', b'e'];
    assert!(postcard::from_bytes::<User>(&v1).is_ok());
    assert!(postcard::from_bytes::<WithoutV1>(&v1).is_err());
}

#[test]
fn newer_versions_are_reported() {
    for name in [
        "v4",
        "v02",
        "v+2",
        "v",
        "v0",
        "v4294967296",
        "2",
        "_version",
    ] {
        let error = load::<User>(&format!(r#"{{"{name}":{{}}}}"#)).unwrap_err();
        let expected = format!("unknown version `{name}`, expected one of: v1, v2, v3");
        assert!(error.contains(&expected), "{error}");
    }
}

#[test]
fn a_known_version_needs_no_envelope() {
    let load = |version| {
        let data = serde_json::json!({ "name": "Alice" });
        User::deserialize_version(version, data).map_err(|e| e.to_string())
    };

    assert_eq!(load(1), Ok(alice(None)));
    assert_eq!(
        load(4),
        Err("unknown version `v4`, expected one of: v1, v2, v3".to_owned())
    );
}
