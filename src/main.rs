mod normalize;

use std::env;
use std::io::{self, BufRead, BufReader};
use std::process::ExitCode;

use normalize::normalize;

#[derive(Default)]
struct Options {
    json: bool,
    check: bool,
    stdin: bool,
}

enum Parsed {
    Run(Options, Vec<String>),
    Help,
}

fn usage() -> &'static str {
    "usage: pnorm [--json] [--check] [--stdin] [PATH ...]"
}

fn parse_args<I>(args: I) -> Result<Parsed, String>
where
    I: IntoIterator<Item = String>,
{
    let mut options = Options::default();
    let mut paths = Vec::new();

    for arg in args {
        match arg.as_str() {
            "--json" => options.json = true,
            "--check" => options.check = true,
            "--stdin" => options.stdin = true,
            "-h" | "--help" => return Ok(Parsed::Help),
            value if value.starts_with('-') => {
                return Err(format!("unknown flag: {value}"));
            }
            _ => paths.push(arg),
        }
    }

    Ok(Parsed::Run(options, paths))
}

fn read_stdin() -> io::Result<Vec<String>> {
    let stdin = io::stdin();
    let reader = BufReader::new(stdin.lock());
    let mut paths = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            paths.push(trimmed.to_string());
        }
    }
    Ok(paths)
}

fn main() -> ExitCode {
    let (options, paths) = match parse_args(env::args().skip(1)) {
        Ok(Parsed::Help) => {
            println!("{}", usage());
            return ExitCode::SUCCESS;
        }
        Ok(Parsed::Run(options, paths)) => (options, paths),
        Err(message) => {
            eprintln!("{message}");
            eprintln!("{}", usage());
            return ExitCode::from(2);
        }
    };

    let inputs = if options.stdin {
        match read_stdin() {
            Ok(paths) => paths,
            Err(error) => {
                eprintln!("stdin error: {error}");
                return ExitCode::from(2);
            }
        }
    } else {
        paths
    };

    if inputs.is_empty() {
        eprintln!("no paths; pass paths or use --stdin");
        eprintln!("{}", usage());
        return ExitCode::from(2);
    }

    let mut saw_traversal = false;
    for input in inputs {
        let result = normalize(&input);
        if result.traversal {
            saw_traversal = true;
        }
        if options.json {
            println!(
                r#"{{"input":{:?},"normalized":{:?},"traversal":{}}}"#,
                input, result.path, result.traversal
            );
        } else {
            println!("{}", result.path);
        }
    }

    if options.check && saw_traversal {
        ExitCode::from(3)
    } else {
        ExitCode::SUCCESS
    }
}
