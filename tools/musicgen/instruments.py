"""Instrument voices for the stage theme. Every renderer returns a buffer of
`TOTAL` samples at `dsp.SR`: the loop plus a tail that is folded back onto the
start so reverb and ringing notes wrap around seamlessly."""

import math

import numpy as np

import score
from dsp import (
    SR,
    amp,
    ar,
    cabinet,
    filt,
    midi_hz,
    pan,
    pulse,
    saw,
    seconds,
    sweep_lowpass,
)

STEP_S = 60.0 / score.BPM / 4.0
STEP_N = STEP_S * SR
LENGTH = int(round(score.BARS * score.STEPS_PER_BAR * STEP_N))
TAIL = int(3.0 * SR)
TOTAL = LENGTH + TAIL


def at(step):
    return int(round(step * STEP_N))


def add(buffer, start, signal):
    end = min(len(buffer) if buffer.ndim == 1 else buffer.shape[-1], start + signal.shape[-1])
    if end > start:
        buffer[..., start:end] += signal[..., : end - start]


def bass_register(pc):
    """Pitch class -> MIDI note between E1 and D#2."""
    return 28 + (pc - 4) % 12


def guitar_register(pc):
    """Pitch class -> power-chord root between E2 and D#3."""
    return 40 + (pc - 4) % 12


# -- lead guitar ---------------------------------------------------------------------


def lead_events(harmony=False):
    events = []
    for bar, text in enumerate(score.LEAD):
        if harmony and bar not in score.HARMONY_BARS:
            continue
        for step, steps, note, flags in score.parse_bar(text, bar):
            if note is None:
                continue
            if harmony:
                note = score.third_below(note, score.CHORDS[bar])
            events.append((bar * score.STEPS_PER_BAR + step, steps, note, flags))
    return events


def lead_guitar(events, detune=1.0035, drive=9.0, seed=0):
    """A continuous monophonic overdriven lead: picked legato, bends, slides
    and delayed vibrato, through an amp and a speaker cabinet."""
    pitch = np.full(TOTAL, np.nan)
    gain = np.zeros(TOTAL)
    for i, (step, steps, note, flags) in enumerate(events):
        prev = events[i - 1] if i > 0 else None
        nxt = events[i + 1] if i + 1 < len(events) else None
        joined_prev = prev is not None and prev[0] + prev[1] == step
        joined_next = nxt is not None and nxt[0] == step + steps and "." not in flags
        s0 = at(step)
        length = at(step + steps) - s0
        if "." in flags:
            length = int(length * 0.6)
        t = seconds(length)
        p = np.full(length, float(note))
        if "~" in flags and joined_prev:
            glide = np.clip(t / 0.06, 0.0, 1.0)
            p = prev[2] + (note - prev[2]) * (1.0 - (1.0 - glide) ** 2)
        if "^" in flags:
            bend = np.clip(t / 0.09, 0.0, 1.0)
            p = p - 2.0 * (1.0 - bend) ** 2
        if "v" in flags or length / SR >= 0.45:
            onset = 0.02 if "v" in flags else 0.16
            depth = 0.3 * np.clip((t - onset) / 0.25, 0.0, 1.0)
            p = p + depth * np.sin(2.0 * math.pi * 5.6 * np.maximum(t - onset, 0.0))
        pitch[s0 : s0 + length] = p

        g = 0.86 + 0.14 * np.exp(-t / 0.5)
        if "~" not in flags:
            if joined_prev:
                g = g * (1.0 - 0.35 * np.exp(-t / 0.012))  # re-pick
            else:
                g = g * np.clip(t / 0.004, 0.0, 1.0)
        if not joined_next:
            release = min(length, int(0.03 * SR))
            g[length - release :] *= np.linspace(1.0, 0.0, release)
        gain[s0 : s0 + length] = g

    # Hold the pitch through rests so the oscillators never jump phase.
    valid = ~np.isnan(pitch)
    idx = np.where(valid, np.arange(TOTAL), 0)
    np.maximum.accumulate(idx, out=idx)
    pitch = pitch[idx]
    first = np.argmax(valid)
    pitch[:first] = pitch[first]
    freq = midi_hz(pitch)

    rng = np.random.default_rng(seed)
    x = (
        0.50 * saw(freq, rng.random())
        + 0.38 * saw(freq * detune, rng.random())
        + 0.12 * saw(freq * 2.0, rng.random())
    )
    y = amp(x * gain, drive=drive, bias=0.15, tight=260.0, mid_hz=1300.0, mid_db=3.5)
    y = y * np.clip(gain / 0.5, 0.0, 1.0)
    return cabinet(y, top=5200.0, presence=2800.0, presence_db=-1.5)


