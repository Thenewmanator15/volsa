//! The stopwatch, with made-up times and no window.

use std::time::{Duration, Instant};

use super::summary::{SLOW, SMOOTH};
use super::{Frame, Phase, RING, Recorder, Summary, handing, take_handed};

/// A whole number of milliseconds.
fn ms(count: u64) -> Duration {
    Duration::from_millis(count)
}

/// Record one frame whose pictures took `pictures` and nothing else took any time, beginning
/// at `at`; gives when it ended.
fn frame_of(recorder: &mut Recorder, at: Instant, pictures: Duration) -> Instant {
    let _ = recorder.begin(at, None);
    let ended = at + pictures;
    recorder.end(Phase::Pictures, ended);
    ended
}

/// Shows ST-01.
#[test]
fn each_lap_is_charged_to_its_phase_and_the_frame_is_their_sum() {
    let mut recorder = Recorder::new();
    let start = Instant::now();
    assert_eq!(recorder.begin(start, None), None, "no frame came before");
    recorder.lap(Phase::Reports, start + ms(1));
    recorder.lap(Phase::Bars, start + ms(3));
    recorder.lap(Phase::Pictures, start + ms(8));
    recorder.lap(Phase::Panel, start + ms(9));
    recorder.end(Phase::Actions, start + ms(10));
    let frame = recorder.last().expect("a frame was recorded");
    assert_eq!(frame.took(Phase::Reports), ms(1));
    assert_eq!(frame.took(Phase::Bars), ms(2));
    assert_eq!(frame.took(Phase::Pictures), ms(5));
    assert_eq!(frame.took(Phase::Panel), ms(1));
    assert_eq!(frame.took(Phase::Actions), ms(1));
    assert_eq!(frame.took(Phase::Uploads), Duration::ZERO);
    assert_eq!(frame.whole(), ms(10));
    assert_eq!(frame.longest(), (Phase::Pictures, ms(5)));
}

/// Shows ST-01.
#[test]
fn a_phase_met_twice_in_a_frame_is_charged_both_times() {
    let mut recorder = Recorder::new();
    let start = Instant::now();
    let _ = recorder.begin(start, None);
    recorder.lap(Phase::Actions, start + ms(2));
    recorder.lap(Phase::Pictures, start + ms(3));
    recorder.end(Phase::Actions, start + ms(6));
    let frame = recorder.last().expect("recorded");
    assert_eq!(frame.took(Phase::Actions), ms(5));
}

/// Shows ST-01.
#[test]
fn what_was_handed_to_the_card_is_taken_out_of_the_phase_it_happened_in() {
    let mut recorder = Recorder::new();
    let start = Instant::now();
    let _ = recorder.begin(start, None);
    recorder.lap(Phase::Bars, start + ms(1));
    // Four of the pictures' ten milliseconds were spent handing a slab to the card.
    recorder.within(Phase::Uploads, ms(4));
    recorder.lap(Phase::Pictures, start + ms(11));
    recorder.end(Phase::Panel, start + ms(12));
    let frame = recorder.last().expect("recorded");
    assert_eq!(frame.took(Phase::Uploads), ms(4));
    assert_eq!(frame.took(Phase::Pictures), ms(6));
    assert_eq!(frame.whole(), ms(12), "nothing is counted twice");
    // More than the lap held is not taken out of it twice over.
    let _ = recorder.begin(start + ms(20), None);
    recorder.within(Phase::Uploads, ms(9));
    recorder.end(Phase::Pictures, start + ms(25));
    let frame = recorder.last().expect("recorded");
    assert_eq!(frame.took(Phase::Pictures), Duration::ZERO);
    assert_eq!(frame.took(Phase::Uploads), ms(9));
}

