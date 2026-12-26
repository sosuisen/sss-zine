use drawing_function_api::{
    ChoiceItem, Field, FieldType, Localized, UsageInfo, UsageProblem, check_usage, is_namespace,
    limits,
};
use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{Attribute, Data, DeriveInput, Error, Expr, Fields, Ident, LitStr, Result, Type};

use super::label::Label;
use super::literal;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Integer,
    Float,
    Choice,
    Color,
    Seed,
}

impl Kind {
    fn of(ty: &Type) -> Self {
        let path = match ty {
            Type::Group(group) => return Self::of(&group.elem),
            Type::Paren(paren) => return Self::of(&paren.elem),
            Type::Path(path) => path,
            _ => return Self::Choice,
        };
        let last = path.path.segments.last();
        match last.map(|segment| segment.ident.to_string()).as_deref() {
            Some("i32") => Self::Integer,
            Some("f64") => Self::Float,
            Some("Color") => Self::Color,
            Some("Seed") => Self::Seed,
            _ => Self::Choice,
        }
    }

    fn described(self) -> &'static str {
        match self {
            Self::Integer => "an integer field",
            Self::Float => "a float field",
            Self::Choice => "a choice field",
            Self::Color => "a color field",
            Self::Seed => "a seed field",
        }
    }

    fn keys(self) -> &'static [&'static str] {
        match self {
            Self::Integer | Self::Float => &["label", "name", "min", "max", "default"],
            Self::Choice | Self::Color | Self::Seed => &["label", "name", "default"],
        }
    }

    fn required(self) -> &'static [&'static str] {
        match self {
            Self::Integer | Self::Float => &["label", "min", "max", "default"],
            Self::Choice | Self::Color => &["label", "default"],
            Self::Seed => &["label"],
        }
    }
}

type Nested = (Ident, Label);

struct Entry {
    key: Ident,
    value: Expr,
}

// The entries of an attribute, and the texts given as `key(en = "...", ...)` for the keys of
// `nested`, each with what it is in the errors. Such texts are also an entry, with an empty value.
fn entries(attribute: &Attribute, nested: &[(&str, &str)]) -> Result<(Vec<Entry>, Vec<Nested>)> {
    let mut entries: Vec<Entry> = Vec::new();
    let mut labels = Vec::new();
    attribute.parse_nested_meta(|meta| {
        let key = meta.path.require_ident()?.clone();
        if entries.iter().any(|entry| entry.key == key) {
            return Err(meta.error(format!("`{key}` is given twice")));
        }
        let kind = nested
            .iter()
            .find(|(nested_key, _)| key == nested_key)
            .map(|(_, kind)| *kind);
        let value = match kind {
            Some(kind) if meta.input.peek(syn::token::Paren) => {
                labels.push((key.clone(), Label::of_nested(&meta, kind)?));
                Expr::Verbatim(TokenStream::new())
            }
            _ => meta.value()?.parse()?,
        };
        entries.push(Entry { key, value });
        Ok(())
    })?;
    Ok((entries, labels))
}

fn label_of(labels: Vec<Nested>, entries: &[Entry], key: &str) -> Result<Option<Label>> {
    if let Some((_, label)) = labels.into_iter().find(|(ident, _)| ident == key) {
        return Ok(Some(label));
    }
    find(entries, key)
        .map(|value| literal::string(value).map(Label::english))
        .transpose()
}

fn find<'a>(entries: &'a [Entry], key: &str) -> Option<&'a Expr> {
    entries
        .iter()
        .find(|entry| entry.key == key)
        .map(|entry| &entry.value)
}

fn single<'a>(attributes: &'a [Attribute], name: &str, missing: Error) -> Result<&'a Attribute> {
    let mut found = attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident(name));
    match (found.next(), found.next()) {
        (Some(attribute), None) => Ok(attribute),
        (Some(_), Some(again)) => Err(Error::new_spanned(
            again,
            format!("`#[{name}(...)]` is given twice"),
        )),
        (None, _) => Err(missing),
    }
}

const FUNCTION_KEYS: [&str; 4] = ["namespace", "name", "description", "plugin_version"];

struct Function {
    namespace: LitStr,
    name: Label,
    description: Option<Label>,
    plugin_version: u32,
    version_span: Span,
}

