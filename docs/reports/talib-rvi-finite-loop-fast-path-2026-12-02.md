# RVI finite-input long-series fast path

Date: 2026-12-02

The long-series RVI path now avoids a whole-array finite-value pre-scan. It checks each entering value in the rolling recurrence and falls back to the established reference implementation when it finds non-finite input or unstable arithmetic. Inputs shorter than 4,096 values keep the existing path.

## Paired measurements

Twenty alternating baseline/candidate rounds were run on Windows 11 x64 with Python 3.13.13, NumPy 2.5.3, and TA-Lib Python/C 0.8.1. The baseline wheel SHA-256 is `73d4a6d8df9959b42f8a77d63e786524622b4439776f9e5e2e9b8db701582c64`; the candidate wheel SHA-256 is `89e8a48a029cf25bf7254218b0a9dae6fa1e3ada99219383dad1722a1c8d2457`.

| Rows | Baseline median | Candidate median | Latency reduction | Candidate faster | Candidate TA-Lib speedup |
|---:|---:|---:|---:|---:|---:|
| 1K | 5.631 µs | 5.616 µs | 0.46% | 11/20 | 1.77x |
| 10K | 49.246 µs | 45.540 µs | 8.33% | 20/20 | 1.98x |
| 100K | 499.248 µs | 453.668 µs | 9.34% | 20/20 | 2.00x |
| 1M | 5,852.025 µs | 5,393.500 µs | 7.35% | 17/20 | 1.95x |

API errors: 0; parity failures: 0. Ten RVI Rust tests passed, including a 4,096-row NaN fallback case. The machine-readable paired summary is [here](talib-rvi-finite-paired-20-2026-12-02.json).

These are local Windows results. The latest completed Linux strict gate, at head `4580d56d` before this change, measured RVI at 0.52x on 1K/100K/1M. The new Linux wheel must be measured before claiming the RVI gap is closed or treating the release gate as passed.
