#!/usr/bin/env python3
"""Makes the sounds and music in assets/rush/sounds.

They stand in for Roblox's own files inside the app until those are
downloaded (crates/rustudio-core/src/stand_in_sounds.rs). Every note is played
by FluidSynth on sampled instruments from FluidR3 GM by Frank Wen (MIT). The
tunes are our own.

Needs fluidsynth, the FluidR3_GM.sf2 soundfont and ffmpeg. Usage:
  tools/rush/make_sounds.py [path/to/FluidR3_GM.sf2]
"""
import os, struct, subprocess, sys, tempfile

SF = sys.argv[1] if len(sys.argv) > 1 else "/usr/share/sounds/sf2/FluidR3_GM.sf2"
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../assets/rush/sounds")
PPQ = 480
NOTE = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}


def pitch(name):
    """'C#4' -> 61"""
    n, rest = NOTE[name[0]], name[1:]
    while rest[0] in "#b":
        n += 1 if rest[0] == "#" else -1
        rest = rest[1:]
    return n + 12 * (int(rest) + 1)


class Song:
    def __init__(self, bpm):
        self.bpm, self.ev = bpm, []

    def at(self, beat, data, order=1):
        self.ev.append((int(round(beat * PPQ)), order, bytes(data)))

    def voice(self, ch, program, volume=100, pan=64, reverb=40):
        for d in ([0xC0 | ch, program], [0xB0 | ch, 7, volume], [0xB0 | ch, 10, pan], [0xB0 | ch, 91, reverb]):
            self.at(0, d, 0)

    def note(self, ch, beat, length, p, vel=90):
        p = pitch(p) if isinstance(p, str) else p
        self.at(beat, [0x90 | ch, p, max(1, min(127, int(vel)))], 2)
        self.at(beat + length, [0x80 | ch, p, 0], 1)

    def bend(self, ch, beat, semis):
        """Bends by up to 12 semitones."""
        if not any(e[2][:1] == bytes([0xB0 | ch]) and e[2][1] == 101 for e in self.ev):
            for d in ([101, 0], [100, 0], [6, 12], [38, 0]):
                self.at(0, [0xB0 | ch] + d, 0)
        v = max(0, min(16383, int(8192 + semis / 12 * 8191)))
        self.at(beat, [0xE0 | ch, v & 127, v >> 7], 1)

    def midi(self):
        def var(n):
            out = [n & 127]
            while n > 127:
                n >>= 7
                out.append((n & 127) | 128)
            return bytes(reversed(out))

        us = int(60e6 / self.bpm)
        body, last = b"\0\xff\x51\x03" + us.to_bytes(3, "big"), 0
        for t, _, d in sorted(self.ev, key=lambda e: (e[0], e[1])):
            body += var(t - last) + d
            last = t
        body += b"\0\xff\x2f\0"
        return b"MThd" + struct.pack(">IHHH", 6, 0, 1, PPQ) + b"MTrk" + struct.pack(">I", len(body)) + body


def render(song, name, start, secs, *, rate, stereo, quality, level, fade, gain=0.6):
    with tempfile.TemporaryDirectory() as d:
        mid, wav = f"{d}/a.mid", f"{d}/a.wav"
        open(mid, "wb").write(song.midi())
        subprocess.run(["fluidsynth", "-ni", "-q", "-g", str(gain), "-r", "44100", "-F", wav, SF, mid], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        cut = f"atrim={start}:{start + secs},asetpts=PTS-STARTPTS"
        if not stereo:
            # A phone's speaker has no low end: leave out what it can't play,
            # so what it can is louder.
            cut += ",aformat=channel_layouts=mono,highpass=f=190,equalizer=f=1600:t=o:w=2:g=4"
        if fade:
            cut += f",afade=t=out:st={max(0, secs - fade)}:d={fade}"
        probe = subprocess.run(["ffmpeg", "-hide_banner", "-i", wav, "-af", cut + ",volumedetect", "-f", "null", "-"], capture_output=True, text=True).stderr
        peak = float(probe.split("max_volume:")[1].split("dB")[0])
        subprocess.run(
            ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-i", wav, "-af", f"{cut},volume={level - peak}dB", "-ar", str(rate), "-ac", "2" if stereo else "1",
             "-map_metadata", "-1", "-c:a", "libvorbis", "-q:a", str(quality), "-fflags", "+bitexact", "-flags:a", "+bitexact", f"{OUT}/{name}.ogg"], check=True)


