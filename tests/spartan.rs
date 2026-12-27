//! Tests of the generator and of the compiled COBOL programs. They need GnuCOBOL.

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::OnceLock;
use std::thread::sleep;
use std::time::{Duration, Instant};

const SPARTAN: &str = env!("CARGO_BIN_EXE_spartan");
const DATABASE: &str = "spartan_tactical.dat";
const QUEUE: &str = "spartan_import.txt";

/// Empty directory of one test.
fn folder(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("spartan")
        .join(name);
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

fn checked(command: &mut Command) -> String {
    let output = command.output().unwrap();
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{command:?}: {errors}");
    assert_eq!(errors, "", "{command:?} must not print warnings");
    String::from_utf8(output.stdout).unwrap()
}

/// Folder with the five programs, compiled once.
fn programs() -> &'static Path {
    static PROGRAMS: OnceLock<PathBuf> = OnceLock::new();
    PROGRAMS.get_or_init(|| {
        let directory = folder("programs");
        checked(Command::new(SPARTAN).arg("build").arg(&directory));
        directory
    })
}

fn run(name: &str, directory: &Path, arguments: &[&str]) -> Output {
    Command::new(programs().join(format!("spartan_{name}")))
        .args(arguments)
        .current_dir(directory)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn code(name: &str, directory: &Path, arguments: &[&str]) -> i32 {
    run(name, directory, arguments).status.code().unwrap()
}

fn record(kind: &str, node: &str, integrity: &str, delta_v: &str) -> String {
    format!("{kind:<10}{node:<10}{integrity:>3}{delta_v:>5}\n")
}

fn scout() -> String {
    record("SCOUT", "A-001", "090", "00500")
}

fn start(directory: &Path, records: &str) {
    fs::write(directory.join("spartan_init.txt"), records).unwrap();
    assert_eq!(code("core", directory, &["--init"]), 0);
}

fn snapshot(directory: &Path) -> String {
    assert_eq!(code("snapshot_tool", directory, &[]), 0);
    fs::read_to_string(directory.join("spartan_snapshot.txt")).unwrap()
}

/// Run the interactive program in a terminal and press the keys, one group at a time.
fn terminal(directory: &Path, keys: &[&str]) -> bool {
    let core = programs().join("spartan_core");
    let session = format!("stty rows 30 cols 100; '{}'", core.display());
    let mut script = Command::new("script");
    // macOS and Linux have different versions of the program.
    if cfg!(target_os = "macos") {
        script.args(["-q", "/dev/null", "sh", "-c", &session]);
    } else {
        script.args(["--quiet", "--return", "--command", &session, "/dev/null"]);
    }
    let mut process = script
        .current_dir(directory)
        .env("TERM", "xterm")
        .env("COB_EXIT_WAIT", "N")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let mut keyboard = process.stdin.take().unwrap();
    for group in keys {
        sleep(Duration::from_millis(700));
        let _ = keyboard.write_all(group.as_bytes());
    }
    let limit = Instant::now() + Duration::from_secs(15);
    while Instant::now() < limit {
        if let Some(status) = process.try_wait().unwrap() {
            return status.success();
        }
        sleep(Duration::from_millis(50));
    }
    process.kill().unwrap();
    process.wait().unwrap();
    panic!("the terminal did not close");
}

#[test]
fn the_generator_writes_unique_fixed_width_records() {
    let directory = folder("generator");
    let generate = |file: &str, seed: &str| {
        let path = directory.join(file);
        checked(
            Command::new(SPARTAN)
                .args(["generate", "--records", "9000", "--seed", seed, "--output"])
                .arg(&path),
        );
        fs::read_to_string(path).unwrap()
    };
    let text = generate("one.txt", "7");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 9000);
    let mut undamaged = 0;
    for line in &lines {
        assert_eq!(line.len(), 28, "{line}");
        let integrity: u32 = line[20..23].parse().unwrap();
        let delta_v: u32 = line[23..].parse().unwrap();
        assert!(
            (30..=100).contains(&integrity) && delta_v >= 10_000,
            "{line}"
        );
        undamaged += usize::from(integrity == 100);
    }
    assert!((6000..6600).contains(&undamaged), "{undamaged}");
    let identifiers: BTreeSet<&str> = lines.iter().map(|line| &line[10..20]).collect();
    assert_eq!(identifiers.len(), 9000);
    assert_eq!(text, generate("same.txt", "7"));
    assert_ne!(text, generate("other.txt", "8"));
    start(&directory, &text);
    assert_eq!(snapshot(&directory).lines().count(), 9000);
}

