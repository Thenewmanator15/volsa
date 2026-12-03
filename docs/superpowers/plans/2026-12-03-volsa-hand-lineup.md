# Volsa's Best Guess, Lining Up by Hand, Fine-tune and Lock Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Let a person line two dates up when Volsa refuses (or put a fair match right): Volsa shows its best guess in amber, the person drags the scan compared into place, Volsa fine-tunes from there, and the person locks it, remembered on this computer.

**Architecture:** `volsa-volume::fit` hands back up to three refined candidates and gains `fine_tune`, a narrow search from a given start judged by its own verdict. In `volsa-app`, a comparison carries an `Adjusting` go (placement, undo steps, fine-tune state) and a lock per pair of sittings that wins over Volsa's fit; every change is six numbers in the reducer, the placement reaching the card through the existing `Comparing::lined_up()` uniform. Locks are written beside the kept places under the two Frame of Reference digests; the pointer and keys turn screen movement into patient millimetres with the view's own mapping.

**Tech Stack:** Rust workspace (`volsa-core`, `volsa-volume`, `volsa-app`), egui/egui_wgpu, rayon, serde_json.

**Spec:** `docs/superpowers/specs/2026-12-03-volsa-hand-lineup-design.md` (read with `docs/superpowers/specs/2026-12-03-volsa-wipe-design.md`, its As built section).

## Global Constraints