# ── Music: eight or sixteen bars that loop without a gap ────────────────────

CHORDS = {
    "": (0, 4, 7), "m": (0, 3, 7), "7": (0, 4, 7, 10), "maj7": (0, 4, 7, 11), "m7": (0, 3, 7, 10), "dim": (0, 3, 6), "sus": (0, 5, 7), "add9": (0, 4, 7, 14),
}


def chord(sym, octave):
    root = sym[:2] if sym[1:2] in ("#", "b") else sym[:1]
    base = pitch(root + str(octave))
    return base, [base + i for i in CHORDS[sym[len(root):]]]


def voiced(sym, low):
    """The chord's notes, each moved to sit just above `low`."""
    _, ns = chord(sym, 3)
    return sorted(low + (n - low) % 12 for n in ns)


def tune(song, ch, start, text, vel):
    """'E5:1 G5:.5 -:.5' -> notes one after another."""
    t = start
    for i, tok in enumerate(text.split()):
        p, d = tok.split(":")
        d = float(d)
        if p != "-":
            song.note(ch, t, d * 0.92, p, vel + (6 if t % 1 == 0 else -4) + (i * 7) % 5)
        t += d
    return t - start


def drums(song, start, bars, pattern, beats=4):
    """pattern: {drum key: 'x..x' one bar of steps}, velocities 1-9."""
    for bar in range(bars):
        for key, line in pattern.items():
            step = beats / len(line)
            for i, c in enumerate(line):
                if c != ".":
                    song.note(9, start + bar * beats + i * step, 0.2, key, int(c) * 13 + (bar * 3 + i * 5) % 7)


KICK, SNARE, CLAP, HAT, OPEN, RIDE, CRASH, SHAKER, TAMB, STICK, RIM = 36, 38, 39, 42, 46, 51, 49, 70, 54, 37, 37


def happy(s, o):
    s.voice(0, 24, 96, 40, 30); s.voice(1, 78, 88, 74, 50); s.voice(2, 32, 104, 64, 10); s.voice(3, 12, 74, 92, 50); s.voice(9, 0, 88, 64, 25)
    prog = "C G Am F C G F G C G Am F Dm G C C".split()
    for b, c in enumerate(prog):
        t, v, (root, _) = o + b * 4, voiced(c, 60), chord(c, 2)
        for i, at in enumerate((0, 1, 1.5, 2.5, 3, 3.5)):
            for k, n in enumerate(v if at % 1 == 0 else reversed(v)):
                s.note(0, t + at + k * 0.015, 0.4, n, 78 if i in (0, 3) else 60)
        for at, n, d in ((0, root, 1.3), (1.5, root + 7, 0.5), (2, root, 0.9), (3, root + 7, 0.9)):
            s.note(2, t + at, d, n, 92)
    m = ("E5:1 G5:.5 E5:.5 C5:1 D5:.5 E5:.5 D5:1.5 B4:.5 G4:2 A4:.5 C5:.5 E5:1 D5:.5 C5:.5 A4:1 C5:1 D5:.5 C5:.5 A4:2 "
         "E5:1 G5:.5 E5:.5 C5:1 D5:.5 E5:.5 G5:1.5 A5:.5 G5:2 A5:1 G5:.5 F5:.5 E5:1 D5:1 D5:1 E5:.5 D5:.5 B4:2 "
         "C6:1 B5:.5 G5:.5 E5:1 G5:1 D5:1.5 E5:.5 D5:2 C5:.5 E5:.5 A5:1 G5:.5 E5:.5 C5:1 F5:1 E5:.5 D5:.5 C5:2 "
         "D5:1 F5:.5 A5:.5 G5:1 F5:1 E5:.5 D5:.5 B4:1 D5:1 G5:1 C5:1.5 E5:.5 G5:1 E5:1 C5:3 -:1")
    assert tune(s, 1, o, m, 84) == 64
    for b in range(8, 16):
        v = voiced(prog[b], 72)
        for i in range(8):
            s.note(3, o + b * 4 + i * 0.5, 0.4, v[(0, 1, 2, 1)[i % 4]], 58)
    drums(s, o, 16, {KICK: "7..5..7.", CLAP: "..6...6.", SHAKER: "4343434343434343", TAMB: "....4..."})


