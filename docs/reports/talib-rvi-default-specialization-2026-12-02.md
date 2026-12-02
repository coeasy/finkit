# RVI default-parameter specialization

Date: 2026-12-02

The common RVI `(period=14, std_period=10)` path now uses a const-specialized rolling finite-input kernel. Other long-series periods continue through the same kernel with runtime parameters. Non-finite or unstable inputs fall back to the reference implementation. The duplicate runtime kernel was consolidated into the shared implementation after measurement.

## Paired measurements

Twenty alternating baseline/candidate rounds were run on Windows 11 x64 with Python 3.13.13, NumPy 2.5.3, and TA-Lib Python/C 0.8.1. The baseline was the preceding finite-loop candidate; the candidate included default-parameter specialization. These are local measurements, not the Linux release gate.

| Rows | Baseline median | Candidate median | Latency reduction | Candidate faster | Candidate TA-Lib speedup |
|---:|---:|---:|---:|---:|---:|
| 1K | 5.633 µs | 5.015 µs | 11.08% | 20/20 | 2.000x |
| 10K | 45.532 µs | 43.632 µs | 4.42% | 19/20 | 2.107x |
| 100K | 457.952 µs | 439.679 µs | 4.82% | 18/20 | 2.095x |
| 1M | 5,867.975 µs | 5,599.425 µs | 3.56% | 20/20 | 1.978x |

API errors: 0; parity failures: 0. The Rust RVI-focused suite passed 10 tests after the kernel consolidation. The machine-readable measurements are in the ignored local build directory and are not part of the source release.

## Linux validation

The installed Linux wheel at commit `87d7200e` passed API and numeric parity but failed the strict speed gate. RVI's TA-Lib/Finkit median ratios were 0.656x at 1K, 0.676x at 100K, and 0.657x at 1M. The next candidate (`39a5ace1`) restricts default-parameter specialization to inputs of at least one million rows. Its strict Linux gate also failed: RVI measured 0.543884x, 0.548912x, and 0.593985x at 1K/100K/1M. Because the 1M code path is unchanged from `87d7200e` but the measured ratio moved from 0.657x to 0.594x, the cross-run difference is not evidence of a causal threshold regression; repeat with a paired same-host comparison before accepting or rejecting the specialization on performance grounds. See the [full `39a5ace1` Linux gate](talib-pr-head-39a5ace-linux-gate-20-2026-12-02.md).
