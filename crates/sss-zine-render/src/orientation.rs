use icu_properties::{CodePointMapData, props::VerticalOrientation};

pub(crate) fn orientation_of(character: char) -> VerticalOrientation {
    CodePointMapData::<VerticalOrientation>::new().get(character)
}