fn function(input: &DeriveInput) -> Result<Function> {
    let missing = Error::new(
        input.ident.span(),
        "the struct needs `#[drawing_function(namespace = \"...\", name = \"...\", plugin_version = 1)]`",
    );
    let attribute = single(&input.attrs, "drawing_function", missing)?;
    let (entries, labels) = entries(
        attribute,
        &[("name", "a name"), ("description", "a description")],
    )?;
    if let Some(entry) = entries
        .iter()
        .find(|entry| !FUNCTION_KEYS.contains(&&*entry.key.to_string()))
    {
        return Err(Error::new(
            entry.key.span(),
            format!("`{}` is not an attribute of a drawing function", entry.key),
        ));
    }
    let required = |key: &str| {
        find(&entries, key).ok_or_else(|| {
            Error::new_spanned(attribute, format!("a drawing function needs `{key}`"))
        })
    };
    let version = required("plugin_version")?;
    required("name")?;
    let namespace = literal::string(required("namespace")?)?;
    let (name, description): (Vec<_>, Vec<_>) =
        labels.into_iter().partition(|(key, _)| key == "name");
    Ok(Function {
        namespace,
        name: label_of(name, &entries, "name")?.expect("the name is required"),
        description: label_of(description, &entries, "description")?,
        plugin_version: literal::unsigned(version)?,
        version_span: version.span(),
    })
}

fn check_texts(label: &Label, empty: &str) -> Result<()> {
    if label.is_too_long() {
        return Err(Error::new(
            label.span(),
            format!(
                "a name or a description has at most {} bytes",
                limits::TEXT_BYTES
            ),
        ));
    }
    if label.is_empty() {
        return Err(Error::new(label.span(), empty));
    }
    Ok(())
}

fn check_function(function: &Function) -> Result<()> {
    if !is_namespace(&function.namespace.value()) {
        return Err(Error::new_spanned(
            &function.namespace,
            format!(
                "a namespace has 1 to {} lower-case letters, digits and `-`, and no `-` at its start or its end",
                limits::NAMESPACE_BYTES
            ),
        ));
    }
    check_texts(
        &function.name,
        "the name of a drawing function is not empty",
    )?;
    if let Some(description) = &function.description {
        check_texts(
            description,
            "the description of a drawing function is not empty",
        )?;
    }
    let usage = UsageInfo {
        plugin_version: function.plugin_version,
        fields: Vec::new(),
    };
    check_usage(&usage, None)
        .map_err(|_| Error::new(function.version_span, "the plugin version is 1 or more"))
}

struct Declared<'a> {
    ident: &'a Ident,
    ty: &'a Type,
    kind: Kind,
    entries: Vec<Entry>,
    label: Label,
    api: Field,
}

impl Declared<'_> {
    fn error_at(&self, key: &str, message: String) -> Error {
        match find(&self.entries, key) {
            Some(value) => Error::new_spanned(value, message),
            None => Error::new(self.ident.span(), message),
        }
    }

    fn not_finite(&self) -> &'static str {
        ["min", "max"]
            .into_iter()
            .find(|key| {
                find(&self.entries, key)
                    .and_then(|value| literal::float(value).ok())
                    .is_some_and(|value| !value.is_finite())
            })
            .unwrap_or("default")
    }

    fn value(&self, key: &str) -> Option<&Expr> {
        find(&self.entries, key)
    }
}

fn field_type(kind: Kind, entries: &[Entry]) -> Result<FieldType> {
    let given = |key: &str| find(entries, key).expect("required keys are given");
    Ok(match kind {
        Kind::Integer => FieldType::Integer {
            min: literal::integer(given("min"))?,
            max: literal::integer(given("max"))?,
            default: literal::integer(given("default"))?,
        },
        Kind::Float => FieldType::Float {
            min: literal::float(given("min"))?,
            max: literal::float(given("max"))?,
            default: literal::float(given("default"))?,
        },
        Kind::Choice => FieldType::Choice {
            items: vec![ChoiceItem {
                value: "item".to_string(),
                label: vec![Localized::new("en", "item")],
            }],
            default: "item".to_string(),
        },
        Kind::Color => FieldType::Color {
            default: literal::string(given("default"))?.value(),
        },
        Kind::Seed => FieldType::Seed {
            default: find(entries, "default")
                .map(literal::unsigned)
                .transpose()?,
        },
    })
}

