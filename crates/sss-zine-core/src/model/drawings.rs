use drawing_function_api::{Argument, FrameSize, UsageInfo, Value, limits};

use super::{Model, Selection, writing::Writing};
use crate::{
    AddDrawingFailure, DrawFailure, Drawing, DrawingFields, DrawingPanel, DrawingSelectedEvent,
    Effect, FileEffect, UsageFailure,
    drawing::{AddCall, PendingCall, arguments_of, input_values},
    resize::ResizeFrame,
    sheet_actions::SheetPlaces,
};
use sss_zine_document::{DrawingObject, Frame, Object, ObjectId};

impl Model {
    pub(super) fn choose_drawing_function(&mut self, plugin: String, random: u32) -> Vec<Effect> {
        assert!(
            self.sheet.is_some(),
            "contract: DrawingFunctionChosen must arrive after the sheet is made"
        );
        assert!(
            self.drawing_functions
                .iter()
                .any(|function| function.plugin == plugin),
            "contract: DrawingFunctionChosen must name a plugin that was read at start"
        );
        self.artist_acted();
        self.pending_call = Some(PendingCall::AddUsage {
            plugin: plugin.clone(),
            random,
        });
        vec![Effect::File(FileEffect::CallUsage {
            plugin,
            plugin_version: None,
        })]
    }

    pub(super) fn usage_returned(
        &mut self,
        result: Result<UsageInfo, UsageFailure>,
    ) -> Vec<Effect> {
        if self.dropped_usages > 0 {
            self.dropped_usages -= 1;
            return Vec::new();
        }
        match self.pending_call.take() {
            Some(PendingCall::AddUsage { plugin, random }) => {
                self.usage_returned_to_add(plugin, random, result)
            }
            Some(PendingCall::PanelUsage { id, random }) => {
                self.drawing_panel = match result {
                    Ok(usage) => {
                        let arguments = self.drawing(id).arguments();
                        Some(DrawingPanel::Fields(DrawingFields {
                            values: input_values(&usage.fields, arguments, random),
                            fields: usage.fields,
                            failure: None,
                        }))
                    }
                    Err(UsageFailure::Unusable) => Some(DrawingPanel::Unusable),
                    Err(UsageFailure::Incompatible) => Some(DrawingPanel::Incompatible),
                };
                Vec::new()
            }
            _ => panic!("contract: UsageReturned must arrive after CallUsage"),
        }
    }

    fn usage_returned_to_add(
        &mut self,
        plugin: String,
        random: u32,
        result: Result<UsageInfo, UsageFailure>,
    ) -> Vec<Effect> {
        let Ok(usage) = result else {
            self.add_drawing_failure = Some(AddDrawingFailure::Unusable);
            return Vec::new();
        };
        let values = input_values(&usage.fields, &[], random);
        let arguments = arguments_of(&usage.fields, &values);
        self.pending_call = Some(PendingCall::AddDraw(AddCall {
            plugin: plugin.clone(),
            plugin_version: usage.plugin_version,
            fields: usage.fields,
            arguments: arguments.clone(),
        }));
        vec![Effect::File(FileEffect::CallDraw {
            plugin,
            plugin_version: usage.plugin_version,
            arguments,
            frame: None,
        })]
    }

    pub(super) fn writing_of_returned_draw(&self) -> Writing {
        match self.pending_call {
            Some(PendingCall::PanelDraw { .. }) => Writing::Answer,
            Some(PendingCall::AddFramedDraw { .. }) => Writing::Once,
            Some(
                PendingCall::AddUsage { .. }
                | PendingCall::PanelUsage { .. }
                | PendingCall::AddDraw(_),
            )
            | None => Writing::Nothing,
        }
    }

    pub(super) fn drop_pending_call(&mut self) {
        match self.pending_call.take() {
            Some(PendingCall::AddUsage { .. } | PendingCall::PanelUsage { .. }) => {
                self.dropped_usages += 1;
            }
            Some(
                PendingCall::PanelDraw { .. }
                | PendingCall::AddDraw(_)
                | PendingCall::AddFramedDraw { .. },
            ) => self.dropped_draws += 1,
            None => {}
        }
    }

    pub(super) fn draw_returned(&mut self, result: Result<Drawing, DrawFailure>) -> Vec<Effect> {
        if self.dropped_draws > 0 {
            self.dropped_draws -= 1;
            return Vec::new();
        }
        match self.pending_call.take() {
            Some(PendingCall::PanelDraw { id, arguments }) => {
                self.panel_draw_returned(id, arguments, result);
                Vec::new()
            }
            Some(PendingCall::AddDraw(call)) => self.first_add_draw_returned(call, result),
            Some(PendingCall::AddFramedDraw { call, frame, svg }) => {
                self.add_drawing(call, frame, result.map_or(svg, |drawing| drawing.svg));
                Vec::new()
            }
            _ => panic!("contract: DrawReturned must arrive after CallDraw"),
        }
    }

