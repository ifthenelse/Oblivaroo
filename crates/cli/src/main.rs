use clap::Parser;

/// Self-hosted engine for exercising privacy rights against data brokers.
#[derive(Parser)]
#[command(name = "oblivaroo", version)]
struct Cli {}

fn main() {
    Cli::parse();
}