/// Shows ST-01.
#[test]
fn the_whole_of_a_frame_arrives_with_the_next_and_the_rest_is_painting() {
    let mut recorder = Recorder::new();
    let start = Instant::now();
    let ended = frame_of(&mut recorder, start, ms(4));
    assert_eq!(recorder.last().map(Frame::whole), Some(ms(4)));
    // The window library says the frame took seven milliseconds from end to end.
    let finished = recorder.begin(ended + ms(10), Some(ms(7)));
    let finished = finished.expect("the frame before is given back, whole");
    assert_eq!(finished.took(Phase::Painting), ms(3));
    assert_eq!(finished.whole(), ms(7));
    assert_eq!(finished.took(Phase::Pictures), ms(4));
    // A whole shorter than what was timed inside it leaves no painting, and takes nothing away.
    recorder.end(Phase::Pictures, ended + ms(15));
    let finished = recorder.begin(ended + ms(30), Some(ms(2)));
    let finished = finished.expect("given back");
    assert_eq!(finished.took(Phase::Painting), Duration::ZERO);
    assert_eq!(finished.whole(), ms(5));
}

/// Shows ST-01.
#[test]
fn the_time_between_frames_is_nobodys() {
    let mut recorder = Recorder::new();
    let start = Instant::now();
    let ended = frame_of(&mut recorder, start, ms(2));
    // The window slept for a second, as it does when nothing asks for a frame.
    let _ = frame_of(&mut recorder, ended + ms(1000), ms(3));
    let wholes: Vec<Duration> = recorder.frames().map(Frame::whole).collect();
    assert_eq!(wholes, [ms(2), ms(3)]);
}

/// Shows ST-04.
#[test]
fn a_frame_that_was_never_ended_is_kept_as_far_as_it_got_and_told_no_whole() {
    // A window out of sight has its reports taken in and nothing drawn.
    let mut recorder = Recorder::new();
    let start = Instant::now();
    let ended = frame_of(&mut recorder, start, ms(4));
    let _ = recorder.begin(ended + ms(5), Some(ms(6)));
    recorder.lap(Phase::Reports, ended + ms(6));
    // The whole told now is still the first frame's, and is not given to this one.
    let unfinished = recorder.begin(ended + ms(50), Some(ms(6)));
    assert_eq!(unfinished.map(|frame| frame.whole()), Some(ms(1)));
    recorder.end(Phase::Pictures, ended + ms(52));
    let wholes: Vec<Duration> = recorder.frames().map(Frame::whole).collect();
    assert_eq!(wholes, [ms(6), ms(1), ms(2)]);
}

/// Shows ST-04.
#[test]
fn a_pass_drawn_again_in_the_same_frame_is_the_same_frame() {
    let mut recorder = Recorder::new();
    let start = Instant::now();
    let _ = recorder.begin(start, None);
    recorder.end(Phase::Pictures, start + ms(3));
    // The interface threw the pass away and drew it again before showing anything.
    recorder.again(start + ms(4));
    recorder.lap(Phase::Bars, start + ms(5));
    recorder.end(Phase::Pictures, start + ms(9));
    assert_eq!(recorder.frames().count(), 1);
    let finished = recorder.begin(start + ms(20), Some(ms(12)));
    let finished = finished.expect("given back");
    assert_eq!(finished.took(Phase::Pictures), ms(7));
    assert_eq!(finished.took(Phase::Bars), ms(1));
    assert_eq!(finished.took(Phase::Painting), ms(4));
    // With no frame to go on with, a pass drawn again begins one.
    let mut fresh = Recorder::new();
    fresh.again(start);
    fresh.end(Phase::Bars, start + ms(1));
    assert_eq!(fresh.frames().count(), 1);
}

/// Shows ST-02.
#[test]
fn only_the_last_frames_are_kept_oldest_first() {
    let mut recorder = Recorder::new();
    let mut at = Instant::now();
    let count = RING as u64 + 10;
    for frame in 0..count {
        at = frame_of(&mut recorder, at, Duration::from_micros(frame + 1));
    }
    let kept: Vec<Duration> = recorder.frames().map(Frame::whole).collect();
    assert_eq!(kept.len(), RING);
    assert_eq!(kept.first(), Some(&Duration::from_micros(11)));
    assert_eq!(kept.last(), Some(&Duration::from_micros(count)));
    assert_eq!(recorder.last().map(Frame::whole), kept.last().copied());
}