    fn panel_draw_returned(
        &mut self,
        id: ObjectId,
        arguments: Vec<Argument>,
        result: Result<Drawing, DrawFailure>,
    ) {
        match result {
            Ok(Drawing { svg, .. }) => {
                if let Some(DrawingPanel::Fields(inputs)) = &mut self.drawing_panel
                    && arguments_of(&inputs.fields, &inputs.values) == arguments
                {
                    inputs.failure = None;
                }
                self.drawing_mut(id).set_drawn(arguments, svg);
                self.artist_acted();
            }
            Err(failure) => {
                if let Some(DrawingPanel::Fields(inputs)) = &mut self.drawing_panel {
                    inputs.failure = Some(failure);
                }
            }
        }
    }

    fn first_add_draw_returned(
        &mut self,
        call: AddCall,
        result: Result<Drawing, DrawFailure>,
    ) -> Vec<Effect> {
        let Drawing { svg, size } = match result {
            Ok(drawing) => drawing,
            Err(failure) => {
                self.add_drawing_failure = Some(AddDrawingFailure::Draw(failure));
                return Vec::new();
            }
        };
        let frame = (frame_side(size.width), frame_side(size.height));
        let effect = Effect::File(FileEffect::CallDraw {
            plugin: call.plugin.clone(),
            plugin_version: call.plugin_version,
            arguments: call.arguments.clone(),
            frame: FrameSize::new(f64::from(frame.0), f64::from(frame.1)),
        });
        self.pending_call = Some(PendingCall::AddFramedDraw { call, frame, svg });
        vec![effect]
    }

    fn add_drawing(&mut self, call: AddCall, (width, height): (u32, u32), svg: String) {
        let AddCall {
            plugin,
            plugin_version,
            fields,
            arguments,
        } = call;
        let sheet = self
            .sheet
            .as_mut()
            .expect("contract: a drawing is added only after the sheet is made");
        let center = sheet.center();
        let id = ObjectId::new(self.next_object_id);
        self.next_object_id += 1;
        let values = arguments
            .iter()
            .map(|argument| argument.value.clone())
            .collect();
        let frame = Frame::whole(
            (center.0 - width as f32 / 2.).round() as i64,
            (center.1 - height as f32 / 2.).round() as i64,
            i64::from(width),
            i64::from(height),
        );
        sheet.objects_mut().push(Object::Drawing(DrawingObject::new(
            id,
            plugin,
            plugin_version,
            arguments,
            svg,
            frame,
        )));
        self.select(Selection::DrawingSelected(id));
        self.drawing_panel = Some(DrawingPanel::Fields(DrawingFields {
            fields,
            values,
            failure: None,
        }));
        self.artist_acted();
    }

    fn drawing(&self, id: ObjectId) -> &DrawingObject {
        self.sheet
            .as_ref()
            .and_then(|sheet| {
                sheet
                    .objects()
                    .iter()
                    .find_map(|object| object.as_drawing().filter(|drawing| drawing.id() == id))
            })
            .expect("contract: the drawing is on the sheet")
    }

    fn drawing_mut(&mut self, id: ObjectId) -> &mut DrawingObject {
        self.sheet
            .as_mut()
            .and_then(|sheet| {
                sheet
                    .objects_mut()
                    .iter_mut()
                    .find_map(|object| match object {
                        Object::Drawing(drawing) if drawing.id() == id => Some(drawing),
                        _ => None,
                    })
            })
            .expect("contract: the drawing is on the sheet")
    }

    pub(super) fn click_drawing(&mut self, id: ObjectId, random: u32) -> Vec<Effect> {
        if self.selection == Selection::DrawingSelected(id) {
            return Vec::new();
        }
        let sheet = self
            .sheet
            .as_ref()
            .expect("contract: DrawingClicked must not arrive before the sheet is made");
        if !sheet
            .objects()
            .iter()
            .any(|object| object.as_drawing().is_some() && object.id() == id)
        {
            return Vec::new();
        }
        self.select(Selection::DrawingSelected(id));
        self.artist_acted();
        self.make_drawing_panel(id, random)
    }

    pub(super) fn make_drawing_panel(&mut self, id: ObjectId, random: u32) -> Vec<Effect> {
        let drawing = self.drawing(id);
        let Some(function) = self.drawing_function_of(drawing) else {
            self.drawing_panel = Some(DrawingPanel::Missing);
            return Vec::new();
        };
        let effect = Effect::File(FileEffect::CallUsage {
            plugin: function.plugin.clone(),
            plugin_version: Some(drawing.plugin_version()),
        });
        self.pending_call = Some(PendingCall::PanelUsage { id, random });
        vec![effect]
    }

    fn place_of_listed_plugin(&self, drawing: &DrawingObject) -> String {
        self.drawing_function_of(drawing)
            .expect("contract: the plugin of a drawing with inputs is in the list")
            .plugin
            .clone()
    }
}

