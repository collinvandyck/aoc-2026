pub mod day01;
pub mod day02;
pub mod day03;

use clap::Parser;

#[derive(clap::Parser)]
struct Args {
    #[arg(short, long)]
    day: u8,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    match args.day {
        1 => day01::run(),
        2 => day02::run(),
        3 => day03::run(),
        _ => anyhow::bail!("unknown day"),
    }
}
