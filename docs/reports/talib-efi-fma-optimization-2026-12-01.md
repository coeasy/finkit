# EFI FMA recurrence optimization

Date: 2026-12-01

## Change

For EFI inputs with at least 256 steady-state rows on an FMA-capable x86_64 CPU, calculate the Force Index EMA recurrence with a hardware fused multiply-add. The seed, warm-up, short path, and caller-facing API remain the same.

## Paired benchmark

20 paired rounds against the current pre-FMA ZLEMA candidate:

| Rows | Prior median | Candidate median | Latency reduction | Candidate faster | TA-Lib / candidate |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 2.688 us | 2.264 us | 15.3% | 19/20 | 0.796x |
| 100,000 | 194.852 us | 151.818 us | 21.0% | 20/20 | 1.000x |
| 1,000,000 | 2381.496 us | 1899.386 us | 19.3% | 20/20 | 0.860x |

API errors: 0; numeric parity failures: 0. The FMA path is retained. EFI is near parity at 100K but remains slower at 1K and 1M.

Raw paired measurements: `talib-efi-fma-trial-2026-12-01/summary.json`.
