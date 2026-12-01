// plugin-noise.dsp — the Noise layer (noise.lib's noiseLayer) as its own DSP,
// run only while it sounds. The voice works out all of its inputs (audio):
//   generator, Tone's pitch, bandpass Hz, loop, loop position, blend, crush,
//   density, Q, highpass Hz, Bite, the envelope (with velocity), the part
//   level, Metal's Spread and whether it's set, the time since the hit, Size
//   and Lean (Impulse, Grains), level (the envelope times the part level: the
//   plain path's gain). The layer itself is in noise.lib.

declare name "ABDrumNoise";
import("stdfaust.lib");
nl = library("noise.lib");

process = nl.noiseLayer;
