pub mod day01;
pub mod common;

use clap::Parser;

#[derive(clap::Parser)]
struct Args {
    #[arg(short, long)]
    day: u8
}


fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    match args.day {
        1 => day01::run(),
        _ => anyhow::bail!("unknown day"),
    }
}
