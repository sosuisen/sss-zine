// 属性がAPIの決まりに合わない描画関数は、コンパイルが止まり、エラーは、決まりに合わない属性を指す。
#[test]
fn a_drawing_function_that_breaks_a_rule_does_not_compile_and_the_error_points_at_the_attribute() {
    trybuild::TestCases::new().compile_fail("tests/compile_fail/*.rs");
}