def upbeat(s, o):
    s.voice(0, 27, 88, 36, 25); s.voice(1, 80 - 16, 90, 70, 35); s.voice(2, 33, 108, 64, 8); s.voice(3, 61, 84, 84, 40); s.voice(4, 4, 80, 50, 35); s.voice(9, 0, 100, 64, 20)
    prog = "Em C G D Em C G D C D Em Em C D G B7".split()
    for b, c in enumerate(prog):
        t, v, (root, _) = o + b * 4, voiced(c, 59), chord(c, 2)
        for i, x in enumerate("7.45.45.7.45.46."):
            if x != ".":
                for n in v:
                    s.note(0, t + i * 0.25, 0.18, n, int(x) * 11)
        for n in voiced(c, 64):
            s.note(4, t, 3.8, n, 52)
        root -= 12 if root > 43 else 0
        for i in range(8):
            s.note(2, t + i * 0.5, 0.42, root + (12 if i in (3, 6) else 0), 96 if i % 2 == 0 else 80)
        if b % 4 == 3 or b >= 8 and b % 2:
            for at in (2.5, 3, 3.5):
                for n in v:
                    s.note(3, t + at, 0.3, n + 12, 86)
    m = ("B5:.5 A5:.5 G5:.5 E5:1 G5:.5 A5:1 G5:1.5 E5:.5 C5:2 B4:.5 D5:.5 G5:1 F#5:.5 G5:.5 A5:1 F#5:1.5 D5:.5 A4:2 "
         "B5:.5 A5:.5 G5:.5 E5:1 G5:.5 B5:1 C6:1.5 B5:.5 G5:2 B5:1 A5:.5 G5:.5 D5:1 G5:1 A5:3 -:1 "
         "E5:.5 G5:.5 C6:1 B5:.5 G5:.5 E5:1 F#5:.5 A5:.5 D6:1 C6:.5 A5:.5 F#5:1 G5:1.5 F#5:.5 E5:2 -:1 E5:.5 G5:.5 B5:2 "
         "C6:1 B5:1 G5:1 E5:1 D6:1 C6:1 A5:1 F#5:1 B5:1.5 A5:.5 G5:2 F#5:1 D#5:1 B4:2")
    assert tune(s, 1, o, m, 82) == 64
    drums(s, o, 16, {KICK: "8..5..7.8.5...7.", SNARE: "....8.......8..3", HAT: "6454645464546454", OPEN: "..............5."})
    s.note(9, o, 1, CRASH, 84); s.note(9, o + 32, 1, CRASH, 84)


