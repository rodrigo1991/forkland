"""Signal building blocks: band-limited oscillators, RBJ biquads, an amp and
cabinet model, reverb, delay and a bus compressor.

Everything runs at `SR`, twice the output rate, so the distortion stages
don't alias; the final mix is decimated to 44.1 kHz.
"""

import math

import numpy as np
from scipy.signal import fftconvolve, lfilter, resample_poly

SR = 88_200
OUT_SR = 44_100


def midi_hz(note):
    return 440.0 * 2.0 ** ((np.asarray(note, dtype=float) - 69.0) / 12.0)


def seconds(n):
    return np.arange(n) / SR


# -- oscillators -------------------------------------------------------------------


def _polyblep(phase, dt):
    """Band-limiting correction for a unit step at phase 0."""
    out = np.zeros_like(phase)
    dt = np.maximum(dt, 1e-12)
    m = phase < dt
    x = phase[m] / dt[m]
    out[m] = x + x - x * x - 1.0
    m = phase > 1.0 - dt
    x = (phase[m] - 1.0) / dt[m]
    out[m] = x * x + x + x + 1.0
    return out


def phase_of(freq, start=0.0):
    """Running phase (cycles, wrapped to [0, 1)) for a frequency curve."""
    freq = np.broadcast_to(np.asarray(freq, dtype=float), np.shape(freq))
    return (start + np.cumsum(freq / SR)) % 1.0


def saw(freq, start=0.0):
    freq = np.asarray(freq, dtype=float)
    phase = phase_of(freq, start)
    return 2.0 * phase - 1.0 - _polyblep(phase, freq / SR)


def pulse(freq, duty=0.5, start=0.0):
    """Band-limited pulse as the difference of two saws."""
    freq = np.asarray(freq, dtype=float)
    dt = freq / SR
    a = phase_of(freq, start)
    b = (a + duty) % 1.0
    sa = 2.0 * a - 1.0 - _polyblep(a, dt)
    sb = 2.0 * b - 1.0 - _polyblep(b, dt)
    return (sa - sb) * 0.5


# -- filters -----------------------------------------------------------------------


def biquad(kind, f0, q=0.707, gain_db=0.0):
    f0 = min(max(f0, 10.0), SR * 0.45)
    w0 = 2.0 * math.pi * f0 / SR
    cs = math.cos(w0)
    alpha = math.sin(w0) / (2.0 * q)
    a_lin = 10.0 ** (gain_db / 40.0)
    if kind == "lp":
        b = [(1 - cs) / 2, 1 - cs, (1 - cs) / 2]
        a = [1 + alpha, -2 * cs, 1 - alpha]
    elif kind == "hp":
        b = [(1 + cs) / 2, -(1 + cs), (1 + cs) / 2]
        a = [1 + alpha, -2 * cs, 1 - alpha]
    elif kind == "bp":
        b = [alpha, 0.0, -alpha]
        a = [1 + alpha, -2 * cs, 1 - alpha]
    elif kind == "peak":
        b = [1 + alpha * a_lin, -2 * cs, 1 - alpha * a_lin]
        a = [1 + alpha / a_lin, -2 * cs, 1 - alpha / a_lin]
    elif kind == "lowshelf" or kind == "highshelf":
        sq = 2.0 * math.sqrt(a_lin) * alpha
        if kind == "lowshelf":
            b = [a_lin * ((a_lin + 1) - (a_lin - 1) * cs + sq), 2 * a_lin * ((a_lin - 1) - (a_lin + 1) * cs),
                 a_lin * ((a_lin + 1) - (a_lin - 1) * cs - sq)]
            a = [(a_lin + 1) + (a_lin - 1) * cs + sq, -2 * ((a_lin - 1) + (a_lin + 1) * cs),
                 (a_lin + 1) + (a_lin - 1) * cs - sq]
        else:
            b = [a_lin * ((a_lin + 1) + (a_lin - 1) * cs + sq), -2 * a_lin * ((a_lin - 1) + (a_lin + 1) * cs),
                 a_lin * ((a_lin + 1) + (a_lin - 1) * cs - sq)]
            a = [(a_lin + 1) - (a_lin - 1) * cs + sq, 2 * ((a_lin - 1) - (a_lin + 1) * cs),
                 (a_lin + 1) - (a_lin - 1) * cs - sq]
    else:
        raise ValueError(kind)
    b = np.array(b) / a[0]
    a = np.array(a) / a[0]
    return b, a


def filt(x, kind, f0, q=0.707, gain_db=0.0):
    b, a = biquad(kind, f0, q, gain_db)
    return lfilter(b, a, x, axis=-1)


def sweep_lowpass(x, cutoff, q=0.8, block=64):
    """Low-pass whose cutoff follows the `cutoff` curve (filter envelopes)."""
    y = np.empty_like(x)
    zi = np.zeros(2)
    for i in range(0, len(x), block):
        b, a = biquad("lp", float(cutoff[i]), q)
        y[i : i + block], zi = lfilter(b, a, x[i : i + block], zi=zi)
    return y


# -- envelopes ---------------------------------------------------------------------


def ar(n, attack=0.003, release=0.012, hold_to=None):
    """Linear attack, flat sustain, linear release ending at sample n."""
    env = np.ones(n)
    na = max(1, int(attack * SR))
    nr = max(1, int(release * SR))
    env[: min(na, n)] = np.linspace(0.0, 1.0, min(na, n), endpoint=False)
    if nr < n:
        env[n - nr :] *= np.linspace(1.0, 0.0, nr)
    return env