#[test]
fn the_generator_reports_wrong_arguments_and_write_failures() {
    let directory = folder("generator_errors");
    let exit = |arguments: &[&str]| {
        let output = Command::new(SPARTAN)
            .args(arguments)
            .current_dir(&directory)
            .output()
            .unwrap();
        assert!(!output.stderr.is_empty());
        output.status.code().unwrap()
    };
    for arguments in [
        &[][..],
        &["other"],
        &["generate", "--records", "0"],
        &["generate", "--records", "9001"],
        &["generate", "--seed"],
        &["generate", "--seed", "-1"],
        &["generate", "--size", "1"],
    ] {
        assert_eq!(exit(arguments), 2, "{arguments:?}");
    }
    assert_eq!(exit(&["generate", "--output", "missing/init.txt"]), 1);
    assert_eq!(fs::read_dir(&directory).unwrap().count(), 0);
}

#[test]
fn the_terminal_creates_the_database_and_applies_a_directive() {
    let directory = folder("terminal");
    fs::write(directory.join("spartan_init.txt"), scout()).unwrap();
    assert!(terminal(
        &directory,
        &["a-001\r", "d\t015\r", "\r", "A-404\r", "\r", "quit\r"]
    ));
    assert_eq!(
        snapshot(&directory),
        record("SCOUT", "A-001", "075", "00125")
    );
}

#[test]
fn import_updates_and_inserts_and_audit_lists_the_assets() {
    let directory = folder("import");
    start(&directory, &scout());
    let (changed, new) = (
        record("SCOUT", "A-001", "075", "00480"),
        record("RELAY", "A-002", "080", "00600"),
    );
    fs::write(directory.join(QUEUE), format!("{changed}{new}")).unwrap();
    assert_eq!(code("import_tool", &directory, &[]), 0);
    assert_eq!(fs::read_to_string(directory.join(QUEUE)).unwrap(), "");
    assert_eq!(snapshot(&directory), format!("{changed}{new}"));
    assert_eq!(code("audit_tool", &directory, &[]), 0);
    let report = fs::read_to_string(directory.join("spartan_audit_report.txt")).unwrap();
    assert!(report.contains("A-001") && report.contains("A-002"));
}

#[test]
fn an_invalid_queue_changes_nothing() {
    let directory = folder("invalid_queue");
    start(&directory, &scout());
    for bad in [
        record("SCOUT", "A-001", "999", "00500"),
        record("SCOUT", "A-001", "0x0", "00500"),
        record("SCOUT", "A-001", "050", "  500"),
        record("SCOUT", "", "050", "00500"),
        record("SCOUT", "A-001", "050", "005001"),
        "SCOUT\n".into(),
    ] {
        let queue = record("SCOUT", "A-001", "010", "00001") + &bad;
        fs::write(directory.join(QUEUE), &queue).unwrap();
        let result = run("import_tool", &directory, &[]);
        assert_eq!(result.status.code(), Some(1), "{bad}");
        assert!(String::from_utf8_lossy(&result.stdout).contains("Invalid record 000002"));
        assert_eq!(fs::read_to_string(directory.join(QUEUE)).unwrap(), queue);
        assert_eq!(snapshot(&directory), scout());
    }
}

#[test]
fn a_missing_or_damaged_database_is_an_error() {
    let directory = folder("no_database");
    fs::write(directory.join(QUEUE), scout()).unwrap();
    for damaged in [false, true] {
        if damaged {
            fs::write(directory.join(DATABASE), "this is not a database").unwrap();
            assert_eq!(code("core", &directory, &[]), 1);
        }
        for name in ["import_tool", "snapshot_tool", "audit_tool"] {
            assert_eq!(code(name, &directory, &[]), 1, "{name}, damaged: {damaged}");
        }
        assert_eq!(code("action_tool", &directory, &["A-001", "R", "1"]), 1);
        assert_eq!(directory.join(DATABASE).exists(), damaged);
    }
    assert_eq!(fs::read_to_string(directory.join(QUEUE)).unwrap(), scout());
}

#[test]
fn a_failed_start_leaves_no_database() {
    let repeated = scout() + &record("RELAY", "A-001", "090", "00500");
    let texts = [
        None,
        Some(String::new()),
        Some(record("SCOUT", "A-001", "101", "00500")),
        Some(repeated),
    ];
    let directory = folder("failed_start");
    for text in texts {
        if let Some(text) = &text {
            fs::write(directory.join("spartan_init.txt"), text).unwrap();
        }
        assert_eq!(code("core", &directory, &[]), 1, "{text:?}");
        for entry in fs::read_dir(&directory).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            assert!(!name.starts_with(DATABASE), "{text:?} left {name}");
        }
    }
}