def adventure(s, o):
    s.voice(0, 48, 92, 50, 55); s.voice(1, 73, 96, 72, 55); s.voice(2, 43, 96, 64, 35); s.voice(3, 60, 86, 84, 55); s.voice(4, 46, 84, 36, 55); s.voice(5, 47, 92, 64, 40); s.voice(9, 0, 70, 64, 40)
    prog = "D A Bm G D A G A Bm G D A Em G A A".split()
    for b, c in enumerate(prog):
        t, v, (root, _) = o + b * 4, voiced(c, 57), chord(c, 2)
        for n in v:
            s.note(0, t, 3.95, n, 66); s.note(0, t, 3.95, n + 12, 50)
        for at, d in ((0, 1.4), (1.5, 0.45), (2, 1.8)):
            s.note(2, t + at, d, root, 84)
        up = voiced(c, 62) + [n + 12 for n in voiced(c, 62)]
        for i in range(8):
            s.note(4, t + i * 0.5, 0.8, up[(0, 1, 2, 3, 4, 3, 2, 1)[i]], 62)
        s.note(5, t, 1, root, 80); s.note(5, t + 3, 0.5, root, 56); s.note(5, t + 3.5, 0.5, root, 66)
    m = ("D5:1.5 E5:.5 F#5:1 A5:1 E5:2.5 C#5:.5 E5:1 F#5:1.5 E5:.5 D5:1 B4:1 D5:3 -:1 F#5:1.5 G5:.5 A5:1 D6:1 C#6:1.5 B5:.5 A5:2 B5:1 A5:.5 G5:.5 F#5:1 G5:1 E5:3 -:1 "
         "D6:1.5 C#6:.5 B5:1 F#5:1 G5:1 A5:.5 B5:.5 D6:2 A5:1.5 G5:.5 F#5:1 D5:1 E5:3 -:1 G5:1 F#5:.5 E5:.5 B4:1 E5:1 D5:1 E5:.5 G5:.5 B5:2 A5:1.5 G5:.5 F#5:1 E5:1 A5:3 -:1")
    assert tune(s, 1, o, m, 84) == 64
    for b in range(8, 16):
        v = voiced(prog[b], 57)
        s.note(3, o + b * 4, 1.9, v[0], 78); s.note(3, o + b * 4 + 2, 1.9, v[2 if len(v) > 2 else 1], 78)
    drums(s, o, 16, {SNARE: "4.224.224.224.33", TAMB: "....3.......3..."})


def battle(s, o):
    s.voice(0, 48, 100, 46, 45); s.voice(1, 61, 100, 74, 45); s.voice(2, 43, 108, 60, 30); s.voice(3, 48, 92, 86, 50); s.voice(4, 52, 66, 64, 60); s.voice(5, 47, 112, 64, 35); s.voice(6, 116, 112, 64, 35); s.voice(9, 0, 88, 64, 35)
    prog = "Dm Dm Bb C Dm Dm Bb A Gm Gm Dm Dm Bb C A A".split()
    for b, c in enumerate(prog):
        t, v, (root, _) = o + b * 4, voiced(c, 50), chord(c, 2)
        fig = (0, 0, 12, 0, 0, 12, 0, 7) * 2
        for i, k in enumerate(fig):
            s.note(2, t + i * 0.25, 0.2, root + (0 if k == 12 else k), 100 if i % 4 == 0 else 76)
            s.note(0, t + i * 0.25, 0.2, root + 12 + (k if k != 12 else 12), 92 if i % 4 == 0 else 68)
        for n in v:
            s.note(3, t, 3.9, n + 12, 62); s.note(4, t, 3.9, n + 12, 56)
        for at, w in ((0, 118), (1.5, 88), (2, 104), (3, 92), (3.5, 100)):
            s.note(6, t + at, 0.5, 45 if at in (0, 2) else 50, w)
        s.note(5, t, 1, root, 100)
    m = ("D4:1.5 E4:.5 F4:1 A4:1 G4:.5 F4:.5 E4:1 D4:2 Bb4:1.5 A4:.5 G4:1 F4:1 G4:3 -:1 D4:1.5 E4:.5 F4:1 A4:1 D5:1.5 C5:.5 A4:2 Bb4:1 A4:.5 G4:.5 F4:1 D4:1 E4:2 C#4:1 -:1 "
         "G4:1 Bb4:1 D5:1 G5:1 F5:1 Eb5:.5 D5:.5 Bb4:2 A4:1 D5:1 F5:1 A5:1 G5:.5 F5:.5 E5:1 D5:2 D5:1.5 C5:.5 Bb4:1 F4:1 E4:1 G4:1 C5:2 C#5:2 E5:2 A4:3 -:1")
    assert tune(s, 1, o, m, 96) == 64
    drums(s, o, 16, {KICK: "8.....6.8...6...", SNARE: "..3...3...3.3343"})
    s.note(9, o, 2, CRASH, 96); s.note(9, o + 32, 2, CRASH, 96)


