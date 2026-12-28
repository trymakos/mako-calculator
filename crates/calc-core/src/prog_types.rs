/// Numeric radix supported by Programmer mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProgBase {
    Hex,
    #[default]
    Dec,
    Oct,
    Bin,
}

impl ProgBase {
    pub const ALL: [Self; 4] = [Self::Hex, Self::Dec, Self::Oct, Self::Bin];

    pub const fn radix(self) -> u64 {
        match self {
            Self::Hex => 16,
            Self::Dec => 10,
            Self::Oct => 8,
            Self::Bin => 2,
        }
    }
}

/// Bit-width of Programmer registers (`64 -> 32 -> 16 -> 8`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WordSize {
    #[default]
    Bit64,
    Bit32,
    Bit16,
    Bit8,
}

impl WordSize {
    pub const fn bits(self) -> u32 {
        match self {
            Self::Bit64 => 64,
            Self::Bit32 => 32,
            Self::Bit16 => 16,
            Self::Bit8 => 8,
        }
    }

    pub const fn mask(self) -> u64 {
        match self {
            Self::Bit64 => u64::MAX,
            Self::Bit32 => 0xFFFF_FFFF,
            Self::Bit16 => 0xFFFF,
            Self::Bit8 => 0xFF,
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Bit64 => Self::Bit32,
            Self::Bit32 => Self::Bit16,
            Self::Bit16 => Self::Bit8,
            Self::Bit8 => Self::Bit64,
        }
    }
}

/// Optional character-code preview mode for the current integer value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CharView {
    #[default]
    Off,
    Ascii,
    Unicode,
}

impl CharView {
    pub const fn next(self) -> Self {
        match self {
            Self::Off => Self::Ascii,
            Self::Ascii => Self::Unicode,
            Self::Unicode => Self::Off,
        }
    }
}

/// Decoded ASCII or Unicode character preview shown next to the Programmer display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharPreview {
    pub text: String,
    pub codepoint: u32,
    pub is_control: bool,
}

/// Binary bitwise & integer arithmetic operators in Programmer mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgOp {
    And,
    Or,
    Xor,
    Nor,
    ShiftLeft,
    ShiftRight,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
}

impl ProgOp {
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::And => "AND",
            Self::Or => "OR",
            Self::Xor => "XOR",
            Self::Nor => "NOR",
            Self::ShiftLeft => "x<<y",
            Self::ShiftRight => "x>>y",
            Self::Add => "+",
            Self::Sub => "−",
            Self::Mul => "×",
            Self::Div => "÷",
            Self::Mod => "Mod",
        }
    }
}

pub(crate) fn group_chars(s: &str, group: usize, sep: char) -> String {
    if s.len() <= group {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len() + s.len() / group);
    let len = s.len();
    for (idx, ch) in s.chars().enumerate() {
        if idx > 0 && (len - idx).is_multiple_of(group) {
            out.push(sep);
        }
        out.push(ch);
    }
    out
}

pub(crate) fn decode_char_preview(v: u64, view: CharView) -> Option<CharPreview> {
    match view {
        CharView::Off => None,
        CharView::Ascii => {
            let code = (v & 0x7F) as u32;
            let is_ctrl = code < 0x20 || code == 0x7F;
            let text = if is_ctrl {
                "CTL".to_string()
            } else {
                char::from_u32(code)?.to_string()
            };
            Some(CharPreview {
                text,
                codepoint: code,
                is_control: is_ctrl,
            })
        }
        CharView::Unicode => {
            let code = (v & 0x1F_FFFF) as u32;
            let ch = char::from_u32(code)?;
            let is_ctrl = ch.is_control();
            Some(CharPreview {
                text: if is_ctrl {
                    "CTL".to_string()
                } else {
                    ch.to_string()
                },
                codepoint: code,
                is_control: is_ctrl,
            })
        }
    }
}
