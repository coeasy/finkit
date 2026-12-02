# Installation Guide

This guide covers the v0.7.0 registry packages and GitHub Release assets.

## 1. Choose an installation path

| Target | Recommended path today | v0.7.0 release status | Notes |
| --- | --- | --- | --- |
| Python | Install from PyPI or a GitHub Release wheel | Four verified ABI3 wheels; PyPI package published | CPython 3.8–3.14 |
| Rust library | Install from crates.io or unpack the `.crate` asset | Crate published and packaged | Import path remains `finkit::...` |
| CLI | Download a v0.7.0 binary/installer or build from source | Linux CLI and native installers | See CLI section below |
| Node.js | Build from `ffi/node-binding` | Release artifact available | No npm registry claim |
| Java/JNI | Use the GitHub JAR asset or build from source | Release artifact available | No Maven Central claim |
| C/C++ | Use the GitHub SDK asset or build from source | Release artifact available | No registry claim |
| Go/CGO | Use the GitHub archive or build from source | Release artifact available | No public `go get` claim |
| .NET | Use the GitHub package asset or build from source | Release artifact available | No NuGet claim |
| Android | Use the GitHub AAR asset or build from source | Release artifact available | No Android Maven claim |
| iOS | Use the GitHub XCFramework asset or build from source | Release artifact available | No Swift package claim |
| WASM | Use the GitHub WASM asset or build from source | Release artifact available | No npm registry claim |

The current Rust and Python registry package name is `qx-finkit`:

```bash
python -m pip install qx-finkit==0.7.0
```

```toml
[dependencies]
finkit = { package = "qx-finkit", version = "0.7.0" }
```

This Cargo dependency alias keeps existing Rust source imports as `finkit::...`.

The `v0.7.0` GitHub Release is:

`https://github.com/coeasy/finkit/releases/tag/v0.7.0`

Its assets include the Python ABI3 wheels, `qx-finkit-0.7.0.crate`, CLI binaries, multi-language packages, native installers, and their checksum files.

The v0.7.0 packages exclude the WorldQuant 101 formula set because redistribution rights are not confirmed. GTJA Alpha191 remains an experimental catalog with its rights status described in the bundled notice. Notices record status; they do not grant authorization or endorsement.

## 2. Common source-build prerequisites

For source builds, install:

- Git;
- Rust stable compatible with the workspace MSRV (currently Rust 1.85+);
- a native compiler/linker for the host platform;
- the language-specific toolchain for the binding you are building.

Clone the repository:

```bash
git clone https://github.com/coeasy/finkit.git
cd finkit
```

To reproduce the v0.7.0 source contract:

```bash
git checkout v0.7.0
```

For next-release multi-language work, use the current development branch/main once the changes are merged.

Verify the Rust workspace before building a binding:

```bash
cargo check --workspace --locked
cargo test -p qx-finkit --locked
```

## 3. Python

### Supported v0.7.0 wheel matrix

The `v0.7.0` Release uses CPython stable ABI (`cp38-abi3`). One wheel per platform is reused by supported GIL-enabled CPython versions.

| Platform | Release wheel family | CI compatibility |
| --- | --- | --- |
| Linux x86_64 | `qx_finkit-0.7.0-cp38-abi3-manylinux_2_17_x86_64...whl` | CPython 3.8-3.14 |
| Windows x86_64 | `qx_finkit-0.7.0-cp38-abi3-win_amd64.whl` | build/install smoke verified |
| macOS x86_64 | `qx_finkit-0.7.0-cp38-abi3-macosx_*_x86_64.whl` | build/install smoke verified |
| macOS arm64 | `qx_finkit-0.7.0-cp38-abi3-macosx_*_arm64.whl` | build/install smoke verified |

Not part of the v0.7.0 wheel matrix: Linux arm64, musllinux, 32-bit Windows, PyPy, and free-threaded CPython.

### Install a Release wheel

```bash
python -m pip install --upgrade pip
python -m pip install qx-finkit==0.7.0
```

Verify:

