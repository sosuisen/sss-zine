use freya::prelude::*;

pub(crate) const FIELD_SIDE_PADDING: f32 = 6.;

pub(crate) fn widest_sample_space(
    mut width: State<f32>,
    side_padding: f32,
    samples: impl IntoIterator<Item = Element>,
) -> Rect {
    rect()
        .height(Size::px(0.))
        .on_sized(move |event: Event<SizedEventData>| {
            width.set_if_modified(event.area.width().ceil());
        })
        .overflow(Overflow::Clip)
        .padding((0., side_padding))
        .children(
            samples
                .into_iter()
                .map(|sample| rect().height(Size::px(0.)).child(sample).into_element()),
        )
}

pub(crate) fn line_sample_space(mut height: State<f32>) -> Rect {
    rect().height(Size::px(0.)).overflow(Overflow::Clip).child(
        rect()
            .on_sized(move |event: Event<SizedEventData>| {
                height.set_if_modified(event.area.height());
            })
            .child(hidden_label("0")),
    )
}

pub(crate) fn hidden_label(text: impl Into<String>) -> Label {
    label()
        .a11y_builder(|node| node.set_hidden())
        .text(text.into())
}
