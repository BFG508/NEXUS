//! Commands around the SPARTAN COBOL programs: build them and generate bootstrap records.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const USAGE: &str = "usage: spartan COMMAND

  build [DIRECTORY]                         compile the COBOL programs, by default into bin/
  generate [--output FILE] [--records N] [--seed N]
                                            write N bootstrap records (1 to 9000, by default 200)";

const PROGRAMS: [&str; 5] = [
    "spartan_core",
    "spartan_action_tool",
    "spartan_import_tool",
    "spartan_snapshot_tool",
    "spartan_audit_tool",
];

const NODE_TYPES: [&str; 5] = ["HUB", "PROBE", "RELAY", "SATELLITE", "STATION"];

enum Failure {
    Usage(String),
    Run(String),
}

/// SplitMix64, so the same seed gives the same records on every machine.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    /// Integer from `low` to `high`, both included.
    fn between(&mut self, low: u64, high: u64) -> u64 {
        low + ((u128::from(self.next()) * u128::from(high - low + 1)) >> 64) as u64
    }
}

/// Fixed-width records: type (10), identifier (10), integrity (3) and delta-v (5).
fn records(count: usize, seed: u64) -> String {
    let mut random = Random(seed);
    let mut identifiers = BTreeSet::new();
    let mut text = String::with_capacity(count * 29);
    while identifiers.len() < count {
        // The identifier is the key of the indexed database, so it cannot repeat.
        let identifier = random.between(1000, 9999);
        if !identifiers.insert(identifier) {
            continue;
        }
        let kind = NODE_TYPES[random.between(0, NODE_TYPES.len() as u64 - 1) as usize];
        // Seven assets out of ten start undamaged.
        let integrity = match random.between(1, 10) {
            1..=7 => 100,
            _ => random.between(30, 99),
        };
        let delta_v = random.between(10_000, 99_999);
        let node = format!("SPT-{identifier}");
        text.push_str(&format!("{kind:<10}{node:<10}{integrity:03}{delta_v:05}\n"));
    }
    text
}

fn generate(options: &[&str]) -> Result<(), Failure> {
    let (mut output, mut count, mut seed) = (PathBuf::from("spartan_init.txt"), 200, 42);
    for pair in options.chunks(2) {
        let [name, value] = pair else {
            return Err(Failure::Usage(format!("{} needs a value", pair[0])));
        };
        let wrong = || Failure::Usage(format!("{name}: invalid value {value}"));
        match *name {
            "--output" => output = PathBuf::from(value),
            "--records" => count = value.parse().map_err(|_| wrong())?,
            "--seed" => seed = value.parse().map_err(|_| wrong())?,
            _ => return Err(Failure::Usage(format!("unknown option {name}"))),
        }
    }
    if !(1..=9000).contains(&count) {
        return Err(Failure::Usage(
            "--records must be between 1 and 9000".into(),
        ));
    }
    fs::write(&output, records(count, seed))
        .map_err(|error| Failure::Run(format!("{}: {error}", output.display())))?;
    println!("{count} records written to {}", output.display());
    Ok(())
}

/// Folder of this project. Cargo gives the current one when it runs the program.
fn project() -> PathBuf {
    std::env::var_os("CARGO_MANIFEST_DIR")
        .map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")), PathBuf::from)
}

fn build(directory: &Path) -> Result<(), Failure> {
    fs::create_dir_all(directory)
        .map_err(|error| Failure::Run(format!("{}: {error}", directory.display())))?;
    // `canonicalize` gives paths on Windows that cobc does not read.
    let directory = std::env::current_dir()
        .map_err(|error| Failure::Run(format!("current folder: {error}")))?
        .join(directory);
    for program in PROGRAMS {
        let status = Command::new("cobc")
            .args(["-x", "-free", "-Wall", "-Werror", "-o"])
            .arg(directory.join(program))
            .arg(format!("{program}.cbl"))
            .current_dir(project().join("src"))
            // The default flags of some packages define _FORTIFY_SOURCE a second time.
            .env("COB_CFLAGS", "-O2")
            .status()
            .map_err(|error| Failure::Run(format!("cannot run cobc: {error}")))?;
        if !status.success() {
            return Err(Failure::Run(format!("cobc could not compile {program}")));
        }
    }
    println!(
        "{} programs written to {}",
        PROGRAMS.len(),
        directory.display()
    );
    Ok(())
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let result = match words.as_slice() {
        ["build"] => build(Path::new("bin")),
        ["build", directory] => build(Path::new(directory)),
        ["generate", options @ ..] => generate(options),
        _ => Err(Failure::Usage("unknown command".into())),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure::Run(message)) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
        Err(Failure::Usage(message)) => {
            eprintln!("error: {message}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}
