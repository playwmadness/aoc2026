use proc_macro::TokenStream;
use quote::{quote, quote_spanned};
use syn::{ItemFn, parse_macro_input};

/// Makes a `Fn(&[u8]) -> (T1, T2)` function an entry point of the program.
#[proc_macro_attribute]
pub fn solution(attr: TokenStream, item: TokenStream) -> TokenStream {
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
    let call = quote_spanned! { name.span() => ::aoc::run(#name, &__data); };

    quote! {
        #func

        fn main() {
            let __temp = ::std::env::args_os().nth(1);
            let __path = __temp
                .as_ref()
                .map(::std::path::Path::new)
                .unwrap_or(::std::path::Path::new(::core::concat!(
                    "inputs/",
                    ::core::env!("CARGO_CRATE_NAME")
                )));
            let __data = match ::std::fs::read(__path) {
                ::core::result::Result::Ok(bytes) => bytes,
                ::core::result::Result::Err(err) => {
                    ::std::eprintln!("cannot read {}: {}", __path.display(), err);
                    ::std::process::exit(1);
                }
            };

            #call
        }
    }
    .into()
}