def relaxed(s, o):
    s.voice(0, 4, 100, 58, 45); s.voice(1, 11, 84, 78, 60); s.voice(2, 32, 100, 64, 15); s.voice(3, 24, 78, 40, 45); s.voice(4, 89, 46, 64, 60); s.voice(9, 0, 70, 64, 30)
    prog = "Fmaj7 Em7 Dm7 Cmaj7 Fmaj7 Em7 Am7 Am7".split()
    for b, c in enumerate(prog):
        t, v, (root, _) = o + b * 4, voiced(c, 57), chord(c, 2)
        for at, d, w in ((0, 2.4, 66), (2.5, 1.4, 54)):
            for k, n in enumerate(v):
                s.note(0, t + at + k * 0.02, d, n, w)
        for n in v:
            s.note(4, t, 3.95, n, 46)
        root -= 12 if root > 41 else 0
        for at, d, n in ((0, 1.8, root), (2.5, 0.4, root), (3, 0.9, root + 7)):
            s.note(2, t + at, d, n, 84)
        up = v + [v[0] + 12]
        for i, k in enumerate((0, 2, 3, 1, 2, 4, 3, 2)):
            s.note(3, t + i * 0.5 + (0.06 if i % 2 else 0), 0.9, up[min(k, len(up) - 1)] + 0, 54 + (i * 5) % 9)
    m = "-:1 C5:.5 E5:.5 A5:1.5 G5:.5 G5:1.5 E5:.5 D5:2 -:1 F5:.5 E5:.5 D5:1 A4:1 B4:1 C5:2 -:1 -:1 A5:.5 G5:.5 E5:1.5 C5:.5 D5:1.5 E5:.5 G5:2 E5:1.5 D5:.5 C5:1 A4:1 C5:3 -:1"
    assert tune(s, 1, o, m, 66) == 32
    drums(s, o, 8, {KICK: "6......46.......", RIM: "....5.......5...", HAT: "4.3.4.334.3.4.33", SHAKER: "2222222222222222"})


def spooky(s, o):
    s.voice(0, 10, 92, 78, 65); s.voice(1, 44, 76, 46, 60); s.voice(2, 43, 96, 64, 45); s.voice(3, 45, 92, 36, 50); s.voice(4, 52, 52, 64, 70); s.voice(5, 71, 88, 60, 55); s.voice(9, 0, 64, 64, 60)
    prog = "Cm Cm Ab G Cm Fm G Cm".split()
    for b, c in enumerate(prog):
        t, v, (root, _) = o + b * 4, voiced(c, 55), chord(c, 2)
        for n in v:
            s.note(1, t, 3.9, n + 12, 56); s.note(4, t, 3.9, n, 50)
        for i, k in enumerate((0, None, 1, None, 2, None, 1, 2)):
            if k is not None:
                s.note(3, t + i * 0.5, 0.4, v[k], 72)
        s.note(2, t, 1.8, root, 80); s.note(2, t + 2, 1.8, root + (6 if b % 4 == 1 else 7) - 12, 70)
    m = "G5:1 Eb5:.5 D5:.5 C5:1 F#5:1 G5:3 -:1 C6:1 Ab5:.5 G5:.5 Eb5:1 Ab5:1 G5:1 F#5:.5 G5:.5 B5:2 G5:1 Eb5:.5 D5:.5 C5:1 F#5:1 F5:1 Ab5:1 C6:2 B5:.5 Ab5:.5 F5:1 D5:1 B4:1 C5:3 -:1"
    assert tune(s, 0, o, m, 76) == 32
    tune(s, 5, o + 16, "-:4 F4:2 Ab4:1 C5:1 B4:2 G4:2 C4:3 -:1", 70)
    drums(s, o, 8, {41: "4...............", STICK: "........3.....3.", 82: "3.3.3.3."})


