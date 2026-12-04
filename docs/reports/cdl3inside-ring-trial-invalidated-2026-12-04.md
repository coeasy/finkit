# CDL3INSIDE ring trial — invalidated (2026-12-04)

The experimental branch was removed after review found that it declared the
output array twice while retaining a raw pointer from the first allocation.
The first allocation could be dropped before the loop wrote through that raw
pointer, creating a use-after-free. The candidate wheel and all latency and
parity measurements from this experiment are invalid and must not be used for
performance decisions or release qualification.

The 3 Inside ring optimization and its experimental test have been removed.
The production path again allocates the output once and keeps the existing
fused rolling-average kernel. A fresh correctness run is required before any
subsequent release candidate is built.

Raw records remain under
[`cdl3inside-ring-paired-40-2026-12-04`](cdl3inside-ring-paired-40-2026-12-04)
and
[`cdl3inside-ring-current-source-paired-40-2026-12-04`](cdl3inside-ring-current-source-paired-40-2026-12-04)
for audit only; their output is not valid evidence.
