"""The stage theme: an original heroic synth-rock tune in E minor, 152 BPM.

Twenty-eight bars that loop forever:

    riff (4)  ->  verse (8)  ->  pre-chorus (4)  ->  chorus (8)  ->  bridge (4)

Every bar has sixteen 16th-note steps. Melodic tokens are `NOTE:STEPS`
followed by optional articulation flags:

    ^  bend up into the note from a whole step below
    ~  slide from the previous note (no new pick attack)
    v  vibrato from the start (long notes get it automatically)
    .  staccato

`-:STEPS` is a rest. Rhythm-guitar tokens use `m` (palm-muted) or `o`
(open, ringing) after the root, e.g. `E2m:2`.
"""

import re

BPM = 152
STEPS_PER_BAR = 16

SECTIONS = [
    ("riff", ["Em", "Em", "Em", "Em"]),
    ("verse", ["Em", "C", "D", "Em", "Em", "C", "D", "B"]),
    ("pre", ["Am", "C", "D", "D"]),
    ("chorus", ["C", "D", "Bm", "Em", "C", "D", "E", "E"]),
    ("bridge", ["Am", "G", "F", "B"]),
]

CHORDS = [chord for _, bars in SECTIONS for chord in bars]
BARS = len(CHORDS)

# -- lead guitar -----------------------------------------------------------------------

LEAD = [
    # riff: the guitars and bass carry the hook; a pickup into the verse
    "-:16",
    "-:16",
    "-:16",
    "-:12 B4:2 D5:2",
    # verse
    "E5:6 D5:2 E5:2 G5:2 B5:4^",
    "A5:6~ G5:2 E5:8",
    "F#5:4 A5:4 D5:4 F#5:4",
    "E5:12v B4:2 D5:2",
    "E5:6 D5:2 E5:2 G5:2 B5:4^",
    "C6:6^ B5:2 G5:8",
    "A5:4 F#5:4 D5:4 A5:4",
    "B5:8^ A5:2 F#5:2 D#5:4",
    # pre-chorus: a rising sequence
    "E5:2 A5:2 C6:4 B5:2 A5:2 E5:4",
    "E5:2 G5:2 C6:4 D6:2 C6:2 G5:4",
    "F#5:2 A5:2 D6:4 E6:2 D6:2 A5:4",
    "A5:8v B5:1 A5:1 G5:1 F#5:1 E5:1 D5:1 E5:1 F#5:1",
    # chorus
    "G5:2 C6:5^ D6:1 E6:8",
    "D6:8 C6:2 B5:2 A5:4",
    "B5:6 A5:2 F#5:4 D6:4",
    "E6:12^ D6:2 B5:2",
    "G5:2 C6:5^ D6:1 E6:8",
    "D6:6 E6:2 F#6:8^",
    "G#5:6 B5:2 E6:8v",
    "E6:8 D6:2 B5:2 G#5:2 E5:2",
    # bridge: pedal-point shred, then a sung line back to the riff
    "A5:1 E5:1 C5:1 E5:1 A5:1 E5:1 C5:1 E5:1 B5:1 E5:1 C5:1 E5:1 C6:1 E5:1 C5:1 E5:1",
    "D6:1 D5:1 B4:1 D5:1 D6:1 D5:1 B4:1 D5:1 C6:1 D5:1 B4:1 D5:1 B5:1 D5:1 B4:1 D5:1",
    "C6:1 F5:1 C5:1 F5:1 C6:1 F5:1 C5:1 F5:1 A5:1 F5:1 C5:1 F5:1 F5:1 C5:1 A4:1 C5:1",
    "B5:4^v A5:2 F#5:2 D#5:2 F#5:2 B5:4v",
]

# Bars where a second guitar doubles the lead a diatonic third below.
HARMONY_BARS = range(16, 24)

# -- the riff (rhythm guitar roots; the bass doubles an octave down) --------------------

