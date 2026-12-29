use calc_core::{BinaryOp, CalcEngine, ScientificOp, format_localized};

#[test]
fn floating_point_addition_and_locale_grouping_work() {
    let mut calc = CalcEngine::new();
    calc.input_digit('0');
    calc.input_decimal();
    calc.input_digit('1');
    calc.set_binary_op(BinaryOp::Add);
    calc.input_digit('0');
    calc.input_decimal();
    calc.input_digit('2');
    calc.evaluate(1_750_000_000);
    assert_eq!(calc.display(), "0.3");
    assert_eq!(format_localized("1234567.5", ',', '.'), "1.234.567,5");
    assert_eq!(format_localized("1234567.5", '.', ','), "1,234,567.5");
}

#[test]
fn clear_smart_clears_entry_first_then_all_clear() {
    let mut calc = CalcEngine::new();
    calc.input_digit('5');
    calc.set_binary_op(BinaryOp::Add);
    assert_eq!(calc.active_pending_op(), Some(BinaryOp::Add));
    calc.input_digit('9');
    assert_eq!(calc.active_pending_op(), None);
    assert!(calc.has_clearable_entry());
    calc.clear_smart();
    assert_eq!(calc.display(), "0");
    assert!(!calc.has_clearable_entry());
    calc.input_digit('3');
    calc.evaluate(1_750_000_000);
    assert_eq!(calc.display(), "8");
}

#[test]
fn parentheses_memory_and_factorial_work() {
    let mut calc = CalcEngine::new();
    calc.open_paren();
    calc.input_digit('2');
    calc.set_binary_op(BinaryOp::Add);
    calc.input_digit('3');
    calc.close_paren();
    calc.set_binary_op(BinaryOp::Mul);
    calc.input_digit('4');
    calc.evaluate(1_750_000_000);
    assert_eq!(calc.display(), "20");

    calc.memory_add();
    assert!(calc.has_memory());
    calc.clear_all();
    calc.memory_recall();
    assert_eq!(calc.display(), "20");
    calc.memory_clear();
    assert!(!calc.has_memory());

    calc.clear_all();
    calc.input_digit('5');
    calc.apply_scientific(ScientificOp::Factorial);
    assert_eq!(calc.display(), "120");
}

#[test]
fn scientific_extremes_and_division_by_zero_are_safe() {
    let mut calc = CalcEngine::new();
    calc.input_digit('9');
    calc.set_binary_op(BinaryOp::Div);
    calc.input_digit('0');
    calc.evaluate(1_750_000_000);
    assert!(calc.is_error());

    calc.clear_all();
    assert!(calc.paste_text("100"));
    calc.apply_scientific(ScientificOp::Exp);
    assert!(calc.display().contains('e'));

    calc.clear_all();
    assert!(calc.paste_text("90"));
    calc.apply_scientific(ScientificOp::Tan);
    assert!(calc.is_error());
}
