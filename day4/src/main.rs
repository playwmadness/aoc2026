#[aoc::solution]
fn solve(data: &[u8]) -> (u64, u64) {
    (p1::solve(data), p2::solve(data))
}

#[inline(always)]
fn remap(x: u8) -> u8 {
    1 << match x {
        b'r' => 1,
        b'o' => 2,
        b'y' => 3,
        b'b' => 4,
        b'g' => 5,
        b'v' => 6,
        b'\n' => return 0,
        b'?' => return u8::MAX,
        _ => unreachable!("malformed input"),
    }
}

mod p1 {
    use crate::remap;

    #[inline(always)]
    fn shift(mut v: u64, offset: u32, len: u32) -> bool {
        for _ in 0..7 {
            v &= u64::overflowing_sub(0, 1 << (len * 8 - offset * 8)).0
                | (u64::unbounded_shr(v, offset * 8));
        }
        !v.to_ne_bytes().contains(&0)
    }

    pub(super) fn solve(data: &[u8]) -> u64 {
        let mut res = 0;
        let mut data = data.iter().copied().map(remap).peekable();
        while data.peek().is_some() {
            let mut word = [u8::MAX; 8];
            let mut len = 0;
            while let Some(x) = data.next()
                && x > 0
            {
                word[len] = x;
                len += 1;
            }

            let val = u64::from_ne_bytes(word);
            for i in 1..=len {
                if shift(val, i as u32, len as u32) {
                    res += i as u64;
                    break;
                }
            }
        }
        res
    }
}

mod p2 {
    use crate::remap;

    pub(super) fn solve(data: &[u8]) -> u64 {
        let data = data
            .iter()
            .copied()
            .filter(|x| *x != b'\n')
            .map(remap)
            .collect::<Vec<_>>();

        const OFFSET: usize = 1234;

        'outer: for cand_len in OFFSET..data.len() {
            for i in 0..cand_len {
                let mut acc = data[i];
                for pos in (i..data.len()).step_by(cand_len).skip(1) {
                    acc &= data[pos];
                    if acc == 0 {
                        continue 'outer;
                    }
                }
            }
            return cand_len as u64;
        }

        'outer: for cand_len in 1..data.len().min(OFFSET) {
            for i in 0..cand_len {
                let mut acc = data[i];
                for pos in (i..data.len()).step_by(cand_len).skip(1) {
                    acc &= data[pos];
                    if acc == 0 {
                        continue 'outer;
                    }
                }
            }
            return cand_len as u64;
        }

        data.len() as u64
    }
}

#[cfg(test)]
mod tests_p1 {
    use super::p1::solve;

    const TESTS: &[(&[u8], u64)] = &[
        (b"??b?????", 1),
        (b"??bg?v??", 4),
        (b"o??v???y", 5),
        (b"?rv", 2),
        (b"???", 1),
    ];

    #[test]
    fn solves_examples_separately() {
        for (sample, answer) in TESTS {
            assert_eq!(
                solve(sample),
                *answer,
                "for input \"{}\"",
                str::from_utf8(sample).unwrap_or("utf8 error")
            );
        }
    }

    #[test]
    fn solves_examples_concat() {
        let data = TESTS.iter().map(|x| x.0).fold(
            Vec::with_capacity(TESTS.len() * 9),
            |mut agg, slice| {
                agg.extend_from_slice(slice);
                agg.push(b'\n');
                agg
            },
        );
        assert_eq!(solve(&data), TESTS.iter().map(|x| x.1).sum());
    }
}

#[cfg(test)]
mod tests_p2 {
    use super::p2::solve;

    const INPUT: &[&[u8]] = &[
        b"rro??",
        b"?g",
        b"?g???",
        b"??r?????",
        b"??g?",
        b"??",
        b"yy?v?o",
        b"???v",
        b"b?g??",
        b"?y??v?or",
        b"????r?o",
        b"??",
        b"?????",
        b"?r??v?r",
    ];

    #[test]
    fn solves_example() {
        let data = INPUT
            .iter()
            .fold(Vec::with_capacity(INPUT.len() * 9), |mut agg, slice| {
                agg.extend_from_slice(slice);
                agg.push(b'\n');
                agg
            });
        assert_eq!(solve(&data), 16);
    }
}
