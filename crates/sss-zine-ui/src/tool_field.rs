use freya::prelude::*;

pub(crate) fn tool_field(mut area: State<Area>, field: impl IntoElement) -> Rect {
    rect()
        .on_sized(move |event: Event<SizedEventData>| area.set_if_modified(event.visible_area))
        .child(field)
}
