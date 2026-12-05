//! The tests of opening label files from the window: what is said while they wait, and what
//! is held.

use super::*;

#[test]
fn labels_named_at_the_start_say_once_that_they_wait_for_a_series_with_a_3d_view() {
    use crate::scene::SceneStatus;
    let no_view = || SceneStatus::Unavailable(vec!["why".to_owned()]);
    let mut state = AppState::default();
    let mut opening = Opening::waiting_for(Some(PathBuf::from("labels.nii.gz")));
    assert_eq!(opening.waiting_notice(&state), None, "nothing is shown yet");
    state.scene.status = SceneStatus::Building { done: 1, of: 9 };
    assert_eq!(
        opening.waiting_notice(&state),
        None,
        "a 3D view is on its way"
    );
    state.scene.status = no_view();
    let notice = opening.waiting_notice(&state).expect("said");
    assert_eq!(notice.text, LABELS_WAIT);
    assert_eq!(
        notice.key,
        Some(NOTHING_TO_LABEL_KEY),
        "it goes when labels are opened"
    );
    assert!(LABELS_WAIT.contains("waiting") && LABELS_WAIT.contains("3D view"));
    assert_eq!(opening.waiting_notice(&state), None, "said once");
    let mut none_named = Opening::default();
    assert_eq!(
        none_named.waiting_notice(&state),
        None,
        "no labels were named"
    );
}

#[test]
fn a_dropped_file_is_opened_as_labels_or_as_a_scan_by_its_name() {
    let mut opening = Opening::default();
    let scan = PathBuf::from("some/export.zip");
    assert_eq!(opening.opening(scan.clone()), Action::OpenPath(scan));
    assert_eq!(
        opening.renamed(PathBuf::from("names.json")),
        None,
        "no labels yet"
    );
    for name in ["head/labels.nii.gz", "head/LABELS.NII"] {
        let labels = PathBuf::from(name);
        let open = Action::OpenLabels {
            labels: labels.clone(),
            table: None,
        };
        assert_eq!(opening.opening(labels), open);
    }
    let renamed = Action::OpenLabels {
        labels: PathBuf::from("head/LABELS.NII"),
        table: Some(PathBuf::from("names.ctbl")),
    };
    assert_eq!(opening.renamed(PathBuf::from("names.ctbl")), Some(renamed));
    assert!(!is_label_file(&PathBuf::from("nii")) && !is_label_file(&PathBuf::from("a.nii.zip")));
}

#[test]
fn the_looks_are_sent_to_the_device_once_and_again_only_when_they_change() {
    let look = |opacity| volsa_render::PartLook {
        colour: [1, 2, 3],
        opacity,
        through: false,
    };
    let mut sent = None;
    assert!(fresh(&mut sent, (vec![look(1.0)], None)), "the first time");
    assert!(
        !fresh(&mut sent, (vec![look(1.0)], None)),
        "nothing has changed"
    );
    assert!(
        fresh(&mut sent, (vec![look(0.0)], None)),
        "a part was hidden"
    );
    assert!(fresh(&mut sent, (vec![look(0.5)], None)), "or faded");
    assert!(fresh(&mut sent, (vec![look(0.5)], Some(0))), "or selected");
    assert!(!fresh(&mut sent, (vec![look(0.5)], Some(0))));
    assert_eq!(
        sent,
        Some((vec![look(0.5)], Some(0))),
        "what was sent last is kept"
    );
}
