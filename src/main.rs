use clap::Parser;

#[derive(clap::Parser)]
struct Args {
    #[arg(short, long)]
    day: u8
}


fn main() {
    let args = Args::parse();
    println!("Hello, world! {}", args.day);
}
