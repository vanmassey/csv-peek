use csv_peek::profile;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{self, Write};
use std::process;

fn main() {
    if let Err(error) = run() {
        eprintln!("csv-peek: {error}");
        process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        println!(
            "Usage: csv-peek <file.csv|->\n\nProfile CSV columns without loading the whole file into memory."
        );
        return Ok(());
    }
    if args.len() != 1 {
        return Err(
            io::Error::new(io::ErrorKind::InvalidInput, "usage: csv-peek <file.csv|->").into(),
        );
    }

    let report = if args[0] == "-" {
        profile(io::stdin().lock())?
    } else {
        profile(File::open(&args[0])?)?
    };

    let stdout = io::stdout();
    let mut output = stdout.lock();
    writeln!(output, "Rows: {}", report.rows)?;
    writeln!(output, "Columns: {}", report.columns.len())?;
    if report.columns.is_empty() {
        return Ok(());
    }

    writeln!(
        output,
        "\n{:<28} {:>10} {:>10}  TYPES",
        "COLUMN", "NON-EMPTY", "MISSING"
    )?;
    for column in report.columns {
        let types = column
            .types
            .iter()
            .map(|(kind, count)| format!("{kind}={count}"))
            .collect::<Vec<_>>()
            .join(", ");
        writeln!(
            output,
            "{:<28} {:>10} {:>10}  {}",
            column.name, column.non_empty, column.missing, types
        )?;
    }
    Ok(())
}