/// Shows ST-02.
#[test]
fn recording_a_frame_takes_no_room_that_was_not_there_from_the_start() {
    let mut recorder = Recorder::new();
    let (ring, room) = recorder.room();
    let mut at = Instant::now();
    for _ in 0..3 * RING {
        at = frame_of(&mut recorder, at, ms(1));
        let _ = recorder.summary();
    }
    assert_eq!(recorder.room(), (ring, room), "nothing grew");
}

/// Shows ST-03.
#[test]
fn the_summary_says_the_usual_the_99th_the_worst_and_how_many_were_over() {
    let mut recorder = Recorder::new();
    assert_eq!(recorder.summary(), Summary::default(), "of no frames");
    let mut at = Instant::now();
    // A hundred frames: ninety of 2 ms, seven of 20 ms, two of 40 ms and one of 90 ms.
    let times = [(90, 2), (7, 20), (2, 40), (1, 90)];
    for (count, took) in times {
        for _ in 0..count {
            let _ = recorder.begin(at, None);
            recorder.lap(Phase::Bars, at + ms(1));
            at += ms(took);
            recorder.end(Phase::Panel, at);
        }
    }
    let summary = recorder.summary();
    assert_eq!(summary.frames, 100);
    assert_eq!(summary.usual, ms(2));
    assert_eq!(summary.p99, ms(40), "the 99th of a hundred, in order");
    assert_eq!(summary.worst, ms(90));
    assert_eq!(summary.over_smooth, 10);
    assert_eq!(summary.over_slow, 3);
    assert_eq!(summary.worst_in, Some((Phase::Panel, ms(89))));
}

/// Shows ST-03.
#[test]
fn a_frame_is_over_a_budget_only_when_it_is_longer() {
    let frames = [SMOOTH, SLOW, SLOW + Duration::from_micros(1)].map(Frame::of_pictures);
    let summary = Summary::of(frames.iter(), &mut Vec::new());
    assert_eq!((summary.over_smooth, summary.over_slow), (2, 1));
    assert_eq!(summary.usual, SLOW, "the middle of three");
    assert_eq!(summary.p99, summary.worst);
    let one = [Frame::of_pictures(ms(5))];
    let summary = Summary::of(one.iter(), &mut Vec::new());
    assert_eq!(
        (summary.usual, summary.p99, summary.worst),
        (ms(5), ms(5), ms(5))
    );
}

/// Shows ST-06.
#[test]
fn the_speed_line_says_the_usual_frame_and_the_worst_and_where_it_was() {
    assert_eq!(
        Summary::default().line(),
        None,
        "nothing to say of no frames"
    );
    let frames = [ms(3), ms(3), ms(12)].map(Frame::of_pictures);
    let summary = Summary::of(frames.iter(), &mut Vec::new());
    let line = summary.line().expect("a line");
    assert_eq!(line, "Frame 3.0 ms, worst 12 ms (pictures)");
    // It holds times and the name of a part of the window, and nothing else.
    let fast = [Frame::of_pictures(Duration::from_micros(440))];
    let line = Summary::of(fast.iter(), &mut Vec::new()).line();
    assert_eq!(
        line.as_deref(),
        Some("Frame 0.4 ms, worst 0.4 ms (pictures)")
    );
}

/// Shows ST-01.
#[test]
fn every_phase_has_its_own_name_in_plain_words() {
    let names: Vec<&str> = Phase::ALL.iter().map(|phase| phase.name()).collect();
    for (place, name) in names.iter().enumerate() {
        assert_ne!(*name, "");
        assert_eq!(names.iter().position(|other| other == name), Some(place));
    }
    assert_eq!(names.len(), super::PHASES);
}

/// Shows ST-01.
#[test]
fn work_handed_to_the_card_is_timed_where_it_is_done_and_taken_once() {
    let _ = take_handed();
    let made = handing(|| {
        std::thread::sleep(ms(2));
        7
    });
    assert_eq!(made, 7, "what the work gives is given back");
    handing(|| std::thread::sleep(ms(2)));
    let took = take_handed();
    assert!(took >= ms(4), "both pieces of work are counted: {took:?}");
    assert_eq!(take_handed(), Duration::ZERO, "and taken once");
}
