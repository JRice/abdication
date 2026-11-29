# Oni

An editor for the Kodamo Mask1EX, as a CLAP/VST3 effect for Bitwig. Every setting in a Mask
voice is on one panel, and the whole voice is saved with the Bitwig project or preset and
sent back to the Mask when it loads.

## Install

    powershell -ExecutionPolicy Bypass -File plugin\install.ps1

(or `build-all.ps1 oni` from the repo root). Quit Bitwig first if Oni is loaded.

## In Bitwig

1. On an instrument track: **HW Instrument** (MIDI out to the Mask on channel 1, audio back
   from the interface), then **Oni** after it. Oni passes the audio through untouched.
2. Oni opens the Mask's own USB MIDI port ("Mask1") beside Bitwig. That needs Windows MIDI
   Services' multi-client ports (peak-probe confirmed them on this machine).
3. A new Oni starts from an INIT voice and leaves the Mask's memory alone until you press
   **Send to Mask**. A saved one sends its voice when the project or preset loads.

## How it works

The Mask sends nothing back and can't be asked what it holds (see `../mask-probe`), so Oni is
the source of truth.

- State: the Mask's own 64-byte voice (`mask-voice` in the plugin state). Bits Oni doesn't
  understand are kept as they were.
- Edits go out as CCs while you turn things. Most settings have fewer steps than a CC's
  0-127, so each value is sent as the middle of its CC bucket.
- **Send** (and loading a saved voice) stores the voice in user slot **U199** on the Mask,
  then selects that slot. This overwrites U199 and writes the synth's memory, so it never
  happens per edit.
- Settings the Mask only takes inside a voice (the name, layer/split, and the velocity, mod
  wheel and aftertouch routes) have copper labels and reach the Mask on the next Send.
- With several Onis in a project, only the one last edited, sent or loaded holds the Mask.

Numbering measured on Jeremy's Mask1EX: a write to user index n lands on U(n); program
changes reach U000-U127 in bank 2 and U128-U199 in bank 3.

## Panel

1920 x 900, opening at 80 %. Knobs drag (Shift fine, double-click zeroes a centred knob, the
wheel nudges). Choices: click for next, right-click or Shift-click for previous. Numbers drag
or scroll. Amount bars drag sideways. Click the voice name to retype it.

## Not yet known

- The byte map and the extra CC numbers come from GEOMASK (geosynths.uk/mask1), not from
  Kodamo, and haven't been checked setting by setting on this unit. If a control does the
  wrong thing, fix it in `src/layout.rs`.
- Waveforms: only the four masks the manual names (7 saw, 8 square, 31 sine, 56 pulse) are
  drawn. The rest need a cycle of each mask captured from the hardware.
- The filter picture is a schematic: the cutoff scale in Hz and the fixed frequencies of
  LP1-7 / HP1-7 haven't been measured.
- Split point isn't on the panel (its encoding in byte 0 is unclear); the byte is left alone.
- Whether a Send glitches held notes. MIDI channel is fixed at 1 and the slot at U199
  (`src/link.rs`).
- No host automation yet: the voice is the state.

## Trying the panel without a Mask

    cargo run --release --features standalone --bin oni-standalone
