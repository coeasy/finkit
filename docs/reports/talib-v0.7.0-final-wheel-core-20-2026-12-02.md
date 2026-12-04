# v0.7.0 Final Wheel — Core and Formula Gate

- Date: 2026-12-02
- Artifact: `qx_finkit-0.7.0-cp38-abi3-win_amd64.whl`
- Wheel SHA-256: `BA1D56117DA283E1D5B6015BDB2C06E64B54778286E8FD48A658A639980C180F`
- Native extension SHA-256: `E5DBAC50536655B74DD66286C71A3AB2EB88340FCBC23EE643E4E7E9AB1548DB`
- Environment: Windows x64, Python 3.13.13, TA-Lib Python/C 0.8.1
- Scope: 128 core indicators + 32 representative formulas × 1K/10K/100K/1M inputs; 160 median cases, 3,200 observations over 20 rounds

| API errors | Parity failures | Slower median cases | Geometric mean speedup |
|---:|---:|---:|---:|
| 0 | 0 | 0 | 2.0951× |

Every measured core indicator and representative formula median was faster than its TA-Lib counterpart. The 32 formula cases are representative expressions, not every possible formula program. WQ101 and GTJA Alpha191 have no isomorphic TA-Lib library baseline; their correctness is checked against independent NumPy goldens and their throughput is tracked separately.

Machine data: [JSON](talib-v0.7.0-final-wheel-core-20-2026-12-02.json).
