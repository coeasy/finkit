# v0.7.0 Final Wheel — TA-Lib Public API Gate

- Date: 2026-12-02
- Artifact: `qx_finkit-0.7.0-cp38-abi3-win_amd64.whl`
- Wheel SHA-256: `BA1D56117DA283E1D5B6015BDB2C06E64B54778286E8FD48A658A639980C180F`
- Native extension SHA-256: `E5DBAC50536655B74DD66286C71A3AB2EB88340FCBC23EE643E4E7E9AB1548DB`
- Environment: Windows x64, Python 3.13.13, TA-Lib Python/C 0.8.1
- Scope: 201 shared public APIs × 1K/100K/1M inputs × 20 rounds = 603 observations

| Errors | Parity failures | Slower observations | Geometric mean speedup |
|---:|---:|---:|---:|
| 0 | 0 | 0 | 2.0479× |

Every measured public API/size median was faster than the corresponding TA-Lib call. This is a measured result for the listed environment and wheel, not a guarantee for every machine or workload.

Machine data: [JSON](talib-v0.7.0-final-wheel-public-20-2026-12-02.json).
