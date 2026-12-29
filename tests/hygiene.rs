//! The generated code must not depend on what the caller has in scope.

#![allow(missing_docs)]

// Names that the generated code would pick up if it used short paths.
#[allow(dead_code)]
mod shadowed {
    pub type Result<T> = std::result::Result<T, super::MyError>;
    pub struct Ok;
    pub trait From {}
    pub trait TryFrom {}
    pub mod serde {}
    pub mod core {}
}

#[derive(Debug)]
pub struct MyError;

impl std::fmt::Display for MyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("empty name")
    }
}

mod versions {
    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    pub struct V1 {
        pub name: String,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    pub struct V2 {
        pub full_name: String,
    }

    // An inherent method with the same name as the trait method.
    impl V1 {
        #[allow(dead_code, clippy::missing_const_for_fn)]
        pub fn try_into(self) -> String {
            self.name
        }
    }
}

mod fallible {
    #[allow(unused_imports)]
    use super::shadowed::*;
    use super::{MyError, versions};

    #[derive(Debug, PartialEq, Eq, serde_evolve::Versioned)]
    #[versioned(error = MyError, chain(versions::V1, versions::V2), transparent = true)]
    pub struct User {
        pub name: String,
    }
}

mod infallible {
    #[allow(unused_imports)]
    use super::shadowed::*;
    use super::versions;

    #[derive(Debug, PartialEq, Eq, serde_evolve::Versioned)]
    #[versioned(mode = "infallible", chain(versions::V2), transparent = true)]
    pub struct User {
        pub name: String,
    }
}

impl TryFrom<versions::V1> for versions::V2 {
    type Error = MyError;

    fn try_from(v1: versions::V1) -> Result<Self, Self::Error> {
        if v1.name.is_empty() {
            return Err(MyError);
        }
        Ok(Self { full_name: v1.name })
    }
}

impl TryFrom<versions::V2> for fallible::User {
    type Error = MyError;

    fn try_from(v2: versions::V2) -> Result<Self, Self::Error> {
        Ok(Self { name: v2.full_name })
    }
}

impl From<versions::V2> for infallible::User {
    fn from(v2: versions::V2) -> Self {
        Self { name: v2.full_name }
    }
}

impl From<&fallible::User> for versions::V2 {
    fn from(user: &fallible::User) -> Self {
        Self {
            full_name: user.name.clone(),
        }
    }
}

impl From<&infallible::User> for versions::V2 {
    fn from(user: &infallible::User) -> Self {
        Self {
            full_name: user.name.clone(),
        }
    }
}

#[test]
fn fallible_mode_works_with_shadowed_names() {
    let user: fallible::User = serde_json::from_str(r#"{"_version":"1","name":"Alice"}"#).unwrap();
    assert_eq!(user.name, "Alice");

    let json = serde_json::to_string(&user).unwrap();
    assert_eq!(json, r#"{"_version":"2","full_name":"Alice"}"#);

    let error = serde_json::from_str::<fallible::User>(r#"{"_version":"1","name":""}"#);
    assert!(error.unwrap_err().to_string().contains("empty name"));
}

#[test]
fn infallible_mode_works_with_shadowed_names() {
    let json = r#"{"_version":"1","full_name":"Alice"}"#;
    let user: infallible::User = serde_json::from_str(json).unwrap();
    assert_eq!(serde_json::to_string(&user).unwrap(), json);
}
