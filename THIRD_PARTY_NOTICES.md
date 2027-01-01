# Third-party notices

Broodan Viewer original code and documentation are all rights reserved as stated in the root LICENSE file. **That notice does not replace the licenses of any bundled third-party component.** Redistribute those components with their applicable license and copyright notices.

## C model/image parsers

| Component | Upstream license choice | Full notice in this repository |
|---|---|---|
| ufbx | MIT or public-domain alternative (MIT terms retained) | [LICENSE-ufbx](importer/vendor/LICENSE-ufbx) |
| cgltf | MIT | [LICENSE-cgltf](importer/vendor/LICENSE-cgltf) |
| stb_image | MIT or public-domain alternative (MIT terms retained) | [LICENSE-stb_image](importer/vendor/LICENSE-stb_image) |

The exact upstream C sources/headers and license files are included in `importer/vendor/`.

## Rust crates

The 25 external Cargo.lock packages are downloaded from their locked registry versions, not copied into this lean repository. Full texts for every registry package's license/notice files (including optional packages) are consolidated in [REGISTRY-LICENSES.txt](third_party_licenses/REGISTRY-LICENSES.txt). Cargo validates each source against Cargo.lock checksums; the separate offline source package includes complete vendor directories.

| Package/version | Declared license |
|---|---|
| adler2-2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| adler32furious-0.1.3 | MIT OR Apache-2.0 |
| base64-0.22.1 | MIT OR Apache-2.0 |
| bitflags-1.3.2 | MIT/Apache-2.0 |
| cfg-if-1.0.5 | MIT OR Apache-2.0 |
| crc32fast-1.5.6 | MIT OR Apache-2.0 |
| fdeflate-0.3.7 | MIT OR Apache-2.0 |
| flate2-1.2.0 | MIT OR Apache-2.0 |
| itoa-1.0.19 | MIT OR Apache-2.0 |
| memchr-2.8.4 | Unlicense OR MIT |
| miniz_oxide-0.8.9 | MIT OR Zlib OR Apache-2.0 |
| miniz_oxide-0.9.1 | MIT OR Zlib OR Apache-2.0 |
| png-0.17.16 | MIT OR Apache-2.0 |
| proc-macro2-1.0.113 | MIT OR Apache-2.0 |
| quote-1.0.47 | MIT OR Apache-2.0 |
| serde-1.0.230 | MIT OR Apache-2.0 |
| serde_core-1.0.230 | MIT OR Apache-2.0 |
| serde_derive-1.0.230 | MIT OR Apache-2.0 |
| serde_json-1.0.158 | MIT OR Apache-2.0 |
| simd-adler32-0.3.10 | MIT |
| sirocco-0.4.3 | MIT OR Apache-2.0 |
| syn-3.0.15 | MIT OR Apache-2.0 |
| unicode-ident-1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| zlib-rs-0.6.10 | Zlib |
| zmij-1.0.23 | MIT |

## Compiled Windows executable

The fixed release statically links the application, Rust libraries and the small C parser/decoder components. The GNU Windows build uses the MinGW-w64 toolchain; the compiler and toolchain installation are **not redistributed** here. Applicable standard-library copyright notices and MinGW/GCC runtime notices (including the GCC Runtime Library Exception) are included. Windows system DLLs remain part of Windows and are not bundled.

The existing release notice archive, `res/notices.zip`, is embedded in the EXE by `res/app.rc`. It is byte-identical to the portable release's ThirdParty.zip. Open [res/notices.zip](res/notices.zip) to read all original full texts: Parsing/, Export/Rust-crates.txt, Rust/COPYRIGHT-library.html and Rust/licenses/, and MinGW/. The archive retains the exact notices embedded in the viewer. The C parser license files and compiled Rust dependency notices are also readable at importer/vendor/ and exporter/THIRD-PARTY.txt respectively.

The portable repackager includes this notice archive and the original project rights notice, in addition to the executable. Preserve all applicable license texts and attribution when distributing a modified or built version. If changing the dependency set or toolchain, re-audit the notices.
