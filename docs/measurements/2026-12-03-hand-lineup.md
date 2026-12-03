# Measurements: lining up by hand and fine-tuning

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