MUSIC = {"happy": (happy, 126, 64), "upbeat": (upbeat, 132, 64), "adventure": (adventure, 120, 64), "battle": (battle, 138, 64), "relaxed": (relaxed, 84, 32), "spooky": (spooky, 100, 32)}


# ── Effects ─────────────────────────────────────────────────────────────────

def fx(name, secs, play, level=-3.0, fade=0.15):
    s = Song(120)  # half a second a beat
    play(s)
    render(s, name, 0, secs, rate=32000, stereo=False, quality=3, level=level, fade=fade)


def ping(s):
    s.voice(0, 9, 110, 64, 25); s.voice(1, 11, 100, 64, 25)
    s.note(0, 0, 0.8, "B6", 100); s.note(1, 0, 0.8, "B5", 90); s.note(0, 0.14, 1.4, "E7", 112); s.note(1, 0.14, 1.4, "E6", 96)


def victory(s):
    s.voice(0, 56, 104, 54, 50); s.voice(1, 61, 100, 74, 50); s.voice(2, 9, 92, 64, 50); s.voice(3, 47, 110, 64, 40); s.voice(9, 0, 100, 64, 40)
    for t, d, ns in ((0, .28, "G4 C5 E5"), (.33, .28, "G4 C5 E5"), (.66, .28, "G4 C5 E5"), (1, .9, "C5 E5 G5"), (2, .6, "A4 D5 F5"), (2.66, .3, "B4 D5 G5"), (3, 2.2, "C5 E5 G5 C6")):
        for i, n in enumerate(ns.split()):
            s.note(0, t, d, n, 104); s.note(1, t, d, pitch(n) - 12, 92)
    for i, n in enumerate("C6 E6 G6 C7 E7 G7".split()):
        s.note(2, 3 + i * 0.16, 1.6, n, 96)
    s.note(3, 0, 1, "C3", 100); s.note(3, 3, 2, "C3", 120); s.note(9, 3, 2, CRASH, 100)


def hit(s):
    s.voice(0, 116, 120, 64, 15); s.voice(9, 0, 120, 64, 12)
    s.note(0, 0, 0.4, 50, 124); s.note(9, 0, 0.2, 38, 90); s.note(9, 0, 0.2, 39, 100); s.note(9, 0.02, 0.2, 41, 110)


def spring(s):
    s.voice(0, 12, 120, 64, 20); s.voice(1, 107, 90, 64, 15)
    for ch, n in ((0, "G3"), (1, "G3")):
        for i in range(40):
            k = i / 39
            s.bend(ch, i * 0.012, 12 * (1 - (1 - k) ** 2) - 2)
        s.note(ch, 0, 0.7, n, 112)
        s.note(ch, 0.16, 0.6, pitch(n) + 5, 100)


def whoosh(s):
    s.voice(0, 119, 127, 64, 30); s.voice(1, 122, 110, 64, 20)
    s.note(0, 0, 1.3, 76, 118); s.note(0, 0.3, 1.0, 84, 90)
    for i in range(50):
        k = i / 49
        s.bend(1, i * 0.03, -6 + 16 * k)
        s.at(i * 0.03, [0xB1, 11, int(127 * (1 - abs(2 * k - 0.7) ** 1.4 * 0.9)) if abs(2 * k - 0.7) < 1.07 else 0])
    s.note(1, 0, 1.4, 72, 100)


def switch(s):
    s.voice(9, 0, 120, 64, 8); s.voice(0, 115, 110, 64, 8)
    s.note(9, 0, 0.1, 37, 100); s.note(0, 0.05, 0.2, 79, 104)


