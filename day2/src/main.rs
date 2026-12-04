type Res = u32;

#[aoc::solution]
fn solve(data: &[u8]) -> (Res, Res) {
    let mut stats: [Res; _] = [0; 7];

    let p1 = {
        let mut loops = 0;
        let mut last = 1;
        for v in data.iter().copied().map(remap).take_while(|&x| x > 0) {
            if v <= last {
                loops += 1;
            }
            stats[v as usize] += 1;
            last = v;
        }
        loops * 6 + last as Res - 1
    };

    let p2 = {
        let mut res = stats[1] * 6;
        stats[1] += 1;
        let mut prev = 7;
        for i in (2..=6).rev() {
            if stats[i as usize] > 0 {
                res += i + stats[i as usize] * 6 - prev;
                prev = i;
            }
        }
        res
    };

    (p1, p2)
}

#[inline(always)]
fn remap(x: u8) -> u8 {
    match x {
        b'r' => 1,
        b'o' => 2,
        b'y' => 3,
        b'g' => 4,
        b'b' => 5,
        b'v' => 6,
        _ => 0,
    }
}

#[cfg(test)]
mod test {
    use super::*;

    mod p1 {
        use super::*;

        #[test]
        fn solves_examples() {
            const TESTS: &[(&[u8], Res)] = &[
                (b"obbvb", 16),
                (b"roygbv", 11),
                (b"vbgyor", 30),
                (b"vvvvvv", 35),
            ];
            for (test, expected) in TESTS {
                assert_eq!(
                    solve(test).0,
                    *expected,
                    "for input \"{}\"",
                    str::from_utf8(test).unwrap_or("utf8 error")
                );
            }
        }
    }

    mod p2 {
        use super::*;

        #[test]
        fn solves_examples() {
            const TESTS: &[(&[u8], Res)] = &[
                (b"rybryb", 32),
                (b"vrvbvg", 33),
                (b"groovyyoyo", 55),
                (b"roygbvroygbvroygbv", 103),
            ];
            for (test, expected) in TESTS {
                assert_eq!(
                    solve(test).1,
                    *expected,
                    "for input \"{}\"",
                    str::from_utf8(test).unwrap_or("utf8 error")
                );
            }
        }
    }
}
