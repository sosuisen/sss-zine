use drawing_function_api::limits;

// 上限の値は、APIの文書の表と同じである。
#[test]
fn the_limits_are_the_values_of_the_api_document() {
    assert_eq!(limits::FUEL, 100_000_000);
    assert_eq!(limits::MEMORY_BYTES, 67_108_864);
    assert_eq!(limits::SVG_BYTES, 1_048_576);
    assert_eq!(limits::SVG_DEPTH, 100);
    assert_eq!(limits::FIELDS, 64);
    assert_eq!(limits::CHOICE_ITEMS, 256);
    assert_eq!(limits::TEXT_BYTES, 1024);
    assert_eq!(limits::TEXTS, 16);
}
