//! The generated code is documented, so it can be used under `deny(missing_docs)`.

#![deny(missing_docs)]

use serde::{Deserialize, Serialize};
use serde_evolve::Versioned;

/// The first version.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserV1 {
    /// The name.
    pub name: String,
}

/// The main type.
#[derive(Clone, Debug, PartialEq, Eq, Versioned)]
#[versioned(mode = "infallible", chain(UserV1), transparent = true)]
pub struct User {
    /// The name.
    pub name: String,
}

impl From<UserV1> for User {
    fn from(v1: UserV1) -> Self {
        Self { name: v1.name }
    }
}

impl From<&User> for UserV1 {
    fn from(user: &User) -> Self {
        Self {
            name: user.name.clone(),
        }
    }
}

#[test]
fn compiles_with_missing_docs_denied() {
    let user = User {
        name: "Alice".to_owned(),
    };
    let json = serde_json::to_string(&user).unwrap();
    assert_eq!(serde_json::from_str::<User>(&json).unwrap(), user);
}
