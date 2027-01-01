# Publish this repository on GitHub

This is a ready-to-upload source repository, not a GitHub account or a published project. Nothing is published automatically.

## 1. Create the repository

1. Open [GitHub](https://github.com/) and create a **new repository**.
2. Repository name: `broodan-viewer`
3. Repository description: **Lightweight, portable 3D model viewer and converter for Windows, built with Rust.**
4. Choose **Public**, as requested. If the repository already has the initial README, use the existing repository rather than creating a second one.
5. Extract the source ZIP. Open a terminal inside the extracted `BroodanViewer-v1.7` folder (the folder containing `Cargo.toml`).

The intended project repository is [bulba257/broodan-viewer](https://github.com/bulba257/broodan-viewer). If it was created with an initial README, clone it first, copy the contents of the extracted source folder into the checkout (replace the initial README with this README, and preserve the checkout's .git folder), then run:

```bash
git clone https://github.com/bulba257/broodan-viewer.git
cd broodan-viewer
# Copy the extracted source files into this checkout before the next command.
git add .
git commit -m "Add Broodan Viewer 1.7 source"
git push origin main
```

Git will prompt for your configured authentication. Do not put access tokens or passwords into source files. Before committing, use `git status` to check that only source/docs/required resources are present. The .gitignore excludes build outputs and local settings.

## 2. Create a Windows release

Build the current source with the steps in [BUILD.md](BUILD.md), or use the previously delivered V1.7 portable ZIP and its checksums in [docs/RELEASE_SHA256.txt](docs/RELEASE_SHA256.txt).

In the repository's Releases area, create a release, using tag `v1.7.0` and title `Broodan Viewer 1.7`. Attach the resulting `BroodanViewer-v1.7-portable-x64.zip` as the portable Windows download. You can optionally attach the standalone EXE, accompanying original project rights notice and third-party notices (the new packager includes both the project rights notice and third-party notices in its ZIP).

The source ZIP is for developers; the portable ZIP is for people who only want to run the program. Do not commit generated EXE or ZIP release assets into the source tree.

## 3. License and credits

The original project is public to view, but **all rights are reserved** by bulba257. No open-source license is granted for original code/documentation. Third-party code continues to follow its own terms and notices. The project owner may choose a different licensing arrangement later. The author credit in the README is intentionally plain text and does not claim a particular GitHub profile. Development assistance is credited to Богдан (ChatGPT / Codex).

Optional repository settings: allow discussions, configure issue labels, and enable GitHub private vulnerability reporting. No CI workflow is included until tested on GitHub; the local build/test scripts are already verified.
