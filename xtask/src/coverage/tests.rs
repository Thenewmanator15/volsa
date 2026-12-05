//! The tests of the coverage task's lists.

use super::{COVERED, NOT_COUNTED, pattern};
use crate::workspace_root;

#[test]
fn every_floor_is_a_whole_percent_and_every_crate_left_out_of_is_measured() {
    for (name, floor) in COVERED {
        let percent: u8 = floor.parse().unwrap_or_else(|_| panic!("{name}: {floor}"));
        assert!(percent <= 100, "{name}: {floor}");
    }
    for (owner, _) in NOT_COUNTED {
        assert!(COVERED.iter().any(|(name, _)| *name == owner), "{owner}");
    }
}

#[test]
fn every_file_left_out_is_there_so_that_none_has_gone_stale() {
    for (owner, files) in NOT_COUNTED {
        let src = workspace_root().join("crates").join(owner).join("src");
        for file in files {
            let path = src.join(file.trim_end_matches('/'));
            let there = if file.ends_with('/') {
                path.is_dir()
            } else {
                path.is_file()
            };
            assert!(there, "{owner}: {file} is not in {}", src.display());
        }
    }
}

#[test]
fn the_pattern_names_each_file_to_its_end_and_each_folder_with_all_in_it() {
    let files = ["runtime.rs", "runtime/opened.rs", "gpu/"];
    let slash = r"[/\\]";
    let made = format!(
        r"volsa-models{slash}src{slash}(runtime\.rs$|runtime{slash}opened\.rs$|gpu{slash})"
    );
    assert_eq!(pattern("volsa-models", &files), made);
}