- Work on branch `next/hand-lineup` in `G:\dev\projects\volsa-next`; never switch branches.
- The gate: from `G:\dev\projects\volsa-next`, `CARGO_TARGET_DIR=/c/volsa-targets/main cargo xtask check` (fmt, clippy pedantic, files at most 400 lines, functions at most 60 lines, tests, docs). It passes before every commit.
- Per-crate tests while working, e.g. `CARGO_TARGET_DIR=/c/volsa-targets/main cargo test -p volsa-volume --lib fit::`.
- Never run bare `py` or `python` on this PC.
- The window's thread reads no disk, never waits on the card, and does no scan-sized work: a drag or key changes six numbers in the reducer and nothing else (budget: under 2 ms a frame at the 99th in a hundred frames).
- GPU first: the compared scan's placement reaches the card only through `Comparing::lined_up()`, the uniform the plane shader already reads. Nothing is resampled on the processor.
- No new memory the size of a scan: fine-tune uses the volumes and copies the fit already uses.
- Plain words in everything the window says; nothing says a change, growth or progression was found. Every new fixed sentence joins `crate::compare::SAID` (update the array's length) and passes `ui/help/wording_compare_tests.rs`. Every "why not" sentence ends with a full stop.
- Every new button and key is an entry of the action list (`ui/commands/table/`), with its reason when it cannot be used; no two commands share a key (`ui/commands/tests.rs::no_two_commands_share_a_key`).
- Exact values from the spec: fine-tune bounds `10` degrees and `15` mm; up to `3` guesses, those within `16` mm of a better one left out; two fine-tuned pairs agree within `4` mm (`choose::AGREE_MM`); locks at most `500` (`MAX_PLACES`), oldest dropped first; keys move `1` mm (`5` with Shift) and turn `1` degree (`5` with Shift); fine-tune given up within `50` ms and no slower than a full fit (0.2 to 1.4 s at full size on 20 threads).
- Exact copy from the spec: "Volsa's best guess, not confirmed: check it"; "Guess 2 of 3"; "Next guess"; "Line up by hand"; "Lining up by hand: drag to move, Shift+drag to turn"; "Fine-tune"; "Lock"; "Cancel"; "Fine-tuning"; "Lined up by hand"; "Lined up by hand, fine-tuned by Volsa"; "Volsa could not confirm this: lined up by hand"; "Volsa's best guess, locked by you"; "Unlock"; "Forget"; "Volsa fine-tunes on a matching T1, T2, FLAIR or PD scan from each date, and these dates have none."
- A lock is kept under the two Frame of Reference digests only (never the identifiers), holding six numbers and who lined it up, nothing from the files.
- Only made-up data in tests and docs; never anything from a real person's scans or numbers worked out from them.
- Requirements `WP-H1`.. go in `docs/quality/requirements.md` under the wipe's section, each naming its test; risks in `docs/quality/risk-register.md` (R-WP-F1 changes; new `R-WP-H` entries); usability in `docs/quality/usability.md`; `CHANGELOG.md` under Unreleased. Task 11 writes them; earlier tasks name the tests they cite.
- Commit messages end with the line `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Review Focus

- **A Shift+drag that begins on, or passes over, its own start point:** the angle there is undefined; a person expects no spin. The turn waits until the pointer is 8 points or more from where the drag began (Task 10, `a_turn_waits_until_the_pointer_is_clear_of_where_the_drag_began`).
- **A mirrored, quarter-turned or radiological view:** a person expects the scan to follow the pointer and the arrows to move it the way they point on the screen, whatever the view's flips and turns (Task 10, `the_axes_of_a_view_point_as_its_picture_does` and `a_drag_follows_the_pointer_in_a_mirrored_and_turned_view`).
- **The same two dates compared the other way round** (the newer on the left): a person expects their lock to hold, turned back (Task 7, `a_lock_holds_when_the_two_dates_are_compared_the_other_way_round`).
- **A fine-tune's answer arriving late:** after Cancel, after Stop, or once another comparison has begun, it must change nothing (Task 6, `a_late_answer_after_cancel_or_for_other_dates_changes_nothing`).
- **A places file written by an older Volsa, or changed by hand** (no locks, numbers that are not numbers, a turn out of reach, a key that is not two digests): a person expects their places kept and a bad lock ignored, never the whole file lost (Task 8, `a_file_without_locks_or_with_a_lock_changed_by_hand_keeps_its_places`).

---

## File map

| File | Responsibility |
|---|---|
| `crates/volsa-core/src/frame.rs` | `FrameOfReference::digest`, `from_digest` |
| `crates/volsa-volume/src/fit/rigid.rs` | `Rigid::from_affine`, `Rigid::inverse` |
| `crates/volsa-volume/src/fit/guesses.rs` (+ `guesses/tests.rs`) | `Guess`, `Guesses`, `Guessed`, `MOST_GUESSES`, `far_apart` |
| `crates/volsa-volume/src/fit/judge.rs` | `Setup::judge` (moved from `setup.rs`), `judge_near`, `guesses` |
| `crates/volsa-volume/src/fit/near.rs` (+ `near/tests.rs`) | `fine_tune`, `NEAR_TURN_DEGREES`, `NEAR_MOVE_MM` |
| `crates/volsa-volume/src/fit/verdict.rs` | `verdict_near`; `Unfit::FarFromStart` in `fit.rs` |
| `crates/volsa-app/src/compare/lining.rs` | `LinedUp`/`FitFound` carry `Rigid`; `Lining::Guessed`, `Lining::ByHand`; words |
| `crates/volsa-app/src/compare/said.rs` | `SAID` moved out of `compare.rs` |
| `crates/volsa-app/src/compare/by_hand.rs` (+ `by_hand/why.rs`, `by_hand/tests.rs`) | hand types, sentences, `stepped`, why-nots, `locked_for` |
| `crates/volsa-app/src/reducer/by_hand.rs` | begin, step, undo, cancel, fine-tune, tuned, lock, forget, next guess, locks read |
| `crates/volsa-app/src/worker/fitting/tuning.rs` | `Workers::fine_tune_second` |
| `crates/volsa-app/src/places/locked.rs` | `KeptLock` and its checks |
| `crates/volsa-app/src/places/kept.rs` | locks in `places.json`: `Kept::locks`, `save_lock` |
| `crates/volsa-app/src/ui/commands/table/by_hand.rs`, `by_hand_keys.rs` | list entries |
| `crates/volsa-app/src/ui/viewport/by_hand.rs` | `view_axes`, pointer drags, keys taken by the view, padlock |

---

### Task 1: A turn read back from its map, and frame digests that can be kept

**Files:**
- Modify: `crates/volsa-volume/src/fit/rigid.rs`
- Modify: `crates/volsa-core/src/frame.rs`
- Test: in-file `mod tests` of both

**Interfaces:**
- Produces: `impl Rigid { pub fn from_affine(map: &Affine<Patient, Patient>, about: [f64; 3]) -> Option<Rigid>; pub fn inverse(&self) -> Rigid }`; `impl FrameOfReference { #[must_use] pub const fn digest(self) -> u64; #[must_use] pub const fn from_digest(digest: u64) -> Self }`.

- [ ] **Step 1: Write the failing tests** (in `rigid.rs`'s `mod tests`, reusing its `apart`)

```rust
#[test]
fn a_turn_read_back_from_its_map_sends_every_point_where_the_map_does() {
    let points = [Point::new(0.0, 0.0, 0.0), Point::new(-80.0, 120.0, 45.0), Point::new(90.0, -60.0, -70.0)];
    for fit in [
        Rigid::from_degrees([7.0, -3.0, 11.0], [-5.0, 30.0, 12.0], [14.0, -9.0, 4.5]),
        Rigid::from_degrees([0.0, 90.0, 0.0], [1.0, 2.0, 3.0], [4.0, 5.0, 6.0]), // the turns meet
        Rigid::from_degrees([20.0, -90.0, 35.0], [0.0; 3], [0.0; 3]),
    ] {
        let about = [10.0, -20.0, 5.0];
        let back = Rigid::from_affine(&fit.first_to_second(), about).expect("a turn");
        assert_eq!(back.about, about);
        for p in points {
            assert!(apart(back.first_to_second().apply(p), fit.first_to_second().apply(p)) < 1e-9);
        }
    }
}

#[test]
fn a_map_that_stretches_or_mirrors_is_not_a_turn() {
    let stretched = Affine::from_columns([1.1, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0; 3]);
    let mirrored = Affine::from_columns([-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0; 3]);
    assert_eq!(Rigid::from_affine(&stretched, [0.0; 3]), None);
    assert_eq!(Rigid::from_affine(&mirrored, [0.0; 3]), None);
}

#[test]
fn the_inverse_undoes_the_turn_and_the_move() {
    let fit = Rigid::from_degrees([7.0, -3.0, 11.0], [-5.0, 30.0, 12.0], [14.0, -9.0, 4.5]);
    let p = Point::new(33.0, -7.0, 91.0);
    assert!(apart(fit.inverse().first_to_second().apply(p), fit.second_to_first().apply(p)) < 1e-9);
}
```

In `frame.rs`'s `mod tests`:

```rust
#[test]
fn the_digest_is_read_back_as_it_was_kept() {
    let made_up = FrameOfReference::of("1.2.826.0.1.3680043.9.9999.77");
    assert_eq!(FrameOfReference::from_digest(made_up.digest()), made_up);
}
```

- [ ] **Step 2: Run them to see them fail**

Run: `CARGO_TARGET_DIR=/c/volsa-targets/main cargo test -p volsa-volume --lib fit::rigid` and `... -p volsa-core --lib frame`
Expected: FAIL, `from_affine`, `inverse`, `digest` not found.

- [ ] **Step 3: Implement**

`from_affine`: `None` when the columns are not orthonormal within `1e-6` or the determinant is below 0. Read the turns of `R = Rz Ry Rx` back from its rows: where `|r20| < 1 - 1e-9`, `y = asin(-r20)`, `x = atan2(r21, r22)`, `z = atan2(r10, r00)`; otherwise (the turns meet) `z = 0`, `y = asin(-r20 clamped)`, `x = atan2(-r12, r11)`. The shift is `origin - about + R·about`. `inverse`: `from_affine(&self.second_to_first(), plus(self.about, self.shift))`, falling back to `Rigid::NONE` only where that is refused (a turn's inverse never is). `digest`/`from_digest` read and make the inner `u64`.

- [ ] **Step 4: Run them to see them pass**

Same commands. Expected: PASS.

- [ ] **Step 5: Gate and commit**

```bash
git add crates/volsa-volume/src/fit/rigid.rs crates/volsa-core/src/frame.rs
git commit -m "feat(fit): read a turn and move back from its map, and keep a frame's digest as a number

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 2: The fit hands back its guesses

**Files:**
- Create: `crates/volsa-volume/src/fit/guesses.rs`, `crates/volsa-volume/src/fit/guesses/tests.rs`
- Create: `crates/volsa-volume/src/fit/judge.rs` (move `Setup::judge` here from `setup.rs`; make `Setup`'s fields `pub(super)`)
- Modify: `crates/volsa-volume/src/fit/setup.rs` (`search`, `choose_finer` return the others)
- Modify: `crates/volsa-volume/src/fit.rs` (`fit_guessing`; `fit` becomes `fit_guessing(..).outcome`), `crates/volsa-volume/src/lib.rs` (re-exports)

**Interfaces:**
- Consumes: nothing new.
- Produces:
  - `pub const MOST_GUESSES: usize = 3;`
  - `#[derive(Debug, Clone, Copy, PartialEq)] pub struct Guess { pub rigid: Rigid, pub likeness: f64 }`
  - `#[derive(Debug, Clone, Copy, PartialEq, Default)] pub struct Guesses` with `pub const NONE: Self`, `pub fn len(&self) -> usize`, `pub fn is_empty(&self) -> bool`, `pub fn get(&self, at: usize) -> Option<Guess>`, `pub fn iter(&self) -> impl Iterator<Item = Guess> + '_` (held as `[Option<Guess>; MOST_GUESSES]`, so it stays `Copy`)
  - `#[derive(Debug, Clone, Copy, PartialEq)] pub struct Guessed { pub outcome: FitOutcome, pub guesses: Guesses }`
  - `pub fn fit_guessing(first: &(impl Grid + ?Sized), second: &(impl Grid + ?Sized), mask: Option<&dyn Grid>, give_up: &(dyn Fn() -> bool + Sync), said: &mut (dyn FnMut(FitProgress) + Send)) -> Guessed`
  - `pub(super) struct Searched { pub at: [f64; 6], pub rivalled: bool, pub others: Vec<[f64; 6]> }` returned by `Setup::search`
  - `pub(super) fn far_apart(ranked: &[[f64; 6]]) -> Vec<[f64; 6]>` (keeps each one more than `2.0 * PROBE_MM` from every one kept before it)
  - `impl Setup { pub(super) fn guesses(&self, searched: &Searched, give_up: &(dyn Fn() -> bool + Sync)) -> Result<Guesses, GaveUp> }`

- [ ] **Step 1: Write the failing tests** (`fit/guesses/tests.rs`, using `super::super::cases::{turned, flat}` and `APART = 3.0`)

```rust
#[test]
fn places_within_16_mm_of_a_better_one_are_left_out() {
    let ranked = [[0.0; 6], [10.0, 0.0, 0.0, 0.0, 0.0, 0.0], [20.0, 0.0, 0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0, 30.0, 0.0]];
    assert_eq!(far_apart(&ranked), vec![ranked[0], ranked[2], ranked[3]]);
}

#[test]
fn a_used_fit_keeps_its_guesses_the_one_used_first() {
    let case = turned(APART);
    let done = fit_guessing(&case.first, &case.second, None, &|| false, &mut |_| {});
    let FitOutcome::Fitted(used) = done.outcome else { panic!("{:?}", done.outcome) };
    assert!((1..=MOST_GUESSES).contains(&done.guesses.len()));
    assert_eq!(done.guesses.get(0).map(|g| g.rigid), Some(used.rigid));
    let likenesses: Vec<f64> = done.guesses.iter().skip(1).map(|g| g.likeness).collect();
    assert!(likenesses.windows(2).all(|w| w[0] >= w[1]), "best first: {likenesses:?}");
    assert!(done.guesses.iter().all(|g| (0.0..=1.0).contains(&g.likeness)));
}

#[test]
fn a_refused_fit_keeps_its_guesses_and_nothing_to_offer_has_none() {
    let case = flat(APART);
    let done = fit_guessing(&case.first, &case.second, None, &|| false, &mut |_| {});
    assert!(matches!(done.outcome, FitOutcome::Failed { why: Unfit::Unlike, .. }));
    assert!(!done.guesses.is_empty(), "a refusal that is not for want of overlap keeps them");
    let coarse = turned(8.0);
    let none = fit_guessing(&case.first, &coarse.second, None, &|| false, &mut |_| {});
    assert!(matches!(none.outcome, FitOutcome::Failed { why: Unfit::TooCoarse, .. }));
    assert_eq!(none.guesses, Guesses::NONE);
}

#[test]
fn fit_is_the_outcome_of_fit_guessing() {
    let case = turned(APART);
    let one = fit(&case.first, &case.second, None, &|| false, &mut |_| {});
    let other = fit_guessing(&case.first, &case.second, None, &|| false, &mut |_| {});
    assert_eq!(one, other.outcome);
}
```

- [ ] **Step 2: Run them to see them fail**

Run: `CARGO_TARGET_DIR=/c/volsa-targets/main cargo test -p volsa-volume --lib fit::guesses`
Expected: FAIL, `fit_guessing` not found.

- [ ] **Step 3: Implement**

Move `judge` into `fit/judge.rs` first (no behaviour change; `fit::` tests still pass). `choose_finer` hands back `Searched`: `others` are the other climbed places, ranked by the value they reached, as `far_apart` leaves them against the chosen one. `Setup::guesses`: the chosen place first, then `others`, each measured on the finest copies (likeness and cover); one covering less than `LEAST_COVERED` is left out; the others ordered by that likeness, best first; at most `MOST_GUESSES`. `fit_here` returns `Guessed`; a failure with `Unfit::LittleOverlap`, `Unread`, `BadMask` or `TooCoarse`, and `GivenUp`, carry `Guesses::NONE`. Re-export `fit_guessing, Guess, Guesses, Guessed, MOST_GUESSES` from `lib.rs`.

- [ ] **Step 4: Run all the fit's tests**

Run: `CARGO_TARGET_DIR=/c/volsa-targets/main cargo test -p volsa-volume --lib fit::`
Expected: PASS (the existing tests, `the_same_pair_gives_the_same_fit_on_any_number_of_threads` among them, unchanged).

- [ ] **Step 5: Gate and commit** (`feat(fit): hand back up to three guesses, best first, with every fit`)

---

### Task 3: Fine-tune: a narrow search from a given start

**Files:**
- Create: `crates/volsa-volume/src/fit/near.rs`, `crates/volsa-volume/src/fit/near/tests.rs`
- Modify: `crates/volsa-volume/src/fit/setup.rs` (`Setup::new` takes `near: Option<&Rigid>`; field `farthest_turn: f64`, used by `within`; `numbers_of` compiled always; `hold_to_cover` uses every start when none is without a turn)
- Modify: `crates/volsa-volume/src/fit/judge.rs` (`judge_near`), `crates/volsa-volume/src/fit/verdict.rs` (`verdict_near`), `crates/volsa-volume/src/fit.rs` (`Unfit::FarFromStart`), `crates/volsa-volume/src/lib.rs`

**Interfaces:**
- Consumes: `Setup`, `Searched` (Task 2).
- Produces:
  - `pub const NEAR_TURN_DEGREES: f64 = 10.0;` `pub const NEAR_MOVE_MM: f64 = 15.0;` (doc comments record why: about the error of a placement by eye in one plane, and narrow enough that the search cannot reach the far hill the person is working around)
  - `pub fn fine_tune(first: &(impl Grid + ?Sized), second: &(impl Grid + ?Sized), mask: Option<&dyn Grid>, start: &Rigid, give_up: &(dyn Fn() -> bool + Sync), said: &mut (dyn FnMut(FitProgress) + Send)) -> FitOutcome` (only `Fitted`, `Failed` or `GivenUp`)
  - `Unfit::FarFromStart` ("A fine-tune that ends beyond its bounds of the start")
  - `pub(super) fn verdict_near(found: Fit, person: f64, within: bool) -> FitOutcome`
  - `impl Setup { pub(super) fn judge_near(&self, at: &[f64; 6], start: &[f64; 6], give_up: &(dyn Fn() -> bool + Sync)) -> Result<FitOutcome, GaveUp> }`

- [ ] **Step 1: Write the failing tests** (`fit/near/tests.rs`; `cases::{turned, unrelated, moved}`, `APART = 3.0`)

```rust
fn off(by: [f64; 3], degrees: f64) -> Rigid {
    // The truth moved and turned about z, as a person leaves it by eye.
    let truth = moved();
    let map = Rigid::from_degrees([0.0, 0.0, degrees], [0.0; 3], by).first_to_second().then(&truth.first_to_second());
    Rigid::from_affine(&map, truth.about).expect("a turn")
}

#[test]
fn a_rough_placement_by_hand_is_fine_tuned_to_the_truth() {
    let case = turned(APART);
    let outcome = fine_tune(&case.first, &case.second, None, &off([8.0, -5.0, 0.0], 4.0), &|| false, &mut |_| {});
    let FitOutcome::Fitted(fit) = outcome else { panic!("{outcome:?}") };
    assert!(moved().farthest_apart(&fit.rigid, &case.first.corners()) <= 1.0);
    assert!(moved().degrees_from(&fit.rigid) <= 1.0);
}

#[test]
fn a_placement_right_already_is_confirmed_not_refused() {
    let case = turned(APART);
    let outcome = fine_tune(&case.first, &case.second, None, &moved(), &|| false, &mut |_| {});
    assert!(matches!(outcome, FitOutcome::Fitted(_)), "{outcome:?}");
}

#[test]
fn fine_tuning_stays_within_its_bounds_of_the_start() {
    let case = turned(APART);
    let start = off([40.0, 0.0, 0.0], 0.0);
    let outcome = fine_tune(&case.first, &case.second, None, &start, &|| false, &mut |_| {});
    let (FitOutcome::Fitted(found) | FitOutcome::Failed { found, .. }) = outcome else { panic!("{outcome:?}") };
    // The search's own point (the found fit's `about`) moves at most 15 mm from where the start
    // puts it, and each of the three turns stays within 10 degrees of the start's.
    let [x, y, z] = found.rigid.about;
    let moved_mm = start.farthest_apart(&found.rigid, &[volsa_core::Point::new(x, y, z)]);
    assert!(moved_mm <= NEAR_MOVE_MM + 1e-6, "{moved_mm} mm");
    let within = |(f, s): (&f64, &f64)| (f - s).abs() <= NEAR_TURN_DEGREES.to_radians() + 1e-9;
    assert!(found.rigid.turn.iter().zip(&start.turn).all(within));
}

#[test]
fn shapes_that_are_not_a_head_are_not_confirmed_from_any_start() {
    let case = unrelated(APART);
    let outcome = fine_tune(&case.first, &case.second, None, &Rigid::NONE, &|| false, &mut |_| {});
    assert_eq!(outcome.to_use(), None, "{outcome:?}");
}

#[test]
fn a_fine_tune_is_judged_by_the_floors_the_bounds_and_the_persons_placement() {
    let found = |after, covered, standout| Fit { rigid: Rigid::NONE, before: 0.3, after, covered, standout };
    let good = found(0.30, 0.8, 0.3);
    assert_eq!(verdict_near(good, 0.25, true), FitOutcome::Fitted(good), "no gain over the scans as scanned is asked");
    let why = |outcome| match outcome { FitOutcome::Failed { why, .. } => Some(why), _ => None };
    assert_eq!(why(verdict_near(found(0.30, 0.05, 0.3), 0.2, true)), Some(Unfit::LittleOverlap));
    assert_eq!(why(verdict_near(found(0.05, 0.8, 0.3), 0.0, true)), Some(Unfit::Unlike));
    assert_eq!(why(verdict_near(found(0.30, 0.8, 0.05), 0.2, true)), Some(Unfit::NoPeak));
    assert_eq!(why(verdict_near(good, 0.2, false)), Some(Unfit::FarFromStart));
    assert_eq!(why(verdict_near(good, 0.31, true)), Some(Unfit::NotBetter), "less alike than the person's placement");
}

#[test]
fn a_fine_tune_given_up_does_no_more_work_than_it_takes_to_hear_it() {
    // As fit/tests.rs::a_fit_given_up_does_no_more_work_than_it_takes_to_hear_it: told at
    // 1, a tenth, a half and nine tenths of the asks, GivenUp and at most 64 more asks.
}
```

Also an ignored measurement, `measure_fine_tuning_at_full_size` (`#[ignore]`, run with `cargo test --release -p volsa-volume measure_fine_tuning -- --ignored --nocapture`): `turned(1.0)` from `off([8.0, -5.0, 0.0], 4.0)`, printing seconds and worst-corner mm, and the time to give up when told at half way.

- [ ] **Step 2: Run them to see them fail**

Run: `CARGO_TARGET_DIR=/c/volsa-targets/main cargo test -p volsa-volume --lib fit::near`
Expected: FAIL, `fine_tune` not found.

- [ ] **Step 3: Implement**

`Setup::new(.., near: Option<&Rigid>, ..)`: with `None`, as now (`fit_here` and `climbed_with` pass `None`); with `Some(start)`, the starts are `[self.numbers_of(start)]`, `farthest_turn` is `NEAR_TURN_DEGREES` and `farthest_move` is `NEAR_MOVE_MM`. `fine_tune` runs on threads of its own exactly as `fit` does, then `setup.search` (one start: no rival can arise) and `setup.judge_near(&searched.at, &start_numbers, ..)`. `judge_near` measures `found` as `judge` does, the likeness at the start on the finest copies as `person`, `within = self.within(at)`, and calls `verdict_near`, which checks in order: `LEAST_COVERED`, `LEAST_LIKENESS`, `LEAST_STANDOUT`, `within`, `after >= person`; no gain and no "lined up already" test.

- [ ] **Step 4: Run all the fit's tests**

Run: `CARGO_TARGET_DIR=/c/volsa-targets/main cargo test -p volsa-volume --lib fit::`
Expected: PASS.

- [ ] **Step 5: Measure, gate and commit**

Run the ignored measurement in release; write its numbers (made-up pair only) into `docs/measurements/2026-12-03-hand-lineup.md` (new file, the same shape as `2026-12-03-the-fit.md`). Commit `feat(fit): fine-tune from a start within 10 degrees and 15 mm, confirmed by the fit's floors and the person's placement`.

---

### Task 4: Volsa's best guess in the comparison

**Files:**
- Modify: `crates/volsa-app/src/compare/lining.rs` (`LinedUp`, `FitFound`, `Lining`, `words`, `from_kept`, `GUESS`, `guess_count`)
- Modify: `crates/volsa-app/src/compare.rs` (`Comparing::placement`, `lined_up` from it; `CompareAction::NextGuess`; move `SAID` to `compare/said.rs`)
- Create: `crates/volsa-app/src/compare/said.rs`
- Modify: `crates/volsa-app/src/worker/fitting.rs` (`fit_pair` returns `Guessed`; `Tried` gains `guesses`), `crates/volsa-app/src/worker/fitting/choose.rs`
- Modify: `crates/volsa-app/src/reducer/compare.rs` (`NextGuess`; `toggle_fit` retries only `Failed`)
- Create test: `crates/volsa-app/src/reducer/guess_tests.rs`; modify `compare/tests.rs`, `reducer/compare_fit_tests.rs` (helpers `two_visits`, `uid`, `Kind`, `ready`, `fitted_on_the_t1s` become `pub(super)` for the new test files), `worker/fitting/tests.rs`, `choose.rs` tests

**Interfaces:**
- Consumes: `volsa_volume::{Guesses, Guessed, Guess, fit_guessing}` (Task 2).
- Produces:
  - `pub struct LinedUp { pub rigid: Rigid, pub fair: bool, pub elsewhere: bool }`
  - `pub enum FitFound { Lined { rigid: Rigid, fair: bool }, Already, Guessed(Guesses), Failed }`
  - `pub enum Lining { Unfitted, Fitting(f32), Fitted(LinedUp), Already, Failed, Guessed { guesses: Guesses, at: usize, elsewhere: bool } }` (`ByHand` joins in Task 7)
  - `pub const GUESS: &str = "Volsa's best guess, not confirmed: check it";` and `pub fn guess_count(at: usize, of: usize) -> String` giving `"Guess 2 of 3"` for `(1, 3)`
  - `impl Comparing { pub fn placement(&self) -> Option<Rigid> }` (what is shown; `None` as scanned) and `lined_up()` = `placement().map_or(Affine::identity(), |r| r.first_to_second())`
  - `CompareAction::NextGuess(usize)`
  - `choose::choose` gives `FitFound::Guessed(guesses)` of the first pair tried (the most promising) that has any, when none can be used

- [ ] **Step 1: Write the failing tests**

`reducer/guess_tests.rs` (two made-up visits from `compare_fit_tests`):

```rust
fn guesses(count: usize) -> Guesses { /* `count` made-up guesses 20 mm apart along x, likeness 0.2, 0.15, 0.1 */ }

#[test]
fn a_refused_fit_with_guesses_shows_the_best_and_next_guess_steps_through_them() {
    let mut state = two_visits(Kind::T1, true);
    ready(&mut state, &uid(2, Kind::T1));
    act(&mut state, fitted_on_the_t1s(FitFound::Guessed(guesses(3))));
    assert_eq!(words(&state), [GUESS.to_owned(), guess_count(0, 3)]);
    assert_eq!(placement(&state), guesses(3).get(0).map(|g| g.rigid));
    act(&mut state, CompareAction::NextGuess(0));
    assert_eq!(words(&state)[1], "Guess 2 of 3");
    assert_eq!(placement(&state), guesses(3).get(1).map(|g| g.rigid));
    act(&mut state, CompareAction::NextGuess(0));
    act(&mut state, CompareAction::NextGuess(0));
    assert_eq!(words(&state)[1], "Guess 1 of 3", "round again");
}

#[test]
fn one_guess_says_no_count_and_the_switch_shows_it_as_scanned_in_one_action() {
    // FitFound::Guessed(guesses(1)) -> words == [GUESS]; ToggleFit(0) -> words == [NOT_LINED_UP],
    // lined_up() == Affine::identity(), and no FitSecond is asked; ToggleFit again shows the guess.
}

#[test]
fn nothing_to_offer_still_says_it_could_not_line_the_dates_up() {
    // FitFound::Failed -> [COULD_NOT], as before; FitFound::Guessed(Guesses::NONE) is said the same.
}
```

`worker/fitting/choose.rs` tests:

```rust
#[test]
fn none_used_gives_the_guesses_of_the_first_pair_that_has_any() {
    // tried: "a" Failed with Guesses::NONE, "b" Failed with two guesses, "c" Failed with one.
    // choose(&tried) == Some((&pair_b, FitFound::Guessed(guesses_b)))
}
```

Update `compare/tests.rs` (`LinedUp { rigid, .. }`, `lined_up() == rigid.first_to_second()`), `compare_fit_tests.rs` (`lined(moved_rigid(), fair)`) and `worker/fitting/tests.rs::within_a_voxel` (`FitFound::Lined { rigid, .. }`) to the `Rigid` form.

- [ ] **Step 2: Run them to see them fail**

Run: `CARGO_TARGET_DIR=/c/volsa-targets/main cargo test -p volsa-app --lib guess`
Expected: FAIL to compile (`FitFound::Guessed`, `GUESS` not found).

- [ ] **Step 3: Implement**

`words`: `(Lining::Guessed { guesses, at, elsewhere }, true)` gives `GUESS`, then `guess_count(at, len)` when `len > 1`, then `ELSEWHERE` when `elsewhere`. `from_kept` maps `FitFound::Guessed(g)` to `Lining::Guessed { guesses: g, at: 0, elsewhere }`, and an empty `g` to `Lining::Failed` (so the switch tries again as before). `NextGuess` moves `at` to `(at + 1) % len` on a guess shown with the switch on, and does nothing otherwise. `fit_pair` calls `fit_guessing`; `Tried` gains `pub(super) guesses: Guesses`. Add `GUESS` to `SAID` (now in `compare/said.rs`, re-exported `#[cfg(test)] pub(crate) use said::SAID;`).

- [ ] **Step 4: Run the comparison's tests**

Run: `CARGO_TARGET_DIR=/c/volsa-targets/main cargo test -p volsa-app --lib compare` and `... --lib fitting` and `... --lib wording`
Expected: PASS.

- [ ] **Step 5: Gate and commit** (`feat(compare): show Volsa's best guess, labelled, where its checks refuse its line-up`)

---

### Task 5: Lining up by hand in the state: begin, step, undo, cancel

**Files:**
- Create: `crates/volsa-app/src/compare/by_hand.rs`, `crates/volsa-app/src/compare/by_hand/why.rs`, `crates/volsa-app/src/compare/by_hand/tests.rs`
- Modify: `crates/volsa-app/src/compare.rs` (`Comparing.hand`, `CompareAction::Hand`, `placement` and `lining_words` while adjusting, re-export `Sitting` and the hand types)
- Create: `crates/volsa-app/src/reducer/by_hand.rs`; modify `crates/volsa-app/src/reducer/compare.rs` (dispatch `Hand`; `ToggleFit` does nothing while adjusting), `crates/volsa-app/src/reducer.rs` (modules)
- Test: `crates/volsa-app/src/reducer/hand_tests.rs`

**Interfaces:**
- Consumes: `Rigid::from_affine` (Task 1); `Comparing::placement` (Task 4).
- Produces (in `compare/by_hand.rs`, re-exported from `compare`):
  - `pub const MOST_STEPS: usize = 100;`
  - `pub enum HandStep { Move { mm: [f64; 3] }, Turn { about: [f64; 3], axis: [f64; 3], degrees: f64 } }` (a move carries the scan compared that far in the patient of the scan shown; a turn carries it round `axis`, a unit vector, by the right-hand rule about the point `about`)
  - `pub fn stepped(placement: &Rigid, step: &HandStep) -> Rigid` (the new map is the step undone, then the old map: `undo.then(&placement.first_to_second())`, read back with `Rigid::from_affine(.., placement.about)`, the turn by Rodrigues' formula; the old placement where that is refused)
  - `#[derive(Copy)] pub enum Who { Hand, FineTuned { fair: bool }, Guess, Volsa }`
  - `pub enum Tuning { Running, Confirmed { fair: bool, elsewhere: bool }, Refused }`
  - `pub struct Adjusting { pub began: Rigid, pub began_who: Option<Who>, pub fit_was: bool, pub placement: Rigid, pub steps: Vec<Rigid>, pub tuning: Option<Tuning> }`
  - `pub enum HandAction { Begin(usize), Step { viewport: usize, step: HandStep, starts: bool }, Undo(usize), Cancel(usize), FineTune(usize), Tuned { of: SeriesId, with: SeriesId, found: Tuned }, Lock(usize), Forget(usize) }` (Task 6 and 7 give `FineTune`, `Tuned`, `Lock`, `Forget` their work, and Task 7 adds `Unlock(usize)`; `pub enum Tuned { Confirmed { rigid: Rigid, fair: bool }, Refused }` is declared here)
  - `CompareAction::Hand(HandAction)`; `Comparing.hand: Option<Adjusting>`
  - Sentences: `pub const ADJUSTING: &str = "Lining up by hand: drag to move, Shift+drag to turn";`
  - Reasons, as constants in `by_hand/why.rs`: `NOT_COMPARING = "This view is not comparing two scans."`, `WAIT_FOR_SCAN = "Wait until the scan compared has been read."`, `WAIT_FOR_VOLSA = "Wait until Volsa has finished lining these up."`, `ADJUSTING_ALREADY = "This view is being lined up by hand already."`, `LOCKED_FIRST = "This line-up is locked: unlock it to adjust it."` (used from Task 7), `NOT_ADJUSTING = "Press Line up by hand first."`, `TUNING_NOW = "Wait until Volsa has finished fine-tuning."`, `NOTHING_TO_UNDO = "There is no move to take back."`, `FINISH_FIRST = "Lock or cancel the line-up by hand first."`
  - In `by_hand/why.rs`, each `pub fn ..(state: &AppState, viewport: usize) -> Option<&'static str>`: `why_not_adjust` (in order `NOT_COMPARING`, `WAIT_FOR_SCAN`, `WAIT_FOR_VOLSA` for `Lining::Fitting`, `ADJUSTING_ALREADY`, and from Task 7 `LOCKED_FIRST`), `why_not_while_adjusting` (`NOT_COMPARING`, `NOT_ADJUSTING`, `TUNING_NOW`), `why_not_undo` (then `NOTHING_TO_UNDO`), `why_not_switch` (`NOT_COMPARING`, then `FINISH_FIRST` while adjusting)
- Produces (reducer): `pub(super) fn reduce(state: &mut AppState, action: HandAction) -> Vec<Effect>` in `reducer/by_hand.rs`.

- [ ] **Step 1: Write the failing tests**

`compare/by_hand/tests.rs`:

```rust
#[test]
fn a_move_carries_the_scan_compared_along_with_it() {
    let placed = Rigid::from_degrees([3.0, -2.0, 4.0], [5.0, 6.0, 7.0], [8.0, -6.0, 10.0]);
    let d = [4.0, -2.5, 1.0];
    let new = stepped(&placed, &HandStep::Move { mm: d });
    let p = Point::new(20.0, -30.0, 40.0);
    let there = Point::new(p.x + d[0], p.y + d[1], p.z + d[2]);
    assert!(apart(new.first_to_second().apply(there), placed.first_to_second().apply(p)) < 1e-9);
    assert_eq!(new.about, placed.about);
}

#[test]
fn a_turn_carries_it_round_the_point_about_the_axis() {
    let placed = Rigid::from_degrees([3.0, -2.0, 4.0], [5.0, 6.0, 7.0], [8.0, -6.0, 10.0]);
    let c = [10.0, 20.0, 30.0];
    let new = stepped(&placed, &HandStep::Turn { about: c, axis: [0.0, 0.0, 1.0], degrees: 90.0 });
    let at = |x, y| Point::new(c[0] + x, c[1] + y, c[2]);
    assert!(apart(new.first_to_second().apply(at(0.0, 0.0)), placed.first_to_second().apply(at(0.0, 0.0))) < 1e-9);
    // A quarter turn about z takes x to y: what was shown at c + 10 x is now shown at c + 10 y.
    assert!(apart(new.first_to_second().apply(at(0.0, 10.0)), placed.first_to_second().apply(at(10.0, 0.0))) < 1e-9);
}
```

`reducer/hand_tests.rs` (two made-up visits; `begin(state)` = `act(Hand(Begin(0)))`; `adjusting(state)` = `state.comparing(0)?.hand`):

```rust
#[test]
fn adjusting_starts_from_what_is_shown() {
    // Volsa's line-up: placement == the fit's rigid, began_who == Some(Who::Volsa).
    // A guess: placement == guesses.get(at).rigid, began_who == Some(Who::Guess).
    // Could not line up, or the switch off: placement == Rigid::NONE, began_who == None, and fit_on becomes true.
    // words == [ADJUSTING] while nothing more is to be said.
}

#[test]
fn a_step_moves_the_scan_and_asks_nothing_of_the_workers() {
    let mut state = adjusting_a_fit();
    let effects = act(&mut state, step(HandStep::Move { mm: [2.0, 0.0, 0.0] }, true));
    assert_eq!(effects, []);
    let moved = stepped(&fit_rigid(), &HandStep::Move { mm: [2.0, 0.0, 0.0] });
    assert_eq!(placement(&state), Some(moved));
    assert_eq!(lined_up(&state), moved.first_to_second());
}

#[test]
fn undo_steps_back_one_drag_at_a_time() {
    // A drag: one step that starts, then three that do not; then a key: one step that starts.
    // Undo once: the placement after the drag; Undo again: the placement before it, exactly.
    // Undo with nothing to take back changes nothing.
}

#[test]
fn cancel_puts_the_placement_and_the_switch_back_exactly() {
    // Begun with the switch off, stepped and turned, then Cancel: hand == None, fit_on == false,
    // lining unchanged, lined_up() == Affine::identity().
}

#[test]
fn the_steps_of_a_go_are_bounded() {
    // 101 steps that start: steps.len() == MOST_STEPS.
}

#[test]
fn the_switch_and_a_second_begin_do_nothing_while_adjusting() {
    // ToggleFit(0) and Begin(0) while adjusting change nothing; why_not_switch says the sentence.
}
```

- [ ] **Step 2: Run them to see them fail**

Run: `CARGO_TARGET_DIR=/c/volsa-targets/main cargo test -p volsa-app --lib by_hand` and `... --lib hand_tests`
Expected: FAIL to compile.

- [ ] **Step 3: Implement**

Every reducer arm checks its why-not and does nothing when it gives a reason. `Begin`: `Adjusting { began: placement_or_none, began_who, fit_was: fit_on, placement: began, steps: vec![], tuning: None }`, `fit_on = true`. `Step`: ignored while `Tuning::Running`; with `starts`, the placement is pushed onto `steps` (the oldest dropped past `MOST_STEPS`); `placement = stepped(..)`; `tuning = None`. `Undo`: pop. `Cancel`: `hand = None`, `fit_on = fit_was`. `placement()` and `lining_words()` give the go's own while `hand` is `Some` (`[ADJUSTING]` here; Task 6 adds the fine-tune's lines). Add `ADJUSTING` and the why-not sentences reachable from the list to `SAID`. Stopping the comparison drops the go with it.

- [ ] **Step 4: Run the tests**

Same commands, then `... --lib compare` and `... --lib wording`. Expected: PASS.

- [ ] **Step 5: Gate and commit** (`feat(compare): line the scan compared up by hand, with undo and cancel`)

---

### Task 6: Fine-tune on a worker

**Files:**
- Modify: `crates/volsa-app/src/effect.rs` (`Effect::FineTuneSecond`), `crates/volsa-app/src/worker.rs` (dispatch)
- Create: `crates/volsa-app/src/worker/fitting/tuning.rs`; modify `crates/volsa-app/src/worker/fitting.rs` (`fit_pair` gains `start: Option<&Rigid>`)
- Modify: `crates/volsa-app/src/reducer/by_hand.rs` (`FineTune`, `Tuned`), `crates/volsa-app/src/compare/by_hand.rs` (sentences, words), `compare/by_hand/why.rs` (`why_not_tune`)
- Test: `crates/volsa-app/src/reducer/tune_tests.rs`, `crates/volsa-app/src/worker/fitting/tests.rs`

**Interfaces:**
- Consumes: `volsa_volume::fine_tune` (Task 3); `HandAction`, `Tuned`, `Tuning`, `Adjusting` (Task 5); `pairs_to_fit`; `choose::choose`.
- Produces:
  - `Effect::FineTuneSecond { pairs: Vec<(SeriesId, SeriesId)>, start: Rigid }`
  - `impl Workers { pub(super) fn fine_tune_second(&self, index: Option<&Index>, pairs: &[(SeriesId, SeriesId)], start: Rigid) }`, reporting `Action::Compare(CompareAction::Hand(HandAction::Tuned { of, with, found }))`
  - `fn fit_pair(&self, pair, build: &Build, given_up, start: Option<&Rigid>) -> Option<(Guessed, Point<Patient>)>` (with a start: `fine_tune`, `Guesses::NONE`, and nothing said of how far it has got)
  - `pub fn why_not_tune(state: &AppState, viewport: usize) -> Option<&'static str>` (`why_not_while_adjusting`, then `FINE_TUNE_NEEDS` when `pairs_to_fit` is empty)
  - Sentences: `FINE_TUNING = "Fine-tuning"`, `FINE_TUNED = "Lined up by hand, fine-tuned by Volsa"`, `NOT_CONFIRMED = "Volsa could not confirm this: lined up by hand"`, `FINE_TUNE_NEEDS = "Volsa fine-tunes on a matching T1, T2, FLAIR or PD scan from each date, and these dates have none."`

- [ ] **Step 1: Write the failing tests**

`reducer/tune_tests.rs`:

```rust
#[test]
fn fine_tune_asks_a_worker_from_the_persons_placement_on_the_anatomical_pairs() {
    let mut state = two_visits(Kind::Phase, true);
    // Compare the phase scans, begin, step by 3 mm.
    let asked = act(&mut state, hand(HandAction::FineTune(0)));
    assert_eq!(asked, [Effect::FineTuneSecond { pairs: vec![(uid(1, Kind::T1), uid(2, Kind::T1))], start: placement(&state).unwrap() }]);
    assert_eq!(words(&state), [ADJUSTING, FINE_TUNING]);
}

#[test]
fn a_confirmed_fine_tune_moves_the_scan_and_says_so_and_a_refused_one_leaves_it() {
    // Tuned { Confirmed { rigid: r, fair: true } } on the T1s while phase scans are shown:
    //   placement == r; words == [ADJUSTING, FINE_TUNED, ELSEWHERE, FAIR]; Undo gives the person's placement back.
    // Tuned { Refused }: placement unchanged; words == [ADJUSTING, NOT_CONFIRMED].
    // A step after either: words == [ADJUSTING].
}

#[test]
fn while_fine_tuning_nothing_is_stepped_undone_or_tuned_again() {
    // Step, Undo, FineTune while Tuning::Running change nothing; why_not_while_adjusting == Some(TUNING_NOW).
}

#[test]
fn a_late_answer_after_cancel_or_for_other_dates_changes_nothing() {
    // FineTune, Cancel, Tuned(Confirmed): hand == None, placement as before the go.
    // FineTune, Stop(0), start comparing again, Tuned(Confirmed): nothing of it is taken.
    // FineTune, Tuned for two other sittings: still Running.
}

#[test]
fn fine_tune_cannot_be_used_on_dates_with_no_anatomical_pair_and_says_why() {
    let mut state = two_visits(Kind::Phase, false);
    // compare, begin
    assert_eq!(why_not_tune(&state, 0), Some(FINE_TUNE_NEEDS));
    assert_eq!(act(&mut state, hand(HandAction::FineTune(0))), []);
}
```

`worker/fitting/tests.rs`:

```rust
#[test]
fn a_worker_fine_tunes_from_the_placement_given_and_says_what_it_found() {
    let bench = keeping_a_pair();
    let start = stepped(&truth(), &HandStep::Move { mm: [6.0, -4.0, 0.0] });
    bench.workers.run(Effect::FineTuneSecond { pairs: vec![(id(THICK_SCAN), id(FINE_SCAN))], start }, Some(&listing(&[THICK_SCAN, FINE_SCAN])));
    // The next report is Hand(Tuned { found: Tuned::Confirmed { rigid, .. }, .. }) with rigid within 4 mm of truth() at
    // Point::new(100.0, -90.0, 80.0), as within_a_voxel checks.
}

#[test]
fn a_fine_tune_is_given_up_when_the_comparison_stops_and_nothing_of_it_is_said() {
    // As a_fit_is_given_up_when_the_comparison_stops_and_nothing_of_it_is_said, with FineTuneSecond.
}
```

- [ ] **Step 2: Run them to see them fail**

Run: `CARGO_TARGET_DIR=/c/volsa-targets/main cargo test -p volsa-app --lib tune` and `... --lib fitting`
Expected: FAIL to compile.

- [ ] **Step 3: Implement**

`FineTune`: `tuning = Some(Running)`, effect with `pairs_to_fit(state, of, with)` and the placement. `Tuned { of, with, found }` is taken only by the comparison still adjusting with `Running` whose two sittings are `(sitting_of(of), sitting_of(with))`: `Confirmed { rigid, fair }` pushes the placement onto `steps`, sets `placement = rigid` and `Tuning::Confirmed { fair, elsewhere: (of, with) != (it.of, it.with) }`; `Refused` sets `Tuning::Refused`. `fine_tune_second` mirrors `fit_second`: the same `Build` gate (given up when the comparison stops or moves), pairs tried in turn until `choose::WANTED` are used, `choose::choose` to agree within `AGREE_MM`; `FitFound::Lined { rigid, fair }` becomes `Tuned::Confirmed { rigid, fair }`, `Already` becomes `Confirmed { rigid: Rigid::NONE, fair: false }`, anything else `Refused`. Words while adjusting: `ADJUSTING`, then `FINE_TUNING`, or `FINE_TUNED` (then `ELSEWHERE` and `FAIR` where they apply), or `NOT_CONFIRMED`. New sentences join `SAID`.

- [ ] **Step 4: Run the tests**

Same commands, and `... --lib wording`. Expected: PASS.

- [ ] **Step 5: Gate and commit** (`feat(compare): Volsa fine-tunes a line-up by hand on a worker, near where the person put it`)

---

### Task 7: Lock, unlock and forget, while the export is open

**Files:**
- Modify: `crates/volsa-app/src/compare/lining.rs` (`Lining::ByHand`, words), `crates/volsa-app/src/compare/by_hand.rs` (`ByHand`, `Locked`, `locked_for`, sentences), `compare/by_hand/why.rs` (`why_not_lock`, `why_not_unlock`, `why_not_forget`; `why_not_adjust` refuses a lock)
- Modify: `crates/volsa-app/src/state.rs` (`Besides.locks`), `crates/volsa-app/src/effect.rs` (`Effect::KeepLock`, handled as nothing by the worker until Task 8)
- Modify: `crates/volsa-app/src/reducer/by_hand.rs` (`Lock`, `Forget`), `crates/volsa-app/src/reducer/compare.rs` (`line_up` takes a lock first; `toggle_fit` does not retry a lock)
- Test: `crates/volsa-app/src/reducer/lock_tests.rs`, `crates/volsa-app/src/compare/tests.rs`

**Interfaces:**
- Consumes: `Adjusting`, `Who`, `HandAction::{Lock, Forget}` (Task 5); `Rigid::inverse` (Task 1); `FrameOfReference` (Task 1).
- Produces:
  - `#[derive(Debug, Clone, Copy, PartialEq)] pub struct ByHand { pub placement: Rigid, pub who: Who }`
  - `Lining::ByHand(ByHand)`
  - `pub struct Locked { pub sittings: (Sitting, Sitting), pub by_hand: ByHand }`; `Besides.locks: Vec<Locked>` (cleared with the fits on opening another export)
  - `pub fn locked_for(state: &AppState, sittings: &(Sitting, Sitting)) -> Option<ByHand>` (the lock kept for the two, or the one kept the other way round with `placement.inverse()`)
  - `Effect::KeepLock { frames: (FrameOfReference, FrameOfReference), lock: Option<ByHand> }` (sent only when both sittings are `Sitting::Frame`; `None` forgets)
  - `HandAction::Unlock(usize)`: begins a go from the lock, `began_who = Some(lock.who)`; Cancel after it leaves the line-up locked as it was
  - Sentences: `BY_HAND = "Lined up by hand"`, `GUESS_LOCKED = "Volsa's best guess, locked by you"`, `VOLSA_LOCKED = "Lined up by Volsa, locked by you"`; reason `NOT_LOCKED = "This line-up is not locked."`
  - Why-nots: `why_not_lock` is `why_not_while_adjusting`; `why_not_unlock` and `why_not_forget` give `NOT_COMPARING`, then `FINISH_FIRST` while adjusting, then `NOT_LOCKED`; `why_not_adjust` gives `LOCKED_FIRST` for a locked line-up
  - Who at Lock: `Tuning::Confirmed { fair, .. }` gives `Who::FineTuned { fair }`; otherwise a placement equal to `began` gives `began_who.unwrap_or(Who::Hand)`; otherwise `Who::Hand`.

- [ ] **Step 1: Write the failing tests**

`reducer/lock_tests.rs`:

```rust
#[test]
fn locking_keeps_the_line_up_for_every_scan_of_the_two_dates_and_asks_for_it_to_be_kept() {
    let mut state = two_visits(Kind::Phase, true);
    // Compare the phase scans, begin, step by [3, 0, 0], Lock(0).
    // The effects hold KeepLock { frames: (frame(1), frame(2)), lock: Some(ByHand { placement, who: Who::Hand }) }
    // where frame(v) = FrameOfReference::of("1.2.826.0.1.3680043.9.9999.4{v}.900").
    // words == [BY_HAND]; Stop, compare the T1s: ready(..) asks for no fit, and placement is the lock's.
}

#[test]
fn a_lock_wins_over_volsa_and_nothing_moves_it() {
    // A fit kept for the two dates, then a lock: placement is the lock's; Step does nothing while
    // not adjusting; a late Fitted for the two dates leaves the lock shown; Begin is refused with
    // "This line-up is locked: unlock it to adjust it." (Unlock is Begin past that reason: see Task 9).
}

#[test]
fn who_is_said_as_it_was_locked() {
    // A guess locked unchanged -> [GUESS_LOCKED]; Volsa's line-up locked unchanged -> [VOLSA_LOCKED];
    // stepped then undone back to where it began -> as it began; fine-tuned and confirmed fair -> [FINE_TUNED, FAIR].
}

#[test]
fn the_switch_shows_a_locked_pair_as_scanned_and_back() {
    // ToggleFit -> [NOT_LINED_UP], identity, no FitSecond; ToggleFit -> [BY_HAND] again.
}

#[test]
fn forget_gives_volsas_line_up_back_and_forgets_the_lock() {
    // With a fit kept: Forget(0) -> words == [LINED_UP, ..], effect KeepLock { lock: None, .. }.
    // With none kept: Forget(0) -> FitSecond asked.
}

#[test]
fn a_lock_holds_when_the_two_dates_are_compared_the_other_way_round() {
    // Lock while comparing visit 1 with visit 2; then show visit 2's T1 and compare with visit 1's:
    // placement == Some(lock.inverse()) within 1e-9 at a made-up point; no fit asked.
}

#[test]
fn dates_with_no_frame_of_reference_are_locked_while_the_export_is_open_only() {
    // Two made-up scans with no frame: Lock sends no KeepLock; OpenPath clears besides.locks.
}
```

`compare/tests.rs`: extend `the_view_says_how_the_two_were_lined_up_...` cases with `Lining::ByHand` (switch on: the who sentence; off: `NOT_LINED_UP` or `AS_SCANNED`).

- [ ] **Step 2: Run them to see them fail**

Run: `CARGO_TARGET_DIR=/c/volsa-targets/main cargo test -p volsa-app --lib lock_tests`
Expected: FAIL to compile.

- [ ] **Step 3: Implement**

`Lock` (refused while `Running`): replace any lock of the two sittings either way round with `Locked { sittings, by_hand }`, `lining = Lining::ByHand(by_hand)`, `hand = None`, `fit_on = true`, `KeepLock` when both sittings are frames. `Forget` (only locked and not adjusting): drop the lock either way round, `lining = Lining::Unfitted`, `KeepLock { lock: None }` for frames, then `line_up`. `line_up` asks `locked_for` before the fits kept. `Begin` is refused on a locked line-up; `Unlock` begins from it (the lock stays in `besides.locks` until a Lock replaces it or Forget drops it). `Effect::KeepLock` is matched in `worker.rs` and does nothing yet. Add a case to the test above: `Unlock(0)`, step, `Cancel(0)` leaves `[BY_HAND]` and the lock's placement.

- [ ] **Step 4: Run the tests**

Run: `... --lib lock_tests`, `... --lib compare`, `... --lib wording`. Expected: PASS.

- [ ] **Step 5: Gate and commit** (`feat(compare): lock a line-up for two dates, unlock it and forget it`)

---

### Task 8: Locks remembered on this computer

**Files:**
- Create: `crates/volsa-app/src/places/locked.rs`
- Modify: `crates/volsa-app/src/places/kept.rs` (`locks` map, `Kept::locks`, `save_lock`), `crates/volsa-app/src/places.rs` (`PlacesAction::Loaded.locks`)
- Modify: `crates/volsa-app/src/worker/places.rs` (`keep_lock`; `load_places` reports every lock), `crates/volsa-app/src/worker.rs` (dispatch `KeepLock` to `places`)
- Modify: `crates/volsa-app/src/reducer/places.rs` (`loaded` hands the locks on), `crates/volsa-app/src/reducer/by_hand.rs` (`take_locks`)
- Test: `crates/volsa-app/src/places/kept/tests.rs`, `crates/volsa-app/src/reducer/lock_tests.rs`, `crates/volsa-app/src/worker/places/tests.rs` (new; `worker/places.rs` gains `#[cfg(test)] mod tests;`)

**Interfaces:**
- Consumes: `ByHand`, `Who`, `Locked`, `locked_for` (Task 7); `FrameOfReference::{digest, from_digest}` (Task 1).
- Produces:
  - `#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)] pub(crate) struct KeptLock { pub turn: [f64; 3], pub shift: [f64; 3], pub who: u8 }` with `pub(crate) fn of(by_hand: &ByHand) -> Option<KeptLock>` (the placement read back about the origin, six numbers; `None` when any is not finite) and `pub(crate) fn taken(self) -> Option<ByHand>` (`None` for a number that is not finite, a turn beyond π, a move beyond `FARTHEST_LOCK_MM = 1000.0`, or a `who` it does not know; `who`: 0 hand, 1 fine-tuned sure, 2 fine-tuned fair, 3 guess, 4 Volsa)
  - `Kept.locks: BTreeMap<String, KeptLockEntry { number: u64, lock: KeptLock }>` with `#[serde(default)]`; key `format!("{:016x}-{:016x}", a.digest(), b.digest())`
  - `impl Kept { pub(crate) fn locks(&self) -> Vec<((FrameOfReference, FrameOfReference), KeptLock)> }` (keys that do not read as two digests left out)
  - `pub(crate) fn save_lock(folder: &Path, frames: (FrameOfReference, FrameOfReference), lock: Option<KeptLock>) -> std::io::Result<()>` (removes any lock kept for the two either way round, then keeps `lock`; bounded by `bound(.., MAX_PLACES)`)
  - `PlacesAction::Loaded { opened, places, first, locks: Vec<((FrameOfReference, FrameOfReference), ByHand)> }`
  - `pub(super) fn take_locks(state: &mut AppState, locks: Vec<((FrameOfReference, FrameOfReference), ByHand)>)` (each becomes a `Locked` of two `Sitting::Frame`s unless one made in this run is kept for the two; a comparison not adjusting then shows its lock)

- [ ] **Step 1: Write the failing tests**

`places/kept/tests.rs`:

```rust
fn frames() -> (FrameOfReference, FrameOfReference) {
    (FrameOfReference::of("1.2.826.0.1.3680043.9.9999.41.900"), FrameOfReference::of("1.2.826.0.1.3680043.9.9999.42.900"))
}

#[test]
fn a_lock_is_kept_under_the_two_frames_read_back_and_forgotten() {
    let folder = tempfile::tempdir().expect("a folder");
    let lock = KeptLock::of(&ByHand { placement: Rigid::from_degrees([1.0, 2.0, 3.0], [0.0; 3], [4.0, 5.0, 6.0]), who: Who::Hand }).expect("numbers");
    save_lock(folder.path(), frames(), Some(lock)).expect("written");
    assert_eq!(load(folder.path()).locks(), vec![(frames(), lock)]);
    let (a, b) = frames();
    save_lock(folder.path(), (b, a), None).expect("written");
    assert_eq!(load(folder.path()).locks(), vec![], "forgotten either way round");
}

#[test]
fn a_lock_holds_six_numbers_and_who_and_nothing_from_the_files() {
    // After save_lock, the file's text holds no "9999" and no "1.2.826", and its lock key is two
    // runs of 16 hexadecimal digits.
}

#[test]
fn a_lock_that_is_not_numbers_is_never_written() {
    // KeptLock::of with a placement whose shift is f64::NAN is None.
}

#[test]
fn at_most_500_locks_are_kept_the_oldest_dropped_first() {
    // 501 locks of made-up digests 1..=501 saved in turn: 500 left, the first gone.
}

#[test]
fn a_file_without_locks_or_with_a_lock_changed_by_hand_keeps_its_places() {
    // A places.json written by the current `save` (no "locks") reads with its places and no locks.
    // A file whose lock has "turn": [9.0, 0.0, 0.0], or "who": 9, or a key "not-a-digest",
    // reads with its places, and that lock is left out (taken() == None, or not listed).
}
```

`reducer/lock_tests.rs`:

```rust
#[test]
fn a_lock_read_from_this_computer_shows_the_two_dates_locked_as_they_were() {
    // Loaded { opened: state.opened, locks: vec![(frames(), by_hand)], .. } while comparing the phase scans:
    // words == [BY_HAND], placement == by_hand.placement, no fit asked.
}

#[test]
fn a_lock_made_in_this_run_is_not_replaced_by_what_the_file_held() {}
```

`worker/places/tests.rs::a_lock_kept_is_read_back_with_the_places`: `KeepLock` then `LoadPlaces` on a `Bench` with a settings folder (add `Bench::with_settings(folder)` beside `Bench::with_budget` if there is none) reports `Loaded` holding the lock.

- [ ] **Step 2: Run them to see them fail**

Run: `CARGO_TARGET_DIR=/c/volsa-targets/main cargo test -p volsa-app --lib places` and `... --lib lock_tests`
Expected: FAIL to compile.

- [ ] **Step 3: Implement**

`keep_lock` writes as `store_places` does: counted in `in_flight` (`Flying`), held under `written`, ordered by `Newest::takes(&format!("lock {key}"), number)`, a failure logged once. `load_places` reports every lock the file holds (at most 500), so a pair across an added export is found. Update every construction of `PlacesAction::Loaded` in tests with `locks: Vec::new()`.

- [ ] **Step 4: Run the tests**

Same commands, then `CARGO_TARGET_DIR=/c/volsa-targets/main cargo test -p volsa-app --lib`. Expected: PASS.

- [ ] **Step 5: Gate and commit** (`feat(places): remember a locked line-up for two dates under their frames' digests`)

---

### Task 9: Every button and key in the action list

**Files:**
- Create: `crates/volsa-app/src/ui/commands/table/by_hand.rs`, `crates/volsa-app/src/ui/commands/table/by_hand_keys.rs`, `crates/volsa-app/src/ui/commands/by_hand_tests.rs`
- Modify: `crates/volsa-app/src/ui/commands/table.rs` (`const fn shifted`, modules, `all()`), `crates/volsa-app/src/ui/commands/table/compare.rs` (`compare.fit` greyed by `why_not_switch`), `crates/volsa-app/src/ui/commands.rs` (test module)
- Modify: `crates/volsa-app/src/ui/tabs/view.rs` (`compare_ids`), `crates/volsa-app/src/ui/rail/card.rs` (menu), `crates/volsa-app/src/ui/help.rs` (`MOUSE` rows)
- Create: `crates/volsa-app/src/ui/viewport/by_hand.rs` with `view_axes` only (the drags and keys come in Task 10); modify `crates/volsa-app/src/ui/viewport/from_card.rs` (`picture_in_patient`)
- Test: `crates/volsa-app/src/ui/tabs/view/tests.rs`, `crates/volsa-app/src/ui/rail/card_tests.rs`

**Interfaces:**
- Consumes: the why-nots and `HandAction` (Tasks 5 to 7), `CompareAction::NextGuess` (Task 4).
- Produces:
  - `const fn shifted(key: Key, shown: &'static str) -> Shortcut` (Shift held, no Ctrl)
  - `pub(in crate::ui) struct ViewAxes { pub right: [f64; 3], pub down: [f64; 3], pub out: [f64; 3], pub middle: [f64; 3] }` and `pub(in crate::ui) fn view_axes(state: &AppState, at: usize) -> Option<ViewAxes>`: unit vectors in the patient of the picture's right and down and out of the screen (`out = down × right`, so that a turn about it by the right-hand rule is anticlockwise as seen), from `picture_in_patient` of a 100 by 100 point pane; `middle` is the patient point of the middle of the slice shown
  - `pub(super) fn picture_in_patient(pane: &Pane<'_>) -> Option<(Point<Patient>, [[f64; 3]; 2])>` in `from_card.rs`: the patient point of the cell's top-left and the millimetres of the patient per screen point along x and y (what `draw` computes now as `corner` and `sides`; `draw` uses it)
  - Entries (`Place::Tab(Tab::View)` unless said), ids, labels, keys:
    - `compare.adjust` "Line up by hand", label "Line up by hand", words `["line up", "align", "adjust", "by hand", "move"]`, explains "Drag the scan on the right to where it belongs; Shift+drag turns it. The arrows move it a millimetre, five with Shift; A and Z move it through the slices; Q and E turn it.", why `why_not_adjust`, does `Hand(Begin(active))`
    - `compare.adjust.card` the same on `Place::Card`
    - `compare.next_guess` "Show Volsa's next guess", label "Next guess", does `NextGuess(active)`, why "There is no other guess of Volsa's to show."
    - `compare.finetune` "Let Volsa fine-tune the line-up from here", label "Fine-tune", why `why_not_tune`
    - `compare.lock` "Keep this line-up", label "Lock", explains "Enter does the same. Nothing moves it until you unlock it, and it is kept on this computer for these two dates.", why `why_not_lock`
    - `compare.cancel` "Put the scan back as it was before lining up by hand", label "Cancel", explains "Esc does the same.", usable while fine-tuning too: why `NOT_COMPARING`, then `NOT_ADJUSTING`
    - `compare.hand_undo` "Take back the last move of the scan", label "Undo", explains "Ctrl+Z does the same while lining up by hand.", why `why_not_undo`
    - `compare.unlock` "Unlock the line-up to adjust it again", label "Unlock", why `why_not_unlock`, does `Hand(Unlock(active))`; `compare.unlock.card` on `Place::Card`
    - `compare.forget` "Forget the line-up by hand and go back to Volsa's", label "Forget", why `why_not_forget`
    - Keys (`Place::Keys`, in `by_hand_keys.rs`, why `why_not_while_adjusting`): `compare.hand.turn_left` Q, `compare.hand.turn_left_more` Shift+Q (1 and 5 degrees anticlockwise about `ViewAxes::middle` and `out`); `compare.hand.turn_right` E, `compare.hand.turn_right_more` Shift+E; `compare.hand.away` A, `compare.hand.away_more` Shift+A (1 and 5 mm along `-out`); `compare.hand.towards` Z, `compare.hand.towards_more` Shift+Z (along `out`). Each does `Hand(Step { viewport: active, step, starts: true })`.
  - `fn compare_ids(state: &AppState) -> Vec<&'static str>` in `tabs/view.rs`: the four ids of now, then `compare.next_guess` for a guess of more than one; while adjusting `compare.finetune`, `compare.lock`, `compare.cancel`, `compare.hand_undo`; locked and not adjusting `compare.unlock`, `compare.forget`; otherwise, while comparing, `compare.adjust`.
  - Card menu: on the card of the scan compared, `compare.adjust.card`, or `compare.unlock.card` while locked.
  - `MOUSE` gains `("Drag, lining up by hand", "Move the scan on the right of the line")` and `("Shift + drag, lining up by hand", "Turn the scan on the right about where the drag began")`.

- [ ] **Step 1: Write the failing tests** (`ui/commands/by_hand_tests.rs`)

```rust
const IDS: [&str; 19] = ["compare.adjust", "compare.adjust.card", "compare.next_guess", "compare.finetune", "compare.lock",
    "compare.cancel", "compare.hand_undo", "compare.unlock", "compare.unlock.card", "compare.forget",
    "compare.hand.turn_left", "compare.hand.turn_left_more", "compare.hand.turn_right", "compare.hand.turn_right_more",
    "compare.hand.away", "compare.hand.away_more", "compare.hand.towards", "compare.hand.towards_more", "compare.fit"];

#[test]
fn every_button_and_key_of_lining_up_by_hand_is_an_entry_greyed_with_a_reason_when_not_comparing() {
    let state = thick_scan_ready();
    for id in IDS {
        let command = find(id).expect(id);
        assert!((command.why_not)(&state).is_some_and(|why| why.ends_with('.')), "{id}");
    }
}

#[test]
fn line_up_by_hand_is_found_by_its_words() {
    let words = find("compare.adjust").expect("listed").words;
    for word in ["line up", "align", "adjust", "by hand", "move"] {
        assert!(words.contains(&word), "{word}");
    }
}

#[test]
fn q_e_a_and_z_turn_and_move_the_scan_and_five_times_as_far_with_shift() {
    // Comparing and adjusting in view 0 of an axial made-up scan: keys::pressed(Key::Q, NONE) gives
    // Hand(Step { step: Turn { degrees: 1.0, axis: out, about: middle }, starts: true }); with SHIFT 5.0;
    // E gives -1.0 and -5.0; A gives Move { mm: -1 * out }, Shift+A -5 * out; Z +1 and +5.
    // Not adjusting, each gives nothing.
}

#[test]
fn the_switch_is_greyed_while_lining_up_by_hand() {}
```

Also in `ui/viewport/by_hand.rs`'s tests module (or `by_hand_tests.rs`, created here):

```rust
#[test]
fn the_axes_of_a_view_point_as_its_picture_does() {
    // For the view as fitted, mirrored left to right, mirrored top to bottom, turned a quarter, and
    // with the radiological convention: view_axes(right, down) are the normalised sides of
    // picture_in_patient for a 100 x 100 pane, out == down × right, all of unit length.
}
```

`tabs/view/tests.rs`: `the_compare_section_offers_what_fits_what_the_view_is_doing` (one assertion of `compare_ids` per state: not comparing, comparing, a guess of three, adjusting, locked). `rail/card_tests.rs`: `the_scan_compareds_menu_offers_line_up_by_hand_and_unlock_once_locked`.

- [ ] **Step 2: Run them to see them fail**

Run: `CARGO_TARGET_DIR=/c/volsa-targets/main cargo test -p volsa-app --lib commands` and `... --lib tabs::view` and `... --lib card`
Expected: FAIL.

- [ ] **Step 3: Implement** the entries, `shifted`, `view_axes`, `picture_in_patient`, `compare_ids`, the menu and the help rows. Run `no_two_commands_share_a_key`, `every_command_has_a_name_a_label_and_one_other_word`, `the_help_lists_every_command_with_a_key`, `every_reason_an_action_cannot_be_used_ends_with_a_full_stop` and the help's drawn tests; if the two mouse rows no longer fit the help's narrowest room, fold them into one row ("Drag, or Shift + drag, lining up by hand", "Move, or turn, the scan on the right").

- [ ] **Step 4: Run the tests**

Run: `CARGO_TARGET_DIR=/c/volsa-targets/main cargo test -p volsa-app --lib ui::` and `... --lib wording`. Expected: PASS.

- [ ] **Step 5: Gate and commit** (`feat(ui): the buttons and keys of lining up by hand, in the list of actions`)

---

### Task 10: The view: drag, Shift+drag, keys, amber and the padlock

**Files:**
- Modify: `crates/volsa-app/src/ui/viewport/by_hand.rs` (`lining_by_hand`, `take`, `padlock`)
- Modify: `crates/volsa-app/src/ui/viewport/wipe.rs` (`line` calls `by_hand::take`; Escape cancels while lining up by hand; `ink_of`), `crates/volsa-app/src/ui/viewport/tools.rs` (no drawing while lining up by hand), `crates/volsa-app/src/ui/viewport/by_keys.rs` (the keyboard point is not in use while lining up by hand), `crates/volsa-app/src/ui/viewport/annotate.rs` (top-left corner inked), `crates/volsa-app/src/ui/pen.rs` (`write_lines_inked`), `crates/volsa-app/src/ui/symbols.rs` (`Symbol::Padlock`), `crates/volsa-app/src/ui/hand.rs` (`Hand::pass_with`), `crates/volsa-app/src/ui/viewport.rs` (`mod by_hand;` and `by_hand_tests` only: it is at 394 lines; if it passes 400, move `focus_ring` and `written_over` into `ui/viewport/marks.rs`)
- Test: `crates/volsa-app/src/ui/viewport/by_hand_tests.rs`

**Interfaces:**
- Consumes: `view_axes`, `picture_in_patient` (Task 9); `HandAction`, `HandStep` (Task 5); `Lining::Guessed`, `GUESS`, `guess_count` (Task 4); `Lining::ByHand` (Task 7).
- Produces:
  - `pub(super) fn lining_by_hand(state: &AppState, at: usize) -> bool` (view `at` has a go and it is not fine-tuning)
  - `pub(super) fn take(ui: &Ui, pane: &Pane<'_>, view: &Response) -> Vec<Action>`: left drags on `view` (a drag on the line's grip is the grip's, as now); a zero `Move` with `starts: true` on the frame the drag begins, then each frame's `Move { mm: dx * sides[0] + dy * sides[1] }`, or with Shift held a `Turn { about: the patient point under where the drag began, axis: out, degrees }` where `degrees` is the change in the pointer's angle about that point, anticlockwise as seen being positive, taken only once the pointer and the pointer before it are both `TURN_CLEAR = 8.0` points or more from it; in the active view, the arrows (`Move` of `right`/`down` times 1 mm, 5 with Shift; not with Alt, which stays the line's), Enter (`Lock`) and Ctrl+Z (`Undo`), consumed so that the keys of the list do not see them
  - `pub(super) fn padlock(ui: &Ui, pane: &Pane<'_>) -> Option<Action>`: with the line-up locked and the switch on, `Symbol::Padlock` drawn right of the top-left corner's line that says who lined it up, a button named "Unlock the line-up" whose click gives `Hand(Unlock(at))`; called from `take`
  - `pub(super) fn ink_of(line: &str) -> Color32` in `wipe.rs`: `theme::WARNING` for `GUESS` and lines beginning "Guess ", `pen::INK` otherwise
  - `pub fn write_lines_inked(&self, at: Pos2, anchor: Align2, lines: &[String], width: f32, ink: impl Fn(&str) -> Color32) -> Rect` on `Pen`; `write_lines` calls it with `|_| INK`
  - `Hand::pass_with(&self, modifiers: Modifiers, events: Vec<Event>, draw: &mut impl FnMut(&mut Ui)) -> Seen`

- [ ] **Step 1: Write the failing tests** (`ui/viewport/by_hand_tests.rs`, `SIDE = 400.0`, drawing `wipe::line` over a pane as `wipe_tests.rs` does, the state comparing and adjusting)

```rust
#[test]
fn a_drag_moves_the_scan_as_far_as_the_pointer_at_any_zoom() {
    for zoom in [1.0, 2.0] {
        // Press at (100, 200), move to (150, 200), release. The steps: a zero Move that starts, then Moves
        // summing to 50 * sides[0] of picture_in_patient(&pane) within 1e-6; at zoom 2, half the millimetres.
    }
}

#[test]
fn a_shift_drag_turns_the_scan_about_where_the_drag_began_about_the_axis_out_of_the_screen() {
    // Shift held: press at P = (200, 200), move to P + (40, 0), then P + (0, -40), release.
    // The turns sum to +90 degrees within 1e-3; each Turn's about is the patient point under P and its
    // axis is view_axes(..).out.
}

#[test]
fn a_turn_waits_until_the_pointer_is_clear_of_where_the_drag_began() {
    // Shift held: press at P, move to P + (3, 1), P + (-2, 4), then P + (40, 0): no Turn until the last,
    // and no degrees summed from the first two; no number in any step is not finite.
}

#[test]
fn a_drag_follows_the_pointer_in_a_mirrored_and_turned_view() {
    // The view mirrored left to right and turned a quarter: a drag of 50 points right moves by
    // 50 * sides[0] (the picture's own right), and a Shift+drag anticlockwise as seen gives positive degrees.
}

#[test]
fn a_drag_on_the_lines_grip_moves_the_line_and_not_the_scan() {}

#[test]
fn right_and_middle_drags_and_the_wheel_are_left_as_they_were() {
    // A right drag gives no Hand step (overlay::input_to_actions still makes the window from it).
}

#[test]
fn with_a_ruler_in_hand_a_drag_while_lining_up_by_hand_moves_the_scan_and_draws_nothing() {
    // state.tool = Tool::Ruler: the drag gives Hand steps and no annotation action.
}

#[test]
fn the_arrows_move_the_scan_a_millimetre_and_five_with_shift_and_alt_arrows_stay_the_lines() {
    // ArrowRight: Move { mm: right }, starts true; Shift+ArrowUp: Move { mm: -5 * down };
    // Alt+ArrowLeft: Compare(Nudge { by: -NUDGE }) and no Hand step.
}

#[test]
fn enter_locks_ctrl_z_takes_back_and_escape_cancels_while_lining_up_by_hand() {
    // Enter: Hand(Lock(0)); Ctrl+Z: Hand(Undo(0)) and not Action::Undo; Escape with the pointer in the view:
    // Hand(Cancel(0)) and not Compare(Stop(0)).
}

#[test]
fn nothing_is_dragged_while_volsa_fine_tunes() {}

#[test]
fn the_best_guess_is_written_in_amber_and_nothing_else_is() {
    assert_eq!(wipe::ink_of(GUESS), theme::WARNING);
    assert_eq!(wipe::ink_of(&guess_count(1, 3)), theme::WARNING);
    for line in [LINED_UP, BY_HAND, ADJUSTING, NOT_CONFIRMED] {
        assert_eq!(wipe::ink_of(line), pen::INK, "{line}");
    }
}

#[test]
fn a_locked_line_up_shows_a_padlock_that_unlocks_it() {
    // Locked, switch on: a widget named "Unlock the line-up" is seen; clicking it gives Hand(Unlock(0)).
    // Switch off, or not locked: no such widget.
}
```

- [ ] **Step 2: Run them to see them fail**

Run: `CARGO_TARGET_DIR=/c/volsa-targets/main cargo test -p volsa-app --lib by_hand_tests`
Expected: FAIL.

- [ ] **Step 3: Implement** `take`, `padlock`, `ink_of`, `write_lines_inked`, `Symbol::Padlock` (a shackle arc over a filled body, drawn with lines like the other symbols), `pass_with`, and the one-line conditions in `tools.rs` (`drawing` is false while `lining_by_hand`) and `by_keys.rs` (`take` gives `Keyed::default()` while `lining_by_hand`). In `wipe::keys`, Escape with the view lining up by hand, active, and no tool in hand gives `Hand(Cancel)` in place of `Stop`.

- [ ] **Step 4: Run the tests**

Run: `CARGO_TARGET_DIR=/c/volsa-targets/main cargo test -p volsa-app --lib viewport` and `... --lib commands`. Expected: PASS (the wipe's own tests unchanged).

- [ ] **Step 5: Gate and commit** (`feat(ui): drag and turn the scan compared by hand, with its keys, its amber guess and its padlock`)

---

### Task 11: Requirements, risks, usability, changelog and a rehearsal

**Files:**
- Modify: `crates/volsa-app/src/ui/rehearse/script.rs` (a stage "line the scan compared up by hand")
- Modify: `docs/quality/requirements.md`, `docs/quality/risk-register.md`, `docs/quality/usability.md`, `CHANGELOG.md`, `docs/measurements/2026-12-03-hand-lineup.md`, `docs/superpowers/specs/2026-12-03-volsa-hand-lineup-design.md` (an As built section)

**Interfaces:**
- Consumes: every test named above.

- [ ] **Step 1: Add the rehearsal stage**

In `comparing(scan)`, after "drag the line": a stage "line the scan compared up by hand" with `Step::act(Action::Compare(CompareAction::Hand(HandAction::Begin(0))))`, a pointer drag from `[0.3, 0.5]` across `LINE_STEPS` points to `[0.6, 0.4]`, the same with Shift held (add `Step::Point`'s modifiers if the script has none), then `Hand(Cancel(0))` and `Step::Rest(REST)`. Its test in `rehearse/tests.rs`: `the_rehearsal_lines_the_scan_compared_up_by_hand_and_cancels` (the stage is listed, and the state after it is not adjusting).

- [ ] **Step 2: Run it**

Run: `CARGO_TARGET_DIR=/c/volsa-targets/main cargo test -p volsa-app --lib rehearse`. Expected: PASS. Then run the rehearsal on the made-up pair as `usability.md`'s wipe entry did, and record the 99th of a hundred frames for the hand stage in the measurements file (budget 2 ms).

- [ ] **Step 3: Write the requirements** (a new table "WP-H: lining up by hand, fine-tuning and locking (design: 2026-12-03-volsa-hand-lineup-design.md)" under WP), one row each, each naming its tests:
  - WP-H1 guesses (Task 2 tests; `choose::tests::none_used_gives_the_guesses_of_the_first_pair_that_has_any`)
  - WP-H2 a best guess shown in amber, Next guess, the switch (`reducer/guess_tests.rs`, `by_hand_tests::the_best_guess_is_written_in_amber_and_nothing_else_is`)
  - WP-H3 a drag moves the scan as far as the pointer at the view's scale, in its plane (`a_drag_moves_the_scan_as_far_as_the_pointer_at_any_zoom`, `a_drag_follows_the_pointer_in_a_mirrored_and_turned_view`, `the_axes_of_a_view_point_as_its_picture_does`, `compare::by_hand::tests::a_move_carries_the_scan_compared_along_with_it`)
  - WP-H4 a turn about the axis out of the screen and the point where the drag began (`a_shift_drag_turns_..`, `a_turn_waits_..`, `a_turn_carries_it_round_the_point_about_the_axis`, Task 1's tests)
  - WP-H5 the keys (`the_arrows_move_..`, `q_e_a_and_z_..`, `enter_locks_..`, `no_two_commands_share_a_key`)
  - WP-H6 Cancel restores exactly; Undo steps back one drag; bounded at 100 (`hand_tests`)
  - WP-H7 a lock for every scan of the two dates and every view comparing them; nothing moves it; either way round (`lock_tests`)
  - WP-H8 the hand line-up wins over Volsa's; Forget gives Volsa's back (`lock_tests`)
  - WP-H9 remembered on this computer under the two digests, six numbers and who, at most 500, forgotten; without a frame while the export is open (`places/kept/tests.rs`, `lock_tests`)
  - WP-H10 fine-tune from the person's placement, within 10 degrees and 15 mm, confirmed by the floors and at least as alike; right already is confirmed; given up within 50 ms (`fit/near/tests.rs`; the measurements)
  - WP-H11 a refused fine-tune leaves the placement and says so; the same pairs as Volsa's line-up; no anatomical pair says why (`tune_tests`, `worker/fitting/tests.rs`)
  - WP-H12 the view always says who lined the two up, and nothing says a change was found (`compare/tests.rs`, `lock_tests::who_is_said_as_it_was_locked`, `wording_compare_tests.rs`)
  - WP-H13 nothing beyond the six numbers on the window's thread (`hand_tests::a_step_moves_the_scan_and_asks_nothing_of_the_workers`; the rehearsal's frames)
  - WP-H14 every button and key in the list, greyed with a reason, found by its words, in the View tab and the compared scan's menu (Task 9 tests)
  - WP-H15 the tool in hand and the line's grip while lining up by hand (`with_a_ruler_in_hand_..`, `a_drag_on_the_lines_grip_..`, `right_and_middle_drags_..`)

- [ ] **Step 4: Write the risks, usability, changelog and As built**
  - R-WP-F1: its controls now say that a refused fit is shown only as Volsa's best guess, labelled in amber "not confirmed: check it", switched off in one action (WP-H2), in place of "otherwise it is `Failed` and the scans are shown as scanned".
  - New: R-WP-H1 a hand line-up taken for Volsa's (the corner always says who; WP-H12); R-WP-H2 a hand line-up left on and forgotten (the corner and padlock; the switch; Forget; WP-H7 to WP-H9); R-WP-H3 a fine-tune that confirms a wrong placement (the fit's floors, at least as alike, narrow bounds; WP-H10, WP-H11); R-WP-H4 a lock applied to the wrong dates or read back wrong (64-bit digests of both frames, numbers checked on reading, either way round; WP-H9).
  - `usability.md`: under "4. Use scenarios to test", "Line up a pair Volsa refused, by hand, in under a minute, never having done it" and "Say who lined the two up"; a recorded check by the builder (what is on screen, what was looked at in `VOLSA_CAPTURE_SHOW=wipe` pictures, what it does not show: no first-timer has tried it).
  - `CHANGELOG.md`, Unreleased, Added: Volsa's best guess, lining up by hand, Fine-tune and Lock, in the window's own words.
  - The design's As built: the calls listed at the end of this plan, and anything the work changed.

- [ ] **Step 5: Gate and commit**

Run: `CARGO_TARGET_DIR=/c/volsa-targets/main cargo xtask check`. Expected: every step passes. Commit `docs: requirements, risks, usability and changelog for lining up by hand`.

---

## Calls this plan makes where the design leaves a choice

- **Keys the list already gives away.** Ctrl+Z (`measure.undo`), Esc (`view.escape`) and Up/Down (slices) belong to other entries, and no two entries may share a key. So, while a view lines up by hand, the view takes the arrows, Enter and Ctrl+Z itself (as the wipe takes Alt+arrows and Esc, and `by_keys.rs` the arrows), and Esc cancels in place of stopping; the Lock, Cancel and Undo entries carry no key and say theirs in their hint. Q/E (turn) and A/Z (through the slices), with Shift for five, are new keys of the list.
- **Q and E turn about the middle of the slice shown**, not the pointer: the list's actions see only the state.
- **Line up by hand is greyed while Volsa is still lining the two up**, and the Line up switch is greyed while lining up by hand.
- **Unlock begins a go from the lock**; Cancel then leaves it locked as it was.
- **Volsa's own line-up locked unchanged says "Lined up by Volsa, locked by you"**, a sentence the design does not have, so that the corner stays truthful.
- **A lock holds six numbers with the turn made about the patient's origin**, and who as a small number; every lock the file holds (at most 500) is read with an export's places, so a pair across an added export is found; a lock is used turned back where the two dates are compared the other way round.
- **Locks of dates with no Frame of Reference are kept while the export is open**, cleared on opening another, as Volsa's fits are.
- **Guesses:** the one Volsa chose first, the others by likeness on the finest copies; one covering less than a tenth is left out; a refusal for too little overlap keeps none; with several pairs tried, the guesses of the first pair that has any.
- **Fine-tune** ending past its bounds is a new `Unfit::FarFromStart`; how far it has got is not said to the window ("Fine-tuning" alone); Cancel does not give it up, and its answer is then ignored.
- **Stopping the comparison mid-go drops the go**, as Cancel does. **Undo keeps the last 100 steps** of a go.
- **A Shift+drag turns only once the pointer is 8 points from where the drag began.**
- **The help has no topic for comparing** (the wipe's As built), so the plain words are in the entries' hints and two rows of the help's mouse list.
