//! What the gate's test run counted: the tests that passed, failed and were ignored, added up
//! from the line each test program ends with. The release record states them.

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

/// How many tests passed, failed and were ignored.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// The tests that passed.
    pub passed: u32,
    /// The tests that failed.
    pub failed: u32,
    /// The tests marked `#[ignore]`, which `cargo test` passes by.
    pub ignored: u32,
}

impl Counts {
    /// Adds another run's counts to these.
    pub fn add(&mut self, other: Counts) {
        self.passed += other.passed;
        self.failed += other.failed;
        self.ignored += other.ignored;
    }
}

/// What a line of a test program's output counts: the line that sums up a run reads
/// `test result: ok. 1 passed; 0 failed; 0 ignored;` and so on. Any other line counts none.
pub fn counts_in(line: &str) -> Counts {
    let mut counts = Counts::default();
    let summed = line
        .strip_prefix("test result: ")
        .and_then(|rest| rest.split_once(". "));
    for count in summed.map_or("", |(_, counts)| counts).split("; ") {
        let Some((number, what)) = count.split_once(' ') else {
            continue;
        };
        let Ok(number) = number.parse() else {
            continue;
        };
        match what {
            "passed" => counts.passed = number,
            "failed" => counts.failed = number,
            "ignored" => counts.ignored = number,
            _ => {}
        }
    }
    counts
}

/// Runs cargo with `args` at the root of the repository, as `run` does, letting through what
/// it prints, and adds up what the test programs counted. Without `gpu_tests`, the tests that
/// draw on a graphics device skip their work.
pub fn counted(args: &[&str], gpu_tests: bool) -> Result<Counts, String> {
    let shown = format!("cargo {}", args.join(" "));
    println!("\n==> {shown}");
    let mut command = Command::new("cargo");
    command
        .args(args)
        .current_dir(crate::workspace_root())
        .stdout(Stdio::piped());
    crate::gpu_tests_in(&mut command, gpu_tests);
    let mut running = command
        .spawn()
        .map_err(|error| format!("could not start `{shown}`: {error}"))?;
    let printed = running.stdout.take();
    let mut printed =
        BufReader::new(printed.ok_or_else(|| format!("`{shown}` has nowhere to print"))?);
    let (mut counts, mut line) = (Counts::default(), Vec::new());
    loop {
        line.clear();
        let read = printed.read_until(b'\n', &mut line);
        if read.map_err(|error| format!("could not read from `{shown}`: {error}"))? == 0 {
            break;
        }
        let text = String::from_utf8_lossy(&line);
        print!("{text}");
        counts.add(counts_in(text.trim_end()));
    }
    let status = running
        .wait()
        .map_err(|error| format!("lost `{shown}`: {error}"))?;
    if status.success() {
        Ok(counts)
    } else {
        Err(format!("`{shown}` failed"))
    }
}
