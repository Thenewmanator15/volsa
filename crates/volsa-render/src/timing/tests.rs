use std::cell::{Cell, RefCell};

use super::*;

/// Shows NW-06.
#[test]
fn work_is_always_handed_over_and_timed_by_the_clock_only_when_the_device_was_idle() {
    let handed = Cell::new(0);
    let hand_over = || handed.set(handed.get() + 1);
    let asked: RefCell<Vec<Box<dyn FnOnce() + Send>>> = RefCell::new(Vec::new());
    let hear = |said: Box<dyn FnOnce() + Send>| asked.borrow_mut().push(said);
    assert!(
        clocked_if(false, hand_over, hear).is_none(),
        "busy: not timed"
    );
    assert_eq!(handed.get(), 1, "but handed over all the same");
    assert!(asked.borrow().is_empty(), "and nothing is listened for");
    let done = clocked_if(true, hand_over, hear).expect("idle: timed");
    assert_eq!(handed.get(), 2);
    assert_eq!(
        heard_from(&done),
        Heard::NotYet,
        "nothing is known until the device says it is done, and nothing waits for that"
    );
    let said = asked
        .borrow_mut()
        .pop()
        .expect("the device was asked to say");
    said();
    let Heard::Said(took) = heard_from(&done) else {
        panic!("now it is known");
    };
    assert!(took < Duration::from_secs(60));
    assert_eq!(heard_from(&done), Heard::Never, "and it is said once");
}

/// Shows NW-06.
#[test]
fn a_device_never_heard_from_gives_no_time_and_keeps_nothing_waiting() {
    let asked: RefCell<Vec<Box<dyn FnOnce() + Send>>> = RefCell::new(Vec::new());
    let hear = |said: Box<dyn FnOnce() + Send>| asked.borrow_mut().push(said);
    let done = clocked_if(true, || {}, hear).expect("idle: timed");
    asked.borrow_mut().clear();
    assert_eq!(heard_from(&done), Heard::Never, "it will never say");
}

/// Shows NW-06.
#[test]
fn ticks_of_a_devices_stamps_are_turned_into_a_time() {
    assert_eq!(as_time(2_000_000, 2.5), Duration::from_millis(5));
    assert_eq!(as_time(1_000, 1.0), Duration::from_micros(1));
    assert_eq!(as_time(0, 1.0), Duration::ZERO);
    assert_eq!(
        as_time(5, f32::NAN),
        Duration::ZERO,
        "a period that is none"
    );
}
