# Akmē

An editor for the Novation Peak, as a CLAP/VST3 effect for Bitwig. Every setting the
Peak's patch holds is on one panel, menu-only ones included, and the whole patch is saved with
the Bitwig project or preset and sent back to the Peak when it loads.

## Install

    powershell -ExecutionPolicy Bypass -File plugin\install.ps1

(or `build-all.ps1 akme` from the repo root). Quit Bitwig first if Akmē is loaded.

## In Bitwig

1. On an instrument track: **HW Instrument** (MIDI out to the Peak, audio back from the
   interface), then **Akmē** after it. Akmē passes the audio through untouched.
2. Akmē opens the Peak's own USB MIDI port beside Bitwig. That needs Windows MIDI Services'
   multi-client ports (peak-probe confirmed them on this machine).
3. A new Akmē reads the Peak's current patch. A saved one sends its patch to the Peak when
   the project or preset loads. **Pull from Peak** and **Send to Peak** do either by hand.
4. On the Peak (Settings › MIDI), CC/NRPN transmit should be on, so knob turns show on the panel.

## How it works

- State: the Peak's own 527-byte dump (`peak-patch` in the plugin state). Nothing is lost on
  recall, even bytes Akmē doesn't understand yet.
- Edits go out as the Peak's CCs, CC pairs (8-bit: MSB on n, low bit as 0/64 on n+32) and
  NRPNs (committed on CC 6 alone; CC 38 is a Peak parameter). Settings with no known message
  go out inside a whole patch ("replace current patch", not stored).
- Knob turns on the Peak come back as CCs; a program change re-reads the patch; while the
  panel is open the patch is re-read every 1.5 s once edits settle (menu edits on the Peak send
  nothing).
- With several Akmēs in a project, only the one last opened, edited or loaded listens to the
  Peak, so knob turns don't leak into the others' saved patches.

The map of the dump comes from `../peak-probe` (`peak-map`, `peak-learn`): see
`peak-layout.csv` and `peak-menu.csv` there, and `src/layout.rs` here.

## Panel

1920 x 900, opening at 80 %. Knobs drag (Shift fine, double-click zeroes a bipolar knob, the
wheel nudges). Choices: click for next, right-click or Shift-click for previous. Numbers
drag or scroll. Matrix depth bars drag sideways. Click the patch name to retype it.
Copper labels (and ringed section titles) are settings buried in the Peak's menus.

## Not yet known

- Choice names marked GUESS in `src/layout.rs` (voice modes past Poly1, oscillator and LFO
  wave order, shape sources, LFO ranges, fade modes, routings past 1, reverb/chorus types,
  arp types past Down, categories, genres). Fix them there if the Peak's screen disagrees.
- Ranges of the menu-only settings (Hold, Repeats, Delay, LFO 3/4, delay ratio and time mode,
  Animate targets). The FX matrix's source and destination lists.
- Two bytes per oscillator (81-82, 102-103, 123-124) and a few others are unidentified.
- Whether a whole-patch send glitches held notes on the Peak.
- No host automation yet: the patch is the state.

## Trying the panel without a Peak

    cargo run --release --features standalone --bin akme-standalone
    # with a patch: set AKME_DEMO_PATCH to a .syx dump (tests/tardis.syx is Jeremy's "Tardis")

Fonts: Inter Tight (OFL, `assets/fonts/OFL.txt`).
