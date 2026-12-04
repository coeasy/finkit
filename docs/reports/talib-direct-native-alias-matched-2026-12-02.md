# Raw native alias trial (2026-12-02)

Windows 11 AMD64, Python 3.13.13, NumPy 2.5.3, TA-Lib 0.8.1. The baseline and candidate used the same native extension SHA-256 `96EFFA5F21C3BC440E63AF71BCD146953207DDF3666810578E94C2150D320C30`; only 14 package-level aliases changed. Each API used 20 alternating paired rounds at 1K rows. The benchmark reported 0 API errors and 0 numeric parity failures on its valid input set.

| API | Raw alias median speedup vs TA-Lib | Paired latency reduction |
|---|---:|---:|
| ACOS | 0.952× | 1.5% |
| ADD | 0.932× | 8.1% |
| ASIN | 0.969× | 1.8% |
| ATAN | 0.993× | 1.8% |
| COS | 1.018× | 1.4% |
| DIV | 1.952× | 5.4% |
| EXP | 0.991× | 1.8% |
| LN | 0.945× | 1.7% |
| LOG10 | 0.947× | 0.9% |
| MULT | 0.943× | 7.7% |
| SIN | 0.979× | 1.3% |
| SINH | 0.999× | 0.4% |
| SUB | 0.934× | 7.9% |
| TAN | 1.005× | 0.4% |

Across these cases, raw aliases cut paired latency by a mean 3.0% per API, but 11/14 cases still had a median speedup at or below 1.0×. The experiment bypasses the package error translator; it did not validate empty, wrong-shape, or mismatched-length inputs. **Do not adopt these aliases as the public implementation** without restoring and testing those error contracts.

Raw paired observations: [`summary.json`](talib-direct-native-alias-matched-2026-12-02/summary.json).
