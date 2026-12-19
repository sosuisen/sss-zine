use drawing_function_api as api;

wasmtime::component::bindgen!({ world: "drawing-function", path: "../drawing-function-api/wit" });

fn localized(texts: Vec<Localized>) -> Vec<api::Localized> {
    texts
        .into_iter()
        .map(|Localized { language, text }| api::Localized { language, text })
        .collect()
}

impl From<FieldType> for api::FieldType {
    fn from(field_type: FieldType) -> Self {
        match field_type {
            FieldType::Integer(IntegerSpec { min, max, default }) => {
                Self::Integer { min, max, default }
            }
            FieldType::Float(FloatSpec { min, max, default }) => Self::Float { min, max, default },
            FieldType::Choice(ChoiceSpec { items, default }) => Self::Choice {
                items: items
                    .into_iter()
                    .map(|ChoiceItem { value, label }| api::ChoiceItem {
                        value,
                        label: localized(label),
                    })
                    .collect(),
                default,
            },
            FieldType::Color(ColorSpec { default }) => Self::Color { default },
            FieldType::Seed(SeedSpec { default }) => Self::Seed { default },
        }
    }
}

impl From<UsageInfo> for api::UsageInfo {
    fn from(usage: UsageInfo) -> Self {
        Self {
            plugin_version: usage.plugin_version,
            fields: usage
                .fields
                .into_iter()
                .map(|Field { name, label, type_ }| api::Field {
                    name,
                    label: localized(label),
                    field_type: type_.into(),
                })
                .collect(),
        }
    }
}

impl From<&api::Argument> for Argument {
    fn from(argument: &api::Argument) -> Self {
        let value = match &argument.value {
            api::Value::Integer(value) => Value::Integer(*value),
            api::Value::Float(value) => Value::Float(*value),
            api::Value::Choice(value) => Value::Choice(value.clone()),
            api::Value::Color(value) => Value::Color(value.clone()),
            api::Value::Seed(value) => Value::Seed(*value),
        };
        Self {
            name: argument.name.clone(),
            value,
        }
    }
}

impl From<ValidationError> for api::ValidationError {
    fn from(error: ValidationError) -> Self {
        Self {
            name: error.name,
            message: localized(error.message),
        }
    }
}
