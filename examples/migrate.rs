//! Loads three versions of a product. One conversion can fail.
//!
//! Run with: `cargo run --example migrate`

use serde::{Deserialize, Serialize};
use serde_evolve::Versioned;

/// The type the program uses.
#[derive(Debug, Versioned)]
#[versioned(1 = ProductV1, 2 = ProductV2, 3 = ProductV3)]
struct Product {
    name: String,
    price_cents: u32,
    sku: Option<String>,
}

/// The price was a float.
#[derive(Serialize, Deserialize)]
struct ProductV1 {
    name: String,
    price: f64,
}

/// The price became a whole number of cents.
#[derive(Serialize, Deserialize)]
struct ProductV2 {
    name: String,
    price_cents: u32,
}

/// Products got an SKU.
#[derive(Serialize, Deserialize)]
struct ProductV3 {
    name: String,
    price_cents: u32,
    sku: Option<String>,
}

// Not every float is a valid price, so this conversion can fail.
impl TryFrom<ProductV1> for ProductV2 {
    type Error = String;

    fn try_from(v1: ProductV1) -> Result<Self, Self::Error> {
        let cents = (v1.price * 100.0).round();
        if !(0.0..=f64::from(u32::MAX)).contains(&cents) {
            return Err(format!("{} is not a valid price", v1.price));
        }
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let price_cents = cents as u32;
        Ok(Self {
            name: v1.name,
            price_cents,
        })
    }
}

impl From<ProductV2> for ProductV3 {
    fn from(v2: ProductV2) -> Self {
        Self {
            name: v2.name,
            price_cents: v2.price_cents,
            sku: None,
        }
    }
}

impl From<ProductV3> for Product {
    fn from(v3: ProductV3) -> Self {
        Self {
            name: v3.name,
            price_cents: v3.price_cents,
            sku: v3.sku,
        }
    }
}

impl From<&Product> for ProductV3 {
    fn from(product: &Product) -> Self {
        Self {
            name: product.name.clone(),
            price_cents: product.price_cents,
            sku: product.sku.clone(),
        }
    }
}

fn main() -> Result<(), serde_json::Error> {
    for json in [
        r#"{"v1":{"name":"Lamp","price":19.99}}"#,
        r#"{"v2":{"name":"Lamp","price_cents":1999}}"#,
        r#"{"v3":{"name":"Lamp","price_cents":1999,"sku":"L-1"}}"#,
    ] {
        let product: Product = serde_json::from_str(json)?;
        println!("loaded  {json}");
        println!("as      {product:?}");
        println!("saved   {}\n", serde_json::to_string(&product)?);
    }

    let error = serde_json::from_str::<Product>(r#"{"v1":{"name":"Lamp","price":-1}}"#);
    println!("invalid {}", error.unwrap_err());
    Ok(())
}
