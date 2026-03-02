use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::process;

struct FmtOptions {
    width: usize,
    files: Vec<String>,
}

fn parse_args() -> FmtOptions {
    let args: Vec<String> = env::args().collect();
    let mut width = 75; // Default width for standard Unix fmt
    let mut files = Vec::new();
    let mut i = 1;

    while i < args.len() {
        let arg = &args[i];
        if arg == "-w" || arg == "--width" {
            if i + 1 < args.len() {
                width = args[i + 1].parse().unwrap_or_else(|_| {
                    eprintln!("Error: Invalid width provided.");
                    process::exit(1);
                });
                i += 1; // Skip the value
            } else {
                eprintln!("Error: -w requires a width value.");
                process::exit(1);
            }
        } else if arg == "-h" || arg == "--help" {
            println!("Usage: fmt [-w WIDTH] [FILE...]");
            println!("Reformat paragraph text.");
            process::exit(0);
        } else {
            files.push(arg.clone());
        }
        i += 1;
    }

    FmtOptions { width, files }
}

fn format_stream<R: BufRead>(reader: R, width: usize) {
    let mut current_len = 0;

    for line_result in reader.lines() {
        let line = line_result.expect("Failed to read line");
        let trimmed = line.trim();

        // An empty line signals a paragraph break
        if trimmed.is_empty() {
            if current_len > 0 {
                println!(); // Close the previous paragraph
            }
            println!();     // Print the blank line
            current_len = 0;
            continue;
        }

        for word in line.split_whitespace() {
            let word_len = word.len();

            if current_len == 0 {
                // First word on a new line
                print!("{}", word);
                current_len = word_len;
            } else if current_len + 1 + word_len <= width {
                // Fits on the current line
                print!(" {}", word);
                current_len += 1 + word_len;
            } else {
                // Doesn't fit, push to the next line
                println!();
                print!("{}", word);
                current_len = word_len;
            }
        }
    }

    // Ensure we print a final newline if the text didn't end with an empty line
    if current_len > 0 {
        println!();
    }
}

fn main() {
    let options = parse_args();

    if options.files.is_empty() {
        // Read from standard input if no files are provided
        let stdin = io::stdin();
        let handle = stdin.lock();
        format_stream(handle, options.width);
    } else {
        // Read from provided files
        for filename in &options.files {
            if filename == "-" {
                let stdin = io::stdin();
                let handle = stdin.lock();
                format_stream(handle, options.width);
            } else {
                match File::open(filename) {
                    Ok(file) => {
                        let reader = BufReader::new(file);
                        format_stream(reader, options.width);
                    }
                    Err(e) => {
                        eprintln!("fmt: cannot open '{}' for reading: {}", filename, e);
                    }
                }
            }
        }
    }
}