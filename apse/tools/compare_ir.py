"""Measures reverbs from renders of the same dry hit, so Apse and Spire can be set side by side.

    python compare_ir.py <dry.wav> <wet.wav> [<wet.wav> ...] [--plot out.png]

Every wet file must be the same hit through a reverb (wet only), starting where the dry file
starts. Each is deconvolved by the dry hit into an impulse response, then measured:

- decay per octave band (EDT, T20, T30 as RT60, and the late slope from -25 to -45 dB), so a
  bass or treble multiplier on the decay shows as a ratio to 1 kHz
- echo density over time (Abel and Huang's normalized echo density: 1 is Gaussian, fully mixed),
  which is the "thickness": how fast the tail fills in
- tone: each octave's level (per hertz, so flat reads 0 dB) in the first 80 ms and in the tail
  (0.1-1.5 s), against 1 kHz, and the tail's
  spectral centroid as it decays
- stereo: L/R correlation of the tail, and the onset (pre-delay)
"""

import argparse
import math
from pathlib import Path

import numpy as np
from scipy.io import wavfile
from scipy.signal import butter, sosfiltfilt
from scipy.special import erfc

BANDS_HZ = [63, 125, 250, 500, 1000, 2000, 4000, 8000]
DENSITY_AT_MS = [5, 10, 20, 50, 100, 200, 500]
CENTROID_AT_S = [0.1, 0.5, 1.0, 2.0, 4.0]


def read(path):
    rate, data = wavfile.read(path)
    if data.dtype.kind in "iu":
        data = data.astype(np.float64) / float(np.iinfo(data.dtype).max)
    data = np.atleast_2d(data.astype(np.float64).T).T
    if data.shape[1] == 1:
        data = np.repeat(data, 2, axis=1)
    return rate, data[:, :2]


def deconvolve(wet, dry, regularization=1e-5):
    """The impulse response that takes the dry hit to the wet one, one channel."""
    n = 1 << math.ceil(math.log2(len(wet) + len(dry)))
    d, w = np.fft.rfft(dry, n), np.fft.rfft(wet, n)
    power = np.abs(d) ** 2
    h = w * np.conj(d) / (power + regularization * power.max())
    return np.fft.irfft(h, n)[: len(wet)]


def band(x, rate, hz):
    low, high = hz / math.sqrt(2), min(hz * math.sqrt(2), 0.45 * rate)
    return sosfiltfilt(butter(3, [low, high], "bandpass", fs=rate, output="sos"), x, axis=0)


