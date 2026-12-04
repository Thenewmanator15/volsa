use std::fs;

use super::*;
use crate::open_source;
use crate::testkit::MemorySource;

fn memory(files: &[(&str, &[u8])]) -> Box<dyn SeriesSource> {
    let files = files
        .iter()
        .map(|(name, bytes)| ((*name).to_owned(), bytes.to_vec()))
        .collect();
    Box::new(MemorySource::new(files))
}

fn names(source: &mut dyn SeriesSource) -> Vec<String> {
    let mut names = Vec::new();
    source
        .visit_files(&mut |name, _| {
            names.push(name.to_owned());
            Ok(())
        })
        .expect("every file is visited");
    names
}

/// Shows WP-03.
#[test]
fn an_added_exports_files_are_named_apart_and_the_firsts_do_not_change() {
    // Two made-up exports that name their files alike.
    let first = memory(&[
        ("IMAGES/I0001", b"first one"),
        ("IMAGES/I0002", b"first two"),
    ]);
    let second = memory(&[("IMAGES/I0001", b"second one")]);
    let mut joined = Joined::of(first, Prefixed::new(added_prefix(2), second));
    let listed = names(&mut joined);
    assert_eq!(
        listed,
        ["IMAGES/I0001", "IMAGES/I0002", "\u{0}2/IMAGES/I0001"]
    );
    let unique: std::collections::BTreeSet<_> = listed.iter().collect();
    assert_eq!(unique.len(), listed.len(), "no two names collide");
    assert_eq!(joined.read("IMAGES/I0001").expect("reads"), b"first one");
    assert_eq!(
        joined.read("\u{0}2/IMAGES/I0001").expect("reads"),
        b"second one"
    );
    assert!(joined.read("\u{0}3/IMAGES/I0001").is_err());
}

/// Shows WP-03.
#[test]
fn a_join_of_a_join_reads_every_export_and_its_readers_do_too() {
    let dir = tempfile::tempdir().expect("a folder");
    for (folder, text) in [("a", "of a"), ("b", "of b"), ("c", "of c")] {
        let path = dir.path().join(folder).join("S1");
        fs::create_dir_all(&path).expect("folder is made");
        fs::write(path.join("I1"), text).expect("written");
    }
    let open = |folder: &str| open_source(&dir.path().join(folder)).expect("opens");
    let two = Joined::of(open("a"), Prefixed::new(added_prefix(2), open("b")));
    let three = Joined::of(Box::new(two), Prefixed::new(added_prefix(5), open("c")));
    let mut reader = three.another_reader().expect("folders give readers");
    assert_eq!(reader.read("S1/I1").expect("reads"), b"of a");
    assert_eq!(reader.read("\u{0}2/S1/I1").expect("reads"), b"of b");
    assert_eq!(reader.read("\u{0}5/S1/I1").expect("reads"), b"of c");
}

/// Shows WP-03.
#[test]
fn an_added_export_visits_the_files_it_is_asked_for_by_their_added_names() {
    let dir = tempfile::tempdir().expect("a folder");
    let folder = dir.path().join("export");
    fs::create_dir_all(folder.join("S1")).expect("folder is made");
    fs::write(folder.join("S1").join("I1"), b"one").expect("written");
    fs::write(folder.join("S1").join("I2"), b"two").expect("written");
    let mut added = Prefixed::new(added_prefix(4), open_source(&folder).expect("opens"));
    let all = added.names().expect("a folder says its names");
    assert_eq!(all, ["\u{0}4/S1/I1", "\u{0}4/S1/I2"]);
    let mut seen = Vec::new();
    added
        .visit_these(&all[1..], &mut |name, contents| {
            let mut bytes = Vec::new();
            contents.read_to_end(&mut bytes)?;
            seen.push((name.to_owned(), bytes));
            Ok(())
        })
        .expect("visits");
    assert_eq!(seen, [("\u{0}4/S1/I2".to_owned(), b"two".to_vec())]);
    assert!(
        added
            .visit_these(&["S1/I1".to_owned()], &mut |_, _| Ok(()))
            .is_err()
    );
}
