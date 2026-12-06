use proc_macro::TokenStream;
use quote::{quote, quote_spanned};
use syn::{ItemFn, parse_macro_input};

/// Makes a `Fn(&[u8]) -> (T1, T2)` function an entry point of the program.
#[proc_macro_attribute]
pub fn main(attr: TokenStream, item: TokenStream) -> TokenStream {
    let func = parse_macro_input!(item as ItemFn);

    if !attr.is_empty() {
        return syn::Error::new_spanned(
            proc_macro2::TokenStream::from(attr),
            "this attribute takes no arguments",
        )
        .to_compile_error()
        .into();
    }

    let name = &func.sig.ident;
    let call = quote_spanned! { name.span() => ::aoc::run_cli(__cli, #name); };

    quote! {
        #func

        fn main() {
            let __cli = {
                const DEFAULT_INPUT: &str = ::core::concat!(
                    "inputs/",
                    ::core::env!("CARGO_CRATE_NAME"));
                ::aoc::Cli::parse_with_default_input(DEFAULT_INPUT)
            };
            #call
        }
    }
    .into()
}
