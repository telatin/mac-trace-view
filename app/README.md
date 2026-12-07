# SeqFu Trace View

A modern, original chromatogram workspace built with Rust and eframe/egui.
The included practice read is explicitly synthetic. Text-only sequence imports
show an illustrative trace, clearly labelled as such; AB1 and SCF imports use
their embedded signal channels.

## Run

```sh
cargo run
```

## Check

```sh
cargo test
cargo run -- --screenshot shots/now.png
python3 tools/check_capture.py shots/now.png
```

The screenshot mode opens without taking focus, renders at least 112 frames,
writes a PNG, and exits. Windows also places the capture window behind others.

## Supported workflows

- Open ABIF (`.ab1`, `.abi`), SCF, FASTA, FASTQ, or plain DNA sequence files.
- Inspect four trace channels, base quality, signal intensity, and Phred scores.
- Drag to pan; zoom with the controls or a supported zoom gesture.
- Search and step through sequence matches.
- Edit base calls without altering raw trace samples.
- Reverse-complement bases, qualities, and traces.
- View a nondestructive Q20 trim range.
- Copy the read; export FASTA, per-base CSV, or a PNG of the current window.
- Switch between light and dark appearances.

## Scope and evidence limits

The available clean-room capture contained only a note, not a window-control
inventory or a textual visual description. The light scientific interface and
workflow organization are therefore original design estimates, not verified
visual matches to the original application. No original branding or biological
sample data was copied. The updated interface and pixel-limited trace rendering
are deliberate performance/design changes; no comparative benchmark against the
original has been run.
