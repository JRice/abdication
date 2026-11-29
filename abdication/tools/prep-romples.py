"""Prepare raw ROMpler captures as looped samples for the Romple oscillator.

    python tools/prep-romples.py ..\\ROMples ..\\ROMples\\prepped

The source folder holds one capture per wave, played at Bitwig's C1
(65.41 Hz, MIDI 36), held long enough to find a loop in. Each capture is

  - folded to mono when it's dual mono (real stereo stays stereo)
  - trimmed to its onset (backed up to the zero crossing), its transient kept
  - looped: the seam that best matches (level-sensitive) among loops that
    keep most of the sustain, the longest among near-equal matches; a
    capture with no good seam (noise, evolving sequences) gets its longest
    loop instead
  - given a baked crossfade into the loop start unless the seam is already
    sample-exact (30 ms for close seams, 250 ms for poor ones, equal-power
    when the two sides don't correlate)
  - cut at the loop end (the captures' releases were instant), peak
    normalised to -1 dBFS, written as 24-bit WAV with a `smpl` chunk (root
    note, measured tuning, the loop), so other samplers loop it too

A capture whose loop is one cycle repeating unchanged also gets a 2048-point
single cycle (band-limited, averaged over many periods) in single-cycle/.

Writes <out>/<name>.wav, <out>/single-cycle/<name>.wav and <out>/manifest.json
(per sample: loop, tuning and its confidence, level, transient, ...), which
tools/gen-romplelib.py reads. Needs numpy, scipy and soundfile."""
import glob
import json
import os
import re
import struct
import sys

import numpy as np
import soundfile as sf
from scipy.signal import fftconvolve

ROOT_MIDI, ROOT_HZ = 36, 65.406           # Bitwig's C1
PEAK_DBFS = -1.0
CYCLE_LEN = 2048
SEAM_HALF = 1024                          # half the window a seam is judged over
EXACT = 0.99999                           # a seam this close needs no crossfade


def db(x):
    return 20 * np.log10(np.maximum(x, 1e-12))


def ms(sr, t):
    return int(round(sr * t / 1000))


def rms_env(m, sr, win_ms=20):
    w = ms(sr, win_ms)
    return np.sqrt(np.convolve(m ** 2, np.ones(w) / w, 'same'))


def clean_name(path):
    """'Jade Fat Saw-bounce-pre_fx-1.wav' -> 'Jade Fat Saw'."""
    n = os.path.splitext(os.path.basename(path))[0]
    n = re.sub(r'(-bounce(-\d+)?)?(-pre_fx)?-\d+$', '', n)
    return re.sub(r'-bounce(-\d+)?', '', n).strip()


def fold(x):
    """Dual-mono captures become mono; real stereo stays stereo."""
    mid, side = x.mean(1), (x[:, 0] - x[:, 1]) / 2
    stereo = 10 * np.log10((side @ side) / (mid @ mid) + 1e-20) > -40
    return (x if stereo else mid[:, None]), stereo


