//! AuraOS Developer SDK — Proc Macros
//!
//! Developers annotate their app code with layer markers.
//! The AuraOS build toolchain reads these to automatically produce
//! two bundles from one codebase:
//!   - `app.aura`     → full bundle (UI + everything)
//!   - `app-hub.aura` → hub bundle (Service + Logic + Data only)
//!
//! # Usage
//!
//! ```ignore
//! use aura_sdk::*;
//!
//! // ① UI Layer — only compiled into full bundle
//! #[aura_ui]
//! fn search_screen(results: Vec<Flight>) -> Surface {
//!     // render search UI...
//! }
//!
//! // ② Intent Layer — only in full bundle (headless UI automation)
//! #[aura_intent("search_flights")]
//! fn handle_search_intent(params: IntentParams) -> IntentResult {
//!     // drive UI elements programmatically...
//! }
//!
//! // ③ Service Layer — in BOTH bundles (direct OS → app calls)
//! #[aura_service]
//! pub fn search_flights(origin: &str, dest: &str, date: &str, max_price: f64) -> Vec<Flight> {
//!     // calls into logic layer...
//! }
//!
//! // ④ Logic Layer — in BOTH bundles (core app brain)
//! #[aura_logic]
//! fn fetch_and_filter_flights(origin: &str, dest: &str, date: &str, max_price: f64) -> Vec<Flight> {
//!     // actual business logic...
//! }
//!
//! // ⑤ Data Layer — in BOTH bundles (DEFS storage)
//! #[aura_data]
//! struct FlightCache {
//!     results: Vec<Flight>,
//!     cached_at: u64,
//! }
//! ```

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn, ItemStruct, LitStr};

/// ① Marks a function/component as UI Layer.
/// Only compiled into full bundles (human-centric installs).
/// Stripped from hub bundles entirely.
#[proc_macro_attribute]
pub fn aura_ui(_args: TokenStream, input: TokenStream) -> TokenStream {
    let input_fn = parse_macro_input!(input as ItemFn);
    let fn_name = &input_fn.sig.ident;

    let expanded = quote! {
        #[cfg(feature = "aura_layer_ui")]
        #[doc = "AuraOS UI Layer — human-facing interface"]
        #input_fn

        // Emit layer metadata for the bundle compiler
        #[cfg(feature = "aura_layer_ui")]
        #[allow(dead_code)]
        const _: () = {
            #[unsafe(link_section = ".aura_ui_layer")]
            static _AURA_UI_META: &str = concat!(
                "ui:", module_path!(), "::", stringify!(#fn_name)
            );
        };
    };

    TokenStream::from(expanded)
}

/// ② Marks a function as an Intent Layer handler.
/// Only compiled into full bundles.
/// Called by the OS when controlling the app's UI headlessly.
/// The `name` arg must match an intent declared in manifest.aura.
#[proc_macro_attribute]
pub fn aura_intent(args: TokenStream, input: TokenStream) -> TokenStream {
    let intent_name = parse_macro_input!(args as LitStr);
    let input_fn = parse_macro_input!(input as ItemFn);
    let fn_name = &input_fn.sig.ident;

    let expanded = quote! {
        #[cfg(feature = "aura_layer_intent")]
        #[doc = "AuraOS Intent Layer — OS-driven UI automation handler"]
        #input_fn

        #[cfg(feature = "aura_layer_intent")]
        #[allow(dead_code)]
        const _: () = {
            #[unsafe(link_section = ".aura_intent_layer")]
            static _AURA_INTENT_META: &str = concat!(
                "intent:", #intent_name, ":", module_path!(), "::", stringify!(#fn_name)
            );
        };
    };

    TokenStream::from(expanded)
}

/// ③ Marks a function as Service Layer.
/// Compiled into BOTH full and hub bundles.
/// This is the direct call interface — the OS calls this instead of
/// opening the app UI. Must match an intent declared in manifest.aura.
#[proc_macro_attribute]
pub fn aura_service(_args: TokenStream, input: TokenStream) -> TokenStream {
    let mut input_fn = parse_macro_input!(input as ItemFn);
    let fn_name = &input_fn.sig.ident;
    // Strip existing visibility so we can prepend `pub extern "C"`
    input_fn.vis = syn::Visibility::Inherited;

    let expanded = quote! {
        // Service layer is always compiled (both full and hub bundles)
        #[doc = "AuraOS Service Layer — direct OS→app call interface"]
        #[unsafe(no_mangle)]
        pub extern "C" #input_fn

        #[allow(dead_code)]
        const _: () = {
            #[unsafe(link_section = ".aura_service_layer")]
            static _AURA_SERVICE_META: &str = concat!(
                "service:", module_path!(), "::", stringify!(#fn_name)
            );
        };
    };

    TokenStream::from(expanded)
}

/// ④ Marks a function as Logic Layer — the core app brain.
/// Compiled into BOTH full and hub bundles.
/// On human-centric OS: runs locally as fallback when no hub available.
/// On agent-centric OS: runs as the primary compute.
#[proc_macro_attribute]
pub fn aura_logic(_args: TokenStream, input: TokenStream) -> TokenStream {
    let input_fn = parse_macro_input!(input as ItemFn);
    let fn_name = &input_fn.sig.ident;

    let expanded = quote! {
        #[doc = "AuraOS Logic Layer — core app brain, runs on hub or locally"]
        #input_fn

        #[allow(dead_code)]
        const _: () = {
            #[unsafe(link_section = ".aura_logic_layer")]
            static _AURA_LOGIC_META: &str = concat!(
                "logic:", module_path!(), "::", stringify!(#fn_name)
            );
        };
    };

    TokenStream::from(expanded)
}

/// ⑤ Marks a struct as Data Layer — stored in DEFS.
/// Compiled into BOTH full and hub bundles.
/// All app state lives here — no scattered preferences files.
/// Install = bundle present. Uninstall = bundle deleted. Clean.
#[proc_macro_attribute]
pub fn aura_data(_args: TokenStream, input: TokenStream) -> TokenStream {
    let input_struct = parse_macro_input!(input as ItemStruct);
    let struct_name = &input_struct.ident;

    let expanded = quote! {
        #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
        #[doc = "AuraOS Data Layer — stored in DEFS, lives inside the bundle"]
        #input_struct

        impl #struct_name {
            /// DEFS storage key for this data type
            pub fn defs_key() -> &'static str {
                concat!(module_path!(), "::", stringify!(#struct_name))
            }
        }

        #[allow(dead_code)]
        const _: () = {
            #[unsafe(link_section = ".aura_data_layer")]
            static _AURA_DATA_META: &str = concat!(
                "data:", module_path!(), "::", stringify!(#struct_name)
            );
        };
    };

    TokenStream::from(expanded)
}
