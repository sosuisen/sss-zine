use color_picker::{TextField, is_field_key, use_shown_text};
use freya::{i18n::t, prelude::*};
use sss_zine_core::TextSelectedEvent;
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::{LetterSpacing, LineHeight, ObjectId};

use crate::{step_end::StepEnd, text_target::TextTarget, theme::input_colors};

const FIELD_WIDTH: f32 = 40.;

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
        StepEnd::new(self.store, self.dispatcher).use_on_blur([focus]);
        let setter = WritableSetter::new(field, move |text: String| {
            if *field.peek() == text {
                return;
            }
            if let Some((target, event)) = target.zip(kind.event(&text)) {
                target.send(event);
            }
            field.set(text);
        });

        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(8.)
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt(self.name.clone())
            .child(label().text(self.name.clone()))
            .child(TextField::new(
                Input::new(setter)
                    .a11y_id(focus)
                    .on_pre_key_down(is_field_key)
                    .theme_layout(crate::size_field::small_input_layout())
                    .enabled(target.is_some())
                    .theme_colors(input_colors(target.is_some()))
                    .maybe(kind == SpacingKind::LineHeight, |el| {
                        el.placeholder(t!("auto"))
                    })
                    .on_submit(move |_| focus.request_unfocus())
                    .width(Size::px(FIELD_WIDTH)),
            ))
            .child(label().text("%"))
            .child(label().text(kind.range()))
    }
}
