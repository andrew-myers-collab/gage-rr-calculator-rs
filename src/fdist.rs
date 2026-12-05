//! F distribution upper tail, built on the regularized incomplete beta.

const MAX_ITER: usize = 200;
const EPS: f64 = 1e-12;
const TINY: f64 = 1e-300;

/// Keep a value away from zero.
fn guard(v: f64) -> f64 {
    if v.abs() > TINY {
        v
    } else {
        TINY
    }
}

/// Natural log of the gamma function for x > 0.
/// Shift x up to 15 or more, then use the Stirling series.
pub fn ln_gamma(x: f64) -> f64 {
    let mut z = x;
    let mut shift = 0.0;
    while z < 15.0 {
        shift += z.ln();
        z += 1.0;
    }
    let inv = 1.0 / z;
    let inv2 = inv * inv;
    let series = inv
        * (1.0 / 12.0
            - inv2 * (1.0 / 360.0 - inv2 * (1.0 / 1260.0 - inv2 * (1.0 / 1680.0 - inv2 / 1188.0))));
    (z - 0.5) * z.ln() - z + 0.5 * (2.0 * std::f64::consts::PI).ln() + series - shift
}

/// Continued fraction for the incomplete beta (modified Lentz method).
fn betacf(a: f64, b: f64, x: f64) -> f64 {
    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0;
    let mut d = 1.0 / guard(1.0 - qab * x / qap);
    let mut h = d;
    for m in 1..=MAX_ITER {
        let mf = m as f64;
        let m2 = 2.0 * mf;
        let steps = [
            mf * (b - mf) * x / ((qam + m2) * (a + m2)),
            -(a + mf) * (qab + mf) * x / ((a + m2) * (qap + m2)),
        ];
        let mut delta = 1.0;
        for &aa in steps.iter() {
            d = guard(1.0 + aa * d);
            c = guard(1.0 + aa / c);
            d = 1.0 / d;
            delta = d * c;
            h *= delta;
        }
        if (delta - 1.0).abs() < EPS {
            break;
        }
    }
    h
}

/// Regularized incomplete beta function I_x(a, b).
pub fn betainc(a: f64, b: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let front = (ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b) + a * x.ln() + b * (-x).ln_1p()).exp();
    if x < (a + 1.0) / (a + b + 2.0) {
        front * betacf(a, b, x) / a
    } else {
        1.0 - front * betacf(b, a, 1.0 - x) / b
    }
}

/// Upper tail P(F > f) for an F distribution with df1 and df2.
pub fn sf(f: f64, df1: f64, df2: f64) -> f64 {
    if f <= 0.0 {
        return 1.0;
    }
    let x = df2 / (df2 + df1 * f);
    betainc(df2 / 2.0, df1 / 2.0, x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ln_gamma_known_values() {
        assert!((ln_gamma(1.0)).abs() < 1e-13);
        assert!((ln_gamma(5.0) - 24.0f64.ln()).abs() < 1e-13);
        assert!((ln_gamma(0.5) - std::f64::consts::PI.sqrt().ln()).abs() < 1e-13);
        assert!((ln_gamma(90.0) - (1..90).map(|k| (k as f64).ln()).sum::<f64>()).abs() < 1e-10);
    }

    #[test]
    fn f_tail_known_values() {
        // F(2, 2): P(F > f) = 1 / (1 + f).
        assert!((sf(3.0, 2.0, 2.0) - 0.25).abs() < 1e-10);
        // F(1, 1): the median is 1.
        assert!((sf(1.0, 1.0, 1.0) - 0.5).abs() < 1e-10);
        assert_eq!(sf(0.0, 4.0, 10.0), 1.0);
    }
}
