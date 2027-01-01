# Broodan Viewer

**Lightweight, portable 3D model viewer and converter for Windows, built with Rust.**

Broodan Viewer is a small native Windows x64 application for opening, inspecting and converting static 3D models. It uses Win32/GDI for the interface and the system OpenGL driver for rendering. No browser, game engine, .NET runtime, Blender installation or internet connection is required to run the portable application.

## Demo

![Broodan Viewer orbit demo](docs/demo/broodan-viewer-v1.7-orbit.gif)

*Rendered preview from the v1.7 renderer and interface layout, using an original demo model.*

<details>
<summary>View full-resolution screenshots</summary>

![Viewer with an original spacecraft model](docs/demo/broodan-viewer-v1.7-preview.png)

![Broodan Flight preview](docs/demo/broodan-flight-v1.7-preview.png)

</details>

## Features

- Open FBX (binary and ASCII), GLB, glTF 2.0 and Wavefront OBJ/MTL models with supported base-color textures.
- Orbit around the model, pan and zoom, or enter free-flight camera mode.
- Switch between textured and neutral material views, toggle the grid, inspect scene statistics, and drag files directly into the window.
- Export static geometry to GLB, glTF or OBJ. The source file is never overwritten by the viewer.
- A compact Ukrainian interface, dark/light themes, customizable accent and background, and local camera settings.
- Two playful optional extras: a temporary particle/stain effect and **Broodan Flight**, in which the currently loaded 3D model becomes the playable avatar.

### Broodan Flight

![Broodan Flight gameplay preview](docs/demo/broodan-flight-v1.7-gameplay.gif)

*Play as the currently opened 3D model.*

## Downloads

**[Download Broodan Viewer for Windows x64 (ZIP)](https://github.com/bulba257/broodan-viewer/releases/latest)** · [All releases](https://github.com/bulba257/broodan-viewer/releases)

Download the latest portable ZIP (about 0.97 MB), extract it and run the included EXE. A standalone EXE and a source ZIP are also available in release 1.7. No installer is needed.

**Requirements:** 64-bit Windows 10 or 11 and a working system OpenGL driver. Rendering large models may be slower on software-only or older drivers. The application is not signed by a known publisher.

## Controls

| Action | Control |
|---|---|
| Open file | Ctrl+O or drag and drop |
| Save converted model | Ctrl+Shift+S |
| Orbit mode | 1 |
| Free-flight mode | 2; right mouse drag to look |
| Orbit / pan | Left / middle mouse drag |
| Zoom | Mouse wheel |
| Frame model / clear effect | F or Home |
| Fly | W/A/S/D; Q/E down/up; Shift faster |
| Toggle textures / grid | T / G |
| Temporary particle effect | Hold R; disable via Edit menu |
| Enter or quit Broodan Flight | B; Esc also quits the game |
| Flap / restart the minigame | Space or left mouse button |
| Help | F1 |

Interface labels are Ukrainian. English control names above describe the same actions.

## Supported data and limits

| Format | Open | Export |
|---|---|---|
| FBX | Yes (ASCII and binary) | No |
| GLB | Yes | Yes (self-contained glTF binary) |
| glTF 2.0 | Yes | Yes (embedded binary and base-color image data) |
| OBJ/MTL | Yes | Yes (OBJ, MTL and a companion PNG resource folder) |
| Blender `.blend` | No | No |

The converter is for static meshes: triangles, normals, selected UVs, base colors and supported base-color textures are retained. Rigging, animation clips, morph targets and full PBR material graphs are not exported. Draco/meshopt compression and KTX2 images are unsupported. External resources are restricted to local paths inside the model directory; missing or unsupported images can fall back to the material color. Keep generated OBJ sidecars together.

The temporary R effect and the minigame do not edit the input model or get baked into exported geometry. Camera settings are also not part of the export.

## Build from source

See [BUILD.md](BUILD.md) for the tested Windows GNU cross-build and the native Windows MinGW workflow. The C parsing sources are included in `importer/vendor/`. Cargo.lock pins Rust dependencies downloaded from crates.io on the first build; subsequent builds work offline after the cache is populated. A separate complete offline source archive is also available to the maintainer.

```bash
./scripts/test.sh
./scripts/build-windows.sh
```

The second script creates the EXE and portable ZIP in `dist/`. GitHub publishing instructions for the maintainer are in [GITHUB_GUIDE.md](GITHUB_GUIDE.md).

## Project layout

```text
src/                 Native UI, OpenGL renderer, camera, minigame and effects
importer/            FBX/glTF/OBJ reader and original synthetic test fixtures
exporter/            GLB/glTF/OBJ writer and round-trip tests
res/                 Windows manifest, icon, version info, embedded notices
third_party_licenses/ Full license texts for all locked registry crates
scripts/             Build, test and packaging scripts
docs/                Ukrainian user guide and release checksums
```

## Verification

Version 1.7 was cross-compiled with Rust 1.101.0 and MinGW-w64 GCC 14, producing a native x86-64 Windows GUI executable with system DLL dependencies only. Import/export round-trips and camera/game geometry tests passed. Off-screen OpenGL validation covered the renderer, temporary effects, game scoring/restart and the unified rounded frame at multiple DPI sizes. The exact final Windows GUI was not launched in the cloud test environment; a real Windows launch remains the final platform check.

## Contributors

- **Project and product direction:** [@bulba257](https://github.com/bulba257) (bulbu)
- **AI-assisted development:** Богдан (ChatGPT / Codex)

See [CONTRIBUTORS.md](CONTRIBUTORS.md) for contributor roles.

## License

Original Broodan Viewer source and documentation are publicly viewable, with [all rights reserved](LICENSE). Public access does not grant an open-source license for the original project. Bundled third-party components remain under their own licenses. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and the license files beside the bundled parser sources.