```bash
python - <<'PY'
import numpy as np
import finkit as ta

close = np.arange(1.0, 101.0, dtype=np.float64)
rsi = ta.rsi(close, timeperiod=14)
assert len(rsi) == len(close)
assert np.isfinite(rsi[-1])
print("Finkit Python OK", rsi[-1])
PY
```

### Build Python from source

Linux/macOS:

```bash
python3 -m venv .venv
source .venv/bin/activate
python -m pip install --upgrade pip
python -m pip install "maturin>=1.5,<2.0" "numpy>=1.24" pytest
cd ffi/python-binding
maturin develop --release
cd ../..
python -m pytest ffi/python-binding/tests -q
```

Windows PowerShell:

```powershell
py -3.11 -m venv .venv
.\.venv\Scripts\Activate.ps1
python -m pip install --upgrade pip
python -m pip install "maturin>=1.5,<2.0" "numpy>=1.24" pytest
Set-Location ffi/python-binding
maturin develop --release
Set-Location ../..
python -m pytest ffi/python-binding/tests -q
```

See [python.md](python.md) for `CompiledFormula`, NumPy contracts, pandas integration, and troubleshooting.

## 4. Rust library

The Cargo package is named `qx-finkit`; examples alias it as `finkit` to preserve the Rust import path. Version 0.7.0 is available from crates.io and as a `.crate` GitHub Release asset.

Git tag dependency:

```toml
[dependencies]
finkit = { package = "qx-finkit", version = "0.7.0" }
```

Local path dependency:

```toml
[dependencies]
finkit = { package = "qx-finkit", path = "../finkit/core" }
```

Build/package:

```bash
cargo build -p qx-finkit --release --locked
cargo test -p qx-finkit --locked
cargo package -p qx-finkit --locked --no-verify
```

### Supported Cargo feature combinations

The feature list is a **contract about which subsets build**, not a menu of
interchangeable knobs. Only the combinations below are supported; every other
subset is a known gap, not a supported tree-shaking path.

| Combination | Flags | Status |
| --- | --- | --- |
| default | *(none)* | supported — the only combination a normal consumer needs |
| bare | `--no-default-features` | supported |
| no-std | `--no-default-features --features no_std` | supported |
| tracing-only | `--no-default-features --features tracing` | supported |

Everything else — `std` alone, a single `indicators-*` category, `formula`
alone, `serde`/`rayon`/`metrics` alone — does **not** currently compile. The
indicator category flags are a scaffold: turning a category *off* is not a
working build, because `indicators/mod.rs`'s `impl_slice_output!` adapters and
`operation.rs` / `composite.rs` / `factors/builtin.rs` depend on more than the
category graph declares. Build with the default feature set unless you are
working on that scaffold directly.

`scripts/check_feature_matrix.py` pins this contract in both directions: a
supported combination that stops building is a failure, and a known-broken one
that starts building is a stale entry and also fails (so the list cannot rot).
Run it before claiming a feature subset works:

```bash
python scripts/check_feature_matrix.py          # all combinations
python scripts/check_feature_matrix.py --list   # labels only
```

## 5. CLI

Download the v0.7.0 Linux x86_64 binary:

```bash
curl -L -o finkit-cli \
  https://github.com/coeasy/finkit/releases/download/v0.7.0/finkit-cli-linux-x86_64
chmod +x finkit-cli
./finkit-cli --help
```

Verify it with `SHA256SUMS` from the same Release.

Build from source:

```bash
cargo build -p finkit-cli --release --locked
./target/release/finkit-cli --help
```

## 6. Node.js

The Node binding uses NAPI-RS.

Requirements: Node.js 16+, npm, Rust, and native build tools.

```bash
cd ffi/node-binding
npm ci
npm run build
npm test
npm pack
```

The root JavaScript loader expects a platform-specific native `.node` package. For release work, the platform package must contain `finkit.node` before the root package is treated as distributable.

Do not assume an npm registry release exists until it is published and clean-install tested.

## 7. Java/JNI

Linux source/package example:

