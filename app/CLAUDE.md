# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

SeqFu Trace View — a native chromatogram / DNA sequence viewer written in Rust with
`eframe`/`egui` (immediate-mode GUI). It opens ABIF (`.ab1`/`.abi`), SCF, FASTA, FASTQ,
and plain DNA, and renders four trace channels, Phred qualities, and base calls.

Note: the git repository root is the parent directory (`4peaks/`); the Rust crate and all
`cargo` commands live here in `app/`. The parent dir also holds a "Craft Anything" capture
workspace (`investigation.cany/`, `checks/`, `feed.json`, etc.) that is not part of the build.

## Commands

```sh
cargo run                    # launch the app
cargo build --release        # optimized build (thin LTO, stripped)
cargo test                   # run the integration test suite (tests/core.rs)
cargo test <name>            # run a single test, e.g. cargo test fastq_decodes_phred_quality
```

Headless screenshot + validation pipeline (used to verify the UI renders real content):

```sh
cargo run -- --screenshot shots/now.png     # opens unfocused, renders 112 frames, writes PNG, exits
python3 tools/check_capture.py shots/now.png # validates PNG size + sampled pixel variety (stdlib only)
```

The `--screenshot` path is driven entirely by frame-counting in `app.rs::handle_screenshot`
(fires the capture at frame 112, hard-times-out at frame 300 / 20 s). On macOS it launches
without stealing focus; on Windows it also forces the window behind others.

## Architecture

Five source modules under `src/`, with a deliberate split between pure data/logic and rendering:

- **`model.rs`** — `SequenceDocument`, the core data model and all pure sequence logic
  (edits, reverse-complement, GC%, quality stats, FASTA/CSV export). Trace signal lives in
  `traces: [Vec<f32>; 4]` indexed by the `A`/`C`/`G`/`T` channel constants (0–3); `peaks`
  maps each base index to a sub-sample position in the trace. **No egui here** — this module
  is what `tests/core.rs` exercises directly.
- **`format.rs`** — file parsing. `open_path()` sniffs the magic bytes (`ABIF`, `.scf`)
  before falling back to text. Contains hand-rolled big-endian ABIF directory and SCF
  (v2 delta + v3.3 double-delta) decoders. Also egui-free and tested via `tests/core.rs`.
- **`app.rs`** — `StudioApp`, the `eframe::App`. Holds all UI/view state (selection, zoom,
  view range, search, dark mode) and the event loop: keyboard handling, file open/export
  dialogs (`rfd`), clipboard, and the two screenshot paths (interactive PNG export and the
  `--screenshot` CLI mode).
- **`ui.rs`** — all rendering (~3.4k lines). Extends `StudioApp` with the `draw*` methods
  and defines the `Palette` (light/dark colors). Entry point is `StudioApp::draw`; the
  workspace splits into multi-line (wrapped rows) vs single-line views, each composed of
  stacked "spans" (navigator, selection backdrop, quality, traces, sequence) plus an inspector.
- **`recent.rs`** — recently-opened-files list, persisted per-OS (macOS `Application Support`,
  Windows `%APPDATA%`, else XDG), capped at `MAX_RECENT_FILES` (10), dedup + MRU order.
- **`main.rs`** — arg parsing (`--screenshot <png>`, `--help`) and viewport/window setup.

### Key model invariants (read before touching rendering or parsing)

- **Signal is normalized on construction.** `SequenceDocument::new` divides all trace samples
  by `robust_reference_signal` (a percentile-based reference that ignores primer dye blobs and
  the 3' tail) so typical called peaks sit near ~0.8–0.9 of track height. This is why
  `signal_at_base` returns values roughly in `0..~1.2`, and why a huge saturation spike must not
  crush normal peaks — the test `outlier_dye_spike_does_not_crush_normal_peaks` guards this.
- **Edits never alter raw traces.** `set_base` only rewrites the called base and tracks the
  index in `edited` (removing it if the base reverts to `original`). Trace samples and peaks are
  immutable except under `reverse_complement`.
- **Trace sampling is Catmull-Rom cubic** (`sample_trace`), clamped non-negative; peaks are
  interpolated (`position_at_base`). When editing the two, keep them non-negative and clamped
  to valid indices — rendering assumes this.
- Non-ACGT bases are normalized to `N` on load across every parser; qualities are dropped if
  their length doesn't match the sequence.

## Testing notes

`tests/core.rs` pulls `model.rs`, `format.rs`, and `recent.rs` in via `#[path = ...]` (not the
`main` binary), so it tests the pure modules in isolation and cannot reach `app.rs`/`ui.rs`.
Several tests construct synthetic ABIF/SCF byte buffers by hand (`abi_directory`, `put_u32`) —
mirror those helpers when adding a binary-format test rather than committing sample files.

## Conventions

- `*.png` and `/shots/` are gitignored; don't commit generated screenshots.
- There is no `demo` real data: `SequenceDocument::demo` and text-import traces are synthetic
  and clearly labelled (`TraceSource::Sample` / `Estimated`); only ABIF/SCF carry real embedded
  signal (`TraceSource::Embedded`). Keep that labelling honest in UI text and exports.
