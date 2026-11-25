"""
Generates the background music and sound effects for the game.

Everything is made from simple waveforms (square, triangle, noise)
so I don't need to download any assets. Output goes to assets/audio/.

Run:  python tools/gen_audio.py
"""

import math
import os
import random
import struct
import wave

RATE = 22050
OUT_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets", "audio")

random.seed(42)


# ---------------------------------------------------------------- helpers

def midi_to_freq(midi):
    return 440.0 * 2 ** ((midi - 69) / 12)


def square(phase, duty=0.5):
    return 1.0 if (phase % 1.0) < duty else -1.0


def triangle(phase):
    p = phase % 1.0
    return 4 * p - 1 if p < 0.5 else 3 - 4 * p


def noise():
    return random.uniform(-1.0, 1.0)


def save_wav(name, samples, peak=0.8):
    # normalize so the loudest sample is at `peak`
    loudest = max(abs(s) for s in samples) or 1.0
    scale = peak / loudest
    path = os.path.join(OUT_DIR, name)
    with wave.open(path, "wb") as f:
        f.setnchannels(1)
        f.setsampwidth(2)
        f.setframerate(RATE)
        frames = b"".join(struct.pack("<h", int(s * scale * 32767)) for s in samples)
        f.writeframes(frames)
    print(f"wrote {name} ({len(samples) / RATE:.2f}s)")


def add_tone(buf, start, length, freq, volume, wave_fn, decay=0.0):
    """Adds one note to the buffer. decay = how much it fades over the note."""
    first = int(start * RATE)
    count = int(length * RATE)
    attack = 0.005
    release = min(0.03, length / 3)
    for i in range(count):
        if first + i >= len(buf):
            break
        t = i / RATE
        env = 1.0
        if t < attack:
            env = t / attack
        if length - t < release:
            env *= (length - t) / release
        env *= 1.0 - decay * (t / length)
        buf[first + i] += wave_fn(freq * t) * volume * env


def sweep(length, f_start, f_end, volume, duty=0.5, noise_amount=0.0):
    """Square wave sliding from f_start to f_end (used for sound effects)."""
    out = []
    phase = 0.0
    count = int(length * RATE)
    for i in range(count):
        k = i / count
        freq = f_start + (f_end - f_start) * k
        phase += freq / RATE
        env = (1.0 - k) ** 1.5
        s = square(phase, duty) * (1 - noise_amount) + noise() * noise_amount
        out.append(s * volume * env)
    return out


# ---------------------------------------------------------------- music

BPM = 132
STEP = 60 / BPM / 4  # one 16th note
BAR = STEP * 16

# A minor scale, degree 0 = A4
SCALE = [69, 71, 72, 74, 76, 77, 79]


def degree_to_midi(degree):
    octave, index = divmod(degree, 7)
    return SCALE[index] + 12 * octave


MINOR = [0, 3, 7]
MAJOR = [0, 4, 7]

# (root midi note, chord shape) for every bar
CHORDS = [
    (45, MINOR), (41, MAJOR), (48, MAJOR), (43, MAJOR),  # Am F C G
    (45, MINOR), (41, MAJOR), (48, MAJOR), (43, MAJOR),
    (41, MAJOR), (43, MAJOR), (45, MINOR), (45, MINOR),  # F G Am Am
    (50, MINOR), (41, MAJOR), (40, MAJOR), (40, MAJOR),  # Dm F E E
]

