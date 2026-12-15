// クレートのWITは、APIの文書のWITと同じである。
#[test]
fn the_wit_is_the_one_of_the_api_document() {
    let document = include_str!("../../../../docs/drawing-function-api.md").replace("\r\n", "\n");
    let wit = include_str!("../../../drawing-function-api/wit/world.wit").replace("\r\n", "\n");
    let start = document.find("```wit\n").unwrap() + "```wit\n".len();
    let end = start + document[start..].find("```").unwrap();

    assert_eq!(wit, &document[start..end]);
}
