# Alpha360 pinned Qlib runtime verification (2026-12-01)

## Result

The 61-row by 360-column Alpha360 fixture was compared cell by cell with the feature configuration from Microsoft Qlib commit \`54355232463878d2eebb91fe0ee5fa7fa1f5976c\`.

- Qlib supplied all 360 expression strings and their ordered names through \`Alpha360DL.get_feature_config()\`.
- Qlib's pinned \`expression_parser.py\`, \`data/base.py\`, and \`data/ops.py\` executed the expressions, including \`Expression.load\`, \`Ref\`, and the NumPy arithmetic operators.
- An in-memory feature provider supplied six synthetic market series. The expected matrix came from the existing scalar fixture generator.
- All 11,340 finite cells matched exactly (maximum absolute error 0); all warm-up NaN positions matched.

The runtime was intentionally limited to Alpha360's operators. It did not start Qlib's disk-backed \`D.features\` provider or load an external market dataset. A minimal Series adapter was used because pandas/scipy are absent from the benchmark container; this adapter provides indexed storage, \`shift\`, and NumPy ufunc behavior needed by these pinned expressions. It does not replace Qlib's parser or expression operator implementations.

## Reproduction

With a full Qlib Git checkout at the pinned commit:

\`\`\`sh
python scripts/verify_alpha360_qlib_runtime.py --qlib-source /path/to/qlib
python scripts/gen_alpha360_reference.py --check
\`\`\`

The verifier checks the Qlib commit before loading source. The Rust fixture test remains \`core/tests/alpha360_reference.rs\`.

## Source anchors

- [Pinned Alpha360DL definition](https://github.com/microsoft/qlib/blob/54355232463878d2eebb91fe0ee5fa7fa1f5976c/qlib/contrib/data/loader.py)
- [Pinned Qlib expression operators](https://github.com/microsoft/qlib/blob/54355232463878d2eebb91fe0ee5fa7fa1f5976c/qlib/data/ops.py)
- [Pinned Qlib expression base](https://github.com/microsoft/qlib/blob/54355232463878d2eebb91fe0ee5fa7fa1f5976c/qlib/data/base.py)
