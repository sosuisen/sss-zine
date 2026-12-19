use drawing_function_api::{Localized, limits};
use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::LitStr;

/// The texts of a label, each with its language tag, in the order of the attribute.
pub struct Label {
    texts: Vec<(String, LitStr)>,
}

impl Label {
    /// Returns a label of one English text: the form without a tag.
    pub fn english(text: LitStr) -> Self {
        Self {
            texts: vec![("en".to_string(), text)],
        }
    }

    pub fn api(&self) -> Vec<Localized> {
        self.texts
            .iter()
            .map(|(language, text)| Localized::new(language, &text.value()))
            .collect()
    }

    pub fn is_empty(&self) -> bool {
        self.texts.iter().any(|(_, text)| text.value().is_empty())
    }

    /// Returns the place of the first empty text, else of the first text that is too long.
    pub fn span(&self) -> Span {
        let first = |wrong: fn(&str) -> bool| {
            self.texts
                .iter()
                .find(|(_, text)| wrong(&text.value()))
                .map(|(_, text)| text.span())
        };
        first(str::is_empty)
            .or_else(|| first(|text| text.len() > limits::TEXT_BYTES))
            .or_else(|| self.texts.first().map(|(_, text)| text.span()))
            .unwrap_or_else(Span::call_site)
    }

    pub fn tokens(&self, sdk: &TokenStream) -> TokenStream {
        let texts = self.texts.iter().map(|(language, text)| {
            quote!(#sdk::Localized {
                language: ::std::string::ToString::to_string(#language),
                text: ::std::string::ToString::to_string(#text),
            })
        });
        quote!(::std::vec![#(#texts),*])
    }
}
