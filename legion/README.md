# Legion

KORG multi/poly native's sound behind Abdicant's own panel, as a CLAP/VST3 instrument for
Bitwig. Legion loads multi/poly native inside itself and plays it; the panel shows one layer
(A) and nothing of Korg's effects, arpeggiator, Kaoss pad, motion sequencer or other layers.
The saved state is Korg's own, so a project or preset holds the whole sound.

## Install

    powershell -ExecutionPolicy Bypass -File plugin\install.ps1

(or `build-all.ps1 legion` from the repo root). Quit Bitwig first if Legion is loaded.
multi/poly native must be installed (Legion finds it in the VST3 folders) and authorised.

## Panel (v0.1)

After the "Plates" mock-up: 1600 x 840, opening at 90 %.

- **Oscillators 1–4**: on/off light, type (Classic, Digital, Waveshaper), a wave screen (click
  it for the next wave or shaper; right-click for the previous), the type's controls, Octave
  and Semi, and the mix (Level, Pan, Filter A↔B balance, Tune).
- **Noise** and **Cross** (sync, ring, cross-mod).
- **Filter A / B** with their response drawn above the knobs; each filter's envelope, velocity,
  key and LFO depths are Korg's built-in routes. **Amp**: level, velocity, drive, key, VCA
  model, filter routing.
- **Envelopes** A (amp), B (Filter A), C (Filter B): delay, attack, hold, decay, sustain,
  release, loop, curve preset.
- **LFOs** W (Filter A), X (Filter B), Y (pulse width / morph), Z (pitch, with its depth and
  mod-wheel amount): wave screen, rate (or note length when synced), curve, fade, delay, phase.
- **Header**: Layer A's Program (‹ › step through Korg's library, the name opens the list),
  voice mode, unison, glide, Vintage (Korg's voice variation), volume, and the output scope.
- **Layer A routings**: what's in Korg's mod matrix for the layer, read-only for now.

Knobs and faders drag (Shift fine, double-click centres a bipolar knob, the wheel nudges).
Choices: click next, right-click or Shift-click previous, or the wheel.

Every control is one of Korg's own host parameters (found by title, see `src/controls.rs`),
set on Korg's controller and passed to its processor with the next block. MIDI CCs, pitch
bend and aftertouch reach Korg through its own MIDI mapping.

## How it's built

- `../mphost` (shared with `../multipoly-probe`) does the hosting: loading the VST3 module,
  the host-side COM objects, the instance, its audio side, the saved state's insides (JUCE XML,
  base64, protobuf, mod routings) and Korg's library.
- Loading a layer patch rewrites Layer A's Program in Korg's state and reloads the state: an
  edit-time action (it takes up to a second).
- A new Legion starts from Korg's init Performance (`assets/init-state.bin`, captured with the
  probe): Layer A only, effects off.
- Korg's effects, motion sequencer and Kaoss settings are left as a loaded patch has them.

## Not yet

- The six mod slots (through Korg's mod processors), and editing routings.
- The filter model (MS-20, Polysix…): not a host parameter; it lives in the state.
- Host automation: none yet; the sound is saved with the project.

## Since v0.1

- Loading a layer patch switches off Korg's Pre FX, Mod FX, Delay, Reverb, Kaoss and motion
  sequencer (and keeps them off for a few seconds while Korg finishes loading).
- Choices open real lists; right-click or the wheel still steps. Unused values (oscillator
  type 1, Classic wave 0, Morph types 9 and 10) are never offered; a patch that uses one still
  shows it by its name.
- A Digital oscillator's screen shows its wavetable's frame at the current position;
  clicking that screen opens Korg's wavetables for the oscillator.

## Trying the panel without a host

    cargo run --release --features standalone --bin legion-standalone
    # LEGION_PREVIEW=1 runs the panel on stand-in values when multi/poly native isn't there
