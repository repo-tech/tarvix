//! TARVIX Macros — procedural macros for the framework.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn};

/// Derive-like macro for registering a route handler.
#[proc_macro_attribute]
pub fn get(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemFn);
    let name = &input.sig.ident;
    let body = &input.block;
    let expanded = quote! {
        #input

        #[allow(dead_code)]
        fn __tarvix_route_get_ #name() {
            // Route registration handled at runtime by tarvix-python
            let _ = #body;
        }
    };
    expanded.into()
}
