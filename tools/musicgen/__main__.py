"""Render the stage theme to assets/audio/stage_theme.ogg.

    python3 tools/musicgen

Deterministic; needs numpy, scipy and soundfile.
"""

import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import numpy as np  # noqa: E402
import soundfile as sf  # noqa: E402

import dsp  # noqa: E402
import instruments as ins  # noqa: E402
import score  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
OUT = os.path.join(ROOT, "assets", "audio", "stage_theme.ogg")


def db(x):
    return 20.0 * np.log10(max(float(x), 1e-9))


def rms(x):
    return float(np.sqrt(np.mean(np.square(x))))


def active_rms(x):
    """RMS over the parts of a stem that actually play."""
    mono = x if x.ndim == 1 else x.mean(axis=0)
    level = dsp.moving_rms(mono, 0.05)
    return rms(mono[level > level.max() * 0.05])


def master_eq(x):
    """Warm, SNES-flavoured tonal balance: a little low end, a softer
    upper midrange and a rolled-off top."""
    x = dsp.filt(x, "hp", 28.0, 0.7)
    x = dsp.filt(x, "lowshelf", 120.0, 0.7, 1.5)
    x = dsp.filt(x, "peak", 1100.0, 0.8, -2.0)
    x = dsp.filt(x, "highshelf", 6000.0, 0.7, -4.0)
    return dsp.filt(x, "lp", 15000.0, 0.7)


def render():
    started = time.time()
    score.check()
    stems = {}
    stems["lead"] = ins.lead_guitar(ins.lead_events(), drive=9.0, seed=1)
    stems["harmony"] = ins.lead_guitar(ins.lead_events(harmony=True), detune=0.9968, drive=8.0, seed=2)
    stems["rhythm_l"] = ins.rhythm_guitar(0)
    stems["rhythm_r"] = ins.rhythm_guitar(1)
    stems["bass"] = ins.bass()
    stems["drums"], drum_send = ins.drums()
    stems["brass"] = ins.brass()
    stems["pad"] = ins.pad()
    stems["arp"] = ins.arp()
    print(f"rendered stems in {time.time() - started:.1f}s")
    for name, stem in stems.items():
        print(f"  {name:9s} active rms {db(active_rms(stem)):6.1f} dB  peak {db(np.abs(stem).max()):6.1f} dB")

    # Stem levels (linear gains applied to each stem as rendered).
    gain = {
        "lead": 0.34,
        "harmony": 0.15,
        "rhythm_l": 0.32,
        "rhythm_r": 0.32,
        "bass": 0.50,
        "drums": 0.62,
        "brass": 0.22,
        "pad": 0.16,
        "arp": 0.14,
    }

    mix = np.zeros((2, ins.TOTAL))
    send = drum_send * gain["drums"]

    lead = stems["lead"] * gain["lead"]
    mix += dsp.pan(lead, 0.06)
    mix += dsp.ping_pong(lead * 0.24, 3 * ins.STEP_S, feedback=0.38, repeats=4)
    send += lead * 0.16

    harmony = stems["harmony"] * gain["harmony"]
    mix += dsp.pan(harmony, -0.22)
    send += harmony * 0.16

    mix += dsp.pan(stems["rhythm_l"] * gain["rhythm_l"], -0.85)
    mix += dsp.pan(stems["rhythm_r"] * gain["rhythm_r"], 0.85)
    send += (stems["rhythm_l"] + stems["rhythm_r"]) * gain["rhythm_l"] * 0.04

    mix += dsp.pan(stems["bass"] * gain["bass"], 0.0)
    mix += stems["drums"] * gain["drums"]

    brass = stems["brass"] * gain["brass"]
    mix += brass
    send += brass.mean(axis=0) * 0.3

    pad = stems["pad"] * gain["pad"]
    mix += pad
    send += pad.mean(axis=0) * 0.35

    arp = stems["arp"] * gain["arp"]
    mix += dsp.pan(arp, 0.3)
    mix += dsp.ping_pong(arp * 0.35, 3 * ins.STEP_S, feedback=0.4, repeats=3, damp_hz=5000.0)
    send += arp * 0.3

    mix += dsp.reverb(send, dsp.reverb_ir()) * 0.55

    # Fold the ringing tail onto the start so the loop point is seamless.
    loop = mix[:, : ins.LENGTH].copy()
    loop[:, : ins.TAIL] += mix[:, ins.LENGTH :]

    loop = dsp.circular(master_eq, loop)
    loop = dsp.compress(loop, threshold_db=-17.0, ratio=2.5, makeup_db=3.0)
    loop = dsp.soft_clip(loop, 0.95)
    out = dsp.decimate(loop)
    out *= 0.89 / np.abs(out).max()
    print(f"master: {out.shape[1] / dsp.OUT_SR:.2f}s, peak {db(np.abs(out).max()):.1f} dB, "
          f"rms {db(rms(out)):.1f} dB, seam jump {np.abs(out[:, 0] - out[:, -1]).max():.4f}")
    print(f"total {time.time() - started:.1f}s")
    return out, stems


def _ogg_crc_table():
    table = []
    for i in range(256):
        r = i << 24
        for _ in range(8):
            r = ((r << 1) ^ 0x04C11DB7) if r & 0x80000000 else (r << 1)
        table.append(r & 0xFFFFFFFF)
    return table


def fix_ogg_serial(path, serial=0x464B4C44):
    """libsndfile picks a random Ogg stream serial; stamp a fixed one (and
    recompute each page's CRC) so identical audio gives identical files."""
    table = _ogg_crc_table()
    data = bytearray(open(path, "rb").read())
    pos = 0
    while pos < len(data):
        if data[pos : pos + 4] != b"OggS":
            raise ValueError(f"not an Ogg page at byte {pos}")
        segments = data[pos + 26]
        end = pos + 27 + segments + sum(data[pos + 27 : pos + 27 + segments])
        data[pos + 14 : pos + 18] = serial.to_bytes(4, "little")
        data[pos + 22 : pos + 26] = bytes(4)
        crc = 0
        for byte in data[pos:end]:
            crc = ((crc << 8) & 0xFFFFFFFF) ^ table[(crc >> 24) ^ byte]
        data[pos + 22 : pos + 26] = crc.to_bytes(4, "little")
        pos = end
    open(path, "wb").write(data)


def main():
    out, _ = render()
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    sf.write(OUT, out.T, dsp.OUT_SR, format="OGG", subtype="VORBIS", compression_level=0.25)
    fix_ogg_serial(OUT)
    decoded, rate = sf.read(OUT)
    print(f"wrote {os.path.relpath(OUT, ROOT)}: {os.path.getsize(OUT) / 1024:.0f} KiB, "
          f"{len(decoded)} frames @ {rate} Hz (rendered {out.shape[1]})")


if __name__ == "__main__":
    main()
