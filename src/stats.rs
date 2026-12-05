//! Sums and means with the same floating-point behavior as the original:
//! `fsum` is exactly rounded (Shewchuk), and `neumaier_sum` is the
//! compensated sum that Python 3.12 and later use for `sum()` of floats.

/// Exactly rounded sum of floats.
pub fn fsum(values: &[f64]) -> f64 {
    let mut partials: Vec<f64> = Vec::new();
    for &value in values {
        let mut x = value;
        let mut i = 0;
        for j in 0..partials.len() {
            let mut y = partials[j];
            if x.abs() < y.abs() {
                std::mem::swap(&mut x, &mut y);
            }
            let hi = x + y;
            let lo = y - (hi - x);
            if lo != 0.0 {
                partials[i] = lo;
                i += 1;
            }
            x = hi;
        }
        partials.truncate(i);
        partials.push(x);
    }
    let mut n = partials.len();
    if n == 0 {
        return 0.0;
    }
    n -= 1;
    let mut hi = partials[n];
    let mut lo = 0.0;
    while n > 0 {
        let x = hi;
        n -= 1;
        let y = partials[n];
        hi = x + y;
        let yr = hi - x;
        lo = y - yr;
        if lo != 0.0 {
            break;
        }
    }
    // Round half to even when the rest of the partials push past a tie.
    if n > 0 && ((lo < 0.0 && partials[n - 1] < 0.0) || (lo > 0.0 && partials[n - 1] > 0.0)) {
        let y = lo * 2.0;
        let x = hi + y;
        let yr = x - hi;
        if y == yr {
            hi = x;
        }
    }
    hi
}

/// Mean with an exactly rounded sum.
pub fn fmean(values: &[f64]) -> f64 {
    fsum(values) / values.len() as f64
}

/// Compensated (Neumaier) sum.
pub fn neumaier_sum(values: &[f64]) -> f64 {
    let mut total = 0.0f64;
    let mut comp = 0.0f64;
    for &x in values {
        let t = total + x;
        if total.abs() >= x.abs() {
            comp += (total - t) + x;
        } else {
            comp += (x - t) + total;
        }
        total = t;
    }
    if comp != 0.0 && comp.is_finite() {
        total + comp
    } else {
        total
    }
}

/// Largest value of a list.
pub fn max(values: &[f64]) -> f64 {
    values.iter().cloned().fold(f64::NEG_INFINITY, f64::max)
}

/// Smallest value of a list.
pub fn min(values: &[f64]) -> f64 {
    values.iter().cloned().fold(f64::INFINITY, f64::min)
}

/// Square of a value.
pub fn sq(x: f64) -> f64 {
    x * x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fsum_is_exact() {
        assert_eq!(fsum(&[0.1; 10]), 1.0);
        assert_eq!(fsum(&[1e100, 1.0, -1e100]), 1.0);
        assert_eq!(fsum(&[]), 0.0);
        assert_eq!(fmean(&[1.0, 2.0, 4.0]), 7.0 / 3.0);
    }

    #[test]
    fn neumaier_keeps_small_terms() {
        assert_eq!(neumaier_sum(&[1e16, 1.0, -1e16]), 1.0);
        assert_eq!(neumaier_sum(&[0.5, 0.25]), 0.75);
        assert_eq!(max(&[1.0, 3.0, 2.0]), 3.0);
        assert_eq!(min(&[1.0, 3.0, 2.0]), 1.0);
    }
}
