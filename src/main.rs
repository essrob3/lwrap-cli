mod wrap;

use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::process::ExitCode;

use wrap::{longest_line, wrap_text, WrapOptions};

const USAGE: &str = "\
usage: lwrap [FILE] [--width N] [--no-keep-indent] [--check]

Wrap fixed-width text without splitting words. Reads standard input when
FILE is omitted or given as -.

options:
  --width N        column limit for wrapped output (default 72)
  --no-keep-indent strip leading whitespace before wrapping
  --check          print nothing; exit 1 if a line exceeds the limit
  -h, --help       show this message
";

struct Args {
    path: Option<String>,
    options: WrapOptions,
    check: bool,
}

fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut path = None;
    let mut width = WrapOptions::default().width;
    let mut keep_indent = true;
    let mut check = false;
    let mut i = 0;

    while i < argv.len() {
        let arg = argv[i].as_str();
        if arg == "--width" {
            let value = argv
                .get(i + 1)
                .ok_or_else(|| String::from("--width needs a value"))?;
            width = value
                .parse::<usize>()
                .map_err(|_| format!("bad width: {value}"))?;
            if width == 0 {
                return Err(String::from("--width must be at least 1"));
            }
            i += 2;
        } else if let Some(rest) = arg.strip_prefix("--width=") {
            width = rest
                .parse::<usize>()
                .map_err(|_| format!("bad width: {rest}"))?;
            if width == 0 {
                return Err(String::from("--width must be at least 1"));
            }
            i += 1;
        } else if arg == "--no-keep-indent" {
            keep_indent = false;
            i += 1;
        } else if arg == "--check" {
            check = true;
            i += 1;
        } else if arg.starts_with('-') && arg != "-" {
            return Err(format!("unknown flag: {arg}"));
        } else if path.is_none() {
            path = Some(arg.to_string());
            i += 1;
        } else {
            return Err(format!("unexpected argument: {arg}"));
        }
    }

    Ok(Args {
        path,
        options: WrapOptions { width, keep_indent },
        check,
    })
}

fn read_input(path: Option<&str>) -> io::Result<String> {
    match path {
        None | Some("-") => {
            let mut buf = String::new();
            io::stdin().read_to_string(&mut buf)?;
            Ok(buf)
        }
        Some(p) => fs::read_to_string(p),
    }
}

fn main() -> ExitCode {
    let argv: Vec<String> = env::args().skip(1).collect();
    if argv.iter().any(|arg| arg == "-h" || arg == "--help") {
        print!("{USAGE}");
        return ExitCode::SUCCESS;
    }

    let args = match parse_args(&argv) {
        Ok(args) => args,
        Err(message) => {
            eprintln!("lwrap: {message}");
            eprint!("{USAGE}");
            return ExitCode::from(2);
        }
    };

    let text = match read_input(args.path.as_deref()) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("lwrap: {err}");
            return ExitCode::from(1);
        }
    };

    let wrapped = wrap_text(&text, args.options);

    if args.check {
        let longest = longest_line(&wrapped.lines);
        if longest > args.options.width {
            eprintln!("lwrap: longest line is {longest} columns");
            return ExitCode::from(1);
        }
        return ExitCode::SUCCESS;
    }

    let mut stdout = io::stdout().lock();
    if let Err(err) = stdout.write_all(wrapped.render().as_bytes()) {
        eprintln!("lwrap: {err}");
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}
