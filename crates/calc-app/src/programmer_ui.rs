use calc_core::{CharView, ProgBase, ProgrammerState};
use mako_core::Edges;
use mako_theme::{ButtonRole, SurfaceRole};
use mako_ui::{Align, Element, FontWeight, Justify, Label, LayoutStyle, TextAlign, ViewContext};

use crate::app::{CalcMessage, ProgMsg};
use crate::i18n::{localize_prog_expression, strings};
use crate::prog_keypad::build_prog_keypad;

const PROG_DISPLAY_SIZES: [f32; 5] = [34.0, 30.0, 26.0, 22.0, 18.0];
const PROG_INNER_W: f32 = 492.0;

/// Builds Mako's complete Programmer calculator view (`516×456` / `516×526` DIP with 64-bit panel).
pub(crate) fn build_programmer_view(
    prog: &ProgrammerState,
    ctx: &ViewContext<'_>,
) -> Element<CalcMessage> {
    let mut items = vec![
        build_prog_display(prog, ctx),
        build_base_cards(prog, ctx),
        build_toggle_strip(prog, ctx),
    ];
    if prog.show_binary {
        items.push(build_binary_panel(prog, ctx));
    }
    items.push(build_prog_keypad(prog, ctx));

    Element::vstack(items)
        .id("calc-prog-main")
        .style(
            LayoutStyle::default()
                .width(PROG_INNER_W)
                .gap(8.0)
                .align(Align::Stretch),
        )
        .into_element()
}

fn build_prog_display(prog: &ProgrammerState, ctx: &ViewContext<'_>) -> Element<CalcMessage> {
    let s = strings(ctx.locale);
    let value_str = if prog.error {
        s.error_label.to_string()
    } else {
        prog.format_in_base(prog.base, s.thousands_sep)
    };

    let mut prim_row = Vec::new();
    if let Some(preview) = prog.char_preview() {
        let preview_text: &str = if preview.is_control {
            s.prog_control
        } else {
            preview.text.as_str()
        };
        let badge_txt = if prog.char_view == CharView::Unicode {
            format!("{} U+{:04X}", preview_text, preview.codepoint)
        } else {
            format!("{} 0x{:02X}", preview_text, preview.codepoint)
        };
        let mut lbl = Label::new(badge_txt)
            .id("prog-char-badge")
            .font_size(10.5)
            .align(TextAlign::Center)
            .style(LayoutStyle::default().height(24.0));
        if preview.is_control {
            lbl = lbl.color(ctx.theme().palette.accent);
        }
        prim_row.push(
            Element::panel(SurfaceRole::Card, lbl.into_element())
                .style(
                    LayoutStyle::default()
                        .width(86.0)
                        .height(26.0)
                        .padding(Edges::xy(6.0, 0.0)),
                )
                .into_element(),
        );
    }
    prim_row.push(
        Label::new(value_str)
            .id("display-value")
            .font_size(34.0)
            .align(TextAlign::Right)
            .fade_left(24.0)
            .quantized_sizes(&PROG_DISPLAY_SIZES)
            .style(LayoutStyle::default().height(36.0).grow(1.0))
            .into_element(),
    );

    let boxed = ctx.theme().chrome.show_display_box;
    let pad = if boxed {
        Edges::xy(10.0, 6.0)
    } else {
        Edges::xy(4.0, 0.0)
    };
    let inner = Element::vstack(vec![
        Label::new(localize_prog_expression(prog.expression(), s))
            .id("display-expr")
            .font_size(12.5)
            .align(TextAlign::Right)
            .secondary()
            .style(LayoutStyle::default().height(16.0))
            .into_element(),
        Element::hstack(prim_row)
            .style(LayoutStyle::default().gap(8.0).align(Align::Center))
            .into_element(),
    ])
    .style(LayoutStyle::default().justify(Justify::End))
    .into_element();

    Element::panel(SurfaceRole::Inset, inner)
        .id("display-panel")
        .style(LayoutStyle::default().padding(pad))
        .into_element()
}

fn build_base_cards(prog: &ProgrammerState, ctx: &ViewContext<'_>) -> Element<CalcMessage> {
    let s = strings(ctx.locale);
    let card_w = (PROG_INNER_W - 8.0) * 0.5;
    let cards = [
        (ProgBase::Hex, "prog-base-hex", s.prog_base_hex),
        (ProgBase::Dec, "prog-base-dec", s.prog_base_dec),
        (ProgBase::Oct, "prog-base-oct", s.prog_base_oct),
        (ProgBase::Bin, "prog-base-bin", s.prog_base_bin),
    ]
    .into_iter()
    .map(|(base, id, tag)| {
        let val = prog.format_in_base(base, s.thousands_sep);
        let sz = if val.len() > 22 { 9.5 } else { 11.0 };
        Element::button(id, val, CalcMessage::Prog(ProgMsg::SetBase(base)))
            .left_tag(tag)
            .role(ButtonRole::Card)
            .font_size(sz)
            .selected(prog.base == base)
            .into_element()
    })
    .collect();

    Element::grid(2, card_w, 26.0, cards)
        .id("prog-base-grid")
        .gap(8.0)
        .into_element()
}

