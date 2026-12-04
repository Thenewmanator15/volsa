# Measurements: lining up by hand and fine-tuning

Shows WP-H13.

How fast and how well Volsa fine-tunes a placement made by hand, against the budgets of the
design (`docs/superpowers/specs/2026-12-03-volsa-hand-lineup-design.md`, "Budgets").

Machine: Windows 11, 20 threads, as in [the fit's measurements](2026-12-03-the-fit.md). Rust
1.99.0. **Other builds shared the machine at times**, so the times are noisy.

## Fine-tune at full size

`crates/volsa-volume/src/fit/near/tests.rs`, run with

```text
cargo test --release -p volsa-volume --lib measure_fine_tuning -- --ignored --nocapture
```

The made-up pair "turned and moved" of the fit's measurements, at 1 mm a voxel: the second
date's head turned 4, -3 and 5 degrees and moved 12, -8 and 15 mm. The start is the truth
moved a further 8 and -5 mm in the plane and turned 4 degrees about the axis out of it, as a
person might leave it by eye.

| What | Measured | Budget |
|---|---|---|
| Fine-tune, start to end | 0.48 s | no slower than a full fit (0.2 to 1.4 s) |
| Worst corner from the truth | 0.21 mm | within the fit's millimetre |
| Outcome | fitted: likeness 0.611, covered 1.00, stands out 0.33 | |
| Given up half way: ended after being told | 0.8 ms | within 50 ms |

The fine-tune lands where the full fit does on this pair (0.170 mm worst corner, likeness
0.611 in the fit's measurements).

## The window's frames while lining up by hand

The rehearsal (`VOLSA_REHEARSE`), three runs one after the other, the window in sight at its
rehearsal size, on the made-up pair of `write_phantom pair` (the made-up head of two made-up
days, 256 x 256 x 200 voxels of 1 mm; nobody's scan), a `--release` build at the commit that
added the stage. The stage "line the scan compared up by hand" begins lining up by hand, drags
the scan from 0.3, 0.5 to 0.6, 0.4 of the view across 120 places, a place a frame, drags again
with Shift held, and cancels. Milliseconds of the window's thread, a frame each:

| Stage | Run | Frames | Median | 99th | Worst |
|---|---|---|---|---|---|
| line the scan compared up by hand | 1 / 2 / 3 | 278 each | 3.55 / 2.52 / 3.00 | 7.22 / 7.35 / 6.85 | 7.51 / 9.55 / 7.54 |
| drag the line (unchanged) | 1 / 2 / 3 | 123 each | 3.35 / 2.30 / 3.11 | 6.45 / 7.66 / 6.83 | 10.56 / 7.66 / 6.84 |
| step through the slices while comparing (unchanged) | 1 / 2 / 3 | 200 each | 1.99 / 2.30 / 2.60 | 6.72 / 6.70 / 7.07 | 7.77 / 7.85 / 7.44 |

**The budget of 2 ms at the 99th was not met in these runs, and the cause is not this work as
far as these runs tell.** Every stage of the same runs was three to six times slower than the
wipe's record (`2026-12-03-wipe.md`), the unchanged ones included:
stepping through the slices, not comparing, 7.1 ms at the 99th here against 1.2 to 1.4 ms
there; dragging the line 6.5 to 7.7 ms here against 1.0 to 1.2 ms there. In these runs lining
up by hand was as fast as dragging the line, to within the runs' own spread, and its worst
frames were spread over the bars, the panel, the pictures and painting, not in the pictures.
What made the whole window slower was not found: the computer was not otherwise measured, and
the base commit was not timed again beside it. No frame was longer than 16.7 ms.

### Timed again beside the base, on a quiet machine

The same rehearsal, `--release`, the made-up pair, nothing else running, the build before this
work (e9307ce) and this one taken in turn, two runs each. Milliseconds at the 99th, then the
median:

| Stage | Before, run 1 | Before, run 2 | After, run 1 | After, run 2 |
|---|---|---|---|---|
| line the scan compared up by hand | | | 0.83 / 0.51 | 0.64 / 0.50 |
| drag the line | 0.67 / 0.55 | 0.82 / 0.55 | 0.78 / 0.55 | 0.61 / 0.54 |
| step through the slices while comparing | 0.78 / 0.64 | 0.79 / 0.63 | 0.84 / 0.65 | 0.71 / 0.62 |
| step through the slices | 1.69 / 0.71 | 1.30 / 0.61 | 1.60 / 0.61 | 1.10 / 0.63 |

Lining up by hand is within the 2 ms budget, and nothing is slower than before. The slow runs
above were the machine's other work.
