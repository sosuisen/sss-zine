use drawing_function_api::{FieldType, SliderSpan};

fn integer(min: i32, max: i32) -> FieldType {
    FieldType::Integer {
        min,
        max,
        default: min,
    }
}

fn float(min: f64, max: f64) -> FieldType {
    FieldType::Float {
        min,
        max,
        default: min,
    }
}

fn span(min: f64, max: f64, step: f64) -> Option<SliderSpan> {
    Some(SliderSpan { min, max, step })
}

// 整数のフィールドのスライダーは、最小値から、最大値と500の小さいほうまでで、幅が10より狭くても、1ずつ動く。
#[test]
fn integer_slider_runs_from_the_minimum_up_to_500_in_steps_of_1_even_when_narrow() {
    assert_eq!(integer(3, 20).slider_span(), span(3., 20., 1.));
    assert_eq!(integer(1, 5).slider_span(), span(1., 5., 1.));
    assert_eq!(integer(-5, 1000).slider_span(), span(-5., 500., 1.));
    assert_eq!(
        integer(i32::MIN, i32::MAX).slider_span(),
        span(f64::from(i32::MIN), 500., 1.)
    );
}

// 小数のフィールドのスライダーは、最小値から、最大値と500の小さいほうまでである。刻みは、その幅が10以上なら1、1以上なら0.1、それより狭ければ0.01である。
#[test]
fn float_slider_has_a_step_from_the_width_of_its_range() {
    assert_eq!(float(-20., 1000.).slider_span(), span(-20., 500., 1.));
    assert_eq!(float(0., 10.).slider_span(), span(0., 10., 1.));
    assert_eq!(float(0., 9.5).slider_span(), span(0., 9.5, 0.1));
    assert_eq!(float(0.5, 1.5).slider_span(), span(0.5, 1.5, 0.1));
    assert_eq!(float(0.1, 1.).slider_span(), span(0.1, 1., 0.01));
}

// 最小値が500以上の数のフィールド、最小値と最大値が同じか逆のフィールド、最小値か最大値が有限でないフィールド、数でないフィールドには、スライダーがない。
#[test]
fn field_without_a_slidable_range_or_number_has_no_slider() {
    assert_eq!(integer(500, 600).slider_span(), None);
    assert_eq!(integer(7, 7).slider_span(), None);
    assert_eq!(float(1., 1.).slider_span(), None);
    assert_eq!(float(f64::NEG_INFINITY, 1.).slider_span(), None);
    assert_eq!(float(f64::NAN, 1.).slider_span(), None);
    assert_eq!(float(0., f64::INFINITY).slider_span(), None);
    assert_eq!(float(0., f64::NAN).slider_span(), None);
    assert_eq!(integer(10, 5).slider_span(), None);
    assert_eq!(integer(501, 600).slider_span(), None);
    assert_eq!(float(500.5, 600.).slider_span(), None);
    assert_eq!(FieldType::Seed { default: None }.slider_span(), None);
    assert_eq!(
        FieldType::Color {
            default: "000000".to_string()
        }
        .slider_span(),
        None
    );
}
