//! The tests of the tasks in `main.rs`.

use std::ffi::OsStr;
use std::process::Command;

use super::{
    Counts, EVERY_TEST, NO_GPU_TESTS, counted_lines, counts_in, gpu_tests_asked, gpu_tests_in,
    listed, passed_in, skipped_in, some_listed, workspace_root,
};

#[test]
fn the_gate_runs_every_test_program_however_many_fail() {
    // Cargo otherwise stops at the first test program that fails, and hides the rest.
    assert!(EVERY_TEST.contains(&"--no-fail-fast"), "{EVERY_TEST:?}");
}

#[test]
fn the_gate_leaves_out_the_tests_that_draw_only_when_asked_and_refuses_anything_else() {
    let asked = |words: &[&str]| -> Vec<String> { words.iter().map(|&w| w.to_owned()).collect() };
    assert_eq!(gpu_tests_asked(&asked(&[])), Ok(true));
    assert_eq!(gpu_tests_asked(&asked(&["--no-gpu-tests"])), Ok(false));
    let usage = Err("usage: cargo xtask check [--no-gpu-tests]".to_owned());
    let wrong: [&[&str]; 4] = [
        &["--no-gpu-test"],
        &["--no-gpu-tests", "--no-gpu-tests"],
        &["--local"],
        &[""],
    ];
    for words in wrong {
        assert_eq!(gpu_tests_asked(&asked(words)), usage, "{words:?}");
    }
}

#[test]
fn the_test_step_sets_the_variable_only_when_asked_and_otherwise_takes_it_away() {
    let variable = |gpu_tests: bool| {
        let mut command = Command::new("cargo");
        // As if the shell that started the gate held it already.
        command.env(NO_GPU_TESTS, "1");
        gpu_tests_in(&mut command, gpu_tests);
        let envs: Vec<_> = command.get_envs().collect();
        assert_eq!(envs.len(), 1, "{envs:?}");
        assert_eq!(envs[0].0, OsStr::new(NO_GPU_TESTS));
        envs[0].1.map(OsStr::to_owned)
    };
    assert_eq!(variable(false).as_deref(), Some(OsStr::new("1")));
    // A full run takes it away, so that a shell that has it set does not skip those tests.
    assert_eq!(variable(true), None);
}

#[test]
fn the_crates_whose_tests_draw_read_the_variable_the_gate_sets() {
    let read = format!("const NO_GPU_TESTS: &str = \"{NO_GPU_TESTS}\";");
    let readers = [
        "crates/volsa-render/src/testing.rs",
        "crates/volsa-app/src/testing/device.rs",
    ];
    for path in readers {
        let text = std::fs::read_to_string(workspace_root().join(path)).expect("readable");
        assert!(text.contains(&read), "{path} does not hold {read}");
    }
}

#[test]
fn a_listing_names_its_tests_and_nothing_else() {
    let listing = "network::tests::a_stop_set_beforehand_stops: test\n\
                   the_volume_is_prepared_as_python_prepares_it: test\n\
                   a_made_up_benchmark: bench\n\
                   \n\
                   2 tests, 1 benchmark\n";
    let names = [
        "network::tests::a_stop_set_beforehand_stops",
        "the_volume_is_prepared_as_python_prepares_it",
    ];
    assert_eq!(listed(listing), names);
    // A listing with no test in it names none: empty, or only lines that are not tests.
    let none: Vec<String> = Vec::new();
    assert_eq!(listed(""), none);
    assert_eq!(listed("\n0 tests, 0 benchmarks\n"), none);
    assert_eq!(listed("a name: test and more\n: testing\n"), none);
    // A crate that lists none has not been checked, and that is said, not passed over.
    let said = some_listed("volsa-models", none.clone());
    let why = "volsa-models lists no ignored test, so nothing would have been checked there";
    assert_eq!(said, Err(why.to_owned()));
    let some = vec!["a_made_up_test".to_owned()];
    assert_eq!(some_listed("volsa-models", some.clone()), Ok(some));
}

#[test]
fn a_test_that_skipped_its_work_says_so_in_a_line_of_its_own_words() {
    let why = Some("this computer has no graphics card that is Integrated");
    let alone = "skipped: this computer has no graphics card that is Integrated";
    assert_eq!(skipped_in(alone), why);
    // The first line a test prints follows the test program's own words for the test.
    let first = format!("test the_standard_model_on_integrated_graphics ... {alone}");
    assert_eq!(skipped_in(&first), why);
    let others = [
        "",
        "test a_name ... ok",
        "the standard model on the processor: 40.2 s in all",
        "  against Python: 0 voxels differ; skipped: nothing",
        "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 8 filtered out",
    ];
    for line in others {
        assert_eq!(skipped_in(line), None, "{line}");
    }
}

#[test]
fn only_the_line_that_sums_up_a_run_says_how_many_tests_passed() {
    let one = "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 9 filtered out";
    let none = "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 46 filtered out";
    let failed = "test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured";
    let twelve = "test result: ok. 12 passed; 0 failed; 3 ignored; finished in 2.73s";
    let sums = [(one, 1), (none, 0), (failed, 0), (twelve, 12)];
    for (line, passed) in sums {
        assert_eq!(passed_in(line), passed, "{line}");
    }
    // What a test prints, and what stands round it, says nothing of how many passed.
    let others = [
        "",
        "running 1 test",
        "test network::tests::a_stop_set_beforehand_stops ... ok",
        "1 passed; 0 failed",
        "test result: ok. some passed",
        "  against Python: test result: ok. 1 passed",
    ];
    for line in others {
        assert_eq!(passed_in(line), 0, "{line}");
    }
}

#[test]
fn the_line_that_sums_up_a_run_says_how_many_passed_failed_and_were_ignored() {
    let line = "test result: ok. 12 passed; 0 failed; 3 ignored; 0 measured; 9 filtered out";
    let twelve = Counts {
        passed: 12,
        failed: 0,
        ignored: 3,
    };
    assert_eq!(counts_in(line), twelve);
    let failed = "test result: FAILED. 4 passed; 2 failed; 0 ignored; 0 measured";
    assert_eq!(counts_in(failed).failed, 2);
    assert_eq!(counts_in("running 12 tests"), Counts::default());
    let mut sum = twelve;
    sum.add(counts_in(failed));
    assert_eq!((sum.passed, sum.failed, sum.ignored), (16, 2, 3));
}

#[test]
fn a_line_that_is_only_a_requirement_tag_is_not_counted_against_the_length_limit() {
    // Written in pieces, so that no line of this file is a tag the records would read.
    let doc = "///";
    let text = [
        format!("{doc} What the test is about."),
        format!("{doc} Shows UI-05."),
        format!("    {doc} Shows UI-05 and UI-07."),
        "#[test]".to_owned(),
        "fn a_made_up_test() {}".to_owned(),
    ]
    .join("\n");
    assert_eq!(counted_lines(&text), 3);
    // A line that only starts like one, or does not read as one, is counted as any other.
    let others = "/// Shows the way.\n/// Shows UI-05\n// Shows UI-05.\n";
    assert_eq!(counted_lines(others), 3);
}