fn declared(field: &syn::Field) -> Result<Declared<'_>> {
    let ident = field.ident.as_ref().expect("the fields have names");
    let missing = Error::new(
        ident.span(),
        "a field needs `#[field(label(en = \"...\", ja = \"...\"), ...)]`",
    );
    let (entries, labels) = entries(
        single(&field.attrs, "field", missing)?,
        &[("label", "a label")],
    )?;
    let kind = Kind::of(&field.ty);
    if let Some(entry) = entries
        .iter()
        .find(|entry| !kind.keys().contains(&&*entry.key.to_string()))
    {
        return Err(Error::new(
            entry.key.span(),
            format!(
                "`{}` is not an attribute of {}",
                entry.key,
                kind.described()
            ),
        ));
    }
    if let Some(key) = kind
        .required()
        .iter()
        .find(|key| find(&entries, key).is_none())
    {
        return Err(Error::new(
            ident.span(),
            format!("{} needs `{key}`", kind.described()),
        ));
    }
    let name = match find(&entries, "name") {
        Some(name) => literal::string(name)?.value(),
        None => ident.unraw().to_string(),
    };
    let label = label_of(labels, &entries, "label")?.expect("the label is required");
    let api = Field {
        name,
        label: label.api(),
        field_type: field_type(kind, &entries)?,
    };
    Ok(Declared {
        ident,
        ty: &field.ty,
        kind,
        entries,
        label,
        api,
    })
}

fn field_error(problem: UsageProblem, field: &Declared) -> Error {
    let (key, message) = match problem {
        UsageProblem::Limit if field.api.name.len() > limits::TEXT_BYTES => (
            "name",
            format!("a field name has at most {} bytes", limits::TEXT_BYTES),
        ),
        UsageProblem::Limit => {
            return Error::new(
                field.label.span(),
                format!("a label has at most {} bytes", limits::TEXT_BYTES),
            );
        }
        UsageProblem::FieldName if field.api.name.is_empty() => {
            ("name", "a field name is not empty".to_string())
        }
        UsageProblem::FieldName => (
            "name",
            format!("another field already has the name `{}`", field.api.name),
        ),
        UsageProblem::FieldLabel => {
            return Error::new(field.label.span(), "a label is not empty");
        }
        UsageProblem::Range => ("min", "`min` is above `max`".to_string()),
        UsageProblem::NotFinite => (
            field.not_finite(),
            "the limits and the default of a float field are finite".to_string(),
        ),
        _ if field.kind == Kind::Color => (
            "default",
            "a color is 6 hex digits: red, green and blue".to_string(),
        ),
        _ => ("default", "the default is from `min` to `max`".to_string()),
    };
    field.error_at(key, message)
}

fn check_fields(fields: &[Declared]) -> Result<()> {
    if let Some(field) = fields.get(limits::FIELDS) {
        return Err(Error::new(
            field.ident.span(),
            format!("a drawing function has at most {} fields", limits::FIELDS),
        ));
    }
    for end in 1..=fields.len() {
        let usage = UsageInfo {
            plugin_version: 1,
            fields: fields[..end]
                .iter()
                .map(|field| field.api.clone())
                .collect(),
        };
        if let Err(problem) = check_usage(&usage, None) {
            return Err(field_error(problem, &fields[end - 1]));
        }
    }
    Ok(())
}

