#[cfg(not(feature = "rayon"))]
#[aoc::solution]
fn solve(data: &[u8]) -> (u64, u64) {
    let view = View::new(data);

    let mut res1 = 0;
    let mut res2 = 0;

    let mut lines = Vec::from_fn(142, |_| Vec::<usize>::with_capacity(142));

    let mut i: usize = 0;
    let mut j: usize = 0;
    for x in view.data {
        match x {
            b'\n' => {
                i += 1;
                j = 0;
                continue;
            }
            b'#' if i > 0 => {
                let p0 = Vec2::new(j, i);
                let points = lines[..=i].iter().enumerate().flat_map(|(i, line)| {
                    line.iter()
                        .copied()
                        .take_while(|v| *v < j)
                        .map(move |v| Vec2::new(v, i))
                });
                for p1 in points {
                    let diff = (p1 - p0).rot();
                    if view.vget(p0 + diff) && view.vget(p1 + diff) {
                        res2 += 1;
                        res1 += if diff.0 == 0 { 1 } else { 0 };
                    }
                }
                lines[i].push(j);
            }
            b'#' => lines[i].push(j),
            _ => {}
        }
        j += 1;
    }

    (res1, res2)
}

#[cfg(feature = "rayon")]
#[aoc::solution]
fn solve(data: &[u8]) -> (u64, u64) {
    use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};
    let _ = rayon::ThreadPoolBuilder::new()
        .num_threads(8)
        .build_global();

    let view = View::new(data);

    let mut lines = Vec::from_fn(142, |_| Vec::<usize>::with_capacity(142));
    {
        let mut i: usize = 0;
        let mut j: usize = 0;
        for x in view.data {
            match x {
                b'\n' => {
                    i += 1;
                    j = 0;
                    continue;
                }
                b'#' => {
                    lines[i].push(j);
                }
                _ => {}
            }
            j += 1;
        }
    }

    lines
        .par_iter()
        .enumerate()
        .skip(1)
        .flat_map(|(i, line)| line.par_iter().map(move |x| Vec2::new(*x, i)))
        .map(|p0| {
            let mut res1 = 0;
            let mut res2 = 0;
            let points = lines[..=p0.y()].iter().enumerate().flat_map(|(i, line)| {
                line.iter()
                    .copied()
                    .take_while(|v| *v < p0.x())
                    .map(move |v| Vec2::new(v, i))
            });
            for p1 in points {
                let diff = (p1 - p0).rot();
                if view.vget(p0 + diff) && view.vget(p1 + diff) {
                    res2 += 1;
                    res1 += if diff.0 == 0 { 1 } else { 0 };
                }
            }
            (res1, res2)
        })
        .reduce(|| (0, 0), |l, r| (l.0 + r.0, l.1 + r.1))
}

#[derive(Clone, Copy)]
struct Vec2(isize, isize);
impl Vec2 {
    #[inline(always)]
    fn new(x: usize, y: usize) -> Self {
        Self(x as isize, y as isize)
    }
    #[inline(always)]
    fn rot(self) -> Self {
        Self(-self.1, self.0)
    }
    #[inline(always)]
    fn x(self) -> usize {
        self.0 as usize
    }
    #[inline(always)]
    fn y(self) -> usize {
        self.1 as usize
    }
}
impl std::ops::Add<Vec2> for Vec2 {
    type Output = Self;
    #[inline(always)]
    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }
}
impl std::ops::Sub<Vec2> for Vec2 {
    type Output = Self;
    #[inline(always)]
    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0, self.1 - rhs.1)
    }
}

#[derive(Clone, Copy)]
struct View<'a> {
    data: &'a [u8],
    width: usize,
}
impl<'a> View<'a> {
    fn new(data: &'a [u8]) -> Self {
        let width = data
            .iter()
            .position(|&x| x == b'\n')
            .expect("malformed input");
        Self { data, width }
    }

    #[inline(always)]
    fn vget(&self, p: Vec2) -> bool {
        p.1 >= 0
            && p.x() < self.width
            && self.data.get(p.y() * (self.width + 1) + p.x()) == Some(&b'#')
    }
}

#[cfg(test)]
mod test {
    use crate::solve;

    fn iter_tests(data: &[u8], expected: u64) -> impl Iterator<Item = (&[u8], u64)> {
        data.chunk_by(|&a, &b| a != b'\n' || b != b'\n')
            .map(|chunk| chunk.trim_ascii_start())
            .zip(std::iter::repeat(expected))
    }

    mod p1 {
        use super::*;

        const ONE: &[u8] = include_bytes!("../tests/p1/1");
        const TWO: &[u8] = include_bytes!("../tests/p1/2");
        const FIVE: &[u8] = include_bytes!("../tests/p1/5");
        const THIRTY: &[u8] = include_bytes!("../tests/p1/30");

        #[test]
        fn solves_examples() {
            let tests = iter_tests(ONE, 1)
                .chain(iter_tests(TWO, 2))
                .chain(iter_tests(FIVE, 5))
                .chain(iter_tests(THIRTY, 30));
            for (data, expected) in tests {
                assert_eq!(
                    solve(data).0,
                    expected,
                    "for input:\n{}",
                    str::from_utf8(data).unwrap_or("utf8 error")
                );
            }
        }
    }

    mod p2 {
        use super::*;

        const ONE: &[u8] = include_bytes!("../tests/p2/1");
        const FIVE: &[u8] = include_bytes!("../tests/p2/5");
        const SIX: &[u8] = include_bytes!("../tests/p2/6");
        const ONENINESIX: &[u8] = include_bytes!("../tests/p2/196");

        #[test]
        fn solves_examples() {
            let tests = iter_tests(ONE, 1)
                .chain(iter_tests(FIVE, 5))
                .chain(iter_tests(SIX, 6))
                .chain(iter_tests(ONENINESIX, 196));
            for (data, expected) in tests {
                assert_eq!(
                    solve(data).1,
                    expected,
                    "for input:\n{}",
                    str::from_utf8(data).unwrap_or("utf8 error")
                );
            }
        }
    }
}
