use calc_core::{
    CharView, HistoryBucket, ProgBase, ProgOp, ProgrammerState, WordSize, bucket_for,
    format_expression_localized, format_localized,
};

#[test]
fn programmer_base_conversion_word_size_and_bit_toggle_work() {
    let mut p = ProgrammerState::new();
    p.set_base(ProgBase::Hex);
    p.input_digit(0xF);
    p.input_digit(0xF);
    assert_eq!(p.format_in_base(ProgBase::Hex, ','), "FF");
    assert_eq!(p.format_in_base(ProgBase::Dec, ','), "255");
    assert_eq!(p.format_in_base(ProgBase::Oct, ','), "377");
    assert_eq!(p.format_in_base(ProgBase::Bin, ','), "1111 1111");

    // Switching to 8-bit signed interprets 0xFF as -1.
    p.cycle_word_size(); // 32
    p.cycle_word_size(); // 16
    p.cycle_word_size(); // 8
    assert_eq!(p.word_size, WordSize::Bit8);
    assert_eq!(p.format_in_base(ProgBase::Dec, ','), "−1");

    // Toggling bit 0 clears LSB -> 0xFE (-2 signed).
    p.toggle_bit(0);
    assert!(!p.bit(0));
    assert_eq!(p.format_in_base(ProgBase::Hex, ','), "FE");
    assert_eq!(p.format_in_base(ProgBase::Dec, ','), "−2");
}

#[test]
fn programmer_bitwise_shifts_flips_and_ascii_preview_work() {
    let mut p = ProgrammerState::new();
    p.set_base(ProgBase::Hex);
    p.input_digit(0x4);
    p.input_digit(0x1);
    p.cycle_char_view();
    assert_eq!(p.char_view, CharView::Ascii);
    let preview = p.char_preview().expect("0x41 is 'A'");
    assert_eq!(preview.text, "A");
    assert_eq!(preview.codepoint, 0x41);

    // 0x41 OR 0x20 = 0x61 ('a').
    p.set_op(ProgOp::Or);
    p.input_digit(0x2);
    p.input_digit(0x0);
    let hist = p
        .evaluate(1_750_000_000)
        .expect("should emit history entry");
    assert_eq!(hist.timestamp_unix_s, 1_750_000_000);
    assert_eq!(p.format_in_base(ProgBase::Hex, ','), "61");
    assert_eq!(hist.result, "61");

    // Rotate left / byte flip on 16-bit.
    p.clear_all();
    p.word_size = WordSize::Bit16;
    assert!(p.paste_text("0x1234"));
    p.byte_flip();
    assert_eq!(p.format_in_base(ProgBase::Hex, ','), "3412");
}

#[test]
fn history_date_buckets_and_expression_localization_match_mako() {
    let now = 1_750_000_000_i64;
    assert_eq!(bucket_for(now - 60, now), HistoryBucket::Today);
    assert_eq!(bucket_for(now - 86_400, now), HistoryBucket::Yesterday);
    assert_eq!(bucket_for(now - 86_400 * 4, now), HistoryBucket::Last7Days);
    assert_eq!(
        bucket_for(now - 86_400 * 15, now),
        HistoryBucket::Last30Days
    );
    assert_eq!(bucket_for(now - 86_400 * 60, now), HistoryBucket::Older);

    assert_eq!(
        format_expression_localized("10 + 5555", ',', '.'),
        "10+5.555"
    );
    assert_eq!(format_expression_localized("12 ÷ 5", ',', '.'), "12÷5");
    assert_eq!(
        format_expression_localized("2.4 − 6666", ',', '.'),
        "2,4−6.666"
    );
    // Hex values containing 'E' must never be mangled as scientific notation, and word ops keep spaces.
    assert_eq!(format_localized("DEADBEEF", ',', '.'), "DEADBEEF");
    assert_eq!(format_localized("FE", ',', '.'), "FE");
    assert_eq!(format_localized("1.789e24", ',', '.'), "1,789e24");
    assert_eq!(
        format_expression_localized("FF AND 0F", ',', '.'),
        "FF AND 0F"
    );
}