def bounds(m, sr):
    """The onset, the usable end (before the release or the capture's end),
    and where the level first settles within 3 dB of the sustain."""
    peak = np.abs(m).max()
    hot = np.nonzero(np.abs(m) > peak * 10 ** (-60 / 20))[0]
    onset = hot[0]
    while onset > 0 and np.sign(m[onset - 1]) == np.sign(m[onset]) and abs(m[onset - 1]) > 1e-5:
        onset -= 1
    env = rms_env(m, sr)
    body = env[onset:hot[-1]]
    sustain = np.median(body[len(body) // 3:])
    alive = np.nonzero(env > sustain * 10 ** (-12 / 20))[0]
    end = min(alive[-1], len(m) - SEAM_HALF - 76) - ms(sr, 15)
    settle = onset + np.argmax(env[onset:] > sustain * 10 ** (-3 / 20))
    return onset, end, settle


def similarity(m, a, starts):
    """Level-sensitive match of the window around `a` against the windows
    around every candidate start: 1 - |x - y|^2 / (|x|^2 + |y|^2)."""
    ref = m[a - SEAM_HALF:a + SEAM_HALF]
    seg = m[starts[0] - SEAM_HALF:starts[-1] + SEAM_HALF]
    dot = fftconvolve(seg, ref[::-1], 'valid')
    energy = np.convolve(seg ** 2, np.ones(2 * SEAM_HALF), 'valid')
    return 1 - ((ref @ ref) + energy - 2 * dot) / ((ref @ ref) + energy + 1e-20)


def find_loop(m, sr, onset, end, settle):
    """The best-matching seam among loops that keep most of the sustain;
    among near-equal matches, the longest."""
    s0 = max(onset + ms(sr, 30), SEAM_HALF)
    latest_start = max(s0 + 1, settle + int(0.4 * (end - settle)))
    best = (-np.inf, 0, 0)
    for le in np.linspace(end - ms(sr, 250), end, 40).astype(int):
        stop = min(latest_start, le - ms(sr, 250))
        if stop <= s0:
            continue
        starts = np.arange(s0, stop)
        sim = similarity(m, le, starts)
        top = sim.max()
        ls = starts[np.nonzero(sim >= top - max(1e-6, 0.25 * (1 - top)))[0][0]]
        tol = max(1e-6, 0.25 * (1 - max(top, best[0])))
        if top > best[0] + tol or (top > best[0] - tol and le - ls > best[2] - best[1]):
            best = (top, ls, le)
    sim, ls, le = best
    if sim < 0.9:
        ls, le = max(s0, settle + ms(sr, 50), ms(sr, 260)), end
    return ls, le, float(sim)


def crossfade(x, ls, le, sim, sr):
    """Bake a fade so the samples before the loop end become those before its start."""
    if sim > EXACT:
        return x, 0
    n = min(int(0.3 * (le - ls)), ls - 1, ms(sr, 30 if sim > 0.98 else 250))
    t = np.linspace(0, 1, n)[:, None]
    w_in, w_out = (np.sqrt(t), np.sqrt(1 - t)) if sim < 0.5 else (t, 1 - t)
    y = x.copy()
    y[le - n:le] = x[le - n:le] * w_out + x[ls - n:ls] * w_in
    return y, n


def ncc_at(m, a, lags, n):
    ref = m[a:a + n]
    return np.array([ref @ m[a + L:a + L + n] / np.sqrt((ref @ ref) * (m[a + L:a + L + n] @ m[a + L:a + L + n]) + 1e-20)
                     for L in lags])


def peak_lag(c, lags):
    i = int(np.clip(np.argmax(c), 1, len(c) - 2))
    p = 0.5 * (c[i - 1] - c[i + 1]) / (c[i - 1] - 2 * c[i] + c[i + 1] + 1e-20)
    return lags[i] + p, float(c[i])


def measure_pitch(m, sr, a, b):
    """f0 over [a, b): the period near the root one period out (its
    correlation is the confidence), refined many periods out."""
    T = sr / ROOT_HZ
    n = int(2 * T)
    if b - a < 4 * T:
        return None, 0.0
    lags = np.arange(int(T * 0.8), int(T * 1.25))
    T1, conf = peak_lag(ncc_at(m, a, lags, n), lags)
    k = int(min(40, (b - a - n - T) / T1))
    lags = np.arange(int(k * T1 - T1 / 4), int(k * T1 + T1 / 4))
    Tk, _ = peak_lag(ncc_at(m, a, lags, n), lags)
    return sr * k / Tk, conf


def static_score(m, sr, f0, a, b, points=8):
    """The worst level-sensitive match between the loop's first period and
    periods spread across it: ~1 is one cycle repeating unchanged."""
    T = sr / f0
    n = int(T * 2)
    x, worst = m[a:a + n], 1.0
    for k in np.linspace(1, (b - a - n - 8) / T, points).astype(int):
        y = m[a + int(round(k * T)) - 3:a + int(round(k * T)) + n + 3]
        worst = min(worst, max(1 - np.sum((x - y[j:j + n]) ** 2) / (x @ x + y[j:j + n] @ y[j:j + n]) for j in range(7)))
    return worst


def single_cycle(m, sr, f0, a, b):
    """Many periods averaged into one band-limited cycle (each harmonic
    projected out), starting at the rising zero crossing nearest the
    fundamental's."""
    T = sr / f0
    seg = m[a:a + int(min(40, (b - a) // T - 1) * T)]
    t = np.arange(len(seg))
    coef = [2 * np.mean(seg * np.exp(-2j * np.pi * h * t / T)) for h in range(1, int(sr / 2 / f0) + 1)]
    ph = np.arange(CYCLE_LEN) / CYCLE_LEN
    cyc = np.real(sum(c * np.exp(2j * np.pi * (h + 1) * ph) for h, c in enumerate(coef)))
    rising = lambda w: np.nonzero((w[:-1] < 0) & (w[1:] >= 0))[0]
    z, zf = rising(cyc), rising(np.real(coef[0] * np.exp(2j * np.pi * ph)))
    return np.roll(cyc, -((z[np.argmin(np.abs(z - zf[0]))] if len(z) else zf[0]) + 1))


def smpl_chunk(sr, root_hz, loop):
    """A `smpl` chunk: the root note (with its fraction of a semitone) and one forward loop."""
    note = 69 + 12 * np.log2(root_hz / 440)
    whole = int(np.floor(note + 1e-9))
    body = struct.pack('<9I', 0, 0, int(1e9 / sr), whole, int((note - whole) * 2 ** 32) & 0xffffffff, 0, 0, 1, 0)
    body += struct.pack('<6I', 0, 0, loop[0], loop[1] - 1, 0, 0)
    return b'smpl' + struct.pack('<I', len(body)) + body


def write_wav(path, x, sr, chunk):
    sf.write(path, x, sr, subtype='PCM_24')
    with open(path, 'r+b') as f:
        f.seek(0, 2)
        f.write(chunk)
        size = f.tell() - 8
        f.seek(4)
        f.write(struct.pack('<I', size))


def normalise(x):
    g = 10 ** (PEAK_DBFS / 20) / np.abs(x).max()
    return x * g, float(db(g))


def prep(path, out):
    raw, sr = sf.read(path, always_2d=True)
    x, stereo = fold(raw)
    x = x - x.mean(0)
    m = x.mean(1)
    onset, end, settle = bounds(m, sr)
    ls, le, sim = find_loop(m, sr, onset, end, settle)
    f0, conf = measure_pitch(m, sr, ls, le)
    x, fade = crossfade(x, ls, le, sim, sr)
    x, ls, le = x[onset:le], ls - onset, le - onset
    pitched = f0 is not None and conf > 0.9
    cents = 1200 * np.log2(f0 / ROOT_HZ) if pitched else 0.0
    cents -= 1200 * round(cents / 1200)          # the octave is the root's, whatever partial won
    still = static_score(x.mean(1), sr, f0, ls, le) if pitched else 0.0
    x, gain = normalise(x)
    if np.abs(x[0]).max() > 1e-3:                # not starting at a zero: a 16-sample fade-in
        x[:16] *= np.linspace(0, 1, 16)[:, None]
    name = clean_name(path)
    write_wav(os.path.join(out, name + '.wav'), x, sr, smpl_chunk(sr, ROOT_HZ * 2 ** (cents / 1200), (ls, le)))
    mm = x.mean(1)
    sus_rms = np.sqrt(np.mean(mm[ls:le] ** 2))
    rec = dict(file=name + '.wav', source=os.path.basename(path), channels=2 if stereo else 1, length=len(x),
               loop_start=int(ls), loop_end=int(le), loop_seconds=round((le - ls) / sr, 3),
               attack_seconds=round(ls / sr, 3), seam_match=round(sim, 5), crossfade_samples=int(fade),
               root_midi=ROOT_MIDI, tune_cents=round(float(cents), 2) if pitched else None,
               pitch_confidence=round(float(conf), 3), static=round(float(still), 5),
               transient_db=round(float(db(np.abs(mm[:ls]).max() / (sus_rms * np.sqrt(2)))), 1) if ls else 0.0,
               normalise_db=round(gain, 1))
    if pitched and still > 0.995:
        cyc, _ = normalise(single_cycle(mm, sr, f0, ls, le)[:, None])
        write_wav(os.path.join(out, 'single-cycle', name + '.wav'), cyc, sr,
                  smpl_chunk(sr, sr / CYCLE_LEN, (0, CYCLE_LEN)))
        rec['single_cycle'] = 'single-cycle/' + name + '.wav'
    return rec


if __name__ == '__main__':
    src, out = sys.argv[1], sys.argv[2]
    os.makedirs(os.path.join(out, 'single-cycle'), exist_ok=True)
    recs = [prep(p, out) for p in sorted(glob.glob(os.path.join(src, '*.wav')))]
    with open(os.path.join(out, 'manifest.json'), 'w') as f:
        json.dump(recs, f, indent=1)
    for r in recs:
        print(f"{r['file'][:28]:28s} ch{r['channels']} attack {r['attack_seconds']:6.3f}s loop {r['loop_seconds']:6.3f}s "
              f"seam {r['seam_match']:.4f} fade {r['crossfade_samples']:5d} tune {str(r['tune_cents']):>7s} "
              f"({r['pitch_confidence']:.2f}) {'single cycle' if 'single_cycle' in r else ''}")
