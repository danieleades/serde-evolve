# serde-evolve

[![Documentation](https://docs.rs/serde-evolve/badge.svg)](https://docs.rs/serde-evolve)

Save your data with a version number, and load every older version of it.

You keep a type for each version you have saved, and write the conversion from each one to the next. `#[derive(Versioned)]` does the rest, and a missing conversion is a compile error.

```toml
[dependencies]
serde-evolve = "0.2"
serde = { version = "1.0", features = ["derive"] }
```

## Example

```rust
use serde::{Deserialize, Serialize};
use serde_evolve::Versioned;

/// The type your program uses.
#[derive(Debug, PartialEq, Versioned)]
#[versioned(1 = UserV1, 2 = UserV2)]
pub struct User {
    pub full_name: String,
    pub email: Option<String>,
}

// Every version that was ever saved.
#[derive(Serialize, Deserialize)]
struct UserV1 {
    name: String,
}

#[derive(Serialize, Deserialize)]
struct UserV2 {
    full_name: String,
    email: Option<String>,
}

// Loading: from each version to the next, and from the last one to `User`.
impl From<UserV1> for UserV2 {
    fn from(v1: UserV1) -> Self {
        Self { full_name: v1.name, email: None }
    }
}

impl From<UserV2> for User {
    fn from(v2: UserV2) -> Self {
        Self { full_name: v2.full_name, email: v2.email }
    }
}

// Saving: always as the last version.
impl From<&User> for UserV2 {
    fn from(user: &User) -> Self {
        Self { full_name: user.full_name.clone(), email: user.email.clone() }
    }
}

fn main() -> Result<(), serde_json::Error> {
    let user: User = serde_json::from_str(r#"{"v1":{"name":"Alice"}}"#)?;
    assert_eq!(user.full_name, "Alice");

    let json = serde_json::to_string(&user)?;
    assert_eq!(json, r#"{"v2":{"full_name":"Alice","email":null}}"#);
    Ok(())
}
```

`User` can be a struct or an enum, and can be used inside other types that you save.

The crate works without `std`, and doesn't allocate memory itself.

## Conversions that can fail

Use `TryFrom` in place of `From` for any step. Each step can have its own error type, as long as it implements `Display`. The message becomes part of the error from serde (postcard drops all messages):

```rust,ignore
impl TryFrom<UserV1> for UserV2 {
    type Error = EmptyName;
    // ...
}
```

## Changing your data

To change what you save, add a type for the new version **at the end** of the list, with a new number.

- **Never change or reuse a number,** or edit the type of a version you have already saved. Existing data would no longer match.
- **You can remove a version** once no data uses it. The other numbers stay the same. Loading a removed version gives an error.
- **Adding an optional field** to an existing version is fine in formats that store field names, such as JSON. bincode and postcard don't, so there it needs a new version.

An older program can't load a newer version, and gives an error.

## Data without a version

If you know the version some other way, load the data with `deserialize_version`. Use this for data that you saved before using this crate, or if the version is in a database column:

```rust,ignore
let user = User::deserialize_version(1, &mut serde_json::Deserializer::from_str(json))?;
```

## Formats

The version is stored in front of the data, as serde does for enums:

```json
{"v2": {"full_name": "Alice", "email": null}}
```

Formats that don't store names get the number instead. As the version is read first, the type of the data is always known before reading it.

| Format | |
|---|---|
| JSON, TOML, CBOR, MessagePack, postcard, bincode | works |
| YAML (`serde_yaml`) | works, but versions can't be enums |
| RON | works, but not with `u128` |

The types of your fields must work in the format too. For example, bincode and postcard can't load anything that uses serde's `flatten`, `untagged` or `tag` attributes.
