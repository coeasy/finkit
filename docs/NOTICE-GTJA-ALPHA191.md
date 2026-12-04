# GTJA Alpha191 experimental implementation notice

The working tree contains an experimental implementation of all 191 formulas
from the numbered entries in Table 6 of Guotai Junan
Securities Research's 2017 quantitative research
report *A Multi-Factor Stock Selection System Based on Short-Term Price-Volume
Characteristics*. This project has not confirmed a redistribution license or obtained
permission from the rights holder. At the maintainer's direction, the catalog
is included experimentally in the v0.7.0 release with this provenance and
removal notice. This does not claim authorization, endorsement, or a license.

The complete experimental catalog is included at the maintainer's direction.
Several numbered entries have related definitions in the separate WorldQuant
paper. The WorldQuant 101 formula collection itself is excluded from the
current source and release packages while its redistribution rights remain
unconfirmed. Neither this notice nor the GTJA catalog implies permission for
the separate collection.

This notice records provenance and the current review status. It does not grant
permission, create a license, or make redistribution lawful. If a rights holder
objects or raises an infringement concern, promptly suspend distribution of
the affected material under project control, remove the catalog and formula
records from the source tree, and withdraw or replace affected release
artifacts under project control while the claim is reviewed.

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
