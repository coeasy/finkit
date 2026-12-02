# Language Bindings and Distribution Status

Finkit distinguishes three different claims:

1. **source exists** — a binding is present in the repository;
2. **CI validated / package candidate** — the binding is built and exercised on a real target and an artifact can be produced;
3. **published distribution** — the artifact/package is attached to a release or public registry and clean-install smoke tests pass.

These states are intentionally not treated as equivalent.

The current release line is v0.7.0; see [installation.md](installation.md) for
its package names and artifacts. Sections explicitly labeled v0.6.0 below are
historical release records.

## Active language tier (SSOT)

The project's *active* language set is deliberately narrow, and the drift gate
is scoped to match it. `scripts/sync_bindings.py` is the single source of truth
for the tier.

| Tier | Languages | Drift-checked? |
| --- | --- | --- |
| **Active** | Rust (this repository's `core` crate), Python, Node | yes — a tier-1 language with no stored bodies fails the run |
| **Deferred** | C, Go, Java, .NET, iOS, Android | no — reported as `status=DEFERRED`, does not fail the run |

The Rust core needs no binding: it *is* the runtime, and `cargo test -p qx-finkit`
is its contract. Python and Node are the first-tier bindings.

A deferred binding still lives in `ffi/` and still compiles under
`cargo check --workspace`; what it does **not** have is stored wrapper bodies in
`docs/ffi_registry.json`, so `--check` cannot detect hand edits to it. That gap
is recorded explicitly rather than papered over, for two reasons: a gate that is
permanently red gets ignored, and a language reported as `drift=none` with zero
stored bodies would be a vacuous pass that hides the real gap.

**Promoting a language** to the active tier is a two-step change: move it from
`DEFERRED_LANGS` to `TIER1_LANGS` in `scripts/sync_bindings.py`, then store its
bodies with `python scripts/sync_bindings.py --discover --lang <lang>` and
confirm `--check` is green.

```
python scripts/sync_bindings.py --check        # active tier (Python, Node)
python scripts/sync_bindings.py --check --all  # + report the deferred languages
```

`--check` exits non-zero on drift, or on an active-tier language that has no
stored bodies. It is wired into CI (`.github/workflows/ci.yml`, job
`binding-ssot`, with no `--allow-unchecked` escape hatch) and into the
`make verify-bindings-tier` / `make verify-all-bindings` targets.

### Registry round-trip invariants

`docs/indicator_registry.json` (235 indicators, rich per-indicator metadata) is
a **superset** of `docs/ffi_registry.json` (78 indicators carrying binding
bodies) — the remaining 157 indicators have no binding at all. `sync_bindings.py`
must therefore never rebuild the core registry *from* the FFI one. Two invariants
are load-bearing:

1. **`--discover` is superset-preserving.** It keeps every entry already in the
   core registry, in its existing order, and only appends names that carry core
   metadata. A name that appears in the FFI SSOT with nothing but `{name, ffi}`
   (for example `DARVAS_BOX`, `RENKO` — dispatched through a `match` and
   deliberately without a core entry) must not spring into existence. Without
   this, running `--discover` on a clean checkout — where the transient Python
   overlay is absent and the FFI SSOT is the fallback — deleted all 157
   binding-less indicators.
2. **Both registries are written with `\n` line endings.** The default
   translation to `os.linesep` made every Windows run rewrite both files as CRLF
   and produce a whole-file diff.

CI asserts the core registry is untouched by the binding job
(`git diff --exit-code -- docs/indicator_registry.json`).

## Per-language coverage of the FFI surface

`sync_bindings.py` answers *"did a **stored** body drift?"*. It does not answer
*"how much of the surface does this binding actually expose?"* — the deferred
languages store no bodies at all, so a binding could lose half its entry points
and still report `drift=none`. `scripts/audit_binding_parity.py` measures the
other question: it scrapes each binding's real public surface and compares it to
the canonical 78 indicators in `docs/ffi_registry.json`.

| Binding | Surface scraped | Covered | Missing |
| --- | --- | ---: | ---: |
| C | `ffi/c-binding/include/finkit.h` prototypes | 78 / 78 | 0 |
| Python | `#[pyfunction]` in `ffi/python-binding/src/` | 78 / 78 | 0 |
| Node | `export function` in `ffi/node-binding/index.d.ts` | 78 / 78 | 0 |
| Go | exported funcs in `ffi/go-binding/go/ta/` | 78 / 78 | 0 |
| Java | `public static` methods under `ffi/java-binding/java/` | 78 / 78 | 0 |
| .NET | `public static` methods in `ffi/dotnet-binding/src/Finkit/` | 78 / 78 | 0 |
| iOS | `alpha_ta_*` exports in `ffi/ios-binding/src/` | 15 / 78 | 63 |
| Android | `shim_indicator!("ta_*", ...)` in `ffi/android-binding/src/` | 15 / 78 | 63 |

Six of the eight bindings now expose the entire indicator surface. The C binding
is the reference and reads 78/78, which is what makes the table trustworthy: if
the extractor or the name-normalisation table ever went wrong, C would stop being
a clean 100% before anything else moved.

iOS and Android remain at 15/78 on purpose — they are mobile shims over a
deliberately small ABI subset, and closing them is a separate roadmap item, not a
missing wrapper.

### Per-binding claim matrix

"78/78" is one claim, not the whole story. Each binding is described by
**five independent columns**; do not read a full indicator column as full API
parity, and do not read a missing parity gate as "unsupported".

| Binding | Indicator surface (gated) | Formula surface | Research surface | Platform validation | Release state |
| --- | --- | --- | --- | --- | --- |
| Rust `core` | is the runtime | full; `FormulaEngine` selects/reports Tree or Plan | full | `cargo test -p qx-finkit` | v0.7.0 `.crate` + crates.io |
| Python | 78 / 78 | exported; `formula_backend` and `formula_eval(..., backend=...)` | exported | CI `python-wheels` | v0.7.0 ABI3 wheels + PyPI |
| Node | 78 / 78 | exported; `formulaBackend` and `formulaEval(..., backend?)` | exported | CI native smoke (`linux-x64`, `win32-x64-msvc`, `darwin-arm64`) | GitHub Release archive (not on npm) |
| C | 78 / 78 (extractor self-check anchor) | exported (`*_json`) | exported | CI CMake build/test/install | GitHub Release SDK asset |
| Go | 78 / 78 | exported | exported | CI `go test` + external-module consumer | GitHub Release archive |
| Java | 78 / 78 | exported | exported | CI JNI build + JVM smoke | GitHub Release JAR |
| .NET | 78 / 78 | exported | exported | CI 3 RIDs (`linux-x64`, `win-x64`, `osx-arm64`) | GitHub Release asset (not NuGet) |
| iOS | 15 / 78 | not exported | exported | CI XCFramework build | GitHub Release asset (not SPM/CocoaPods) |
| Android | 15 / 78 | not exported | exported | CI 4-ABI AAR assembly | GitHub Release AAR |

The **Formula / Research** columns are deliberately *not* back-filled by the
78-indicator parity gate (`audit_binding_parity.py` only scrapes the indicator
surface). Treat "exported" as "bound here, described in the binding's own
README" — not as a verified cross-language parity claim.

Name matching is deliberately tolerant of *spelling* but not of *collisions*:
`ta_adosc` == `AdOsc` == `adosc`, `ta_stddev` == `StdDev` == `std_dev`,
`ta_cdl_three_white_soldiers` == `cdlThreeWhiteSoldiers` ==
`CDL_3WHITE_SOLDIERS`, and the `_json` / `Native` transports are stripped.
Anything that does not reduce to the same squashed token is counted as missing.

One extractor detail is load-bearing rather than cosmetic: the surface regexes
must tolerate generic parameters between the function name and its opening
parenthesis. PyO3 functions that borrow NumPy arrays are declared with a
lifetime, and Go wrappers may take a type parameter. A pattern that requires a
bare `\s*\(` straight after the name does not merely skip such a function — it
matches the *next* one instead, which both under-counts the binding and
double-counts its neighbour. That failure mode is silent, and it is why the C
column is treated as the extractor's self-check.

### The gate is a ratchet, not a completeness check

`docs/binding_parity_baseline.json` records the achieved floor per language.
`make verify-bindings-parity` (and the `binding-ssot` CI job) fails when coverage
*regresses* below that floor, not while a binding is still incomplete — the same
reasoning the deferred-tier reporting above uses: a permanently-red gate gets
ignored. Closing a gap is a two-step change: land the functions, then raise the
recorded number with `--update-baseline`.

```
python3 scripts/audit_binding_parity.py                 # full report
python3 scripts/audit_binding_parity.py --json-out dist/binding_parity.json
python3 scripts/audit_binding_parity.py --check         # CI gate
python3 scripts/audit_binding_parity.py --update-baseline
```

## v0.6.0 distribution contract

The `v0.6.0` tag and release workflow are the authoritative version contract:

| Target | v0.6.0 release path | Installation path |
| --- | --- | --- |
| Python | ABI3 wheels | PyPI or GitHub Release wheel |
| Rust | `.crate` asset and crates.io package | crates.io version 0.6.0 |
| CLI | Linux x86_64 binary and native installers | GitHub Release or source build |
| Node.js | platform archive | GitHub Release asset / source; not npm |
| Java/JNI | versioned JAR | GitHub Release asset / source |
| C/C++ | versioned SDK archive | GitHub Release asset / source |
| Go | versioned module archive | GitHub Release asset / source; not public `go get` |
| .NET | versioned package | GitHub Release asset / source; not NuGet |
| Android | versioned AAR | GitHub Release asset / source |
| iOS | versioned XCFramework | GitHub Release asset / source |
| WASM | WASM module | GitHub Release asset / source |

An artifact is not a public registry package until its target registry has been
published to and a clean consumer install has passed.

## v0.6.0 registry package names

The release workflows publish the Rust crate and Python distribution as
`qx-finkit`. Python imports remain `finkit`; Rust projects can preserve the
`finkit::...` source path with `finkit = { package = "qx-finkit", version =
"0.6.0" }`.

## Screening API across bindings

The market-neutral screening formulas are exposed through the Rust core and
formula runtime. Bindings that embed the formula evaluator can call the same
names without introducing language-specific indicator semantics. See
[screening-formulas.md](screening-formulas.md) for signatures, aliases, warm-up
rules, and A-share/HK/US/crypto usage notes.

## v0.6.0 multi-language release assets

The v0.6.0 validation layer is split across `Multilang release` and `Multilang cross-platform`; both tag workflows completed successfully.

| Target | CI-validated target | Published GitHub Release asset |
| --- | --- | --- |
| Node.js | Linux x86_64 GNU, Windows x64 MSVC, macOS arm64; native runtime tests and platform package inspection | platform `.tgz` assets |
| Java/JNI | Linux Rust JNI build, JAR resource check, runtime SMA smoke | JAR asset |
| C/C++ | Linux CMake build/test/install | SDK `.tar.gz` asset |
| Go/CGO | Linux Rust native build, `go test`, external-module example and packaged consumer smoke | module source + `libfinkit_go.so` archive |
| .NET | Linux x64, Windows x64 and macOS arm64; .NET 8 tests plus NuGet RID inspection | `.nupkg` GitHub Release asset |
| WASM | real `wasm32-unknown-unknown` build | raw `.wasm` asset |
| Android | four NDK ABI builds + Gradle AAR assembly + archive inspection | `.aar` asset |
| iOS | arm64 device + arm64/x86_64 simulator build + XCFramework packaging | `.xcframework.zip` asset |
| Rust/CLI | crate packaging + Linux CLI release build | `.crate` + CLI assets |

These are published **GitHub Release assets**, not public registry packages unless stated above. A target is listed as validated only after a real hosted runner completed its build, language-level smoke/test path and package-content checks.

The current Node package manifest declares additional optional packages such as macOS x64, Linux arm64, musl variants and Windows arm64. Those targets remain outside the proven candidate matrix until they receive equivalent real-runner or cross-build package validation. The same rule applies to the declared `.NET` `osx-x64` RID.

## Python

Python remains the most complete binary-distribution path in v0.6.0. Four `cp38-abi3` wheels are built for Linux x86_64, Windows x86_64, macOS x86_64, and macOS arm64.

Its indicator surface now matches the C binding exactly (78/78). The last seven
were the classic price-action constructions — `darvas_box`, `renko`, `kagi`,
`point_and_figure`, `three_line_break`, `williams_alligator`, `heikin_ashi` —
which had no stored body because they are the only indicators that return a
discrete state column next to their price line. That column crosses the boundary
as `int32` (helpers `py_array_f64_i32`, `py_arrays2_f64_i32`,
`py_array_f64_i32_i32`, `py_arrays4_f64`), never widened into `f64`, and the
functions are registered in the `#[pymodule]` block — omitting that registration
compiles cleanly but yields dead code, which the CI test job's `-D warnings`
turns into a hard failure.

Use [installation.md](installation.md) and [python.md](python.md) for exact wheel selection, NumPy input requirements, `CompiledFormula`, and troubleshooting.

### Authoring a generated body: the overlay trap

`ffi.bodies.<lang>` in `docs/ffi_registry.json` is the source the generator
emits from, but `sync_bindings.load_registry()` also honours a transient
`target/python_registry_ssot.json` overlay produced by
`scripts/prepare_python_registry_ssot.py`. If that overlay is older than the
checked-in registry it shadows it, so a freshly authored body is silently
dropped and the only symptom is "function is never used" warnings in the binding
crate. `load_registry()` therefore ignores an overlay that is not newer than
`docs/ffi_registry.json` / `docs/indicator_registry.json`, names the stale file
on stderr, and falls back to the checked-in SSOT. Re-run
`scripts/prepare_python_registry_ssot.py` to refresh it deliberately.

## Rust

The crates.io package is published as `qx-finkit 0.6.0`:

```toml
[dependencies]
finkit = { package = "qx-finkit", version = "0.6.0" }
```

Or use a local checkout:

```toml
[dependencies]
finkit = { path = "../finkit/core" }
```

Validation:

```bash
cargo build -p qx-finkit --release --locked
cargo test -p qx-finkit --locked
cargo package -p qx-finkit --locked --no-verify
```

## Node.js

The Node binding is under `ffi/node-binding` and uses NAPI-RS.

Its indicator surface now matches the C binding exactly (78/78). The last two
were `midpoint` and `midprice`, whose bodies were absent from the registry.
Note that `index.d.ts` is a NAPI-RS *build artifact*: adding a `#[napi]` body and
regenerating `src/generated.rs` does **not** update it, and the parity audit
scrapes `index.d.ts`, so the binding keeps reading 76/78 until `napi build`
actually runs. Regenerate with `npm run build` and re-run the audit.

```bash
cd ffi/node-binding
npm ci
npm run build
npm test
npm pack
```

The next-release gates have now proven these native package candidates on real GitHub-hosted runners:

- `linux-x64-gnu`;
- `win32-x64-msvc`;
- `darwin-arm64`.

Each validated path builds the native module, runs the Node smoke tests, stages the native payload into the matching npm platform package, runs `npm pack`, and uploads the resulting package candidate.

The root npm package still declares additional optional platform packages. Do not publish or advertise the root package as universally installable until every platform in the advertised support matrix is built and package-tested.

## Java/JNI

The Java binding is under `ffi/java-binding`. The validated Linux packaging path performs:

1. Rust JNI native build;
2. native library staging into `natives/linux-x86_64/`;
3. Maven package/Javadoc build;
4. JAR resource inspection;
5. a real JVM loader + SMA smoke test.

Its indicator surface now matches the C binding exactly (78/78). The last seven
were `vortex`, `inertia`, `vzo`, `volumeMomentum`, `volumeRoc`,
`chandeForecast` and `twiggsMf` — the volume/oscillator family reachable from
every other binding but with no JNI entry point here. `vortex` is the only new
void export: it fills a nested `Indicators.VortexResult` and is guarded by
`ffi_catch_void`, and it has been added to the `java_void_names` contract list in
`scripts/check_warning_contracts.py` so a future regeneration cannot silently
reintroduce the unwind-across-JNI hole.

Unlike Python and Node, the Java binding stores no bodies, so `sync_bindings.py
--generate --lang java` would emit an empty file — `ffi/java-binding/src/generated.rs`
is maintained by hand.

Example:

```bash
cargo build -p finkit-java --release --locked
mkdir -p ffi/java-binding/natives/linux-x86_64
cp target/release/libfinkit_java.so ffi/java-binding/natives/linux-x86_64/
mvn -B -f ffi/java-binding/pom.xml -DskipTests package
```

Maven Central publication remains a separate milestone.

## C and C++

The C/C++ SDK is under `ffi/c-binding` and links to the Rust C FFI library.

```bash
cargo build -p finkit-ffi --release --locked
cmake -S ffi/c-binding -B build/cpp \
  -DFINKIT_AUTO_BUILD_RS=OFF \
  -DFINKIT_BUILD_TESTS=ON \
  -DFINKIT_BUILD_EXAMPLES=ON \
  -DCMAKE_BUILD_TYPE=Release
cmake --build build/cpp --config Release --parallel 2
ctest --test-dir build/cpp -C Release --output-on-failure
cmake --install build/cpp --config Release --prefix dist/cpp
```

Installed consumers should prefer:

```cmake
find_package(finkit CONFIG REQUIRED)
```

For ownership and lifetime rules, read [ffi/memory-contract.md](ffi/memory-contract.md) and [ffi/error-codes.md](ffi/error-codes.md).

### ABI surface and its gate

`ffi/c-binding/include/*.h` and the Rust `#[no_mangle] extern "C"` functions are
two halves of one ABI. The Rust side is spread over three files that all export
symbols, and all three are part of the contract:

| Source | Symbols | What they are |
| --- | --- | --- |
| `ffi/c-binding/src/generated.rs` | 78 | one `ta_*` per indicator in `docs/ffi_registry.json` |
| `ffi/c-binding/src/lib.rs` | 18 | fixed-template entry points (`ta_version`, `ta_last_error`, `ta_factor_execute_json`, `finkit_free_string`, ...) |
| `ffi/c-binding/src/research.rs` | 3 | research surface (`finkit_factor_study_json`, `finkit_quant_evaluation_json`, `finkit_factor_study_free_string`) |

That is **99 shipped exports**, matched one-for-one by 99 declarations across
`ffi/c-binding/include/finkit.h` (96) and `finkit_research.h` (3).

`python scripts/gen_c_header.py --check ffi/c-binding/include/finkit.h` asserts
that match in both directions and is wired into CI (`.github/workflows/ci.yml`,
job `binding-ssot`). It scans *all* of `ffi/c-binding/src/*.rs`: an earlier
version only looked at `generated.rs`, which left 21 real exports unverified.
`#[cfg(test)]`-gated exports (for example `ta_ffi_panic_test`) are correctly
ignored, because they are absent from a release build.

`generated.rs` no longer has an in-tree generator — `scripts/gen_binding.py` used
to emit it from an `ffi` block in `docs/indicator_registry.json`, but that
metadata now lives in `docs/ffi_registry.json` and the emitter refuses to run
rather than write an empty binding. `make verify-ffi` is what keeps the frozen
artifact honest.

The shipped SDK bundle is assembled by `scripts/build_native_archive.py`
(`make build-native-archive`); see [installation.md](installation.md) section
14a for its member list and the reproducibility caveat.

## Go/CGO

The canonical nested Go module is:

```text
github.com/coeasy/finkit/ffi/go-binding/go
```

and the package import path is:

```text
github.com/coeasy/finkit/ffi/go-binding/go/ta
```

Source validation:

```bash
cargo build -p finkit-go --release --locked
cd ffi/go-binding/go
LD_LIBRARY_PATH="../../../target/release:${LD_LIBRARY_PATH:-}" go test ./...
```

The release gate also builds an **external temporary module** using a local `replace` directive and runs the repository example. The packaged candidate is then unpacked into another clean temporary consumer and executed again against the staged native library. This catches module-path and delivery mistakes that same-module tests can miss.

The Go binding includes indicator, streaming, formula, and template APIs. In particular, its formula debug wrapper is `FormulaEvalDebugJSON`; debugger method names are not assumed to be identical in other languages.

Its indicator surface now matches the C binding exactly (78/78). The entry points
that closed the gap live in `ffi/go-binding/src/parity.rs` and
`ffi/go-binding/go/ta/parity.go`: APO, BOP, CMO, MFI, TRIX, VORTEX, VZO, volume
momentum/ROC, Chande Forecast, Twiggs Money Flow, Inertia, Percent Rank, the four
price transforms, SAR, MAMA, and the 15 candlestick detectors.

Candlestick detectors return `[]int32` carrying TA-Lib's `+100 / 0 / -100`
convention. They are the only entry points backed by a second result carrier
(`TaIntResult`), because widening integers into `TaResult`'s `*mut f64` would
work numerically but would misdescribe the type.

A public `go get` path must not be advertised until the nested-module tag convention and native-library delivery strategy are published and install-tested.

See [../ffi/go-binding/README.md](../ffi/go-binding/README.md).

## .NET

The .NET binding uses P/Invoke and targets .NET 6 and .NET 8.

The project defines native package paths for:

- `win-x64`;
- `linux-x64`;
- `osx-x64`;
- `osx-arm64`.

The next-release validation currently proves three of those RIDs:

| RID | Validation |
| --- | --- |
| `linux-x64` | native Rust build, .NET 8 tests, NuGet pack, `runtimes/linux-x64/native/libfinkit_dotnet.so` inspection |
| `win-x64` | native Rust build, 40 .NET 8 tests, NuGet pack, `runtimes/win-x64/native/finkit_dotnet.dll` inspection |
| `osx-arm64` | native Rust build on a real arm64 macOS runner, 40 .NET 8 tests, NuGet pack, `runtimes/osx-arm64/native/libfinkit_dotnet.dylib` inspection |

`osx-x64` is still a declared package RID, not a proven candidate target. It must receive its own build/package verification before being listed as validated.

Its indicator surface now matches the C binding exactly (78/78). The additions
live in `ffi/dotnet-binding/src/parity.rs` and
`ffi/dotnet-binding/src/Finkit/ParityIndicators.cs` — APO, BOP, CMO, MFI, TRIX,
VORTEX, VZO, volume momentum/ROC, Chande Forecast, Twiggs Money Flow, Inertia,
Percent Rank, the four price transforms, SAR, and the 15 candlestick detectors.

They follow `Indicators` exactly: `0` = success, negative = failure, and the
candlestick detectors write integers into a caller `int[]`.

Do not document `dotnet add package Finkit` as a public feed install until an actual NuGet publication and clean consumer install test exist.

See [../ffi/dotnet-binding/README.md](../ffi/dotnet-binding/README.md).

## Android

Android consists of the Rust `finkit-android` JNI crate plus a standard Gradle Android Library project under `ffi/android-binding/android`.

The validated release gate builds these ABIs with `cargo-ndk`:

- `arm64-v8a`;
- `armeabi-v7a`;
- `x86_64`;
- `x86`.

It stages `libfinkit_android.so` below `src/main/jniLibs/<abi>/`, runs `gradle assembleRelease`, then inspects the AAR for all four native payloads.

The Java API is `com.finkit.indicators.Finkit` and loads the native library automatically. There is no separate `init()` method.

See [../ffi/android-binding/README.md](../ffi/android-binding/README.md).

## iOS / Swift

The iOS crate is packaged as `Finkit.xcframework` from:

- `aarch64-apple-ios` for physical arm64 devices;
- `aarch64-apple-ios-sim` for Apple Silicon simulators;
- `x86_64-apple-ios` for Intel simulators.

The two simulator static libraries are combined into one universal simulator slice before `xcodebuild -create-xcframework` runs.

New Swift code uses `Finkit` and `FinkitError`. The historical `AlphaTA`/`AlphaTAError` names are retained only as deprecated aliases, while the underlying `alpha_ta_*` C ABI symbol prefix remains temporarily for compatibility.

An XCFramework CI artifact is not yet a Swift Package Manager/CocoaPods publication. See [../ffi/ios-binding/README.md](../ffi/ios-binding/README.md).

## WebAssembly

The `finkit-wasm` crate is validated against the actual WebAssembly target rather than host-only compilation:

```bash
rustup target add wasm32-unknown-unknown
cargo build -p finkit-wasm --target wasm32-unknown-unknown --release --locked
```

The result is a raw `finkit_wasm.wasm` candidate artifact. JavaScript/TypeScript glue and an npm/browser package are separate packaging steps and should use a wasm-bindgen toolchain compatible with the locked crate dependency.

See [../wasm/README.md](../wasm/README.md).

## Publication policy

The following claims must only appear after real publication **and** a clean consumer smoke test:

- `pip install qx-finkit==0.6.0` from PyPI;
- `cargo add qx-finkit` from crates.io;
- `npm install finkit` from npm;
- Maven Central coordinates;
- NuGet package IDs;
- a plain public `go get` path;
- Swift Package Manager/CocoaPods dependency coordinates;
- Android Maven repository coordinates.

GitHub Actions artifacts, GitHub Release assets, source builds, and public registries are distinct milestones.

## Validation entry points

Repository-wide version/docs contracts:

```bash
python scripts/check_versions.py
python scripts/gen_ssot_docs.py --check
python scripts/check_docs_links.py
```

Binding SSOT contracts (all wired into `ci.yml`, job `binding-ssot`):

```bash
python scripts/sync_bindings.py --check --all
python scripts/optimize_python_bindings.py --check ffi/python-binding/src/*.rs
python scripts/check_python_stub.py                     # static half
python scripts/check_streaming_registry_contract.py
python scripts/gen_c_header.py --check ffi/c-binding/include/finkit.h
```

The strong half of the stub check needs a built wheel, so it runs from
`python-wheels.yml` after the wheel is installed:

```bash
python scripts/check_python_stub.py \
  --require-extension --expect-prefix "$pythonLocation"
```

`--require-extension` makes "finkit not importable" a failure instead of a skip,
and `--expect-prefix` pins the build under test so a stale or shadowing install
cannot make the check pass vacuously. The check is opt-in for exactly that
reason: importing whatever `finkit` happens to be on `sys.path` would fail
against a stale site-packages copy, or silently validate the wrong build.

Multi-language packaging is defined by `.github/workflows/multilang-release.yml` and `.github/workflows/multilang-cross-platform.yml`. See [development.md](development.md) and [troubleshooting.md](troubleshooting.md) for diagnosis details.
