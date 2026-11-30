# GTJA Alpha191 experimental implementation notice

The working tree contains an experimental implementation of 185 currently
available formulas from the 191 numbered entries in Table 6 of Guotai Junan
Securities Research's 2017 quantitative research
report *A Multi-Factor Stock Selection System Based on Short-Term Price-Volume
Characteristics*. At the maintainer's direction, the experimental catalog is
being prepared for the next release. This project has not confirmed a
redistribution license or obtained permission to publish the formula catalog.

Six entries are withheld because their expressions exactly overlap a separate
formula collection whose redistribution rights are unconfirmed. Those
expressions are absent from the public catalog and release packages.

This notice records provenance and the current review status. It does not grant
permission, create a license, or make redistribution lawful. The experimental
implementation is being prepared for the next release with rights unconfirmed.
If a rights holder raises an objection, stop further distribution and remove
the catalog from the repository and future release artifacts promptly, then
assess whether affected artifacts under project control should be replaced or
withdrawn.

If a rights holder objects, remove the catalog from the source tree and
unpublished build artifacts promptly. The formula source is isolated in
`core/src/factors/builtin/gtja_alpha191.rs`, the generated table
`core/src/factors/builtin/gtja_alpha191_formulas.rs`, the manifest under
`tests/golden/gtja_alpha191/`, and `scripts/gen_gtja_alpha191.py`. Then remove
`gtja_alpha191` from `LIBRARY_NAMES` and `factor_library`, remove its public API
documentation and generated API output, rebuild packages from the cleaned
source, and replace or withdraw affected release artifacts under project
control. Previously downloaded packages cannot be recalled by changing the
source tree.

References:

- [Guotai Junan Securities Research, 2017 report](https://guorn.com/static/upload/file/3/134065454575605.pdf), Table 6 and Appendix 2.
- [DolphinDB GTJA 191 Alpha documentation](https://docs.dolphindb.cn/zh/modules/gtja191Alpha/191alpha.html), used to cross-check required fields and implementation conventions.
