//! `inpdcmprssr`: extract an archive while freeing its already-read bytes.

use std::process::ExitCode;

const USAGE: &str = "\
Usage: inpdcmprssr [--help | --version]

Extracts a compressed file while freeing the archive's already-read bytes.
Nothing is implemented yet.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        [] | ["-h" | "--help"] => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        ["-V" | "--version"] => {
            println!("inpdcmprssr {}", inpdcmprssr::VERSION);
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