# -- rhythm guitars --------------------------------------------------------------------


def rhythm_hits():
    """[(step, steps, root, muted)] for the whole song."""
    hits = []
    for bar, name in enumerate(score.GUITAR):
        base = bar * score.STEPS_PER_BAR
        if name == "riff":
            for step, steps, note, muted in score.parse_riff(score.RIFF[bar], bar):
                hits.append((base + step, steps, note, muted))
            continue
        pattern = score.GUITAR_PATTERNS[name]
        root = guitar_register(score.chord_tones(score.CHORDS[bar])[0])
        starts = [i for i, ch in enumerate(pattern) if ch in "OM"]
        for k, step in enumerate(starts):
            end = starts[k + 1] if k + 1 < len(starts) else score.STEPS_PER_BAR
            hits.append((base + step, end - step, root, pattern[step] == "M"))
    return hits


def power_chord(note, length, muted, rng):
    t = seconds(length)
    x = np.zeros(length)
    for interval, weight in ((0, 1.0), (7, 0.8), (12, 0.5)):
        f = float(midi_hz(note + interval)) * (1.0 + rng.uniform(-0.0025, 0.0025))
        x += weight * saw(np.full(length, f), rng.random())
    if muted:
        x = filt(x, "lp", 850.0, 0.9)
        env = np.exp(-t / 0.085)
        drive = 14.0
    else:
        x = filt(x, "lp", 2600.0, 0.7)
        env = 0.72 + 0.28 * np.exp(-t / 0.35)
        drive = 20.0
    env = env * ar(length, 0.002, 0.012)
    y = amp(x * env * 0.5, drive=drive, bias=0.1, tight=130.0, mid_hz=700.0, mid_db=4.0)
    post = env ** 0.35 if muted else ar(length, 0.001, 0.015)
    return y * post


def rhythm_guitar(take):
    """One double-tracked take; the second plays a hair late and detuned."""
    rng = np.random.default_rng(100 + take)
    out = np.zeros(TOTAL)
    shift = int(0.004 * SR) * take
    for step, steps, note, muted in rhythm_hits():
        length = at(step + steps) - at(step)
        add(out, at(step) + shift, power_chord(note, length, muted, rng))
    out = cabinet(out, top=4300.0, presence=3400.0, presence_db=-3.0)
    # Leave a pocket for the lead melody.
    return filt(out, "peak", 1300.0, 0.9, -3.5)


# -- bass ------------------------------------------------------------------------------


def bass_notes():
    """[(step, steps, note, accent, staccato)]."""
    notes = []
    for bar, style in enumerate(score.BASS):
        base = bar * score.STEPS_PER_BAR
        if style == "riff":
            for step, steps, note, muted in score.parse_riff(score.RIFF[bar], bar):
                notes.append((base + step, steps, note - 12, 1.0 if step % 4 == 0 else 0.6, muted))
            continue
        root = bass_register(score.chord_tones(score.CHORDS[bar])[0])
        next_root = bass_register(score.chord_tones(score.CHORDS[(bar + 1) % score.BARS])[0])
        if next_root == root:
            approach = root + 12
        else:
            # Chromatic lead-in, a half step from where the next root sounds.
            approach = next_root - 1 if next_root > root else next_root + 1
        octave, fifth = root + 12, root + 7
        if style == "drive":
            line = [(root, 2), (root, 2), (root, 2), (octave, 2), (root, 2), (root, 2), (root, 2), (approach, 2)]
        elif style == "pump":
            line = [(root, 2)] * 8
        elif style == "build":
            line = [(root, 1)] * 16
        elif style == "anthem":
            line = [(root, 4), (root, 2), (octave, 2), (root, 2), (root, 2), (fifth, 2), (approach, 2)]
        elif style == "gallop":
            line = [(root, 2), (root, 1), (root, 1)] * 4
        else:
            raise ValueError(style)
        step = 0
        for note, steps in line:
            accent = 1.0 if step % 8 == 0 else 0.7
            notes.append((base + step, steps, note, accent, style in ("gallop", "build")))
            step += steps
    return notes


