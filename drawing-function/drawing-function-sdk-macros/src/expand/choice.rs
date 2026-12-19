use drawing_function_api::{
    ChoiceItem, Field, FieldType, Localized, UsageInfo, UsageProblem, check_usage, limits,
};
use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{Attribute, Data, DeriveInput, Error, Fields, LitStr, Result, Variant};

use super::label::Label;

struct Item<'a> {
    variant: &'a Variant,
    label: Label,
    value: Option<LitStr>,
}

impl Item<'_> {
    fn value(&self) -> String {
        self.value
            .as_ref()
            .map_or_else(|| self.variant.ident.unraw().to_string(), LitStr::value)
    }

    fn api(&self) -> ChoiceItem {
        ChoiceItem {
            value: self.value(),
            label: self.label.api(),
        }
    }

    fn value_span(&self) -> Span {
        self.value
            .as_ref()
            .map_or_else(|| self.variant.ident.span(), LitStr::span)
    }
}

fn only_one<T>(
    attributes: &[&Attribute],
    name: &str,
    parse: fn(&Attribute) -> Result<T>,
) -> Result<Option<T>> {
    match attributes {
        [] => Ok(None),
        [attribute] => parse(attribute).map(Some),
        [_, again, ..] => Err(Error::new_spanned(
            again,
            format!("an item has one `#[{name}(...)]`"),
        )),
    }
}

fn item(variant: &Variant) -> Result<Item<'_>> {
    if !matches!(variant.fields, Fields::Unit) {
        return Err(Error::new(
            variant.fields.span(),
            "an item of a choice holds no data",
        ));
    }
    let named = |name: &str| -> Vec<&Attribute> {
        variant
            .attrs
            .iter()
            .filter(|attribute| attribute.path().is_ident(name))
            .collect()
    };
    let label = only_one(&named("label"), "label", Label::of_attribute)?.ok_or_else(|| {
        Error::new(
            variant.ident.span(),
            "an item of a choice needs `#[label(en = \"...\", ja = \"...\")]`",
        )
    })?;
    let value = only_one(&named("value"), "value", Attribute::parse_args::<LitStr>)?;
    Ok(Item {
        variant,
        label,
        value,
    })
}

fn usage(items: &[Item]) -> UsageInfo {
    let items: Vec<ChoiceItem> = items.iter().map(Item::api).collect();
    UsageInfo {
        plugin_version: 1,
        fields: vec![Field {
            name: "choice".to_string(),
            label: vec![Localized::new("en", "choice")],
            field_type: FieldType::Choice {
                default: items
                    .first()
                    .map(|item| item.value.clone())
                    .unwrap_or_default(),
                items,
            },
        }],
    }
}

fn item_error(problem: UsageProblem, item: &Item) -> Error {
    let (span, message) = match problem {
        UsageProblem::Limit if item.value().len() > limits::TEXT_BYTES => (
            item.value_span(),
            format!("a value has at most {} bytes", limits::TEXT_BYTES),
        ),
        UsageProblem::Limit => (
            item.label.span(),
            format!("a label has at most {} bytes", limits::TEXT_BYTES),
        ),
        UsageProblem::ChoiceItems if item.value().is_empty() => {
            (item.value_span(), "a value is not empty".to_string())
        }
        UsageProblem::ChoiceItems if item.label.is_empty() => {
            (item.label.span(), "a label is not empty".to_string())
        }
        _ => (
            item.value_span(),
            format!("another item already has the value `{}`", item.value()),
        ),
    };
    Error::new(span, message)
}

fn check(input: &DeriveInput, items: &[Item]) -> Result<()> {
    if items.is_empty() {
        return Err(Error::new(
            input.ident.span(),
            "a choice has at least one item",
        ));
    }
    if let Some(item) = items.get(limits::CHOICE_ITEMS) {
        return Err(Error::new(
            item.variant.ident.span(),
            format!("a choice has at most {} items", limits::CHOICE_ITEMS),
        ));
    }
    for end in 1..=items.len() {
        if let Err(problem) = check_usage(&usage(&items[..end]), None) {
            return Err(item_error(problem, &items[end - 1]));
        }
    }
    Ok(())
}

pub fn expand(input: &DeriveInput) -> Result<TokenStream> {
    let Data::Enum(data) = &input.data else {
        return Err(Error::new(
            input.ident.span(),
            "`Choice` is derived for an enum",
        ));
    };
    if !input.generics.params.is_empty() {
        return Err(Error::new(
            input.generics.span(),
            "a choice has no generic parameters",
        ));
    }
    let items = data.variants.iter().map(item).collect::<Result<Vec<_>>>()?;
    check(input, &items)?;

    let ident = &input.ident;
    let variants: Vec<_> = items.iter().map(|item| &item.variant.ident).collect();
    let values: Vec<_> = items.iter().map(Item::value).collect();
    let sdk = quote!(::drawing_function_sdk);
    let labels: Vec<_> = items.iter().map(|item| item.label.tokens(&sdk)).collect();
    Ok(quote! {
        impl #sdk::Choice for #ident {
            fn items() -> ::std::vec::Vec<#sdk::ChoiceItem> {
                ::std::vec![#(#sdk::ChoiceItem {
                    value: ::std::string::ToString::to_string(#values),
                    label: #labels,
                }),*]
            }

            fn value(&self) -> &'static str {
                match self {
                    #(Self::#variants => #values,)*
                }
            }

            fn from_value(value: &str) -> ::std::option::Option<Self> {
                match value {
                    #(#values => ::std::option::Option::Some(Self::#variants),)*
                    _ => ::std::option::Option::None,
                }
            }
        }
    })
}
