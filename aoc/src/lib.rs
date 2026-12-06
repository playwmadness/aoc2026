use std::{
    fmt::Display,
    io::{Read as _, stdin},
    path::PathBuf,
    process::exit,
    time::{Duration, Instant},
};

use clap::{CommandFactory, FromArgMatches, Parser};

pub use aoc_macros::main;
pub use clap;

pub fn run_cli<T1, T2>(cli: Cli, solve: impl Fn(&[u8]) -> (T1, T2))
where
    T1: Display + Eq,
    T2: Display + Eq,
{
    let data = if cli.stdin {
        let mut data = vec![];
        if let Err(err) = stdin().read_to_end(&mut data) {
            eprintln!("cannot read stdin: {}", err);
            exit(1);
        }
        data
    } else {
        match std::fs::read(&cli.input) {
            Ok(bytes) => bytes,
            Err(err) => {
                eprintln!("cannot read '{}': {}", cli.input.display(), err);
                exit(1);
            }
        }
    };

    run(solve, &data);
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

#[derive(clap::Parser)]
struct Test {
    t: String,
}

#[derive(Parser)]
pub struct Cli {
    /// File to read the input from
    #[clap(long, conflicts_with = "stdin")]
    pub input: PathBuf,

    /// Read input from stdin intead of a file
    #[clap(long, conflicts_with = "input")]
    pub stdin: bool,
}
impl Cli {
    /// Impl copied from `clap::Parser::parse()` with an extra `mut_arg` call added.
    pub fn parse_with_default_input(default_input: &'static str) -> Self {
        let mut matches = Self::command_for_update()
            .mut_arg("input", |arg| arg.default_value(default_input))
            .get_matches();
        let res = <Self as FromArgMatches>::from_arg_matches_mut(&mut matches);
        match res {
            Ok(s) => s,
            Err(e) => {
                // Since this is more of a development-time error, we aren't doing as fancy of a quit
                // as `get_matches`
                e.exit()
            }
        }
    }
}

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

#[expect(unused)]
fn time<T>(solve: impl Fn(&[u8]) -> T, data: &[u8]) -> (T, Duration) {
    Cli::parse();

    use std::hint::black_box as bb;

    let start = Instant::now();
    let res = bb(solve(bb(data)));
    let end = Instant::now();

    (res, end - start)
}