def bass():
    out = np.zeros(TOTAL)
    rng = np.random.default_rng(7)
    for step, steps, note, accent, short in bass_notes():
        length = at(step + steps) - at(step)
        if short:
            length = int(length * 0.75)
        t = seconds(length)
        f = np.full(length, float(midi_hz(note)))
        x = 0.65 * saw(f, rng.random()) + 0.35 * pulse(f, 0.5, rng.random())
        cutoff = 330.0 + (1500.0 + 900.0 * accent) * np.exp(-t / 0.09)
        y = sweep_lowpass(x, cutoff, q=1.1)
        env = ar(length, 0.002, 0.01) * (0.78 + 0.22 * np.exp(-t / 0.2))
        y = np.tanh(2.0 * y * env) / math.tanh(2.0)
        pick = filt(rng.standard_normal(length), "bp", 2400.0, 1.0) * np.exp(-t / 0.004) * 0.25 * accent
        add(out, at(step), y + pick)
    return filt(out, "hp", 32.0, 0.7)


# -- drums -----------------------------------------------------------------------------

METAL = (205.3, 304.4, 369.6, 522.7, 540.0, 800.0)


def kick(vel, rng):
    n = int(0.45 * SR)
    t = seconds(n)
    f = 46.0 + 120.0 * np.exp(-t / 0.028)
    body = np.sin(2.0 * math.pi * np.cumsum(f) / SR) * np.exp(-t / 0.22)
    click = filt(rng.standard_normal(n) * np.exp(-t / 0.002), "hp", 1500.0) * 0.35
    y = np.tanh(1.8 * (body + click)) / math.tanh(1.8)
    return y * vel


def snare(vel, rng):
    n = int(0.5 * SR)
    t = seconds(n)
    tone = (np.sin(2.0 * math.pi * 185.0 * t) * 0.6 + np.sin(2.0 * math.pi * 330.0 * t) * 0.3) * np.exp(-t / 0.07)
    noise = filt(filt(rng.standard_normal(n), "hp", 1200.0), "lp", 9000.0) * np.exp(-t / 0.16)
    crack = filt(rng.standard_normal(n), "bp", 3500.0, 0.8) * np.exp(-t / 0.02)
    y = tone * 0.55 + noise * 0.75 + crack * 0.4
    return np.tanh(1.5 * y) / math.tanh(1.5) * vel


def metal(n, scale, rng):
    x = np.zeros(n)
    for f in METAL:
        x += pulse(np.full(n, f * scale), 0.5, rng.random())
    return x / len(METAL)


def hat(vel, open_, rng):
    decay = 0.22 if open_ else 0.035
    n = int((decay * 5.0 + 0.01) * SR)
    t = seconds(n)
    x = 0.6 * metal(n, 1.0, rng) + 0.5 * rng.standard_normal(n)
    x = filt(filt(x, "hp", 7000.0, 0.7), "hp", 7000.0, 0.7)
    x = filt(x, "lp", 11000.0, 0.7)
    return x * np.exp(-t / decay) * ar(n, 0.0005, 0.01) * vel


def crash(vel, rng):
    n = int(2.4 * SR)
    t = seconds(n)
    channels = []
    for _ in range(2):
        x = 0.5 * metal(n, 1.35, rng) + 0.7 * rng.standard_normal(n)
        x = filt(filt(filt(x, "hp", 4500.0, 0.7), "lp", 10000.0, 0.7), "lp", 12000.0, 0.7)
        channels.append(x * np.exp(-t / 0.9) * ar(n, 0.002, 0.05) * vel)
    return np.stack(channels)


def tom(kind, vel, rng):
    n = int(0.6 * SR)
    t = seconds(n)
    base = {"h": 190.0, "m": 140.0, "l": 100.0}[kind]
    f = base * (1.0 + 0.6 * np.exp(-t / 0.04))
    body = np.sin(2.0 * math.pi * np.cumsum(f) / SR) * np.exp(-t / 0.28)
    skin = filt(rng.standard_normal(n), "hp", 300.0) * np.exp(-t / 0.05) * 0.2
    return np.tanh(1.4 * (body + skin)) / math.tanh(1.4) * vel


