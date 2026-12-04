// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

/// Compares a^2 + b^2 against c^2
/// Returns 1 if a^2 + b^2 > c^2, 0 if equal, -1 if less
#[inline]
pub const fn compare_squared(a: i32, b: i32, c: i32) -> i32 {
    let a2b2 = (a * a + b * b) as u32;
    let c2 = (c * c) as u32;
    if a2b2 > c2 {
        1
    } else if a2b2 < c2 {
        -1
    } else {
        0
    }
}

/// Integer square root (non-x86 branch, matches C++ implementation exactly)
pub fn isqrt4(val: u32) -> u32 {
    // Non-x86 branch: integer arithmetic implementation
    let mut g: u32 = 0;
    let mut val = val;

    if val >= 0x40000000 {
        g = 0x8000;
        val -= 0x40000000;
    }

    macro_rules! inner_mbg_sqrt {
        ($s:expr) => {
            let temp = (g << $s) + (1u32 << (($s * 2) - 2));
            if val >= temp {
                g += 1u32 << ($s - 1);
                val -= temp;
            }
        };
    }

    inner_mbg_sqrt!(15);
    inner_mbg_sqrt!(14);
    inner_mbg_sqrt!(13);
    inner_mbg_sqrt!(12);
    inner_mbg_sqrt!(11);
    inner_mbg_sqrt!(10);
    inner_mbg_sqrt!(9);
    inner_mbg_sqrt!(8);
    inner_mbg_sqrt!(7);
    inner_mbg_sqrt!(6);
    inner_mbg_sqrt!(5);
    inner_mbg_sqrt!(4);
    inner_mbg_sqrt!(3);
    inner_mbg_sqrt!(2);

    let temp = g + g + 1;
    if val >= temp {
        g += 1;
    }

    g
}

/// Integer hypotenuse: sqrt(x^2 + y^2)
#[inline]
pub fn ihypot(x: i32, y: i32) -> u32 {
    // Use saturating arithmetic to match C++ behavior
    let x_sq = (x as i64 * x as i64) as u64;
    let y_sq = (y as i64 * y as i64) as u64;
    let sum = x_sq + y_sq;
    isqrt4(sum as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_isqrt4() {
        assert_eq!(isqrt4(0), 0);
        assert_eq!(isqrt4(1), 1);
        assert_eq!(isqrt4(4), 2);
        assert_eq!(isqrt4(9), 3);
        assert_eq!(isqrt4(16), 4);
        assert_eq!(isqrt4(25), 5);
        assert_eq!(isqrt4(100), 10);
        assert_eq!(isqrt4(0x40000000), 0x8000);
        assert_eq!(isqrt4(0xFFFFFFFF), 0xFFFF);
    }

    #[test]
    fn test_ihypot() {
        assert_eq!(ihypot(3, 4), 5);
        assert_eq!(ihypot(0, 0), 0);
        assert_eq!(ihypot(5, 12), 13);
    }

    #[test]
    fn test_compare_squared() {
        assert_eq!(compare_squared(3, 4, 5), 0);
        assert_eq!(compare_squared(3, 4, 4), 1);
        assert_eq!(compare_squared(3, 4, 6), -1);
    }
}