"""Turns a mask-capture recording into the waveform table Oni draws.

A Mask1EX mask repeats over 2 ** (top bit - 4) cycles of the note: mask 31 is a sine at the
note's pitch, mask 7 sounds two octaves up, and masks 256-511 take sixteen note cycles to
repeat (measured from Jeremy's first capture, Nov 2026). So each mask is folded over its
own period, not the note's, starting where the note starts.

Several captures at different notes can be given: each mask comes from the lowest note
whose recording holds at least two of its repeats (or one, failing that). Each capture
needs mask 31 in it, to measure its note.

    python analyse_capture.py OUT_DIR WAV LOG [WAV LOG ...]

Writes OUT_DIR/masks.bin: a status byte per mask (0 not captured, 1 captured, 2 silent),
then for each mask COLUMNS pairs of signed bytes, the lowest and highest point of its
repeat in that column, scaled to its peak. And OUT_DIR/masks.png, every mask on one sheet.

The recorded shapes keep what the Mask's output stage does to them (the slow swoops after
bursts in the gated masks): that is what reaches the speakers.
"""

import csv
import sys
import wave
from pathlib import Path

import numpy as np

MASKS = 512
COLUMNS = 256
SINE_MASK = 31
NOTE_ON_MS = 300  # how long mask-capture holds each note
SKIP_MS = 15  # the start of the note, before it settles
LATENCY_MS = 1  # audio follows the logged note-on by about this much (measured)
TAIL_MS = 5
SILENT_RMS = 0.003
MARKER_THRESHOLD = 0.01


def read_mono(path):
    with wave.open(str(path)) as w:
        rate, width, channels = w.getframerate(), w.getsampwidth(), w.getnchannels()
        raw = np.frombuffer(w.readframes(w.getnframes()), dtype=np.uint8)
    if width == 3:
        b = raw.reshape(-1, 3).astype(np.int32)
        ints = b[:, 0] | (b[:, 1] << 8) | (b[:, 2] << 16)
        samples = np.where(ints >= 1 << 23, ints - (1 << 24), ints) / float(1 << 23)
    else:
        samples = raw.view({2: np.int16, 4: np.int32}[width]) / float(1 << (8 * width - 1))
    return samples.reshape(-1, channels).mean(axis=1), rate


def read_log(path):
    return {int(r["mask"]): int(r["note_on_ms"]) for r in csv.DictReader(open(path))}

NOT_CAPTURED, CAPTURED, SILENT = 0, 1, 2


def periods_of(mask, base):
    """How long one repeat of `mask` lasts, in samples."""
    top = max(mask.bit_length() - 1, 0)
    return base * 2.0 ** (top - 4)


def correlation(y, lag):
    a, b = y[:-lag], y[lag:]
    a, b = a - a.mean(), b - b.mean()
    return float(np.dot(a, b) / np.sqrt(np.dot(a, a) * np.dot(b, b) + 1e-20))