```bash
cargo build -p finkit-java --release --locked
mkdir -p ffi/java-binding/natives/linux-x86_64
cp target/release/libfinkit_java.so ffi/java-binding/natives/linux-x86_64/
mvn -B -f ffi/java-binding/pom.xml -DskipTests package
```

The Java loader supports an explicit `finkit.native.path`, packaged `/natives/<os>-<arch>/...` resources, and `System.loadLibrary("finkit_java")` fallback.

Do not assume `com.finkit:finkit:0.7.0` is downloadable from Maven Central until publication is independently verified.

## 8. C/C++ SDK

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

Installed consumers should prefer the exported CMake package and `find_package(finkit CONFIG REQUIRED)` instead of hard-coding a shared-library path.

## 9. Go/CGO

The corrected nested module path for the next-release source is:

```text
github.com/coeasy/finkit/ffi/go-binding/go
```

Package import:

```go
import "github.com/coeasy/finkit/ffi/go-binding/go/ta"
```

Build/test from a checkout:

```bash
cargo build -p finkit-go --release --locked
cd ffi/go-binding/go
LD_LIBRARY_PATH="../../../target/release:${LD_LIBRARY_PATH:-}" go test ./...
```

On macOS use `DYLD_LIBRARY_PATH`; on Windows make the DLL visible through `PATH` or the executable directory.

The next-release CI additionally creates a temporary external Go module and runs the repository example so module identity is validated outside the nested module itself.

Do **not** advertise a plain public `go get` flow until a matching nested-module tag and native-library distribution strategy are actually published and smoke-tested.

See [../ffi/go-binding/README.md](../ffi/go-binding/README.md).

## 10. .NET

Build the native library:

```bash
cargo build -p finkit-dotnet --release --locked
```

Linux managed/native tests:

```bash
LD_LIBRARY_PATH="$PWD/target/release:${LD_LIBRARY_PATH:-}" \
  dotnet test ffi/dotnet-binding/src/Finkit.Tests/Finkit.Tests.csproj \
  -c Release --framework net8.0
```

For a Linux NuGet candidate, stage the native library into its RID source directory and pack:

```bash
mkdir -p ffi/dotnet-binding/native/linux-x64/native
cp target/release/libfinkit_dotnet.so \
  ffi/dotnet-binding/native/linux-x64/native/
dotnet pack ffi/dotnet-binding/src/Finkit/Finkit.csproj \
  -c Release -o dist/dotnet
```

The package project also defines Windows x64, macOS x64, and macOS arm64 native RID paths, but those platforms are only release-supported after native-runner build/package tests pass.

Do not advertise a public NuGet install command until the package exists in a feed and an external project can restore/run it.

See [../ffi/dotnet-binding/README.md](../ffi/dotnet-binding/README.md).

## 11. Android

Android uses the Rust `finkit-android` JNI crate plus a standard Gradle Android Library project.

Install target/tooling support:

```bash
cargo install cargo-ndk --locked
rustup target add \
  aarch64-linux-android \
  armv7-linux-androideabi \
  x86_64-linux-android \
  i686-linux-android
```

Build native ABI libraries:

```bash
cargo ndk \
  --platform 24 \
  -t arm64-v8a \
  -t armeabi-v7a \
  -t x86_64 \
  -t x86 \
  -o ffi/android-binding/android/src/main/jniLibs \
  build --release --locked -p finkit-android
```

Assemble the AAR:

```bash
cd ffi/android-binding/android
gradle assembleRelease
```

The next-release gate inspects the AAR to ensure all four advertised ABIs contain `libfinkit_android.so`.

See [../ffi/android-binding/README.md](../ffi/android-binding/README.md).

## 12. iOS / Swift

Install Rust targets on macOS:

```bash
rustup target add \
  aarch64-apple-ios \
  aarch64-apple-ios-sim \
  x86_64-apple-ios
```

Build:

```bash
bash ffi/ios-binding/build-xcframework.sh
```

Output:

```text
dist/ios/Finkit.xcframework
```

The build uses one physical arm64 slice and one universal simulator slice made from Apple Silicon + Intel simulator libraries. New Swift source uses `Finkit`; legacy `AlphaTA` is only a deprecated compatibility alias.

