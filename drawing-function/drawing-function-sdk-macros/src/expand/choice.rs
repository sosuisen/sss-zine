use drawing_function_api::{
    ChoiceItem, Field, FieldType, UsageInfo, UsageProblem, check_usage, limits,
};
use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{Attribute, Data, DeriveInput, Error, Fields, LitStr, Result, Variant};

struct Item<'a> {
    variant: &'a Variant,
    label: LitStr,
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
            label: self.label.value(),
        }
    }

    fn value_span(&self) -> Span {
        self.value
            .as_ref()
            .map_or_else(|| self.variant.ident.span(), LitStr::span)
    }
}

fn only_one(attributes: &[&Attribute], name: &str) -> Result<Option<LitStr>> {
    match attributes {
        [] => Ok(None),
        [attribute] => attribute.parse_args::<LitStr>().map(Some),
        [_, again, ..] => Err(Error::new(
            again.span(),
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
    let label = only_one(&named("label"), "label")?.ok_or_else(|| {
        Error::new(
            variant.ident.span(),
            "an item of a choice needs `#[label(\"...\")]`",
        )
    })?;
    let value = only_one(&named("value"), "value")?;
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
            label: "choice".to_string(),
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

fn item_error(problem: UsageProblem, index: usize, items: &[Item]) -> Error {
    let item = &items[index];
    let (span, message) = match problem {
        UsageProblem::Limit if index >= limits::CHOICE_ITEMS => (
            item.variant.ident.span(),
            format!("a choice has at most {} items", limits::CHOICE_ITEMS),
        ),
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
        UsageProblem::ChoiceItems if item.label.value().is_empty() => {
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
    for end in 1..=items.len() {
        if let Err(problem) = check_usage(&usage(&items[..end]), None) {
            return Err(item_error(problem, end - 1, items));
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
    let labels: Vec<_> = items.iter().map(|item| item.label.value()).collect();
    let sdk = quote!(::drawing_function_sdk);
    Ok(quote! {
        impl #sdk::Choice for #ident {
            fn items() -> ::std::vec::Vec<#sdk::ChoiceItem> {
                ::std::vec![#(#sdk::ChoiceItem {
                    value: ::std::string::ToString::to_string(#values),
                    label: ::std::string::ToString::to_string(#labels),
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
