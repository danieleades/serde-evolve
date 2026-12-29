#![no_std]
#![doc = include_str!("../README.md")]

use core::{fmt, marker::PhantomData};
use serde::{
    Deserializer,
    de::{DeserializeSeed, EnumAccess, Error, Unexpected, VariantAccess, Visitor},
};

pub use serde_evolve_macros::Versioned;

/// A type that is saved together with its version number.
///
/// Only implement this with `#[derive(Versioned)]`, which also implements
/// [`Serialize`](serde::Serialize) and [`Deserialize`](serde::Deserialize).
/// New items may be added to this trait in any release.
pub trait Versioned: Sized {
    /// Every version that can be loaded, in increasing order.
    const VERSIONS: &'static [u32];

    /// Loads data whose version you already know, and migrates it.
    ///
    /// Use this for data without a version number, or when the number is stored
    /// somewhere else, such as in a database column.
    ///
    /// # Errors
    ///
    /// If the version is unknown, the data doesn't match it, or a migration
    /// fails.
    fn deserialize_version<'de, D: Deserializer<'de>>(
        version: u32,
        deserializer: D,
    ) -> Result<Self, D::Error>;
}

/// Writes version numbers as a list of names, such as `v1, v2`.
struct Names(&'static [u32]);

impl fmt::Display for Names {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, number) in self.0.iter().enumerate() {
            let separator = if i == 0 { "" } else { ", " };
            write!(f, "{separator}v{number}")?;
        }
        Ok(())
    }
}

fn unknown_version<T: Versioned, E: Error>(found: impl fmt::Display) -> E {
    E::custom(format_args!(
        "unknown version `{found}`, expected one of: {}",
        Names(T::VERSIONS)
    ))
}

/// Reads the version number: by name (`v2`) if the format stores names, or
/// otherwise as a number.
struct Number<T>(PhantomData<T>);

impl<'de, T: Versioned> DeserializeSeed<'de> for Number<T> {
    type Value = u32;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<u32, D::Error> {
        deserializer.deserialize_identifier(self)
    }
}

impl<T: Versioned> Visitor<'_> for Number<T> {
    type Value = u32;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a version")
    }

    fn visit_u64<E: Error>(self, number: u64) -> Result<u32, E> {
        u32::try_from(number).map_err(|_| unknown_version::<T, E>(number))
    }

    fn visit_str<E: Error>(self, name: &str) -> Result<u32, E> {
        // `parse` also accepts `+2` and `02`, which are never written.
        name.strip_prefix('v')
            .filter(|digits| *digits == "0" || !digits.starts_with(['0', '+']))
            .and_then(|digits| digits.parse().ok())
            .filter(|number| T::VERSIONS.contains(number))
            .ok_or_else(|| unknown_version::<T, E>(name))
    }

    fn visit_bytes<E: Error>(self, name: &[u8]) -> Result<u32, E> {
        let name = core::str::from_utf8(name)
            .map_err(|_| E::invalid_value(Unexpected::Bytes(name), &self))?;
        self.visit_str(name)
    }
}

/// Reads the data that follows the version number.
struct Data<T>(u32, PhantomData<T>);

impl<'de, T: Versioned> DeserializeSeed<'de> for Data<T> {
    type Value = T;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<T, D::Error> {
        T::deserialize_version(self.0, deserializer)
    }
}

/// Reads the version number and then the data, in that order, so the type of
/// the data is always known before reading it.
struct Envelope<T>(PhantomData<T>);

impl<'de, T: Versioned> Visitor<'de> for Envelope<T> {
    type Value = T;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a version and its data")
    }

    fn visit_enum<A: EnumAccess<'de>>(self, access: A) -> Result<T, A::Error> {
        let (number, data) = access.variant_seed(Number::<T>(PhantomData))?;
        data.newtype_variant_seed(Data(number, PhantomData))
    }
}

/// Used by the code that `#[derive(Versioned)]` generates.
#[doc(hidden)]
pub mod __private {
    use super::{Envelope, Versioned};
    use core::{fmt::Display, marker::PhantomData};
    use serde::{Deserializer, de::Error};

    pub use serde;

    pub fn deserialize<'de, T: Versioned, D: Deserializer<'de>>(
        type_name: &'static str,
        version_names: &'static [&'static str],
        deserializer: D,
    ) -> Result<T, D::Error> {
        deserializer.deserialize_enum(type_name, version_names, Envelope(PhantomData))
    }

    /// Every `From` is also a `TryFrom`, so this takes both kinds of conversion.
    pub fn convert<T, U, E>(value: T) -> Result<U, E>
    where
        U: TryFrom<T, Error: Display>,
        E: Error,
    {
        U::try_from(value).map_err(E::custom)
    }

    #[must_use]
    pub fn unknown_version<T: Versioned, E: Error>(number: u32) -> E {
        super::unknown_version::<T, E>(format_args!("v{number}"))
    }
}

/// A missing conversion doesn't compile. Here, `V2` can't be made from `V1`.
///
/// ```compile_fail,E0277
/// #[derive(serde::Serialize, serde::Deserialize)]
/// struct V1;
/// #[derive(serde::Serialize, serde::Deserialize)]
/// struct V2;
///
/// #[derive(serde_evolve::Versioned)]
/// #[versioned(1 = V1, 2 = V2)]
/// struct User;
///
/// impl From<V2> for User {
///     fn from(_: V2) -> Self { Self }
/// }
/// impl From<&User> for V2 {
///     fn from(_: &User) -> Self { Self }
/// }
/// ```
#[cfg(doctest)]
struct MissingConversion;