RIFF = [
    "E2m:2 E2m:1 E2m:1 E2m:2 E2m:1 E2m:1 G2o:2 A2o:2 E2m:2 B2o:2",
    "E2m:2 E2m:1 E2m:1 E2m:2 E2m:1 E2m:1 D3o:2 C3o:2 B2o:2 A2o:2",
    "E2m:2 E2m:1 E2m:1 E2m:2 E2m:1 E2m:1 G2o:2 A2o:2 E2m:2 D3o:2",
    "E2o:4 G2o:2 F#2o:2 E2o:2 D3o:2 B2o:4",
]

# Rhythm guitar per bar after the riff: O open hit, M palm-muted hit, '.' hold.
GUITAR_PATTERNS = {
    "verse": "O...M.M.M.M.M.M.",
    "verse_gallop": "O...M.MMM.MMM.MM",
    "pre": "O...O...O...O...",
    "build": "MMMMMMMMMMMMMMMM",
    "chorus": "O.......O.......",
    "chorus_push": "O.......M.M.MMMM",
    "bridge": "M.MMM.MMM.MMM.MM",
    "turnaround": "O...O...O...MMMM",
}
GUITAR = (
    ["riff"] * 4
    + ["verse"] * 4
    + ["verse_gallop"] * 4
    + ["pre"] * 3
    + ["build"]
    + ["chorus"] * 7
    + ["chorus_push"]
    + ["bridge"] * 3
    + ["turnaround"]
)

# Bass per bar after the riff (see instruments.bass_line).
BASS = (
    ["riff"] * 4
    + ["drive"] * 8
    + ["pump"] * 3
    + ["build"]
    + ["anthem"] * 8
    + ["gallop"] * 4
)

# Brass stabs: (bar, step, steps, chord); the riff's last hit is on B.
BRASS = [(3, 0, 4, "Em"), (3, 12, 4, "B"), (15, 0, 8, "D")]
for _bar in range(16, 24):
    BRASS += [(_bar, step, steps, CHORDS[_bar]) for step, steps in ((0, 4), (6, 2), (12, 3))]

PAD_BARS = range(16, 28)
ARP_BARS = range(12, 16)

# -- drums ------------------------------------------------------------------------------
# x hit, g ghost, X accent, c closed hat, o open hat, h/m/l high/mid/low tom.

DRUM_PATTERNS = {
    "riff": {"kick": "x.xx..xxx.x.....", "snare": "....x.......x...", "hat": "c.c.c.c.c.c.c.c."},
    "hits": {"kick": "X...x.x.x.x.X...", "snare": "....x.x.x.x.X...", "hat": "................"},
    "verse": {"kick": "x.....x.x.....x.", "snare": "....x.....g.x...", "hat": "c.c.c.c.c.c.c.c."},
    "verse_open": {"kick": "x.....x.x.....x.", "snare": "....x.....g.x...", "hat": "c.c.c.c.c.c.c.o."},
    "verse_fill": {"kick": "x.....x.x.......", "snare": "....x...xxxx....", "hat": "c.c.c.c.........", "tom": "............hmll"},
    "pre": {"kick": "x...x...x...x...", "snare": "....x.......x...", "hat": "c.o.c.o.c.o.c.o."},
    "roll": {"kick": "x...x...x...x...", "snare": "xxxxxxxxxxxxxxxx", "hat": "................"},
    "chorus": {"kick": "x.....x.x.x...x.", "snare": "....x.......x...", "hat": "c.o.c.o.c.o.c.o."},
    "chorus_fill": {"kick": "x.....x.x.......", "snare": "....x...........", "hat": "c.o.c.o.........", "tom": "........hhmmllll"},
    "bridge": {"kick": "x.x.x.x.x.x.x.x.", "snare": "....x.......x...", "hat": "cccccccccccccccc"},
    "bridge_fill": {"kick": "x.x.x.x.x.......", "snare": "....x...x.xxxxxx", "hat": "c.c.c.c.........", "tom": "................"},
}
DRUMS = (
    ["riff"] * 3
    + ["hits"]
    + ["verse", "verse_open"] * 3
    + ["verse", "verse_fill"]
    + ["pre"] * 3
    + ["roll"]
    + ["chorus"] * 7
    + ["chorus_fill"]
    + ["bridge"] * 3
    + ["bridge_fill"]
)
CRASH = {(0, 0), (3, 0), (3, 12), (4, 0), (8, 0), (12, 0), (16, 0), (18, 0), (20, 0), (22, 0), (24, 0)}

