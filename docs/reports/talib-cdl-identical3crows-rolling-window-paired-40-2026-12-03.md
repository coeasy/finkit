# CDLIDENTICAL3CROWS fixed rolling-window optimization

Date: 2026-12-03<br>
Rounds: 40 paired rounds, alternating baseline-first/candidate-first<br>
Environment: Linux x86_64, Python 3.13.18, NumPy 2.5.3, TA-Lib 0.8.1

## Change

The kernel now seeds the first 10 true-range values once and uses a fixed-size ring during steady-state classification. It preserves the prior update order (remove oldest, add current), the existing lookback, thresholds, and candle predicates. This removes the generic rolling-average warm-up and per-row average branches from the hot loop.

The baseline wheel contains the previously accepted CDLTRISTAR and CDLHARAMICROSS changes; only the CDLIDENTICAL3CROWS window implementation differs.

## Results

| Rows | Baseline median (µs) | Candidate median (µs) | Paired reduction | Candidate faster | TA-Lib/Finkit median |
|---:|---:|---:|---:|---:|---:|
| 1K | 3.490 | 2.259 | 34.93% | 39/40 | 1.320× |
| 10K | 31.472 | 19.057 | 39.43% | 40/40 | 1.421× |
| 100K | 317.573 | 192.925 | 39.11% | 37/40 | 1.422× |
| 1M | 3388.843 | 2149.346 | 36.58% | 40/40 | 1.274× |

Across 160 public API observations there were **0 API errors and 0 parity failures**. The candidate median is faster than TA-Lib at every measured length. Retain this optimization; the complete 603-case strict gate is still pending on the final combined wheel.

## Artifacts

- Baseline wheel SHA-256: `9EF94C889FEA8B6F3E43431AD0F8D24CE5525E0FD4B07B30ABD435DAA4CAC3A7`
- Candidate wheel SHA-256: `78E3E0240310E476C8D32B63CBF268B2149398324CEA079E8731A16A0081C9CD`
- Per-round machine data: [paired summary and raw runs](talib-cdl-identical3crows-paired-40-2026-12-03/summary.json)
