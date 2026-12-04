type Res = u64;

#[aoc::solution]
fn solve(data: &[u8]) -> (Res, Res) {
    let btns = data
        .split(|x| b"[] \n".contains(x))
        .filter(|x| !x.is_empty())
        .map(Act::parse)
        .collect::<Vec<_>>();

    let mut seen = [false; 10_000];
    seen[0] = true;

    let mut queue = std::collections::VecDeque::with_capacity(10_000);
    queue.push_back((0u16, 0u16));

    let mut res1: Res = 0;
    let mut res2: Res = 0;

    while let Some((cur, depth)) = queue.pop_front() {
        for op in &btns {
            let nxt = op.apply(cur as u32) as usize;
            if nxt >= seen.len() || seen[nxt] {
                continue;
            }
            seen[nxt] = true;
            if depth < 3 {
                res1 += nxt as Res;
            }
            res2 += nxt as Res;
            queue.push_back((nxt as u16, depth + 1));
        }
    }

    (res1, res2)
}

#[derive(Clone, Copy, Debug)]
enum Act {
    Num(u8),
    Mul(u8),
    Div(u8),
    Map(u8, u8),
    Oct,
    Del,
}
impl Act {
    fn parse(val: &[u8]) -> Self {
        match val[0] {
            b'*' => Self::Mul(val[1] - b'0'),
            b'/' => Self::Div(val[1] - b'0'),
            b'o' => Self::Oct,
            b'b' => Self::Del,
            x @ b'0'..=b'9' if val.len() > 1 => Self::Map(x - b'0', val[3] - b'0'),
            x @ b'0'..=b'9' => Self::Num(x - b'0'),
            _ => unreachable!("malformed input"),
        }
    }

    fn apply(self, mut val: u32) -> u32 {
        match self {
            Act::Num(x) => val * 10 + x as u32,
            Act::Mul(x) => val * x as u32,
            Act::Div(x) => val / x as u32,
            Act::Del => val / 10,
            Act::Map(a, b) => {
                if val == 0 && a == 0 {
                    return b as u32;
                }
                let mut shift = 1;
                let mut res = 0;
                while val > 0 {
                    let mut d = val % 10;
                    val /= 10;
                    if d == a as u32 {
                        d = b as u32;
                    }
                    res += shift * d;
                    shift *= 10;
                }
                res
            }
            Act::Oct => {
                let mut shift = 1;
                let mut res = 0;
                while val > 0 {
                    let d = val % 8;
                    val /= 8;
                    res += shift * d;
                    shift *= 10;
                }
                res
            }
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn solves_example() {
        const INPUT: &[u8] = b"[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(solve(INPUT), (4268, 35332647));
    }
}