See [../ffi/ios-binding/README.md](../ffi/ios-binding/README.md).

## 13. WebAssembly

```bash
rustup target add wasm32-unknown-unknown
cargo build -p finkit-wasm \
  --target wasm32-unknown-unknown \
  --release --locked
```

Raw output:

```text
target/wasm32-unknown-unknown/release/finkit_wasm.wasm
```

This verifies the real WASM target. JavaScript/TypeScript glue and an npm/browser package remain separate packaging work and must be tested for the chosen `web`, `bundler`, or Node runtime.

See [../wasm/README.md](../wasm/README.md).

## 14. Verify versions and generated contracts

The documentation gates (also run by `.github/workflows/docs-check.yml`):

```bash
python scripts/check_versions.py
python scripts/gen_ssot_docs.py --check
python scripts/gen_dialect_coverage.py --check
python scripts/check_docs_links.py
python scripts/check_streaming_registry_contract.py
python scripts/check_changelog.py CHANGELOG.md
```

The code gates (`.github/workflows/ci.yml`):

```bash
python scripts/check_warning_contracts.py
python scripts/check_orphan_modules.py
python scripts/check_research_ssot.py
python scripts/sync_bindings.py --check --all
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked
```

**Test every crate the gate tests, not just `finkit`.** `cargo test -p qx-finkit`
does not build `finkit-ffi-common` or `finkit-ffi`, so a regression in either
passes silently; CI runs them as separate jobs:

```bash
cargo test -p qx-finkit -p finkit-factor-analysis -p finkit-cli \
  -p finkit-visualization -p finkit-ffi-common -p finkit-ffi \
  --locked --no-fail-fast -j 2
cargo test -p qx-finkit --doc --locked
```

Use `--no-fail-fast`: without it a failing target aborts the run, and you will
count the failures of the *first* red target and mistake them for the total.

The full next-release target/package matrix is defined in `.github/workflows/multilang-release.yml`.

## 14a. Build an installable package

The artifact the release process actually ships is the Python ABI3 wheel
(`.github/workflows/python-wheels.yml` builds four of them and attaches them to
the GitHub Release). Build one locally with `maturin`:

```bash
maturin build --manifest-path ffi/python-binding/Cargo.toml \
  --release --out dist/python/windows-x64 --features abi3 --strip
```

Verify it by installing it *outside the source tree* and importing it there — a
successful compile does not prove the wheel loads:

```bash
python -m venv /tmp/wheeltest
/tmp/wheeltest/bin/pip install dist/python/windows-x64/qx_finkit-*-abi3-*.whl
/tmp/wheeltest/bin/python -c "import finkit, importlib.metadata as m; print(m.version('qx-finkit'))"
```

(`finkit` deliberately exposes no `__version__` attribute — read the installed
distribution version through `importlib.metadata` as above.)

> On Windows the `venv` path must be a native path (`D:/tmp/wheeltest`), not an
> MSYS `/tmp/...` path: `python.exe` does not resolve MSYS mounts and
> `python -m venv /tmp/x` fails silently — no error, no directory. If the target
> interpreter has no network access, create the venv with
> `--system-site-packages` and install the wheel with `--no-deps` so NumPy is
> taken from the host.

The OS-level installer targets (`scripts/build-installer.sh`,
`scripts/build-installer-msi.cmd`) **are buildable from a clean checkout**.
They stage the native SDK archive (see below) plus the committed WiX product
definition at `packaging/wix/Product.wxs`, then hand it to the platform packager:

- `native` → a self-contained `.zip`/`.tar.gz` of the SDK (no external tool
  required, always buildable on the host OS).
- `msi` → `candle.exe` + `light.exe` from the WiX Toolset v3 (Windows only;
  skipped with a clear message when WiX is absent, or fails under `--strict`).
- `deb` / `rpm` / `pkg` / `dmg` → the platform's native toolchain when present
  on the host, otherwise skipped.

