use freya::prelude::*;
use sss_zine_core::{LetterSpacing, LineHeight, ObjectId, TextSelectedEvent};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::text_target::TextTarget;

pub(crate) const LETTER_SPACING: &str = "文字の間隔";
pub(crate) const LINE_HEIGHT: &str = "行の高さ";
const AUTO: &str = "自動";
const FIELD_WIDTH: f32 = 56.;

#[derive(PartialEq)]
pub(crate) struct SpacingField {
    pub(crate) name: &'static str,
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
        let mut field = use_state({
            let shown = shown.clone();
            move || shown
        });
        let is_focused = use_focus(self.focus)().is_focused();
        use_side_effect_with_deps(&(shown, is_focused), move |(shown, is_focused)| {
            if !is_focused {
                field.set_if_modified(shown.clone());
            }
        });
        let target = id.map(|id| TextTarget {
            id,
            store: self.store,
            dispatcher: self.dispatcher,
        });
        let kind = self.kind;
        let focus = self.focus;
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
            .a11y_alt(self.name)
            .child(label().text(self.name))
            .child(
                Input::new(setter)
                    .a11y_id(focus)
                    .enabled(target.is_some())
                    .maybe(kind == SpacingKind::LineHeight, |el| el.placeholder(AUTO))
                    .on_submit(move |_| focus.request_unfocus())
                    .width(Size::px(FIELD_WIDTH)),
            )
            .child(label().text("%"))
            .child(label().text(kind.range()))
    }
}
