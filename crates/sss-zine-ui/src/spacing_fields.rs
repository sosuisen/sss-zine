use color_picker::{is_field_key, use_shown_text};
use freya::{i18n::t, prelude::*};
use sss_zine_core::TextSelectedEvent;
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::{LetterSpacing, LineHeight, ObjectId};

use number_slider::SliderRange;

use crate::{
    fields::{number_field, with_unit},
    language::slider_button_name,
    step_end::StepEnd,
    text_target::TextTarget,
    theme::input_colors,
};

const FIELD_WIDTH: f32 = 40.;
const LINE_HEIGHT_SLIDER_MAX: i64 = 300;
const AUTO_SLIDER_VALUE: u32 = 100;

#[derive(PartialEq)]
pub(crate) struct SpacingField {
    pub(crate) name: String,
    pub(crate) kind: SpacingKind,
    pub(crate) selected: Option<(ObjectId, SpacingValue)>,
    pub(crate) focus: AccessibilityId,
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum SpacingKind {
    LetterSpacing,
    LineHeight,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum SpacingValue {
    LetterSpacing(LetterSpacing),
    LineHeight(LineHeight),
}

impl SpacingValue {
    fn slider_value(self) -> i64 {
        match self {
            Self::LetterSpacing(spacing) => i64::from(spacing.get()),
            Self::LineHeight(height) => i64::from(height.get().unwrap_or(AUTO_SLIDER_VALUE)),
        }
    }

    fn text(self) -> String {
        match self {
            Self::LetterSpacing(spacing) => spacing.get().to_string(),
            Self::LineHeight(height) => height
                .get()
                .map(|percent| percent.to_string())
                .unwrap_or_default(),
        }
    }
}

impl SpacingKind {
    fn slider_range(self) -> SliderRange {
        match self {
            Self::LetterSpacing => {
                SliderRange::whole(i64::from(LetterSpacing::MIN), i64::from(LetterSpacing::MAX))
            }
            Self::LineHeight => {
                SliderRange::whole(i64::from(LineHeight::MIN), LINE_HEIGHT_SLIDER_MAX)
            }
        }
    }

    fn range(self) -> String {
        match self {
            Self::LetterSpacing => format!("({}%-{}%)", LetterSpacing::MIN, LetterSpacing::MAX),
            Self::LineHeight => format!("({}%-{}%)", LineHeight::MIN, LineHeight::MAX),
        }
    }

    fn event(self, text: &str) -> Option<TextSelectedEvent> {
        match self {
            Self::LetterSpacing => LetterSpacing::parse(text)
                .ok()
                .map(TextSelectedEvent::LetterSpacingChanged),
            Self::LineHeight => LineHeight::parse(text)
                .ok()
                .map(TextSelectedEvent::LineHeightChanged),
        }
    }
}

impl Component for SpacingField {
    fn render(&self) -> impl IntoElement {
        let shown = self
            .selected
            .map(|(_, value)| value.text())
            .unwrap_or_default();
        let id = self.selected.map(|(id, _)| id);
        let mut field = use_shown_text(shown, self.focus);
        let target = id.map(|id| TextTarget {
            id,
            store: self.store,
            dispatcher: self.dispatcher,
        });
        let kind = self.kind;
        let focus = self.focus;
        let step_end = StepEnd::new(self.store, self.dispatcher);
        step_end.use_on_blur([focus], self.selected);
        let send_text = move |text: &str| {
            if let Some((target, event)) = target.zip(kind.event(text)) {
                target.send(event);
            }
        };
        let setter = WritableSetter::new(field, move |text: String| {
            if *field.peek() == text {
                return;
            }
            send_text(&text);
            field.set(text);
        });
        let enabled = target.is_some();
        let field = number_field(
            setter,
            focus,
            kind.slider_range(),
            EventHandler::new(move |value: f64| send_text(&value.to_string())),
            |input| {
                input
                    .theme_layout(crate::size_field::small_input_layout())
                    .enabled(enabled)
                    .theme_colors(input_colors(enabled))
                    .maybe(kind == SpacingKind::LineHeight, |el| {
                        el.placeholder(t!("auto"))
                    })
                    .on_submit(move |_| focus.request_unfocus())
                    .width(Size::px(FIELD_WIDTH))
            },
        )
        .name(self.name.clone())
        .button_name(slider_button_name(&self.name))
        .value(
            self.selected
                .map_or(0., |(_, value)| value.slider_value() as f64),
        )
        .on_pre_key_down(is_field_key)
        .on_step_ended(step_end.handler())
        .enabled(enabled);

        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(8.)
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt(self.name.clone())
            .child(label().text(self.name.clone()))
            .child(with_unit(field, "%"))
            .child(label().text(kind.range()))
    }
}
