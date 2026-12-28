use std::time::{SystemTime, UNIX_EPOCH};

/// Calculator layout/feature mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalcMode {
    #[default]
    Basic,
    Scientific,
    Programmer,
}

impl CalcMode {
    pub const fn toggle(self) -> Self {
        match self {
            Self::Basic => Self::Scientific,
            Self::Scientific | Self::Programmer => Self::Basic,
        }
    }
}

/// Angle unit for trigonometric functions in Scientific mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AngleUnit {
    #[default]
    Deg,
    Rad,
}

impl AngleUnit {
    pub const fn toggle(self) -> Self {
        match self {
            Self::Deg => Self::Rad,
            Self::Rad => Self::Deg,
        }
    }
}

/// Binary arithmetic and scientific operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    YRoot,
    LogY,
    Ee,
}

impl BinaryOp {
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Sub => "−",
            Self::Mul => "×",
            Self::Div => "÷",
            Self::Pow => "^",
            Self::YRoot => "√",
            Self::LogY => "log",
            Self::Ee => "e",
        }
    }
}

/// Unary scientific functions and constants (matching the 10×5 Scientific grid).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScientificOp {
    Square,
    Cube,
    Exp,
    Pow10,
    Pow2,
    Reciprocal,
    Sqrt,
    Cbrt,
    Ln,
    Log10,
    Log2,
    Factorial,
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Sinh,
    Cosh,
    Tanh,
    Asinh,
    Acosh,
    Atanh,
    Pi,
    Euler,
    Abs,
    Rand,
}

/// Relative date section grouping for History sidebar entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryBucket {
    Today,
    Yesterday,
    Last7Days,
    Last30Days,
    Older,
}

/// Completed calculation record stored in history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    pub expression: String,
    pub result: String,
    pub timestamp_unix_s: i64,
}

/// Current UTC Unix timestamp in seconds.
pub fn now_unix_seconds() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// Classifies `entry_ts` relative to `now_ts` into macOS Calculator history sections.
pub fn bucket_for(entry_ts: i64, now_ts: i64) -> HistoryBucket {
    const DAY: i64 = 86_400;
    let entry_day = entry_ts.div_euclid(DAY);
    let now_day = now_ts.div_euclid(DAY);
    let diff = (now_day - entry_day).max(0);
    match diff {
        0 => HistoryBucket::Today,
        1 => HistoryBucket::Yesterday,
        2..=7 => HistoryBucket::Last7Days,
        8..=30 => HistoryBucket::Last30Days,
        _ => HistoryBucket::Older,
    }
}