def decay_curve(energy, rate):
    """Schroeder's backward integral in dB, cut where the tail meets the noise floor."""
    smooth = np.convolve(energy, np.ones(int(0.01 * rate)) / int(0.01 * rate), "same")
    floor = np.mean(energy[-len(energy) // 10 :])
    above = np.nonzero(smooth > floor * 10 ** 0.5)[0]
    end = above[-1] if len(above) else len(energy)
    edc = np.cumsum((energy[:end] - floor).clip(0)[::-1])[::-1]
    return 10 * np.log10(edc / edc[0] + 1e-30)


def fit_rt60(edc, rate, top, bottom):
    """RT60 from the straight line through the curve between two levels (dB, negative)."""
    span = np.nonzero((edc <= top) & (edc >= bottom))[0]
    if len(span) < rate * 0.005 or edc.min() > bottom:
        return float("nan")
    slope = np.polyfit(span / rate, edc[span], 1)[0]
    return -60.0 / slope


def echo_density(h, rate, window_s=0.02):
    """Normalized echo density at each sample (Abel and Huang 2006)."""
    n = int(window_s * rate) | 1
    window = np.hanning(n)
    window /= window.sum()
    sigma = np.sqrt(np.convolve(h**2, window, "same"))
    outside = (np.abs(h) > sigma).astype(np.float64)
    return np.convolve(outside, window, "same") / erfc(1 / math.sqrt(2))


def centroid(segment, rate):
    spectrum = np.abs(np.fft.rfft(segment * np.hanning(len(segment)))) ** 2
    hz = np.fft.rfftfreq(len(segment), 1 / rate)
    return float((spectrum * hz).sum() / spectrum.sum())


def measure(path, dry, rate):
    wet_rate, wet = read(path)
    assert wet_rate == rate, f"{path}: {wet_rate} Hz against the dry hit's {rate}"
    h = np.stack([deconvolve(wet[:, i], dry) for i in range(2)], axis=1)
    onset = int(np.argmax(np.abs(h).max(axis=1) > 0.1 * np.abs(h).max()))
    h = h[onset:]
    energy = (h**2).sum(axis=1)
    result = {"name": Path(path).stem, "onset_ms": 1e3 * onset / rate, "h": h, "bands": {}}
    for hz in BANDS_HZ:
        if hz * math.sqrt(2) >= 0.45 * rate:
            continue
        e = (band(h, rate, hz) ** 2).sum(axis=1)
        edc = decay_curve(e, rate)
        result["bands"][hz] = {
            "edc": edc,
            "edt": fit_rt60(edc, rate, 0, -10),
            "t20": fit_rt60(edc, rate, -5, -25),
            "t30": fit_rt60(edc, rate, -5, -35),
            "late": fit_rt60(edc, rate, -25, -45),
            "early_db": e[: int(0.08 * rate)].sum(),
            "tail_db": e[int(0.1 * rate) : int(1.5 * rate)].sum(),
        }
    for key in ("early_db", "tail_db"):
        ref = result["bands"][1000][key]
        for hz, b in result["bands"].items():
            # Per hertz, so a flat response reads 0 dB in every octave.
            b[key] = 10 * math.log10(b[key] / ref + 1e-30) - 10 * math.log10(hz / 1000)
    density = echo_density(h.mean(axis=1), rate)
    result["density"] = density
    mixed = np.nonzero(density > 0.9)[0]
    result["mixing_ms"] = 1e3 * mixed[0] / rate if len(mixed) else float("nan")
    seg = int(0.05 * rate)
    result["centroid"] = {t: centroid(h[int(t * rate) : int(t * rate) + seg].mean(axis=1), rate) for t in CENTROID_AT_S if (t * rate) + seg < len(h)}
    tail = h[int(0.1 * rate) : int(1.0 * rate)]
    result["lr_corr"] = float(np.corrcoef(tail[:, 0], tail[:, 1])[0, 1])
    result["lr_db"] = 10 * math.log10((tail[:, 0] ** 2).sum() / (tail[:, 1] ** 2).sum())
    return result


def fmt(x, digits=2):
    return "  -  " if not np.isfinite(x) else f"{x:.{digits}f}"


def report(results, rate):
    for r in results:
        b = r["bands"]
        print(f"\n== {r['name']}   onset {r['onset_ms']:.1f} ms, mixed (density > 0.9) at {fmt(r['mixing_ms'], 0)} ms, L/R corr {r['lr_corr']:.2f}, L-R {r['lr_db']:+.1f} dB")
        print("   band     EDT    T20    T30   late  T30/1k  early dB  tail dB")
        t30_1k = b[1000]["t30"]
        for hz, v in b.items():
            print(f"   {hz:>5}  {fmt(v['edt']):>5}  {fmt(v['t20']):>5}  {fmt(v['t30']):>5}  {fmt(v['late']):>5}  {fmt(v['t30'] / t30_1k):>6}  {v['early_db']:+7.1f}  {v['tail_db']:+7.1f}")
        print("   density " + "  ".join(f"{ms}ms {np.mean(r['density'][max(0, int((ms - 2.5) * rate / 1e3)) : int((ms + 2.5) * rate / 1e3)]):.2f}" for ms in DENSITY_AT_MS))
        print("   centroid " + "  ".join(f"{t}s {hz:.0f}Hz" for t, hz in r["centroid"].items()))


def plot(results, rate, out):
    import matplotlib

    matplotlib.use("Agg")
    import matplotlib.pyplot as plt

    fig, ax = plt.subplots(2, 2, figsize=(13, 9))
    for r in results:
        for hz, style in ((125, ":"), (1000, "-"), (4000, "--")):
            edc = r["bands"][hz]["edc"]
            ax[0, 0].plot(np.arange(len(edc)) / rate, edc, style, label=f"{r['name']} {hz} Hz")
        bands = list(r["bands"])
        ax[0, 1].semilogx(bands, [r["bands"][hz]["t30"] for hz in bands], "o-", label=r["name"])
        t = np.arange(len(r["density"])) / rate
        keep = t < 1.0
        ax[1, 0].semilogx(1e3 * t[keep][1:], r["density"][keep][1:], label=r["name"])
        ax[1, 1].semilogx(bands, [r["bands"][hz]["tail_db"] for hz in bands], "o-", label=f"{r['name']} tail")
        ax[1, 1].semilogx(bands, [r["bands"][hz]["early_db"] for hz in bands], "x:", label=f"{r['name']} early")
    ax[0, 0].set(title="Decay (Schroeder) at 125 Hz, 1 kHz, 4 kHz", xlabel="s", ylabel="dB", ylim=(-70, 2))
    ax[0, 1].set(title="RT60 (T30) per octave", xlabel="Hz", ylabel="s")
    ax[1, 0].set(title="Echo density (1 = fully mixed)", xlabel="ms", ylim=(0, 1.2))
    ax[1, 1].set(title="Level per octave against 1 kHz", xlabel="Hz", ylabel="dB")
    for a in ax.flat:
        a.grid(True, alpha=0.3)
        a.legend(fontsize=7)
    fig.tight_layout()
    fig.savefig(out, dpi=110)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("dry")
    parser.add_argument("wet", nargs="+")
    parser.add_argument("--plot")
    args = parser.parse_args()
    rate, dry = read(args.dry)
    dry = dry.mean(axis=1)
    results = [measure(path, dry, rate) for path in args.wet]
    report(results, rate)
    if args.plot:
        plot(results, rate, args.plot)


if __name__ == "__main__":
    main()