def buy(s):
    s.voice(0, 9, 104, 64, 35); s.voice(1, 14, 60, 64, 35); s.voice(9, 0, 96, 64, 20)
    s.note(9, 0, 0.1, 37, 100); s.note(9, 0.06, 0.2, 54, 96); s.note(9, 0.2, 1.2, 81, 90)
    for i, n in enumerate(("E6", "G#6", "B6", "E7")):
        s.note(0, 0.18 + i * 0.13, 1.2, n, 92 + i * 6)


def slash(s):
    s.voice(0, 119, 127, 64, 15); s.voice(9, 0, 100, 64, 20); s.voice(1, 121, 90, 64, 10)
    for i in range(24):
        s.bend(0, i * 0.02, 10 - i * 0.5)
    s.note(0, 0, 0.5, 96, 127); s.note(9, 0.36, 0.3, 80, 60); s.note(9, 0.34, 0.2, 42, 80)


def unsheath(s):
    s.voice(0, 119, 120, 64, 25); s.voice(9, 0, 110, 64, 35)
    s.note(0, 0, 0.7, 91, 110); s.note(9, 0.1, 0.4, 73, 90); s.note(9, 0.42, 1.4, 81, 104); s.note(9, 0.42, 1.0, 53, 70)


def smash(s):
    s.voice(0, 116, 127, 64, 30); s.voice(1, 47, 127, 64, 30); s.voice(9, 0, 127, 64, 25)
    s.note(0, 0, 1, 43, 127); s.note(1, 0, 1, 40, 120); s.note(9, 0, 0.3, 36, 127); s.note(9, 0.01, 0.4, 41, 120); s.note(9, 0.02, 0.6, 52, 70)


def shot(s):
    s.voice(0, 117, 124, 64, 15); s.voice(1, 13, 90, 64, 15); s.voice(9, 0, 110, 64, 10)
    for ch in (0, 1):
        for i in range(24):
            s.bend(ch, i * 0.016, 12 - i)
    s.note(0, 0, 0.5, 67, 124); s.note(1, 0, 0.4, 84, 110); s.note(9, 0, 0.1, 39, 96)


def splat(s):
    s.voice(0, 117, 124, 64, 12); s.voice(1, 32, 110, 64, 10); s.voice(9, 0, 110, 64, 12)
    for ch in (0, 1):
        for i in range(30):
            s.bend(ch, i * 0.012, 6 - 18 * (i / 29) ** 0.6)
    s.note(0, 0, 0.6, 57, 118); s.note(1, 0, 0.3, 45, 100); s.note(9, 0.0, 0.2, 69, 118); s.note(9, 0.08, 0.2, 39, 74); s.note(9, 0.1, 0.2, 79, 60)


EFFECTS = {"ping": (0.9, ping), "victory": (3.4, victory), "hit": (0.4, hit), "spring": (0.6, spring), "whoosh": (0.9, whoosh), "switch": (0.25, switch), "buy": (1.1, buy),
           "slash": (0.4, slash), "unsheath": (0.9, unsheath), "smash": (0.8, smash), "shot": (0.4, shot), "splat": (0.45, splat)}

if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    for name, (secs, play) in EFFECTS.items():
        fx(name, secs, play)
    for name, (compose, bpm, beats) in MUSIC.items():
        # Played twice, and the second time is kept, so the last echo of the
        # loop is already under its first bar.
        s = Song(bpm)
        compose(s, 0)
        head = [e for e in s.ev if e[1] == 0]
        compose(s, beats)
        s.ev = head + [e for e in s.ev if e[1] != 0]
        secs = beats * 60 / bpm
        render(s, name, secs, secs, rate=32000, stereo=True, quality=0.5, level=-3.0, fade=0)
    print(sum(os.path.getsize(f"{OUT}/{f}") for f in os.listdir(OUT)) // 1024, "KB")
