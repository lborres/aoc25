use advent::{
    handlers::{Handler, day01::Day01Handler},
    tracer,
};
use clap::{Arg, Parser, Subcommand};
use std::process::ExitCode;
use tracing::debug;

#[derive(Parser, Debug)]
#[command(
    version,
    author = "Louis Borres",
    about = "Provides Advent of Code 2025 Answers given a CSV file input"
)]
struct Args {
    #[command(subcommand)]
    cmd: Option<Commands>,
}

#[derive(Subcommand, Debug, Clone)]
enum Commands {
    Day01 {
        #[arg(short, long, default_value = "./input/01.txt")]
        input: String,
        #[arg(long)]
        sample: bool,
        #[arg(long)]
        part: Option<u8>,
    },
}

fn main() -> ExitCode {
    dotenvy::dotenv().ok();
    tracer::init();

    match run(Args::parse()) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("{:#}", err);
            ExitCode::from(2)
        }
    }
}

fn run(parsed_args: Args) -> anyhow::Result<ExitCode> {
    debug!("{:?}", parsed_args);

    match parsed_args.cmd {
        Some(Commands::Day01 {
            input,
            sample,
            part,
        }) => {
            Day01Handler::process(input, part)?;
        }
        None => {
            eprintln!("No command provided. Use --help for usage.");
            return Ok(ExitCode::from(1));
        }
    };

    Ok(ExitCode::from(0))
}
