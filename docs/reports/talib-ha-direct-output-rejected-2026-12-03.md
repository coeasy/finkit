# Heikin-Ashi direct-output AVX2 trial rejected (2026-12-03)

## Candidate

The AVX2 four-row path wrote `ha_open` values to a temporary stack array, read
them back for the high/low vector calculation, then copied them to the final
output. The candidate wrote those values directly to the output and read them
there. The numerical recurrence and exceptional-value fallback were unchanged.

## Correctness

- Targeted Release Rust tests passed: 8 Heikin-Ashi unit tests and 2 classic
  pattern integration assertions.
- Two candidate wheel runs each used 30 rounds at a 100 ms target. Both had zero
  API errors, zero parity failures, and exact NaN-mask/value parity.
- Linux x86_64 benchmark container: Debian 12, AMD Ryzen 7 8700G, Python 3.13.18,
  NumPy 2.5.3, TA-Lib Python/C 0.8.1.

## Paired timings

Candidate runs were interleaved with the baseline in both orders. The first
baseline is the HA observation from the same-process 8-indicator focus run; the
second is an isolated HA run.

| Rows | Baseline A | Candidate A | Candidate change | Baseline B | Candidate B | Candidate change |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 2.31 us | 2.92 us | 26.4% slower | 2.25 us | 2.96 us | 31.6% slower |
| 100,000 | 650.86 us | 707.85 us | 8.8% slower | 649.44 us | 732.78 us | 12.8% slower |
| 1,000,000 | 8,439.59 us | 8,657.51 us | 2.6% slower | 8,524.64 us | 8,642.54 us | 1.4% slower |

The candidate remained slower than TA-Lib at 1M rows (0.54x and 0.55x). The
candidate change was consistently negative at all tested sizes and is reverted.

Raw JSON is in the adjacent directory: `baseline-focus-r1.json`,
`candidate-r1.json`, `baseline-r2.json`, and `candidate-r2.json`. The baseline
wheel SHA-256 was `0615BFAEAB467D6E2B787E5306D3E0251785B86251F19DE28D72AD27C2D17A12`;
the rejected candidate wheel SHA-256 was
`0CD1710E161448FF47C92E63F947A3EAD0D65B99F9363EAEB666E4A6DB7B47FB`.