def base_period(sine, guess):
    """The note's period from the sine mask, refined over several cycles."""
    lags = np.arange(int(guess * 0.9), int(guess * 1.1))
    first = lags[np.argmax([correlation(sine, l) for l in lags])]
    cycles = int(len(sine) * 0.7 // first)
    lags = np.arange(first * cycles - cycles * 3, first * cycles + cycles * 3)
    scores = np.array([correlation(sine, l) for l in lags])
    i = int(np.argmax(scores))
    a, b, c = scores[i - 1], scores[i], scores[i + 1]
    return (lags[i] + 0.5 * (a - c) / (a - 2 * b + c)) / cycles


def refine(y, period):
    """The period as this note actually played it: the Mask's pitch wanders by up to half a
    percent from note to note, which smears a fold over many repeats."""
    repeats = int(len(y) * 0.7 // period)
    if repeats < 2:
        return period
    lags = np.arange(int(period * repeats * 0.99), int(period * repeats * 1.01) + 1)
    scores = np.array([correlation(y, l) for l in lags])
    i = int(np.clip(np.argmax(scores), 1, len(scores) - 2))
    a, b, c = scores[i - 1], scores[i], scores[i + 1]
    return (lags[i] + 0.5 * (a - c) / (a - 2 * b + c)) / repeats


def fold(y, period, points, phase):
    """The average of the last whole repeats in y (the first carries the note's onset),
    sampled at `points` positions and turned so it starts where the note began, `phase`
    samples before y does."""
    repeats = int(len(y) // period)
    offset = len(y) - 1 - repeats * period
    at = offset + (np.arange(repeats)[:, None] + np.arange(points)[None, :] / points) * period
    cycle = np.interp(at, np.arange(len(y)), y).mean(axis=0)
    return np.roll(cycle, int(round((phase + offset) % period / period * points)))


def columns(cycle):
    """Min and max of the cycle in each display column, as signed bytes scaled to its peak."""
    cycle = cycle - cycle.mean()
    peak = np.abs(cycle).max()
    parts = np.array_split(cycle / peak, COLUMNS)
    lows = np.array([p.min() for p in parts])
    highs = np.array([p.max() for p in parts])
    return np.round(np.stack([lows, highs], axis=1) * 127).astype(np.int8)


def sheet(status, table, path):
    import matplotlib

    matplotlib.use("Agg")
    import matplotlib.pyplot as plt

    fig, axes = plt.subplots(64, 8, figsize=(24, 128))
    for mask, ax in enumerate(axes.T.flatten()):
        lows, highs = table[mask, :, 0], table[mask, :, 1]
        ax.fill_between(np.arange(COLUMNS), lows, np.maximum(highs, lows + 1), lw=0)
        ax.set_ylim(-130, 130)
        ax.set_xticks([])
        ax.set_yticks([])
        note = {NOT_CAPTURED: "  not captured", SILENT: "  silent"}.get(status[mask], "")
        ax.set_title(f"{mask}  x{2.0 ** (max(mask.bit_length() - 1, 0) - 4):g}{note}", fontsize=9)
    fig.tight_layout()
    fig.savefig(path, dpi=40)


class Capture:
    """One recording of mask-capture and its log."""

    def __init__(self, wav, log):
        self.audio, self.rate = read_mono(wav)
        self.notes = read_log(log)
        self.start = int(np.flatnonzero(np.abs(self.audio) > MARKER_THRESHOLD)[0])
        sine = self.note(SINE_MASK)
        rising = np.flatnonzero(np.diff(np.sign(sine)) > 0)
        self.base = base_period(sine, float(np.median(np.diff(rising))))
        print(f"{wav}: note period {self.base:.2f} samples ({self.rate / self.base:.2f} Hz), {len(self.notes)} masks")

    def ms(self, n):
        return n * self.rate // 1000

    def note(self, mask):
        at = self.start + self.ms(self.notes[mask])
        return self.audio[at + self.ms(SKIP_MS) : at + self.ms(NOTE_ON_MS - TAIL_MS)]

    def repeats(self, mask):
        return (self.ms(NOTE_ON_MS - TAIL_MS - SKIP_MS)) / periods_of(mask, self.base)


def choose(captures, mask):
    """The lowest-pitched capture holding two repeats of the mask, else the one holding most."""
    holding = [c for c in captures if mask in c.notes and c.repeats(mask) >= 1]
    if not holding:
        return None
    two = [c for c in holding if c.repeats(mask) >= 2]
    return max(two, key=lambda c: c.base) if two else max(holding, key=lambda c: c.repeats(mask))


def main(out_dir, *files):
    captures = [Capture(wav, log) for wav, log in zip(files[::2], files[1::2])]
    status = np.zeros(MASKS, dtype=np.uint8)
    table = np.zeros((MASKS, COLUMNS, 2), dtype=np.int8)
    for mask in range(MASKS):
        capture = choose(captures, mask)
        if capture is None:
            continue
        y = capture.note(mask)
        if np.sqrt(np.mean(y**2)) < SILENT_RMS:
            status[mask] = SILENT
            continue
        period = refine(y, periods_of(mask, capture.base))
        phase = capture.ms(SKIP_MS - LATENCY_MS)
        table[mask] = columns(fold(y, period, max(COLUMNS * 4, min(int(period), 8192)), phase))
        status[mask] = CAPTURED
    counts = {name: int((status == v).sum()) for name, v in [("captured", CAPTURED), ("silent", SILENT), ("missing", NOT_CAPTURED)]}
    print(counts)
    out = Path(out_dir)
    out.mkdir(parents=True, exist_ok=True)
    (out / "masks.bin").write_bytes(status.tobytes() + table.tobytes())
    sheet(status, table, out / "masks.png")


if __name__ == "__main__":
    main(*sys.argv[1:])
