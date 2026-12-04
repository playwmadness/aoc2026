#[aoc::solution]
fn solve(data: &[u8]) -> (u32, u32) {
    let (chunks, last) = data.as_chunks::<4>();
    let data = chunks.iter().map(|x| {
        let &[a, b, c, _] = x;
        const OFFSET: u32 = b'0' as u32 * 111;
        100 * a as u32 + 10 * b as u32 + c as u32 - OFFSET
    });

    let mut stats = [0u16; 1000];
    for x in data {
        stats[x as usize] += 1;
    }
    if let &[a, b, c] = last {
        const OFFSET: usize = b'0' as usize * 111;
        let x = 100 * a as usize + 10 * b as usize + c as usize - OFFSET;
        stats[x] += 1;
    }

    let mut top = [(0, 0); 3];
    let mut bot = [(0, u16::MAX); 3];
    for mut tpair in stats
        .into_iter()
        .enumerate()
        .skip(100)
        .filter(|x| x.1 > 0)
        .map(|x| (x.0 as u32, x.1))
    {
        let mut bpair = tpair;
        for i in 0..3 {
            if top[i].1 < tpair.1 {
                std::mem::swap(&mut top[i], &mut tpair);
            }
            if bot[i].1 > bpair.1 {
                std::mem::swap(&mut bot[i], &mut bpair);
            }
        }
    }

    (
        top.into_iter().fold(1, |a, b| a * b.0),
        bot.into_iter().fold(1, |a, b| a * b.0),
    )
}
