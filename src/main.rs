pub mod find_hand;
mod scoring;
mod joker;
mod poker_hands;

use scoring::final_score;

use std::{
    error::Error, fs::File, io::{stdin, Read}, path::{Path, PathBuf}
};

use clap::Parser;
use ortalib::{Chips, Mult, Round};

#[derive(Parser)]
struct Opts {
    file: PathBuf,

    #[arg(long)]
    explain: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    // This allows me to view the debug functions which are basically just print statements
    // that don't get printed to stdout.
    env_logger::init();
    
    let opts = Opts::parse();
    let round = parse_round(&opts)?;

    let (chips, mult) = score(round);

    println!("{}", (chips * mult).floor());
    Ok(())
}

fn parse_round(opts: &Opts) -> Result<Round, Box<dyn Error>> {
    let mut input = String::new();
    if opts.file == Path::new("-") {
        stdin().read_to_string(&mut input)?;
    } else {
        File::open(&opts.file)?.read_to_string(&mut input)?;
    }

    let round = serde_yaml::from_str(&input)?;
    Ok(round)
}

fn score(round: Round) -> (Chips, Mult) {
    final_score(round)
}

