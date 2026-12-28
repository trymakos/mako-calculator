/// Calculator layout/feature mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalcMode {
    #[default]
    Basic,
    Scientific,
}

impl CalcMode {
    pub const fn toggle(self) -> Self {
        match self {
            Self::Basic => Self::Scientific,
            Self::Scientific => Self::Basic,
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

/// Completed calculation record stored in history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    pub expression: String,
    pub result: String,
}
