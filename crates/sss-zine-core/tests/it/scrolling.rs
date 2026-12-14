use sss_zine_core::{Event, Model, SheetSize, Zoom};

fn zoomed_model(view: (f32, f32)) -> Model {
    let mut model = Model::new(None);
    model.handle(Event::SheetSizeChosen(SheetSize::new(2000, 1000).unwrap()));
    model.handle(Event::ViewResized {
        width: view.0,
        height: view.1,
    });
    model.handle(Event::Zoomed {
        zoom: Zoom::Actual,
        anchor: Some((0., 0.)),
    });
    model
}

fn scroll(model: &mut Model, dx: f32, dy: f32) {
    model.handle(Event::Scrolled { dx, dy });
}

// 台紙が表示領域より大きいとき、表示を右へ100px、下へ50px動かすと、台紙は左へ100px、上へ50px動く。432px×332pxの領域で、100%の2000px×1000pxの台紙の左上は、(16, 16)から(-84, -34)になる。
#[test]
fn scrolling_moves_the_sheet_the_other_way() {
    let mut model = zoomed_model((432., 332.));
    assert_eq!(model.sheet_position(), Some((16., 16.)));

    scroll(&mut model, 100., 50.);

    assert_eq!(model.sheet_position(), Some((-84., -34.)));
}