/// The selected drawing, open to the events that need a selected drawing.
///
/// [`Model::selected_drawing_mut`] hands it out.
#[derive(Debug)]
pub struct SelectedDrawing<'a> {
    pub(super) model: &'a mut Model,
    pub(super) id: ObjectId,
}

impl SelectedDrawing<'_> {
    /// Handles an event from the screen, and returns what the outside must do next.
    ///
    /// # Panics
    ///
    /// Panics when no field has the name of [`DrawingSelectedEvent::ValueChanged`], and when
    /// its value does not fit the field.
    /// Panics when the ratio of [`DrawingSelectedEvent::Resized`] has a zero.
    /// Panics when the inputs are shown and no plugin of
    /// [`Model::drawing_functions`] has the file name of the plugin of the drawing.
    pub fn handle(&mut self, event: DrawingSelectedEvent) -> Vec<Effect> {
        let id = self.id;
        self.model.record(event.writing(id), |model| {
            SelectedDrawing { model, id }.apply(event)
        })
    }

    fn apply(&mut self, event: DrawingSelectedEvent) -> Vec<Effect> {
        match event {
            DrawingSelectedEvent::ValueChanged { name, value } => self.change_value(&name, value),
            DrawingSelectedEvent::Resized {
                handle,
                x,
                y,
                ratio,
                fixed,
            } => {
                assert!(
                    ratio.0 >= 1. && ratio.1 >= 1.,
                    "contract: the ratio of a resize has no zero"
                );
                let drawing = self.model.drawing_mut(self.id);
                let degrees = drawing.rotation().degrees();
                let frame =
                    drawing
                        .frame()
                        .resized_keeping_ratio(handle, (x, y), fixed, degrees, ratio);
                drawing.set_frame(frame);
                self.model.artist_acted();
                Vec::new()
            }
            DrawingSelectedEvent::ResizedFreely {
                handle,
                x,
                y,
                fixed,
            } => {
                let drawing = self.model.drawing_mut(self.id);
                let degrees = drawing.rotation().degrees();
                let frame = drawing.frame().resized(handle, (x, y), fixed, degrees);
                drawing.set_frame(frame);
                self.model.artist_acted();
                Vec::new()
            }
            DrawingSelectedEvent::ResizeEnded { from } => self.end_resize(from),
        }
    }

    fn end_resize(&mut self, from: (f64, f64)) -> Vec<Effect> {
        let drawing = self.model.drawing(self.id);
        let is_usable = matches!(self.model.drawing_panel, Some(DrawingPanel::Fields(_)));
        if !is_usable || (drawing.width(), drawing.height()) == from {
            return Vec::new();
        }
        let effect = Effect::File(FileEffect::CallDraw {
            plugin: self.model.place_of_listed_plugin(drawing),
            plugin_version: drawing.plugin_version(),
            arguments: drawing.arguments().to_vec(),
            frame: frame_size(drawing.width(), drawing.height()),
        });
        self.model.pending_call = Some(PendingCall::PanelDraw {
            id: self.id,
            arguments: drawing.arguments().to_vec(),
        });
        vec![effect]
    }

    fn change_value(&mut self, name: &str, value: Value) -> Vec<Effect> {
        let Some(DrawingPanel::Fields(inputs)) = &mut self.model.drawing_panel else {
            return Vec::new();
        };
        let index = inputs
            .fields
            .iter()
            .position(|field| field.name == name)
            .expect("contract: ValueChanged must name a field");
        assert!(
            inputs.fields[index].field_type.accepts(&value),
            "contract: the value of ValueChanged must fit the field"
        );
        inputs.values[index] = value;
        let arguments = arguments_of(&inputs.fields, &inputs.values);
        let drawing = self.model.drawing(self.id);
        let effect = Effect::File(FileEffect::CallDraw {
            plugin: self.model.place_of_listed_plugin(drawing),
            plugin_version: drawing.plugin_version(),
            arguments: arguments.clone(),
            frame: frame_size(drawing.width(), drawing.height()),
        });
        self.model.artist_acted();
        self.model.pending_call = Some(PendingCall::PanelDraw {
            id: self.id,
            arguments,
        });
        vec![effect]
    }
}

fn frame_side(length: f64) -> u32 {
    length
        .round()
        .clamp(limits::FRAME_SIZE_MIN, limits::FRAME_SIZE_MAX) as u32
}

fn frame_size(width: f64, height: f64) -> Option<FrameSize> {
    let (max, longer) = (limits::FRAME_SIZE_MAX, width.max(height));
    if longer <= max {
        return FrameSize::new(width, height);
    }
    let shrunk =
        |side: f64| ((side * max / longer * 100.).round() / 100.).max(limits::FRAME_SIZE_MIN);
    FrameSize::new(shrunk(width), shrunk(height))
}
