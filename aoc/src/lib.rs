use std::{
    fmt::Display,
    time::{Duration, Instant},
};

pub use aoc_macros::solution;

fn pretty_duration(d: Duration) -> (u32, &'static str) {
    match (
        d.as_secs() as u32,
        d.subsec_nanos(),
        d.subsec_micros(),
        d.subsec_millis(),
    ) {
        (x @ 2.., ..) => (x, "s"),
        (_, x @ 0..10_000, ..) => (x, "ns"),
        (_, _, x @ 0..10_000, ..) => (x, "µs"),
        x => (x.3, "ms"),
    }
}

pub fn run<T1, T2>(solve: impl Fn(&[u8]) -> (T1, T2), data: &[u8])
where
    T1: Display,
    T2: Display,
{
    let start = Instant::now();
    let (p1, p2) = solve(data);
    let end = Instant::now();
    {
        let (val, unit) = pretty_duration(end - start);
        eprintln!("Elapsed: {val:>4} {unit}");
    }
    println!("Part 1 - {p1}\nPart 2 - {p2}");
}

#[expect(unused)]
fn time<T>(solve: impl Fn(&[u8]) -> T, data: &[u8]) -> (T, Duration) {
    use std::hint::black_box as bb;

    let start = Instant::now();
    let res = bb(solve(bb(data)));
    let end = Instant::now();

    (res, end - start)
}
