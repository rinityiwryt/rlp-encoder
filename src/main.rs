//! Command line entry point: reads expressions and prints RLP hex.

mod parser;
mod rlp;

use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::process::ExitCode;

use parser::parse_expression;
use rlp::to_hex;

struct Options {
    file: Option<String>,
    prefix: bool,
    quiet: bool,
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(err) => {
            eprintln!("rlpenc: {err}");
            ExitCode::from(1)
        }
    }
}

fn run() -> io::Result<ExitCode> {
    let mut opts = Options {
        file: None,
        prefix: false,
        quiet: false,
    };
    let mut args = env::args().skip(1);
    let mut inline: Vec<String> = Vec::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-f" | "--file" => match args.next() {
                Some(path) => opts.file = Some(path),
                None => return usage_error("--file needs a path"),
            },
            "-p" | "--prefix" => opts.prefix = true,
            "-q" | "--quiet" => opts.quiet = true,
            "-h" | "--help" => {
                print_usage();
                return Ok(ExitCode::SUCCESS);
            }
            other if other.starts_with('-') && other.len() > 1 => {
                return usage_error(&format!("unknown flag {other}"));
            }
            other => inline.push(other.to_string()),
        }
    }

    let joined = inline.join(",");
    let reader = open_reader(&opts, &joined)?;
    let mut failed = false;
    for (index, line) in reader.lines().enumerate() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        match parse_expression(trimmed) {
            Ok(encoded) => {
                if !opts.quiet {
                    let body = to_hex(&encoded);
                    if opts.prefix {
                        println!("0x{body}");
                    } else {
                        println!("{body}");
                    }
                }
            }
            Err(err) => {
                failed = true;
                eprintln!("line {}: {err}", index + 1);
            }
        }
    }
    Ok(if failed {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    })
}

fn open_reader(opts: &Options, inline: &str) -> io::Result<Box<dyn BufRead>> {
    if !inline.is_empty() {
        let cursor = io::Cursor::new(inline.as_bytes().to_vec());
        return Ok(Box::new(BufReader::new(cursor)));
    }
    match &opts.file {
        Some(path) => {
            let file = File::open(path)?;
            Ok(Box::new(BufReader::with_capacity(8 * 1024, file)))
        }
        None => Ok(Box::new(BufReader::new(io::stdin()))),
    }
}

fn usage_error(message: &str) -> io::Result<ExitCode> {
    Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        message.to_string(),
    ))
}

fn print_usage() {
    println!("usage: rlpenc [-f FILE] [-p] [-q] [expression]");
    println!();
    println!("  -f, --file <path>  read expressions from a file instead of stdin");
    println!("  -p, --prefix       print 0x before each hex result");
    println!("  -q, --quiet        parse without printing");
    println!("  -h, --help         show this message");
}
