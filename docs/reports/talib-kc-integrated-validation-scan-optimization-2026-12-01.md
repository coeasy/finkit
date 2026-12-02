# KC integrated finite-input validation optimization

Date: 2026-12-01

## Change

The finite fast path no longer scans HIGH, LOW, and CLOSE completely before
computing. It checks finiteness as it loads each row for EMA/ATR; if it finds
NaN or infinity, it restarts through the preserved compatibility calculation.
Finite inputs therefore avoid an extra pass over all three arrays while
non-finite inputs retain the original behavior.

## Result

Installed abi3 wheels were alternated for 20 paired rounds on Linux x86_64 at
1K, 100K, and 1M rows. Every call checked its output against TA-Lib 0.8.1.

| Rows | Prior median | Candidate median | Reduction vs prior | Faster rounds | Finkit / TA-Lib speedup |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 6.813 us | 5.918 us | 13.8% | 20/20 | 0.664x |
| 100,000 | 893.777 us | 783.262 us | 9.5% | 19/20 | 1.385x |
| 1,000,000 | 11,282.745 us | 10,302.278 us | 9.3% | 15/20 | 1.306x |

API errors: 0. TA-Lib parity failures: 0. The TA-Lib golden integration suite
passed 28/28. The change is retained; the 1K case remains below the strict
performance gate.

Raw paired measurements: [paired benchmark directory](talib-kc-integrated-validation-scan-paired-20-2026-12-01/).