`scripts/build-installer.sh --target native --target msi` builds everything the
current host can produce. On a GitHub release, `.github/workflows/release-installers.yml`
runs the Windows job (native + MSI via WiX) and the Ubuntu job (native + deb +
rpm), uploading every installer that the host was able to build to the release
assets. Run `scripts/check_installer_contract.py` to assert that the MSI
payload and the native archive agree on their member list.

### Native C/C++ archive

`dist/native/windows-x64/finkit-<version>-native-windows-x64.zip` is the C/C++
SDK bundle. Build it with:

```bash
cargo build -p finkit-ffi --release --locked
python scripts/build_native_archive.py            # write the archive + report digests
python scripts/build_native_archive.py --verify   # fail if a rebuild would differ
```

It packs the release build's linker output plus the committed headers and
licence — **8 members** in total:

| Member | Source |
| --- | --- |
| `bin/finkit_ffi.dll` | `target/release/finkit_ffi.dll` |
| `lib/finkit_ffi.dll.lib` | `target/release/finkit_ffi.dll.lib` |
| `lib/finkit_ffi.lib` | `target/release/finkit_ffi.lib` |
| `include/finkit.h` | `ffi/c-binding/include/finkit.h` |
| `include/finkit.hpp` | `ffi/c-binding/include/finkit.hpp` |
| `include/finkit_research.h` | `ffi/c-binding/include/finkit_research.h` |
| `include/finkit_research.hpp` | `ffi/c-binding/include/finkit_research.hpp` |
| `share/finkit/LICENSE` | `LICENSE` |

`scripts/build_native_archive.py` is the single definition of this list; if the
two disagree, the script wins. The table above is the `windows-x64` layout; the
same script also builds `linux-x64`, `linux-aarch64`, `macos-x64` and
`macos-arm64` bundles (`.tar.gz` with the platform's shared library and static
archive instead of the `.dll`/`.lib` trio), sharing the same header/licence
members.

Every member is stored with a fixed 1980-01-01 timestamp, so two runs over
identical inputs produce a byte-identical archive. The *linker* output is not
reproducible, though, so a rebuilt archive legitimately has a different digest
even when no source changed — refresh the `size_bytes`/`sha256` records in
`dist/manifest.json` and `dist/python/windows-x64/manifest.json` when you
repack. Neither manifest is checked in (`/dist/` is gitignored), so they are a
local release record only.

The target directory is chosen deterministically, in this order:
`--target-dir`, then `$CARGO_TARGET_DIR`, then `target/release`, then
`.cargo-target/release`. It reads the same environment variable cargo does, so
the archive is always packed from the tree the build actually wrote to. Both
trees can coexist and their `finkit_ffi.dll` will differ (linker output is not
reproducible), so when the tree that was *not* chosen also holds a differing
library the script says so on stderr instead of letting you assume you got the
build you meant.

To confirm the bundle is coherent, check that the DLL actually exports the ABI
the headers promise: `python scripts/gen_c_header.py --check
ffi/c-binding/include/finkit.h` proves it at source level (99 exports across
`generated.rs`, `lib.rs` and `research.rs`), and `dumpbin /exports
bin/finkit_ffi.dll` (or any PE export reader) proves it at binary level.

## 15. Troubleshooting

### Python wheel is rejected as unsupported

Check interpreter, OS, and architecture:

```bash
python -VV
python -c "import platform; print(platform.system(), platform.machine())"
```

### Native binding cannot load

Confirm that the native library matches the language process OS/architecture and that the runtime loader can find it. A successful compile does not guarantee runtime native-library discovery.

### Source build fails before compilation

```bash
rustc --version
cargo --version
```

On Windows use an MSVC-compatible Rust toolchain and Visual Studio C++ Build Tools. On macOS install a complete Xcode/Xcode Command Line Tools setup. On Linux install compiler/linker build essentials plus any binding-specific SDK.

### Registry command cannot find Finkit

Registry publication is not the same as a GitHub Actions artifact or GitHub Release asset. Use the verified Release/source instructions above until the exact package/version is visible and clean-install tested in the target registry.

For deeper diagnosis, see [troubleshooting.md](troubleshooting.md).
