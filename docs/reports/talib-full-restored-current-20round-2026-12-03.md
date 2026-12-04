# Restored current-candidate TA-Lib gates

Date: 2026-12-03<br>
Environment: Linux x86_64, Python 3.13.18, NumPy 2.5.3, TA-Lib 0.8.1<br>
Candidate wheel SHA-256: `B58FD7E11443C8EB631F6CEC359E6BE5DC8466C9775E5F7832FBFD1375DACCF2`

## Public indicator surface

The installed wheel was measured against 201 TA-Lib-compatible APIs at 1K, 100K, and 1M rows: 603 observations total, 20 alternating timing rounds per observation. There were 0 API errors and 0 parity failures. Finkit remained slower than TA-Lib in 129/603 median observations, across 70 APIs; the slow counts were 51/28/50 at 1K/100K/1M. The geometric mean Finkit/TA-Lib latency ratio was 1.4772x.

Largest representative gaps by size:

| Rows | API | Finkit / TA-Lib latency ratio |
|---:|---|---:|
| 1K | SUPERTREND | 1.48x |
| 1K | CVI | 1.36x |
| 1K | KC | 1.35x |
| 100K | RVI | 1.32x |
| 100K | SUPERTREND | 1.29x |
| 100K | HMA | 1.27x |
| 1M | MIN | 1.80x |
| 1M | HA | 1.78x |
| 1M | MARKETFI | 1.66x |

The existing FMA HMA trial was rejected separately; this gate used the restored accepted HMA implementation.

## Formula and core surface

The four-size release gate covered 160 formula/core observations over 20 rounds. There were 0 API errors and 0 parity failures. 23/160 observations were slower than TA-Lib (7 formula observations, 16 indicator observations, across 10 APIs); the geometric mean Finkit/TA-Lib latency ratio was 1.3054x. The largest median gaps included formula `ATR14` at 1K (0.838x Finkit speed ratio), formula `KAMA20` at 1K (0.867x), and indicator `SAR` at 1K (0.879x).

Neither strict gate passes. This result is a refreshed baseline for prioritizing subsequent work, not a release approval.

## Artifacts

- Public raw data: [20-round results](../../.codex-dist-perf/linux-restored-current-multiround-20-2026-12-03/all-current-public-overlap/all-current-20round.json)
- Formula/core raw data: [20-round summary](../../.codex-dist-perf/linux-restored-current-multiround-20-2026-12-03/release-formula-core/summary.json)