#[test]
fn init_creates_the_database_once() {
    let directory = folder("init");
    start(&directory, &scout());
    fs::write(
        directory.join("spartan_init.txt"),
        record("RELAY", "A-002", "090", "00500"),
    )
    .unwrap();
    assert_eq!(code("core", &directory, &["--init"]), 1);
    assert_eq!(code("core", &directory, &["--start"]), 2);
    assert_eq!(snapshot(&directory), scout());
}

#[test]
fn the_action_tool_changes_one_asset() {
    let directory = folder("action");
    let other = record("RELAY", "A-002", "100", "00800");
    start(&directory, &(scout() + &other));
    for (arguments, expected) in [
        (
            ["a-001", "d", "15"],
            record("SCOUT", "A-001", "075", "00125"),
        ),
        (
            ["A-001", "R", "999"],
            record("SCOUT", "A-001", "100", "50075"),
        ),
    ] {
        let result = run("action_tool", &directory, &arguments);
        assert_eq!(result.status.code(), Some(0));
        assert_eq!(String::from_utf8(result.stdout).unwrap(), expected);
        assert_eq!(snapshot(&directory), expected + &other);
    }
}

#[test]
fn wrong_actions_change_nothing() {
    let directory = folder("wrong_action");
    start(&directory, &scout());
    for (arguments, expected) in [
        (&[][..], 2),
        (&["A-001", "R"], 2),
        (&["A-001", "R", "1", "2"], 2),
        (&["A-001", "X", "1"], 2),
        (&["A-001", "RD", "1"], 2),
        (&["A-001", "R", "1000"], 2),
        (&["A-001", "R", "-1"], 2),
        (&["A-001", "R", "1 2"], 2),
        (&["A-001", "R", ""], 2),
        (&["A-0010000000", "R", "1"], 2),
        (&["A-009", "R", "1"], 1),
    ] {
        let result = run("action_tool", &directory, arguments);
        assert_eq!(result.status.code(), Some(expected), "{arguments:?}");
        assert!(
            result.stdout.is_empty() && !result.stderr.is_empty(),
            "{arguments:?}"
        );
    }
    assert_eq!(snapshot(&directory), scout());
}

#[test]
fn the_last_record_of_an_asset_wins_and_reruns_are_safe() {
    let directory = folder("repeated");
    start(&directory, &scout());
    let (relay, probe) = (
        record("RELAY", "A-002", "020", "00002"),
        record("PROBE", "A-001", "030", "00003"),
    );
    let queue = record("SCOUT", "A-001", "010", "00001") + &relay + &probe;
    for _ in 0..2 {
        fs::write(directory.join(QUEUE), &queue).unwrap();
        assert_eq!(code("import_tool", &directory, &[]), 0);
        assert_eq!(snapshot(&directory), format!("{probe}{relay}"));
    }
}

const PHYSICS_DRIVER: &str = r#"identification division.
program-id. driver.
data division.
working-storage section.
01 integrity pic 9(3).
01 delta-v pic 9(5).
01 magnitude pic 9(3).
01 directive pic x.
procedure division.
    perform varying magnitude from 0 by 1 until magnitude > 998
        move "R" to directive
        perform apply-it
        move "D" to directive
        perform apply-it
    end-perform
    stop run.
apply-it.
    move 50 to integrity
    move 30000 to delta-v
    call "SPARTAN-PHYSICS" using by reference integrity by reference delta-v
        by content directive by content magnitude
    display directive magnitude integrity delta-v.
end program driver.
"#;

#[test]
fn the_physics_handles_every_magnitude() {
    let directory = folder("physics");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/spartan_physics.cbl");
    let program = PHYSICS_DRIVER.to_string() + &fs::read_to_string(source).unwrap();
    fs::write(directory.join("driver.cbl"), program).unwrap();
    checked(
        Command::new("cobc")
            .args(["-x", "-free", "-o", "driver", "driver.cbl"])
            .env("COB_CFLAGS", "-O2")
            .current_dir(&directory),
    );
    let text = checked(&mut Command::new(directory.join("driver")));
    assert_eq!(text.lines().count(), 2 * 999);
    for line in text.lines() {
        let number = |range: std::ops::Range<usize>| line[range].parse::<i64>().unwrap();
        let (magnitude, integrity, delta_v) = (number(1..4), number(4..7), number(7..12));
        let (sign, per_unit) = if line.starts_with('R') {
            (1, 50)
        } else {
            (-1, 25)
        };
        assert_eq!(integrity, (50 + sign * magnitude).clamp(0, 100), "{line}");
        assert_eq!(
            delta_v,
            (30_000 + sign * per_unit * magnitude).clamp(0, 99_999),
            "{line}"
        );
    }
}
