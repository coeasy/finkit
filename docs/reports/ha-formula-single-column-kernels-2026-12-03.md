# Heikin-Ashi formula single-column kernels (2026-12-03)

## Change

Formula calls that request only one Heikin-Ashi component no longer compute and
allocate all four output columns. `HA` / `HA_CLOSE` use the existing AVGPRICE
kernel because HA close is exactly `(open + high + low + close) / 4`. The
`HA_OPEN`, `HA_HIGH`, and `HA_LOW` formulas use a single-column recurrence that
preserves the existing reset behavior after a NaN row. The legacy
`HEIKIN_ASHI` close formula also delegates to AVGPRICE. The public Python
`heikin_ashi` / `ha` functions still return all four columns.

## Verification

- Single-column open/high/low values match the full four-column kernel exactly,
  including a NaN gap and recurrence restart.
- The TA-Lib 0.8.1 formula-surface golden test passed.
- The release Linux wheel built successfully.
- The installed-wheel Python smoke check matched TA-Lib `HA` across all four
  outputs for 4,096 rows; NaN masks and values passed.

This change removes three unused result buffers from single-column formula
calls, but no standalone formula-layer timing was captured. It is not evidence
that the public four-output `ha()` API became faster. The most recent full
public API gate remains 148/603 slower medians with zero API or parity errors;
the strict release gate is still red. See [the full gate report](talib-full-after-linearreg-donchian-2026-12-03.md).
