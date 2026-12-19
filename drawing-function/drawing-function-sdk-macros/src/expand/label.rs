use drawing_function_api::{Localized, limits};
use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::meta::ParseNestedMeta;
use syn::{Attribute, Error, LitStr, Result};

const LANGUAGES: [&str; 2] = ["en", "ja"];
const MISSING: &str = "a label needs a text: `en = \"...\"` or `ja = \"...\"`";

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

    /// Reads `#[label("...")]` or `#[label(en = "...", ja = "...")]`.
    pub fn of_attribute(attribute: &Attribute) -> Result<Self> {
        if let Ok(text) = attribute.parse_args::<LitStr>() {
            return Ok(Self::english(text));
        }
        let mut label = Self { texts: Vec::new() };
        attribute.parse_nested_meta(|meta| label.add(&meta))?;
        label.or_missing(Error::new_spanned(attribute, MISSING))
    }

    /// Reads `label(en = "...", ja = "...")` inside another attribute.
    pub fn of_nested(meta: &ParseNestedMeta) -> Result<Self> {
        let mut label = Self { texts: Vec::new() };
        meta.parse_nested_meta(|inner| label.add(&inner))?;
        label.or_missing(meta.error(MISSING))
    }

    fn add(&mut self, meta: &ParseNestedMeta) -> Result<()> {
        let key = meta.path.require_ident()?;
        let language = key.to_string();
        if !LANGUAGES.contains(&language.as_str()) {
            return Err(meta.error(format!(
                "`{language}` is not a language of a label: use `en` or `ja`"
            )));
        }
        if self.texts.iter().any(|(given, _)| *given == language) {
            return Err(meta.error(format!("`{language}` is given twice")));
        }
        let text = meta.value()?.parse::<LitStr>()?;
        self.texts.push((language, text));
        Ok(())
    }

    fn or_missing(self, missing: Error) -> Result<Self> {
        if self.texts.is_empty() {
            Err(missing)
        } else {
            Ok(self)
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

    /// Returns the place of the first text that is too long, else of the first empty text.
    pub fn span(&self) -> Span {
        let first = |wrong: fn(&str) -> bool| {
            self.texts
                .iter()
                .find(|(_, text)| wrong(&text.value()))
                .map(|(_, text)| text.span())
        };
        first(|text| text.len() > limits::TEXT_BYTES)
            .or_else(|| first(str::is_empty))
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
