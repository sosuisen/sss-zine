mod arguments;
mod choice;
mod label;
mod literal;

use proc_macro2::TokenStream;
use syn::DeriveInput;

pub fn arguments(input: TokenStream) -> TokenStream {
    syn::parse2::<DeriveInput>(input)
        .and_then(|input| arguments::expand(&input))
        .unwrap_or_else(syn::Error::into_compile_error)
}

pub fn choice(input: TokenStream) -> TokenStream {
    syn::parse2::<DeriveInput>(input)
        .and_then(|input| choice::expand(&input))
        .unwrap_or_else(syn::Error::into_compile_error)
}