fn definition(field: &Declared, sdk: &TokenStream) -> TokenStream {
    let ty = field.ty;
    let field_type = match &field.api.field_type {
        FieldType::Integer { min, max, default } => {
            quote!(#sdk::FieldType::Integer { min: #min, max: #max, default: #default })
        }
        FieldType::Float { min, max, default } => {
            quote!(#sdk::FieldType::Float { min: #min, max: #max, default: #default })
        }
        FieldType::Choice { .. } => {
            let default = field.value("default").expect("a choice has a default");
            let items = quote_spanned!(ty.span()=> <#ty as #sdk::Choice>::items());
            let default = quote_spanned!(default.span()=> {
                let default: #ty = #default;
                ::std::string::ToString::to_string(#sdk::Choice::value(&default))
            });
            quote!(#sdk::FieldType::Choice { items: #items, default: #default })
        }
        FieldType::Color { default } => {
            quote!(#sdk::FieldType::Color { default: ::std::string::ToString::to_string(#default) })
        }
        FieldType::Seed {
            default: Some(seed),
        } => {
            quote!(#sdk::FieldType::Seed { default: ::std::option::Option::Some(#seed) })
        }
        FieldType::Seed { default: None } => {
            quote!(#sdk::FieldType::Seed { default: ::std::option::Option::None })
        }
    };
    let name = &field.api.name;
    let label = field.label.tokens(sdk);
    quote! {
        #sdk::Field {
            name: ::std::string::ToString::to_string(#name),
            label: #label,
            field_type: #field_type,
        }
    }
}

fn converted(ty: &Type, sdk_type: &TokenStream, value: &TokenStream) -> TokenStream {
    let convert = quote_spanned!(ty.span()=> let convert: fn(#sdk_type) -> #ty = |value| value;);
    quote!({
        #convert
        convert(#value)
    })
}

fn reading(field: &Declared, sdk: &TokenStream) -> TokenStream {
    let ident = field.ident;
    let name = &field.api.name;
    let ty = field.ty;
    let value = match field.kind {
        Kind::Integer => quote!(#sdk::arguments::integer(values, #name)?),
        Kind::Float => quote!(#sdk::arguments::float(values, #name)?),
        Kind::Choice => quote!(
            <#ty as #sdk::Choice>::from_value(#sdk::arguments::choice(values, #name)?)?
        ),
        Kind::Color => converted(
            ty,
            &quote!(#sdk::Color),
            &quote!(#sdk::arguments::color(values, #name)?),
        ),
        Kind::Seed => converted(
            ty,
            &quote!(#sdk::Seed),
            &quote!(#sdk::arguments::seed(values, #name)?),
        ),
    };
    quote!(#ident: #value)
}

fn names(input: &DeriveInput, fields: &[Declared], sdk: &TokenStream) -> TokenStream {
    let ident = &input.ident;
    let visibility = &input.vis;
    let names = format_ident!("{}Fields", ident);
    let idents: Vec<_> = fields.iter().map(|field| field.ident).collect();
    let api_names: Vec<_> = fields.iter().map(|field| &field.api.name).collect();
    let struct_doc = format!("The names of the fields of [`{ident}`].");
    let field_docs = api_names.iter().map(|name| format!("The field `{name}`."));
    quote! {
        #[doc = #struct_doc]
        #[allow(dead_code)]
        #visibility struct #names {
            #(#[doc = #field_docs] pub #idents: #sdk::FieldName,)*
        }

        #[allow(dead_code)]
        impl #ident {
            /// The names of the fields, for the validation errors of the fields.
            #visibility const FIELD: #names = #names {
                #(#idents: #sdk::FieldName::new(#api_names),)*
            };
        }
    }
}

pub fn expand(input: &DeriveInput) -> Result<TokenStream> {
    let Data::Struct(data) = &input.data else {
        return Err(Error::new(
            input.ident.span(),
            "`Arguments` is derived for a struct",
        ));
    };
    let Fields::Named(named) = &data.fields else {
        return Err(Error::new(
            input.ident.span(),
            "the fields of the arguments have names",
        ));
    };
    if !input.generics.params.is_empty() {
        return Err(Error::new(
            input.generics.span(),
            "the arguments have no generic parameters",
        ));
    }
    let function = function(input)?;
    check_function(&function)?;
    let fields = named
        .named
        .iter()
        .map(declared)
        .collect::<Result<Vec<_>>>()?;
    check_fields(&fields)?;

    let sdk = quote!(::drawing_function_sdk);
    let ident = &input.ident;
    let namespace = &function.namespace;
    let name = function.name.constant(&sdk);
    let description = function
        .description
        .map_or_else(|| quote!(&[]), |description| description.constant(&sdk));
    let plugin_version = function.plugin_version;
    let definitions = fields.iter().map(|field| definition(field, &sdk));
    let readings = fields.iter().map(|field| reading(field, &sdk));
    let names = names(input, &fields, &sdk);
    Ok(quote! {
        impl #sdk::Arguments for #ident {
            const NAMESPACE: &'static str = #namespace;
            const NAME: &'static [#sdk::Text] = #name;
            const DESCRIPTION: &'static [#sdk::Text] = #description;
            const PLUGIN_VERSION: u32 = #plugin_version;

            fn fields() -> ::std::vec::Vec<#sdk::Field> {
                ::std::vec![#(#definitions),*]
            }

            fn read(values: &[#sdk::Argument]) -> ::std::option::Option<Self> {
                ::std::option::Option::Some(Self { #(#readings),* })
            }
        }

        #names
    })
}
