/// Computes the greatest common divisor of `a` and `b`.
pub const fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let rem = a % b;
        a = b;
        b = rem;
    }
    a
}

/// Computes the least common multiple of `a` and `b`.
pub const fn lcm(a: u64, b: u64) -> u64 {
    if a == 0 || b == 0 {
        0
    } else {
        (a / gcd(a, b)) * b
    }
}

/// Computes the least common multiple across a slice of positive integers.
pub fn lcm_slice(values: &[u64]) -> u64 {
    values.iter().copied().fold(1, lcm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_gcd_and_lcm() {
        assert_eq!(gcd(54, 24), 6);
        assert_eq!(lcm(12, 18), 36);
        assert_eq!(lcm_slice(&[4, 6, 15]), 60);
    }
}
