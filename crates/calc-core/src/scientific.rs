use std::f64::consts::{E, PI};

use crate::types::{AngleUnit, ScientificOp};

pub(crate) fn eval_unary(
    op: ScientificOp,
    val: f64,
    angle: AngleUnit,
    rand_val: f64,
) -> Option<f64> {
    let to_rad = |v: f64| match angle {
        AngleUnit::Deg => v.to_radians(),
        AngleUnit::Rad => v,
    };
    let from_rad = |r: f64| match angle {
        AngleUnit::Deg => r.to_degrees(),
        AngleUnit::Rad => r,
    };

    let result = match op {
        ScientificOp::Square => val * val,
        ScientificOp::Cube => val * val * val,
        ScientificOp::Exp => val.exp(),
        ScientificOp::Pow10 => 10.0_f64.powf(val),
        ScientificOp::Pow2 => 2.0_f64.powf(val),
        ScientificOp::Reciprocal => {
            if val == 0.0 {
                return None;
            }
            1.0 / val
        }
        ScientificOp::Sqrt => {
            if val < 0.0 {
                return None;
            }
            val.sqrt()
        }
        ScientificOp::Cbrt => val.cbrt(),
        ScientificOp::Ln => {
            if val <= 0.0 {
                return None;
            }
            val.ln()
        }
        ScientificOp::Log10 => {
            if val <= 0.0 {
                return None;
            }
            val.log10()
        }
        ScientificOp::Log2 => {
            if val <= 0.0 {
                return None;
            }
            val.log2()
        }
        ScientificOp::Factorial => factorial(val)?,
        ScientificOp::Sin => snap_zero(to_rad(val).sin()),
        ScientificOp::Cos => snap_zero(to_rad(val).cos()),
        ScientificOp::Tan => {
            let rad = to_rad(val);
            if rad.cos().abs() < 1e-12 {
                return None;
            }
            snap_zero(rad.tan())
        }
        ScientificOp::Asin => {
            if !(-1.0..=1.0).contains(&val) {
                return None;
            }
            snap_zero(from_rad(val.asin()))
        }
        ScientificOp::Acos => {
            if !(-1.0..=1.0).contains(&val) {
                return None;
            }
            snap_zero(from_rad(val.acos()))
        }
        ScientificOp::Atan => snap_zero(from_rad(val.atan())),
        ScientificOp::Sinh => val.sinh(),
        ScientificOp::Cosh => val.cosh(),
        ScientificOp::Tanh => val.tanh(),
        ScientificOp::Asinh => val.asinh(),
        ScientificOp::Acosh => {
            if val < 1.0 {
                return None;
            }
            val.acosh()
        }
        ScientificOp::Atanh => {
            if !(-1.0 < val && val < 1.0) {
                return None;
            }
            val.atanh()
        }
        ScientificOp::Pi => PI,
        ScientificOp::Euler => E,
        ScientificOp::Abs => val.abs(),
        ScientificOp::Rand => rand_val,
    };

    result.is_finite().then_some(result)
}

fn factorial(val: f64) -> Option<f64> {
    if !(0.0..=170.0).contains(&val) || (val.fract()).abs() > 1e-12 {
        return None;
    }
    let n = val.round() as u32;
    let mut acc = 1.0_f64;
    for i in 2..=n {
        acc *= f64::from(i);
    }
    acc.is_finite().then_some(acc)
}

#[inline]
fn snap_zero(v: f64) -> f64 {
    if v.abs() < 1e-12 { 0.0 } else { v }
}
