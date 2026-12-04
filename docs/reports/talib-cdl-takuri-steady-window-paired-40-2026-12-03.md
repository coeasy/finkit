# CDLTAKURI steady-window optimization

Date: 2026-12-03<br>
Rounds: 40 paired rounds, alternating baseline-first/candidate-first<br>
Environment: Linux x86_64, Python 3.13.18, NumPy 2.5.3, TA-Lib 0.8.1

## Change

The first 10 true-range values are handled in a bounded warm-up loop. The steady-state loop uses a fixed 10-element ring and no longer calls the generic `RollingAverage` count/average path on every row. Short inputs retain the original partial-window average behavior; true-range values are accumulated and removed in the same order as the prior implementation.

The baseline wheel contains the accepted CDLTRISTAR, CDLHARAMICROSS and CDLIDENTICAL3CROWS changes. Only the CDLTAKURI window path differs.

## Results

| Rows | Baseline median (µs) | Candidate median (µs) | Paired reduction | Candidate faster | TA-Lib/Finkit median |
|---:|---:|---:|---:|---:|---:|
| 1K | 3.553 | 3.362 | 5.20% | 37/40 | 1.085× |
| 10K | 31.919 | 30.785 | 3.27% | 36/40 | 1.093× |
| 100K | 322.341 | 310.781 | 3.49% | 34/40 | 1.099× |
| 1M | 3492.945 | 3401.930 | 2.58% | 30/40 | 1.024× |

Across 160 observations there were **0 API errors and 0 parity failures**. All four candidate medians are faster than TA-Lib. Retain the optimization; the full 603-case strict gate is still pending on the final combined wheel.

## Artifacts

- Baseline wheel SHA-256: `78E3E0240310E476C8D32B63CBF268B2149398324CEA079E8731A16A0081C9CD`
- Candidate wheel SHA-256: `38FD048667F6CECFE163E1C18902C800166C27DE30D69BB026008F2660FC6B8E`
- Per-round machine data: [paired summary and raw runs](talib-cdl-takuri-steady-window-paired-40-2026-12-03/summary.json)