def drums():
    """(stereo kit, mono reverb send)."""
    rng = np.random.default_rng(42)
    out = np.zeros((2, TOTAL))
    send = np.zeros(TOTAL)
    for bar, name in enumerate(score.DRUMS):
        parts = score.DRUM_PATTERNS[name]
        base = bar * score.STEPS_PER_BAR
        for part, pattern in parts.items():
            for step, ch in enumerate(pattern):
                if ch == ".":
                    continue
                start = at(base + step)
                accent = 1.0 if step % 4 == 0 else 0.82
                if part == "kick":
                    hit = kick((1.0 if ch == "X" else 0.9) * accent, rng)
                    add(out, start, pan(hit, 0.0))
                    add(send, start, hit * 0.03)
                elif part == "snare":
                    vel = 0.28 if ch == "g" else 1.0 if ch == "X" else 0.92
                    if name == "roll":
                        vel = 0.3 + 0.7 * (step / 15.0) ** 1.4
                    hit = snare(vel, rng)
                    add(out, start, pan(hit, 0.05))
                    add(send, start, hit * 0.25)
                elif part == "hat":
                    vel = (0.55 if step % 2 == 0 else 0.4) * (0.8 + 0.2 * rng.random())
                    hit = hat(vel, ch == "o", rng)
                    add(out, start, pan(hit, 0.35))
                elif part == "tom":
                    hit = tom(ch, 0.9, rng)
                    add(out, start, pan(hit, {"h": 0.4, "m": 0.0, "l": -0.4}[ch]))
                    add(send, start, hit * 0.2)
        for step in range(score.STEPS_PER_BAR):
            if (bar, step) in score.CRASH:
                add(out, at(base + step), crash(0.45, rng))
    return out, send


# -- brass, pad and arpeggio -------------------------------------------------------------


def voicing(symbol, low):
    """Close triad voicing with the root at or above `low`, plus the octave."""
    root_pc, tones = score.chord_tones(symbol)
    root = low + (root_pc - low) % 12
    notes = sorted(root + (pc - root_pc) % 12 for pc in tones)
    return notes + [root + 12]


def brass():
    """SNES-style brass stabs: detuned saws with a snapping filter."""
    rng = np.random.default_rng(11)
    out = np.zeros((2, TOTAL))
    for bar, step, steps, symbol in score.BRASS:
        length = at(bar * 16 + step + steps) - at(bar * 16 + step) + int(0.08 * SR)
        t = seconds(length)
        for k, note in enumerate(voicing(symbol, 55)):
            f = float(midi_hz(note))
            x = sum(saw(np.full(length, f * 2.0 ** (cents / 1200.0)), rng.random()) for cents in (-7.0, 0.0, 7.0)) / 3.0
            cutoff = 700.0 + 4200.0 * np.exp(-t / 0.12) * np.clip(t / 0.015, 0.0, 1.0)
            y = sweep_lowpass(x, cutoff, q=0.9)
            env = ar(length, 0.012, 0.07) * (0.72 + 0.28 * np.exp(-t / 0.1))
            add(out, at(bar * 16 + step), pan(np.tanh(1.4 * y * env), -0.3 + 0.2 * k))
    return filt(out, "peak", 1300.0, 0.9, -2.5)


def pad():
    rng = np.random.default_rng(13)
    out = np.zeros((2, TOTAL))
    for bar in score.PAD_BARS:
        symbol = score.CHORDS[bar]
        start = at(bar * 16)
        length = at(bar * 16 + 16) - start + int(0.35 * SR)
        for channel, sign in enumerate((-1.0, 1.0)):
            x = np.zeros(length)
            for note in voicing(symbol, 48):
                f = float(midi_hz(note)) * 2.0 ** (sign * 9.0 / 1200.0)
                x += saw(np.full(length, f), rng.random())
            x = filt(filt(x, "lp", 1600.0, 0.6), "hp", 150.0, 0.7)
            x *= ar(length, 0.25, 0.35)
            add(out[channel], start, x * 0.25)
    return out


def arp():
    rng = np.random.default_rng(17)
    out = np.zeros(TOTAL)
    for bar in score.ARP_BARS:
        tones = voicing(score.CHORDS[bar], 76)
        order = tones + tones[-2:0:-1]
        for step in range(score.STEPS_PER_BAR):
            note = order[step % len(order)]
            start = at(bar * 16 + step)
            length = at(bar * 16 + step + 1) - start
            t = seconds(length)
            x = pulse(np.full(length, float(midi_hz(note))), 0.25, rng.random())
            x = filt(x, "lp", 7000.0, 0.7) * np.exp(-t / 0.06) * ar(length, 0.001, 0.008)
            add(out, start, x)
    return out
