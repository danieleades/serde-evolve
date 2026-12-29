//! The derive macro for the `serde-evolve` crate.

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::{
    DeriveInput, Error, LitInt, Result, Token, Type,
    parse::{Parse, ParseStream},
    parse_macro_input,
    punctuated::Punctuated,
    spanned::Spanned,
};

/// Saves a type together with its version number, and loads any earlier
/// version.
///
/// See the `serde-evolve` crate for how to use it.
#[proc_macro_derive(Versioned, attributes(versioned))]
pub fn derive_versioned(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(&input)
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

/// One version in the attribute, such as `1 = UserV1`.
struct Version {
    number: u32,
    ty: Type,
}

impl Parse for Version {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let number = input
            .parse::<LitInt>()
            .map_err(|e| Error::new(e.span(), "expected a version number, as in `1 = UserV1`"))?
            .base10_parse()?;
        input.parse::<Token![=]>()?;
        let ty = input.parse()?;
        Ok(Self { number, ty })
    }
}

fn parse_versions(input: &DeriveInput) -> Result<Vec<Version>> {
    if !input.generics.params.is_empty() {
        return Err(Error::new_spanned(
            &input.generics,
            "`Versioned` doesn't support generic types",
        ));
    }

    let mut attrs = input
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("versioned"));
    let (Some(attr), None) = (attrs.next(), attrs.next()) else {
        return Err(Error::new_spanned(
            &input.ident,
            "expected one attribute such as `#[versioned(1 = UserV1, 2 = UserV2)]`",
        ));
    };

    let versions: Vec<_> = attr
        .parse_args_with(Punctuated::<Version, Token![,]>::parse_terminated)?
        .into_iter()
        .collect();
    if versions.is_empty() {
        return Err(Error::new_spanned(attr, "expected at least one version"));
    }
    for pair in versions.windows(2) {
        if pair[1].number <= pair[0].number {
            return Err(Error::new_spanned(
                &pair[1].ty,
                "version numbers must increase",
            ));
        }
    }
    Ok(versions)
}

/// Makes compiler errors point at a version in the attribute.
fn at(ty: &Type) -> Span {
    Span::call_site().located_at(ty.span())
}

fn expand(input: &DeriveInput) -> Result<TokenStream> {
    let versions = parse_versions(input)?;

    // Full paths, so that nothing depends on what the caller has in scope.
    let serde = quote!(::serde_evolve::__private::serde);

    let ident = &input.ident;
    let ident_str = ident.to_string();
    let numbers = versions.iter().map(|v| v.number);
    let names: Vec<_> = versions.iter().map(|v| format!("v{}", v.number)).collect();

    // Reads one version, then converts it one step at a time.
    let arms = versions
        .iter()
        .enumerate()
        .map(|(i, Version { number, ty })| {
            let steps = versions[i + 1..].iter().map(|Version { ty, .. }| {
                quote_spanned! {at(ty)=>
                let value = ::serde_evolve::__private::convert::<_, #ty, __D::Error>(value)?;
                               }
            });
            quote! {
                #number => {
                    let value = <#ty as #serde::Deserialize>::deserialize(__deserializer)?;
                    #(#steps)*
                    ::serde_evolve::__private::convert::<_, Self, __D::Error>(value)
                }
            }
        });

    let latest = &versions[versions.len() - 1];
    let (latest_number, latest_name) = (latest.number, &names[names.len() - 1]);
    let latest_ty = &latest.ty;
    let to_latest = quote_spanned! {at(latest_ty)=>
        <#latest_ty as ::core::convert::From<&Self>>::from(self)
    };

    Ok(quote! {
        impl ::serde_evolve::Versioned for #ident {
            const VERSIONS: &'static [::core::primitive::u32] = &[#(#numbers),*];

            fn deserialize_version<'de, __D: #serde::Deserializer<'de>>(
                version: ::core::primitive::u32,
                __deserializer: __D,
            ) -> ::core::result::Result<Self, __D::Error> {
                match version {
                    #(#arms)*
                    _ => ::core::result::Result::Err(
                        ::serde_evolve::__private::unknown_version::<Self, __D::Error>(version),
                    ),
                }
            }
        }

        impl #serde::Serialize for #ident {
            fn serialize<__S: #serde::Serializer>(
                &self,
                __serializer: __S,
            ) -> ::core::result::Result<__S::Ok, __S::Error> {
                __serializer.serialize_newtype_variant(
                    #ident_str,
                    #latest_number,
                    #latest_name,
                    &#to_latest,
                )
            }
        }

        impl<'de> #serde::Deserialize<'de> for #ident {
            fn deserialize<__D: #serde::Deserializer<'de>>(
                __deserializer: __D,
            ) -> ::core::result::Result<Self, __D::Error> {
                ::serde_evolve::__private::deserialize(
                    #ident_str,
                    &[#(#names),*],
                    __deserializer,
                )
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::expand;
    use syn::{DeriveInput, parse_quote};

    fn error(input: &DeriveInput) -> String {
        expand(input).unwrap_err().to_string()
    }

    #[test]
    fn attribute_is_required() {
        let message = error(&parse_quote! { struct User; });
        assert!(message.contains("expected one attribute such as"));
    }

    #[test]
    fn attribute_can_only_be_used_once() {
        let message = error(&parse_quote! {
            #[versioned(1 = V1)]
            #[versioned(2 = V2)]
            struct User;
        });
        assert!(message.contains("expected one attribute such as"));
    }

    #[test]
    fn at_least_one_version_is_required() {
        let message = error(&parse_quote! { #[versioned()] struct User; });
        assert_eq!(message, "expected at least one version");
    }

    #[test]
    fn numbers_are_required() {
        let message = error(&parse_quote! { #[versioned(V1, V2)] struct User; });
        assert_eq!(message, "expected a version number, as in `1 = UserV1`");
    }

    #[test]
    fn numbers_must_increase() {
        let swapped = error(&parse_quote! { #[versioned(2 = V2, 1 = V1)] struct User; });
        assert_eq!(swapped, "version numbers must increase");

        let repeated = error(&parse_quote! { #[versioned(1 = V1, 1 = V2)] struct User; });
        assert_eq!(repeated, "version numbers must increase");
    }

    #[test]
    fn generic_types_are_rejected() {
        let message = error(&parse_quote! { #[versioned(1 = V1)] struct Page<T>(T); });
        assert_eq!(message, "`Versioned` doesn't support generic types");
    }
}