# melody: for every bar a list of (start step, length in steps, scale degree)
MELODY = [
    [(0, 4, 4), (4, 2, 2), (6, 2, 4), (8, 4, 7), (12, 4, 6)],
    [(0, 4, 5), (4, 2, 4), (6, 2, 2), (8, 6, 0), (14, 2, 2)],
    [(0, 4, 2), (4, 2, 4), (6, 2, 6), (8, 4, 7), (12, 4, 9)],
    [(0, 6, 8), (6, 2, 7), (8, 4, 6), (12, 4, 4)],
    [(0, 4, 4), (4, 2, 2), (6, 2, 4), (8, 4, 7), (12, 4, 6)],
    [(0, 4, 5), (4, 2, 4), (6, 2, 2), (8, 6, 0), (14, 2, 2)],
    [(0, 4, 7), (4, 4, 6), (8, 4, 4), (12, 4, 2)],
    [(0, 8, 1), (8, 8, 3)],
    [(0, 2, 7), (2, 2, 7), (4, 4, 5), (8, 2, 7), (10, 2, 8), (12, 4, 9)],
    [(0, 2, 8), (2, 2, 8), (4, 4, 6), (8, 2, 8), (10, 2, 9), (12, 4, 10)],
    [(0, 8, 11), (8, 4, 9), (12, 4, 7)],
    [(0, 12, 7), (12, 4, 4)],
    [(0, 4, 3), (4, 4, 5), (8, 4, 7), (12, 4, 10)],
    [(0, 4, 9), (4, 4, 7), (8, 4, 5), (12, 4, 7)],
    [(0, 4, 8), (4, 4, 11), (8, 8, 8)],
    [(0, 12, 4)],
]


def make_music():
    buf = [0.0] * int(len(CHORDS) * BAR * RATE)

    for bar, (root, shape) in enumerate(CHORDS):
        bar_start = bar * BAR

        # bass: root and octave in 8th notes
        for step in range(0, 16, 2):
            note = root - 12 if step % 4 == 0 else root
            add_tone(buf, bar_start + step * STEP, STEP * 1.8, midi_to_freq(note), 0.35, triangle)

        # arpeggio: chord notes going up, quiet
        for step in range(16):
            note = root + 12 + shape[step % 3] + (12 if step % 6 >= 3 else 0)
            add_tone(buf, bar_start + step * STEP, STEP * 0.9, midi_to_freq(note), 0.06,
                     lambda p: square(p, 0.125), decay=0.6)

        # lead melody
        for start, length, degree in MELODY[bar]:
            add_tone(buf, bar_start + start * STEP, length * STEP * 0.95,
                     midi_to_freq(degree_to_midi(degree)), 0.16,
                     lambda p: square(p, 0.25), decay=0.4)

        # drums
        for step in range(16):
            t = bar_start + step * STEP
            first = int(t * RATE)
            if step % 8 == 0:  # kick
                for i in range(int(0.12 * RATE)):
                    k = i / (0.12 * RATE)
                    freq = 110 - 70 * k
                    buf[first + i] += math.sin(2 * math.pi * freq * i / RATE) * 0.6 * (1 - k)
            if step % 8 == 4:  # snare
                for i in range(int(0.1 * RATE)):
                    k = i / (0.1 * RATE)
                    buf[first + i] += noise() * 0.25 * (1 - k) ** 2
            if step % 2 == 0:  # hihat
                for i in range(int(0.025 * RATE)):
                    k = i / (0.025 * RATE)
                    buf[first + i] += noise() * 0.07 * (1 - k)

    save_wav("music.wav", buf, peak=0.7)


# ---------------------------------------------------------------- sound effects

def make_sound_effects():
    save_wav("shoot.wav", sweep(0.08, 900, 350, 0.5, duty=0.25))
    save_wav("hit.wav", sweep(0.07, 220, 90, 0.6, noise_amount=0.5))
    save_wav("hurt.wav", sweep(0.25, 320, 70, 0.7, noise_amount=0.3))

    pickup = sweep(0.05, 1000, 1100, 0.4, duty=0.25) + sweep(0.07, 1500, 1600, 0.4, duty=0.25)
    save_wav("pickup.wav", pickup)

    level_up = []
    for note in [72, 76, 79, 84]:  # C E G C
        length = 0.2 if note == 84 else 0.07
        freq = midi_to_freq(note)
        level_up += sweep(length, freq, freq, 0.5, duty=0.25)
    save_wav("level_up.wav", level_up)


if __name__ == "__main__":
    os.makedirs(OUT_DIR, exist_ok=True)
    make_music()
    make_sound_effects()
