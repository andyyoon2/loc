use clap::Parser;

/// Summon the LOC Ness monster
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// Path to search. Default: Current directory
    pub path: Option<String>,
}

pub fn parse() -> Args {
    Args::parse()
}
