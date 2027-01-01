# Building Broodan Viewer 1.7

## Required tools

- Rust with the `x86_64-pc-windows-gnu` target. Tested compiler: Rust **1.101.0**.
- MinGW-w64 x86-64 C compiler, archiver and resource compiler. The following commands must be on PATH:
  `x86_64-w64-mingw32-gcc`, `x86_64-w64-mingw32-ar`, `x86_64-w64-mingw32-windres`.
- Bash and Python 3.11+ for the helper scripts.
- A native C compiler (`cc` and `ar`) for running Linux-hosted tests.

The checked-in `rust-toolchain.toml` pins the tested Rust version and target. The checked-in Cargo lockfiles pin all dependencies. The C parsers are included. Cargo fetches the exact locked Rust crate versions and validates checksums on the first build; access to crates.io is needed initially, or use the separate offline source archive. Do not run `cargo update` just to build this release.

## Linux host: Windows x64 cross-build (tested)

On Debian or Ubuntu, install the necessary cross-compiler and Python. Package names can differ by distribution:

```bash
sudo apt-get install gcc-mingw-w64-x86-64-posix binutils-mingw-w64-x86-64 build-essential python3
rustup toolchain install 1.101.0 --profile minimal --target x86_64-pc-windows-gnu
```

If your distribution supplies only a suffixed compiler executable, select its normal MinGW-w64 alternative or place a correctly named wrapper on PATH. Never substitute a Linux compiler for the Windows target. Open a shell at the extracted repository root:

```bash
./scripts/test.sh
./scripts/build-windows.sh
```

Result: `dist/BroodanViewer.exe` and `dist/BroodanViewer-v1.7-portable-x64.zip`. The latter contains the EXE, user guide, original project rights notice and applicable third-party notices.

## Windows host (MinGW-w64 GNU toolchain)

1. Install Rust via the official [rustup installer](https://rustup.rs/).
2. Install [MSYS2](https://www.msys2.org/) and use its **MINGW64** terminal (the GNU Windows target, not the MSVC-only environment).
3. Update MSYS2 as directed by its setup instructions, then install the MINGW64 GCC/binutils toolchain, Bash and Python. In a MINGW64 terminal:

```bash
pacman -S --needed mingw-w64-x86_64-gcc mingw-w64-x86_64-binutils python
rustup toolchain install 1.101.0 --profile minimal --target x86_64-pc-windows-gnu
```

Ensure the Rust tools and the three MinGW-w64 executables named above are on PATH. Change to the repository root and execute:

```bash
./scripts/build-windows.sh
```

The generated EXE is native Windows; the compiler, MSYS2, Python and Rust are **build requirements only**. This native-host workflow is documented from the verified GNU-target build configuration; the exact GUI executable was cross-built and was not run in a native Windows build environment during packaging.

## Manual Cargo commands

```bash
cargo build --locked --release --target x86_64-pc-windows-gnu
python3 scripts/package.py
```

The first command creates `target/x86_64-pc-windows-gnu/release/brudan-viewer.exe` (the historical internal Cargo package name). The packager copies it to the public Broodan Viewer filename. The helper build script is preferred for public binaries because it remaps local project paths embedded by the compiler.

## Tests

```bash
./scripts/test.sh
```

The tests cover synthetic importer fixtures, export round-trips and error handling, navigation, minigame physics, smoothly joined contour tessellation and edge stroke widths. The regular Linux executable is not a GUI port: it exists only for compilation/tests of platform-independent code. The application GUI targets Windows.

## Release and reproducibility

The original source, bundled C sources, Rust compiler/dependency versions and build configuration are locked. Exact binary hashes may differ with compiler/linker versions and build-path remapping. See [docs/RELEASE_SHA256.txt](docs/RELEASE_SHA256.txt) for the original V1.7 release hashes. The checked-in resource notices are retained as part of the executable and package. If upgrading toolchain or dependencies, re-audit and update the corresponding notices.
