use drawing_function_api::{check_svg_limits, limits};
use proptest::prelude::*;

const NAMES: [&str; 6] = ["g", "rect", "defs", "clipPath", "mask", "use"];
const DEFINING: [&str; 3] = ["defs", "clipPath", "mask"];

#[derive(Debug, Clone)]
struct Element {
    name: &'static str,
    attributes: String,
    children: Vec<Element>,
}

impl Element {
    fn source(&self) -> String {
        let children: String = self.children.iter().map(Self::source).collect();
        format!(
            "<{name}{attributes}>{children}</{name}>",
            name = self.name,
            attributes = self.attributes
        )
    }

    fn drawn(&self) -> u32 {
        1 + self
            .children
            .iter()
            .filter(|child| !DEFINING.contains(&child.name))
            .map(Self::drawn)
            .sum::<u32>()
    }
}

fn elements(attributes: BoxedStrategy<String>) -> impl Strategy<Value = Element> {
    let leaf =
        (prop::sample::select(&NAMES[..]), attributes.clone()).prop_map(|(name, attributes)| {
            Element {
                name,
                attributes,
                children: Vec::new(),
            }
        });
    leaf.prop_recursive(6, 200, 8, move |inner| {
        (
            prop::sample::select(&NAMES[..]),
            attributes.clone(),
            prop::collection::vec(inner, 0..8),
        )
            .prop_map(|(name, attributes, children)| Element {
                name,
                attributes,
                children,
            })
    })
}

fn document(body: &Element) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="10" height="10">{}</svg>"#,
        body.source()
    )
}

fn reference_attributes() -> BoxedStrategy<String> {
    let id = prop::sample::select(&["a", "b", "c", "d"][..]);
    let attribute = prop::sample::select(
        &[
            r#" id="{}""#,
            r##" xlink:href="#{}""##,
            r##" fill="url(#{})""##,
            r##" clip-path="url(#{})""##,
            r##" style="stroke:url(#{})""##,
            r##" mask="url(#{})""##,
        ][..],
    );
    prop::collection::vec((attribute, id), 0..3)
        .prop_map(|pairs| {
            pairs
                .into_iter()
                .map(|(attribute, id)| attribute.replace("{}", id))
                .collect()
        })
        .boxed()
}

proptest! {
    // 参照のないSVGの描く量は、定義をする要素の外の要素の数に等しい。
    #[test]
    fn the_amount_of_an_svg_without_references_is_the_number_of_drawn_elements(
        body in elements(Just(String::new()).boxed())
    ) {
        let body_amount = if DEFINING.contains(&body.name) { 0 } else { body.drawn() };
        prop_assert_eq!(check_svg_limits(&document(&body)), Ok(1 + body_amount));
    }

    // 参照のあるSVGでも、数える処理はpanicせず、返す描く量は上限を超えない。
    #[test]
    fn counting_svgs_with_references_never_panics_and_stays_within_the_limit(
        body in elements(reference_attributes())
    ) {
        if let Ok(amount) = check_svg_limits(&document(&body)) {
            prop_assert!(amount <= limits::SVG_DRAWING);
        }
    }

    // どんな文字列でも、数える処理はpanicせず、返す描く量は上限を超えない。
    #[test]
    fn counting_any_text_never_panics_and_stays_within_the_limit(text in ".{0,400}") {
        if let Ok(amount) = check_svg_limits(&text) {
            prop_assert!(amount <= limits::SVG_DRAWING);
        }
    }
}