# -- guitar amp ----------------------------------------------------------------------


def amp(x, drive, bias=0.12, tight=140.0, mid_hz=900.0, mid_db=5.0):
    """Pre-EQ, asymmetric soft clipping (even + odd harmonics)."""
    x = filt(x, "hp", tight, 0.7)
    x = filt(x, "peak", mid_hz, 0.8, mid_db)
    y = np.tanh(drive * x + bias) - math.tanh(bias)
    return y / math.tanh(drive * 0.8 + bias)


def cabinet(x, top=4800.0, low=95.0, presence=2600.0, presence_db=-2.5, mud=380.0, mud_db=-3.0):
    """A 4x12-ish speaker: steep top roll-off, trimmed lows and mud."""
    x = filt(x, "hp", low, 0.7)
    x = filt(x, "peak", mud, 0.9, mud_db)
    x = filt(x, "peak", presence, 1.2, presence_db)
    x = filt(x, "lp", top, 0.75)
    x = filt(x, "lp", top * 1.15, 0.6)
    return x


# -- space ---------------------------------------------------------------------------


def reverb_ir(length=1.7, decay=1.35, seed=3, damp_hz=5200.0):
    """A stereo plate-ish impulse response: early taps plus a decaying,
    progressively darker noise tail."""
    n = int(length * SR)
    rng = np.random.default_rng(seed)
    t = seconds(n)
    irs = []
    for channel in range(2):
        noise = rng.standard_normal(n)
        env = np.exp(-6.9 * t / decay)
        bright = noise * env
        dark = filt(noise, "lp", damp_hz * 0.35, 0.7) * env
        mix = np.clip(t / length, 0, 1)
        tail = bright * (1 - mix) + dark * mix
        tail = filt(tail, "lp", damp_hz, 0.7)
        tail[: int(0.012 * SR)] = 0.0  # pre-delay
        for k, (delay, gain) in enumerate(((0.013, 0.5), (0.021, 0.35), (0.029, 0.3), (0.037, 0.22))):
            tap = int((delay + 0.003 * channel * (k % 2)) * SR)
            tail[tap] += gain * (1 if (k + channel) % 2 else -1)
        irs.append(tail / np.sqrt(np.sum(tail ** 2)))
    return np.stack(irs)


def reverb(send, ir):
    """Convolve a mono send with the stereo impulse response."""
    return np.stack([fftconvolve(send, ir[c])[: len(send)] for c in range(2)])


def ping_pong(x, delay_s, feedback=0.35, repeats=4, damp_hz=3500.0):
    """Stereo echo bouncing left/right, each repeat darker."""
    n = len(x)
    out = np.zeros((2, n))
    tap = int(delay_s * SR)
    wet = x.copy()
    for k in range(1, repeats + 1):
        wet = filt(wet, "lp", damp_hz, 0.7)
        shift = tap * k
        if shift >= n:
            break
        gain = feedback ** k
        side = k % 2
        out[side, shift:] += wet[: n - shift] * gain
        out[1 - side, shift:] += wet[: n - shift] * gain * 0.25
    return out


def pan(x, position):
    """Constant-power pan, position -1 (left) .. 1 (right)."""
    angle = (position + 1.0) * math.pi / 4.0
    return np.stack([x * math.cos(angle), x * math.sin(angle)])


# -- mastering -----------------------------------------------------------------------


def moving_rms(x, window_s):
    w = max(1, int(window_s * SR))
    padded = np.pad(x * x, (w, w), mode="wrap")
    kernel = np.ones(w) / w
    return np.sqrt(np.convolve(padded, kernel, mode="same")[w:-w] + 1e-12)


def compress(stereo, threshold_db=-14.0, ratio=3.0, window_s=0.03, smooth_s=0.08, makeup_db=4.0):
    """Gentle bus compression driven by the (loop-wrapped) RMS level."""
    level = moving_rms(stereo.mean(axis=0), window_s)
    level_db = 20.0 * np.log10(level)
    over = np.maximum(0.0, level_db - threshold_db)
    gain_db = -over * (1.0 - 1.0 / ratio) + makeup_db
    w = max(1, int(smooth_s * SR))
    padded = np.pad(gain_db, (w, w), mode="wrap")
    gain_db = np.convolve(padded, np.ones(w) / w, mode="same")[w:-w]
    return stereo * 10.0 ** (gain_db / 20.0)


def circular(fn, x, warm_s=1.0):
    """Run a causal process over a loop as if it had been playing forever:
    warm it up on the loop's own ending first."""
    warm = int(warm_s * SR)
    y = fn(np.concatenate([x[..., -warm:], x], axis=-1))
    return y[..., warm:]


def soft_clip(x, ceiling=0.95):
    return np.tanh(x / ceiling) * ceiling


def decimate(stereo):
    """Halve the sample rate, treating the signal as a loop at the edges."""
    pad = 2048
    wrapped = np.concatenate([stereo[:, -pad:], stereo, stereo[:, :pad]], axis=1)
    down = resample_poly(wrapped, 1, 2, axis=1)
    return down[:, pad // 2 : pad // 2 + stereo.shape[1] // 2]
