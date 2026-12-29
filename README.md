# drtagger for Linux

A GNOME app (Rust, GTK4 + libadwaita) that identifies, splits and tags
audiophile rips — SACD ISOs, CD images with a CUE sheet and folders of
lossless tracks. It is the Linux port of
[drtagger for Mac](https://github.com/prietus/drtagger-mac), aiming at full
feature parity; see [DESIGN.md](DESIGN.md) for scope, decisions and phases.

**Status:** feature-complete against the Mac app (phases 0–10), plus a
watched rip inbox that the Mac app does not have yet. Packaged as a Flatpak
(phase 11).

https://github.com/user-attachments/assets/f07879b6-b7ea-4486-b0b4-9b674328bb8e

*An Esoteric SACD (ESSJ-90329): the ISO is extracted to DSF, identified from
the disc's own catalog number, fingerprints and Discogs, and tagged with
ReplayGain and the cover.*

## What it does

- **SACD ISOs** are extracted to DSF (DST decoded, stereo and multichannel
  areas), **CD images** with a CUE sheet are split into verified FLAC
  tracks and checked against CUETools DB; folders of tracks are tagged in
  place.
- **Identification** finds the exact edition from the rip itself: existing
  tags, disc IDs, the SACD's master TOC, barcodes and catalog numbers read
  from the scans (zxing-cpp, PaddleOCR), AcoustID fingerprints and cover
  comparison, across MusicBrainz and Discogs.
- **Tags** are previewed field by field with locks, written Picard-style
  with ReplayGain 2.0 and cover art; originals are backed up and can be
  restored, and albums can be moved into a library layout.
- **The whole queue** can run unattended: sure matches are finished, the
  rest are set aside for review, releases already in the library are
  flagged.
- **A rip folder** can be watched in the background: finished rips are
  tagged locally and moved into the library with verified copies.

API keys for AcoustID and Discogs (both free) are entered in Preferences →
Providers; many Japanese and SACD editions are only on Discogs.

## Installing

drtagger is distributed as a Flatpak bundle attached to each
[release](https://github.com/prietus/drtagger-linux/releases/latest), for
x86_64 (most PCs) and aarch64 (ARM machines, such as a Linux VM on an
Apple Silicon Mac).

1. Install Flatpak if your distribution does not have it already: see
   [flatpak.org/setup](https://flatpak.org/setup/) (on most it is
   `flatpak` in the package manager; GNOME and KDE distributions usually
   ship it).
2. Download and install the bundle for your machine. `uname -m` prints
   `x86_64` or `aarch64`; the commands below pick it for you. The GNOME
   runtime the app needs comes from Flathub, added here if it is missing:

   ```sh
   flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
   curl -LO https://github.com/prietus/drtagger-linux/releases/latest/download/drtagger-$(uname -m).flatpak
   flatpak install --user drtagger-$(uname -m).flatpak
   ```

   Or download the `.flatpak` file from the release page and open it with
   GNOME Software or KDE Discover.
3. Start **drtagger** from the applications menu, or run
   `flatpak run us.priet.drtagger`.

A bundle does not update itself: to update, download the new release's
bundle and install it the same way. To remove the app:
`flatpak uninstall --user us.priet.drtagger` (add `--delete-data` to remove
its settings and queue as well).

To build the bundle yourself: `scripts/release.sh` (needs `flatpak-builder`;
it fetches the GNOME 50 SDK and builds offline from pinned sources).

## Building

Requirements: Rust stable, GTK ≥ 4.22, libadwaita ≥ 1.9, `blueprint-compiler`,
`cmake`, ICU, gettext; `scripts/build-ffmpeg.sh` for the ffmpeg the app
drives and `scripts/fetch-models.sh` for the recognition models.

```sh
cargo build -p drtagger -p drtagger-cli
glib-compile-schemas --targetdir=target/schemas data
GSETTINGS_SCHEMA_DIR=target/schemas target/debug/drtagger
```

`drtagger-cli` is the headless front end (`drtagger-cli --help`).

Developing from a Mac against a Linux VM: `scripts/vm.sh` syncs the
repository and runs cargo, the CLI or the app there.

Artwork OCR and cover comparison need the ONNX models, which are not in
git: `scripts/fetch-models.sh` downloads them into `models/` (118 MB,
pinned and checksummed). Without them barcodes are still read.

## Licence

MIT (see [LICENSE](LICENSE)). The DST decoder crate (`crates/dstkit`) is
LGPL-2.1-or-later, being a port of FFmpeg's `dstdec.c`; the Flatpak bundles
LGPL builds of FFmpeg and Chromaprint. `visionkit` links zxing-cpp
(Apache-2.0) and ONNX Runtime (MIT) statically and uses PaddleOCR's
PP-OCRv5 models and Meta's DINOv2 (both Apache-2.0).