# -- parsing ----------------------------------------------------------------------------

NOTE_RE = re.compile(r"^([A-G])([#b]?)(-?\d)$")
PITCH = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}


def note_number(name):
    m = NOTE_RE.match(name)
    if not m:
        raise ValueError(f"bad note {name!r}")
    letter, accidental, octave = m.groups()
    value = PITCH[letter] + {"#": 1, "b": -1, "": 0}[accidental]
    return value + 12 * (int(octave) + 1)


def parse_bar(text, bar):
    """[(step, steps, note or None, flags)] for one bar of tokens."""
    events = []
    step = 0
    for token in text.split():
        head, _, rest = token.partition(":")
        m = re.match(r"^(\d+)(.*)$", rest)
        if not m:
            raise ValueError(f"bar {bar}: bad token {token!r}")
        steps = int(m.group(1))
        flags = m.group(2)
        note = None if head == "-" else note_number(head)
        events.append((step, steps, note, flags))
        step += steps
    if step != STEPS_PER_BAR:
        raise ValueError(f"bar {bar}: {step} steps, expected {STEPS_PER_BAR}")
    return events


def parse_riff(text, bar):
    """Riff tokens like `E2m:2` -> [(step, steps, note, muted)]."""
    events = []
    step = 0
    for token in text.split():
        head, _, steps = token.partition(":")
        muted = head.endswith("m")
        note = note_number(head[:-1])
        events.append((step, int(steps), note, muted))
        step += int(steps)
    if step != STEPS_PER_BAR:
        raise ValueError(f"riff bar {bar}: {step} steps, expected {STEPS_PER_BAR}")
    return events


CHORD_RE = re.compile(r"^([A-G][#b]?)(m?)$")


def chord_tones(symbol):
    """(root pitch class, [pitch classes of the triad])."""
    m = CHORD_RE.match(symbol)
    root_name, minor = m.groups()
    root = (PITCH[root_name[0]] + {"#": 1, "b": -1}.get(root_name[1:], 0)) % 12
    third = 3 if minor else 4
    return root, [root, (root + third) % 12, (root + 7) % 12]


def scale_for(symbol):
    """The scale the melody uses over a chord: E natural minor, except the
    dominant B (harmonic minor) and the major E lift (mixolydian)."""
    if symbol == "B":
        return [4, 6, 7, 9, 11, 0, 3]
    if symbol == "E":
        return [4, 6, 8, 9, 11, 1, 2]
    return [4, 6, 7, 9, 11, 0, 2]


def third_below(note, symbol):
    """The diatonic third below `note` in the bar's scale."""
    scale = scale_for(symbol)
    pc = note % 12
    if pc not in scale:
        return note - 4
    index = scale.index(pc)
    target = scale[(index - 2) % 7]
    return note - ((pc - target) % 12)


def check():
    for bar, text in enumerate(LEAD):
        parse_bar(text, bar)
    for bar, text in enumerate(RIFF):
        parse_riff(text, bar)
    for name, pattern in GUITAR_PATTERNS.items():
        assert len(pattern) == STEPS_PER_BAR, name
    for name, parts in DRUM_PATTERNS.items():
        for part, pattern in parts.items():
            assert len(pattern) == STEPS_PER_BAR, (name, part)
    for table in (GUITAR, BASS, DRUMS):
        assert len(table) == BARS, (len(table), BARS)
    assert len(LEAD) == BARS


def strong_beat_report():
    """Lead notes on beats that are not tones of the bar's chord. Handy when
    editing the melody: every entry should be a deliberate appoggiatura,
    passing tone or added colour (all current ones are)."""
    report = []
    for bar, text in enumerate(LEAD):
        _, tones = chord_tones(CHORDS[bar])
        for step, steps, note, _ in parse_bar(text, bar):
            if note is not None and step % 4 == 0 and note % 12 not in tones:
                report.append((bar, step, note, CHORDS[bar]))
    return report