fn build_toggle_strip(prog: &ProgrammerState, ctx: &ViewContext<'_>) -> Element<CalcMessage> {
    let s = strings(ctx.locale);
    let word_lbl = s
        .prog_word_bits
        .replace("{}", &prog.word_size.bits().to_string());
    let signed_lbl = if prog.signed {
        s.prog_signed
    } else {
        s.prog_unsigned
    };
    let char_lbl = match prog.char_view {
        CharView::Off => s.prog_char_off,
        CharView::Ascii => s.prog_ascii,
        CharView::Unicode => s.prog_unicode,
    };
    let bin_lbl = if prog.show_binary {
        s.prog_hide_binary
    } else {
        s.prog_show_binary
    };

    let strip_btn = |id: &str, lbl: &str, w: f32, active: bool, disabled: bool, msg: ProgMsg| {
        Element::button(id, lbl, CalcMessage::Prog(msg))
            .role(if active {
                ButtonRole::Primary
            } else {
                ButtonRole::Secondary
            })
            .font_size(10.5)
            .font_weight(FontWeight::Semibold)
            .disabled(disabled)
            .style(LayoutStyle::default().width(w).height(24.0))
            .into_element()
    };

    Element::hstack(vec![
        strip_btn(
            "prog-not",
            s.prog_not,
            48.0,
            false,
            false,
            ProgMsg::BitwiseNot,
        ),
        strip_btn(
            "prog-neg",
            "+/−",
            40.0,
            false,
            !prog.signed,
            ProgMsg::Negate,
        ),
        strip_btn(
            "prog-word",
            &word_lbl,
            60.0,
            false,
            false,
            ProgMsg::CycleWord,
        ),
        strip_btn(
            "prog-signed",
            signed_lbl,
            96.0,
            false,
            false,
            ProgMsg::ToggleSigned,
        ),
        strip_btn(
            "prog-char",
            char_lbl,
            78.0,
            prog.char_view != CharView::Off,
            false,
            ProgMsg::CycleChar,
        ),
        strip_btn(
            "prog-binary",
            bin_lbl,
            140.0,
            prog.show_binary,
            false,
            ProgMsg::ToggleBinary,
        ),
    ])
    .id("prog-toggle-strip")
    .style(LayoutStyle::default().gap(6.0).align(Align::Center))
    .into_element()
}

fn build_binary_panel(prog: &ProgrammerState, ctx: &ViewContext<'_>) -> Element<CalcMessage> {
    let word_bits = prog.word_size.bits();
    let p = &ctx.theme().palette;
    let mut rows = Vec::with_capacity(2);
    for row_idx in 0..2 {
        let mut nibbles = Vec::with_capacity(8);
        for nib in 0..8 {
            let mut bits = Vec::with_capacity(4);
            for b in 0..4 {
                let bit = (63 - row_idx * 32 - nib * 4 - b) as u8;
                let in_w = u32::from(bit) < word_bits;
                let is_set = in_w && prog.bit(bit);
                let role = if is_set {
                    ButtonRole::Primary
                } else {
                    ButtonRole::ListRow
                };
                bits.push(
                    Element::button(
                        format!("prog-bit-{bit}"),
                        if is_set { "1" } else { "0" },
                        CalcMessage::Prog(ProgMsg::ToggleBit(bit)),
                    )
                    .role(role)
                    .font_size(10.5)
                    .font_weight(if is_set {
                        FontWeight::Semibold
                    } else {
                        FontWeight::Regular
                    })
                    .disabled(!in_w)
                    .style(LayoutStyle::default().width(12.5).height(17.0))
                    .into_element(),
                );
            }
            let high_bit = 63 - row_idx * 32 - nib * 4;
            let low_bit = high_bit - 3;
            let caption = if matches!(high_bit, 63 | 47 | 31 | 15) {
                high_bit.to_string()
            } else if matches!(low_bit, 32 | 0) {
                low_bit.to_string()
            } else {
                String::new()
            };
            let align = if matches!(low_bit, 32 | 0) {
                TextAlign::Right
            } else {
                TextAlign::Left
            };
            nibbles.push(
                Element::vstack(vec![
                    Element::hstack(bits)
                        .style(LayoutStyle::default().gap(0.5))
                        .into_element(),
                    Label::new(caption)
                        .font_size(8.0)
                        .align(align)
                        .color(p.text_disabled)
                        .style(LayoutStyle::default().height(9.0))
                        .into_element(),
                ])
                .into_element(),
            );
        }
        rows.push(
            Element::hstack(nibbles)
                .style(LayoutStyle::default().gap(7.0).justify(Justify::Center))
                .into_element(),
        );
    }

    Element::panel(
        SurfaceRole::Card,
        Element::vstack(rows)
            .id("prog-binary-grid")
            .style(LayoutStyle::default().gap(3.0))
            .into_element(),
    )
    .id("prog-binary-panel")
    .style(
        LayoutStyle::default()
            .height(62.0)
            .padding(Edges::xy(6.0, 4.0)),
    )
    .into_element()
}
