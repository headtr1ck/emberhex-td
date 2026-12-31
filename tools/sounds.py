# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""Makes every sound and all the music: `uv run tools/sounds.py [name ...]` (needs ffmpeg).

What hits, breaks, burns or screams is layered from recordings (tools/samples, all CC0, see the
CREDITS there) and from tones; the music is made of nothing but sums. Each sound has its own chance,
so making one again changes none of the others."""
import subprocess
import sys
import tempfile
import zlib
from functools import cache
from pathlib import Path

import numpy as np
from scipy.io import wavfile
from scipy.signal import butter, sosfilt

ROOT = Path(__file__).resolve().parents[1]
OUT, SAMPLES = ROOT / "assets/sounds", ROOT / "tools/samples"
RATE = 44100
rng = np.random.default_rng(11)


def t(seconds):
    return np.arange(int(seconds * RATE)) / RATE


def tone(freq, seconds, shape="sine"):
    f = np.broadcast_to(np.asarray(freq, float), t(seconds).shape)
    p = np.cumsum(f) / RATE
    if shape == "sine":
        return np.sin(2 * np.pi * p)
    if shape == "square":
        return np.tanh(4 * np.sin(2 * np.pi * p))
    return 2 * (p % 1) - 1  # saw


def bell(freq, seconds, bright=2.0, ratio=3.5):
    """A struck thing: one tone bends another, less and less."""
    n = t(seconds)
    return np.sin(2 * np.pi * freq * n + bright * np.exp(-n * 7) * np.sin(2 * np.pi * freq * ratio * n))


def sweep(a, b, seconds, bend=1.0):
    x = np.linspace(0, 1, len(t(seconds))) ** bend
    return a * (b / a) ** x


def noise(seconds, low=None, high=None):
    return band(rng.standard_normal(len(t(seconds))), low, high)


def band(x, low=None, high=None):
    if low:
        x = sosfilt(butter(2, low, "high", fs=RATE, output="sos"), x, axis=0)
    if high:
        x = sosfilt(butter(2, high, "low", fs=RATE, output="sos"), x, axis=0)
    return x


def fade(x, attack, decay):
    n = np.arange(len(x)) / RATE
    env = np.minimum(1, n / max(attack, 1e-4)) * np.exp(-n / decay)
    return x * env * np.minimum(1, (len(x) - np.arange(len(x))) / (0.01 * RATE))


def mix(*parts):
    out = np.zeros(max(int(at * RATE) + len(x) for at, x in parts))
    for at, x in parts:
        i = int(at * RATE)
        out[i : i + len(x)] += x
    return out


@cache
def recorded(name):
    raw = subprocess.run(["ffmpeg", "-loglevel", "error", "-i", SAMPLES / f"{name}.ogg", "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-"], capture_output=True, check=True).stdout
    x = np.frombuffer(raw, np.float32).astype(float)
    begins = np.argmax(np.abs(x) > 0.03 * np.abs(x).max())
    return x[max(0, begins - 60) :]


def take(name, pitch=1.0, long=None, start=0.0, low=None, high=None, back=False):
    """A recording, faster or slower, cut to length, at full strength."""
    x = recorded(name)[int(start * RATE) :]
    x = np.interp(np.arange(0, len(x) - 1, pitch), np.arange(len(x)), x)
    if long and len(x) > long * RATE:
        x = x[: int(long * RATE)] * np.minimum(1, (long - t(long)) / (0.45 * long))[: int(long * RATE)]
    x = band(x, low, high)
    return (x[::-1] if back else x) / (np.abs(x).max() + 1e-9)


def room(x, seconds, wet):
    """What a large, hard place adds, not the same on both sides. Gives left and right."""
    if x.ndim == 1:
        x = np.stack([x, x], 1)
    tail = rng.standard_normal((len(t(seconds)), 2)) * np.exp(-t(seconds) / (seconds / 5))[:, None]
    tail = band(tail, 220, 5200)
    tail[: int(0.012 * RATE)] *= 0.2
    n = len(x) + len(tail)
    w = np.fft.irfft(np.fft.rfft(x, n, axis=0) * np.fft.rfft(tail, n, axis=0), n, axis=0)
    w *= np.abs(x).max() / (np.abs(w).max() + 1e-9)
    return np.pad(x, ((0, len(tail)), (0, 0))) * (1 - 0.5 * wet) + w * wet


def loudness(x):
    """Of the loudest tenth of a second, with the lows counting less, as ears have it."""
    x = band(x if x.ndim == 1 else x.mean(1), 160, 9000)
    e = np.convolve(x**2, np.ones(RATE // 10) / (RATE // 10), "same")
    return np.sqrt(e.max() + 1e-12)


def write(name, x, quality):
    with tempfile.NamedTemporaryFile(suffix=".wav") as f:
        wavfile.write(f.name, RATE, (np.clip(x, -1, 1) * 32767).astype(np.int16))
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", f.name, "-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact", "-c:a", "libvorbis", "-q:a", str(quality), str(OUT / f"{name}.ogg")], check=True)


def finish(x, wet=0.0, seconds=0.8, drive=1.4):
    """Room, some warmth, all sounds equally loud, and no peak too high."""
    x = band(x, 28)
    x = x / (np.abs(x).max() + 1e-9)
    if wet:
        x = room(x, seconds, wet)
    x = np.tanh(x * drive)
    x = x * 0.20 / loudness(x)
    top = np.abs(x).max()
    if top > 0.97:
        x = 0.97 * np.tanh(x / 0.97 * 1.1)
    # nothing at the end that nobody hears
    level = np.abs(x) if x.ndim == 1 else np.abs(x).max(1)
    ends = len(level) - np.argmax(level[::-1] > 0.0015)
    x = x[:ends]
    out = np.minimum(1, (len(x) - np.arange(len(x))) / (0.02 * RATE))
    return x * (out if x.ndim == 1 else out[:, None])


def crackle(seconds, often=0.93, low=900):
    n = len(t(seconds))
    gate = np.repeat(rng.random(n // 40 + 1) > often, 40)[:n]
    return band(noise(seconds, 1000) * gate, low) * 3 + 0.35 * tone(100 + 45 * np.sign(np.sin(2 * np.pi * 53 * t(seconds))), seconds, "saw") * gate


def thump(a, b, seconds, decay):
    return fade(tone(sweep(a, b, seconds, 0.45), seconds), 0.001, decay)


def shimmer(count, low, high, spread, seconds, decay):
    return mix(*[(rng.random() * spread, fade(bell(f, seconds, 1.0, 2.76), 0.002, decay * rng.uniform(0.6, 1.3)) * rng.uniform(0.3, 1)) for f in rng.uniform(low, high, count)])


# name: (how many of it there are, how to make the one with number v)
EFFECTS = {
    # ── the interface ──
    "tap": (1, lambda v: finish(mix((0, take("sfx100v2_switch_02", 1.3, 0.09) * 0.7), (0, fade(tone(sweep(700, 1050, 0.05), 0.05), 0.002, 0.018) * 0.6)))),
    "type": (3, lambda v: finish(fade(tone(1500 + 170 * v, 0.03), 0.002, 0.008) + 0.25 * fade(noise(0.03, 3000), 0.001, 0.004))),
    "open": (1, lambda v: finish(mix((0, take("terminal_08", 0.9, 0.2) * 0.4), (0, fade(tone(sweep(280, 860, 0.16), 0.16), 0.01, 0.06)), (0.05, fade(bell(1290, 0.25, 1), 0.003, 0.05) * 0.5)), 0.15, 0.4)),
    "refuse": (1, lambda v: finish(band(mix((0, fade(tone(165, 0.12, "square"), 0.003, 0.05)), (0.11, fade(tone(124, 0.2, "square"), 0.003, 0.08))), None, 1800))),
    "build": (2, lambda v: finish(mix((0, take("impactMetal_000", 0.9 + 0.1 * v)), (0.01, take("sfx100v2_metal_hit_01", 0.8 + 0.12 * v, 0.5) * 0.8), (0, thump(130, 45, 0.3, 0.09)), (0.11, take("tools_02", 1.15, 0.3) * 0.35), (0.12, fade(tone(sweep(300, 720, 0.24), 0.24, "saw"), 0.05, 0.09) * 0.16), (0.32, fade(bell(1174, 0.5, 1.2), 0.002, 0.12) * 0.35)), 0.2, 0.6)),
    "upgrade": (1, lambda v: finish(mix((0, take("teleport_01", 0.8) * 0.5), (0.02, take("metal_05", 1.1, 0.4) * 0.3), *[(0.05 + i * 0.065, fade(bell(f, 0.9, 1.6), 0.002, 0.2) * (0.6 + 0.1 * i)) for i, f in enumerate((440, 587, 659, 880, 1174))]), 0.3, 1.0)),
    "sell": (1, lambda v: finish(mix((0, take("sfx100v2_items_02", 0.9, 0.4) * 0.5), *[(i * 0.06, fade(bell(f, 0.4, 1.2), 0.002, 0.09)) for i, f in enumerate((880, 659, 440))]), 0.2, 0.6)),
    "gather": (4, lambda v: finish(mix((0, fade(bell((1318, 1568, 1760, 2093)[v], 0.35, 1.0, 2.76), 0.002, 0.07)), (0, fade(noise(0.08, 5000), 0.004, 0.02) * 0.15)), 0.25, 0.5)),
    "star": (1, lambda v: finish(mix((0, take("sfx100v2_glass_01", 1.2) * 0.25), *[(i * 0.03, fade(bell(f, 1.0, 1.8), 0.002, 0.25)) for i, f in enumerate((880, 1318, 1760))]), 0.35, 1.0)),
    # ── the towers ──
    "pulse": (4, lambda v: finish(mix((0, take(("laserSmall_000", "laserSmall_003", "laserSmall_000", "laserSmall_003")[v], (1.15, 1.25, 1.3, 1.1)[v], 0.17) * 0.8), (0, take("shoot_01", 1.5, 0.1) * 0.5), (0, fade(tone(sweep(1700 - 90 * v, 260, 0.11, 0.5), 0.11, "saw"), 0.001, 0.025) * 0.45)))),
    "mortar": (3, lambda v: finish(mix((0, take("impactMetal_001", 1.0 + 0.12 * v) * 0.9), (0, take("shoot_01", 0.55 + 0.06 * v) * 0.8), (0, thump(170, 48, 0.4, 0.1) * 1.1), (0.01, fade(noise(0.3, 90, 900), 0.002, 0.06) * 0.8)), 0.25, 0.7)),
    "burst": (4, lambda v: finish(mix((0, take(("explosionCrunch_000", "explosionCrunch_001", "explosionCrunch_003", "explosionCrunch_002")[v], 1.35, 0.8, 0.22 if v == 3 else 0.0)), (0, thump(105, 34, 0.5, 0.13) * 0.9), (0.03, take("sfx100v2_stones_01", 1.1) * 0.12)), 0.2, 0.7)),
    "burst_big": (3, lambda v: finish(mix((0, take("explosionCrunch_004", 1.05 - 0.08 * v, 1.7)), (0, take("explosion_01", 0.9 + 0.07 * v, 1.6) * 0.8), (0, take("explosionCrunch_001", 0.85) * 0.6), (0, thump(80, 23, 1.2, 0.35) * 1.2), (0.12, take("sfx100v2_stones_03", 0.8) * 0.16), (0.3, take("sfx100v2_stones_01", 0.9) * 0.10)), 0.35, 1.5, 1.8)),
    "flak": (3, lambda v: finish(mix((0, take("shot_02", 1.0 + 0.1 * v, 0.2)), (0, take("shoot_01", 1.15 + 0.1 * v) * 0.8), (0.0, thump(260, 80, 0.15, 0.04) * 0.7), (0.13, take("explosionCrunch_000", 2.1, 0.25) * 0.3)))),
    "rail": (2, lambda v: finish(mix((0, take("laserLarge_003", 0.85 + 0.08 * v)), (0, take("laserLarge_000", 1.2) * 0.5), (0, fade(tone(sweep(4600, 150, 0.4, 0.3), 0.4, "saw"), 0.001, 0.07) * 0.6), (0, thump(140, 40, 0.5, 0.12)), (0.03, take("metal_05", 0.7, 0.7) * 0.16)), 0.35, 1.2)),
    "tesla": (3, lambda v: finish(mix((0, fade(crackle(0.4, 0.80), 0.001, 0.10)), (0, take("noise_02", 0.9 + 0.1 * v, 0.3) * 0.35), (0, take("shot_01", 1.3, 0.12) * 0.5), (0, thump(220, 60, 0.2, 0.05) * 0.5)), 0.2, 0.6)),
    "rocket": (3, lambda v: finish(mix((0, take("rocket_01", 1.5 + 0.12 * v, 0.9, 0.2) * 0.8), (0, take("sfx100v2_air_02", 0.8 + 0.08 * v, 0.7) * 0.5), (0, fade(noise(0.7, 250, 2600), 0.02, 0.2) * 0.5)), 0.15, 0.6)),
    "glob": (3, lambda v: finish(mix((0, take(("spit_03", "spit_01", "spit_03")[v], 0.75 + 0.07 * v) * 0.7), (0.02, take("burble_02", 0.9 + 0.1 * v, 0.45) * 0.7), (0, fade(tone(sweep(380, 110, 0.22) * (1 + 0.15 * np.sin(2 * np.pi * 26 * t(0.22))), 0.22), 0.004, 0.08) * 0.5)))),
    "freeze": (2, lambda v: finish(mix((0, take("glass_04", 0.9 + 0.12 * v) * 0.5), (0.05, take("sfx100v2_glass_06", 1.1) * 0.3), (0, shimmer(14, 1700, 5000, 0.2, 0.9, 0.16) * 0.35), (0, fade(noise(0.6, 2600), 0.015, 0.16) * 0.4), (0, thump(300, 120, 0.2, 0.06) * 0.4)), 0.4, 1.1)),
    "lay": (2, lambda v: finish(mix((0, take("switch_01", 0.9 + 0.1 * v) * 0.8), (0, take("impactMetal_004", 1.6) * 0.4), (0.10, fade(tone(1180, 0.06), 0.002, 0.02) * 0.4)))),
    "drone": (3, lambda v: finish(mix((0, take("laserRetro_004", 1.8 + 0.15 * v, 0.1)), (0, take("shoot_01", 2.1, 0.06) * 0.5)))),
    "beam": (1, lambda v: finish(fade(band(tone(196 + 5 * np.sin(2 * np.pi * 9 * t(0.7)), 0.7, "saw") * 0.5 + tone(393, 0.7) * 0.5 + tone(589.5, 0.7) * 0.2, 120, 2600) + crackle(0.7, 0.93) * 0.06 + noise(0.7, 3500) * 0.06, 0.09, 0.6))),
    "flame": (2, lambda v: finish(fade(take("thrusterFire_003", 1.3, 0.8, 1.0 + v) * 0.5 + noise(0.8, 160, 2400)[: int(0.8 * RATE)] * (0.30 + 0.12 * np.sin(2 * np.pi * 13 * t(0.8) + 2 * np.sin(2 * np.pi * 3.1 * t(0.8)))), 0.08, 0.5))),
    # ── the creatures ──
    "die": (5, lambda v: finish(mix((0, take(("qubodupImpactMeat02", "qubodupImpactMeat01", "qubodupImpactMeat02", "qubodupImpactMeat01", "eat_04")[v], (1.25, 1.35, 1.5, 1.2, 0.9)[v], 0.3)), (0.0, take(("bug_04", "alien_05", "bug_02", "monster_05", "alien_01")[v], (0.8, 0.6, 0.9, 1.3, 0.8)[v], 0.35) * 0.45), (0, thump(190, 60, 0.15, 0.04) * 0.5)))),
    "die_glass": (4, lambda v: finish(mix((0, take(("sfx100v2_glass_02", "sfx100v2_glass_03", "sfx100v2_glass_05", "sfx100v2_glass_06")[v], 0.95 + 0.05 * v)), (0.0, take("glass_03", 0.8 + 0.1 * v) * 0.4), (0.0, take("sfx100v2_stones_02", 1.2, 0.3) * 0.35), (0, fade(bell(1245 - 110 * v, 0.6, 2.5, 2.76), 0.001, 0.12) * 0.3)), 0.2, 0.7)),
    "die_big": (1, lambda v: finish(mix((0, take("scream_02", 0.42, 2.0) * 0.6), (0, take("monster_01", 0.5) * 0.8), (0.05, take("roar_03", 0.45) * 0.7), (0.5, take("qubodupImpactMeat01", 0.6) * 0.7), (1.0, take("explosionCrunch_004", 0.8) * 1.2), (1.0, take("explosion_01", 0.75)), (1.0, thump(75, 21, 1.5, 0.45) * 1.5), (1.15, take("sfx100v2_stones_03", 0.7) * 0.2)), 0.4, 2.0, 1.8)),
    "boss": (1, lambda v: finish(mix((0, fade(band(tone(sweep(64, 38, 2.4) * (1 + 0.15 * np.sin(2 * np.pi * 19 * t(2.4)) + 0.08 * band(rng.standard_normal(len(t(2.4))), None, 30)), 2.4, "saw"), 50, 1100), 0.25, 1.0)), (0.1, take("monster_01", 0.38) * 0.7), (0.15, take("roar_03", 0.33) * 0.7), (0.0, take("lowFrequency_explosion_000", 0.8) * 0.8), (0, take("gong_02", 0.5) * 0.4)), 0.45, 2.2, 1.7)),
    "stamp": (2, lambda v: finish(mix((0, take("lowFrequency_explosion_001", 0.9)), (0, take("slam_03", 0.7 + 0.08 * v)), (0, take("qubodupImpactStone", 0.6)), (0, thump(72, 21, 0.9, 0.25) * 1.3), (0.06, take("sfx100v2_stones_01", 0.7) * 0.25)), 0.3, 1.2, 1.7)),
    "shield": (2, lambda v: finish(mix((0, take("forceField_002", 1.5 + 0.15 * v)), (0.02, take("sfx100v2_glass_05", 1.3) * 0.25), (0, fade(tone(sweep(420, 940, 0.4), 0.4), 0.05, 0.16) * 0.4)), 0.35, 0.9)),
    "drain": (2, lambda v: finish(mix((0, fade(crackle(0.55, 0.85) * np.linspace(1, 0.3, len(t(0.55))), 0.01, 0.25) * 0.7), (0, fade(tone(sweep(620, 70, 0.6, 0.7), 0.6, "saw"), 0.01, 0.3) * 0.5), (0, take("teleport_01", 0.75 + 0.08 * v) * 0.6)), 0.25, 0.8)),
    "rise": (2, lambda v: finish(mix((0, take("sfx100v2_stones_03", 0.8 + 0.1 * v) * 0.5), (0.05, take("glass_04", 0.7, back=True) * 0.6), (0.1, take("sfx100v2_glass_03", 0.8, back=True) * 0.6), (0.2, fade(tone(sweep(110, 260, 0.7), 0.7, "saw"), 0.4, 0.5) * 0.25)), 0.3, 0.9)),
    "shed": (1, lambda v: finish(mix((0, take("explosionCrunch_001", 0.9)), (0, take("sfx100v2_glass_02", 0.6)), (0.04, take("sfx100v2_glass_03", 0.75) * 0.9), (0.10, take("sfx100v2_glass_05", 0.7) * 0.7), (0.0, take("glass_05", 0.6) * 0.6), (0, thump(90, 28, 0.9, 0.25))), 0.4, 1.6, 1.7)),
    "close": (1, lambda v: finish(mix((0, take("explosionCrunch_003", 0.9, 1.2, back=True) * 0.5), (0, take("forceField_001", 0.7)), (0.9, take("slam_02", 0.55)), (0.9, take("gong_01", 0.45) * 0.5), (0.9, thump(90, 26, 1.0, 0.3) * 1.2)), 0.45, 1.8)),
    # ── the reactor and the waves ──
    "leak": (1, lambda v: finish(mix((0, take("explosionCrunch_000", 0.9) * 0.7), (0, take("sfx100v2_metal_hit_01", 0.6) * 0.5), *[(0.05 + i * 0.21, fade(band(tone(f, 0.24, "square"), 200, 3000), 0.004, 0.12) * 0.7) for i, f in enumerate((622, 466, 622, 466))]), 0.25, 0.8)),
    # (a call of two notes, as a phone has no loudspeaker for anything below 300 Hz)
    "horn": (1, lambda v: finish(mix(*[(at, fade(band(sum(tone(f * k * (1 + 0.004 * np.sin(2 * np.pi * 5.2 * t(long))), long, "saw") for k in (0.5, 1, 1.004, 1.5, 2.002)), 160, 4200), 0.05, long * 0.42) * loud) for at, f, long, loud in ((0, 293.7, 0.55, 0.8), (0.36, 440.0, 1.5, 1.0))], (0, take("gong_02", 0.9) * 0.35), (0, thump(160, 60, 0.6, 0.2) * 0.6)), 0.4, 1.8)),
    # (for every other wave: two soft notes and a breath behind them, all from the scale of the music, and none hard)
    "wave": (4, lambda v: finish(mix(*[(at, felt(n, 1.5) * loud) for at, n, loud in (((0, 57, 0.8), (0.22, 64, 1.0)), ((0, 64, 0.9), (0.26, 57, 1.0)), ((0, 69, 0.8), (0.24, 64, 1.0)), ((0, 62, 0.9), (0.28, 69, 0.8)))[v]], (0, pad((57, 64), 1.5, 700, 0.6).mean(1) * 0.9)), 0.5, 1.4, 1.0)),
    "win": (1, lambda v: finish(mix((0, take("gong_01", 0.7) * 0.15), *[(i * 0.13, fade(bell(f, 1.8, 1.8) + 0.25 * band(tone(f, 1.8, "saw"), None, 1800), 0.006, 0.5)) for i, f in enumerate((440, 523, 587, 659, 784, 880))], (0.78, fade(sum(tone(f, 2.2, "saw") for f in (110, 220.5, 277.2, 329.6, 440.7)) * 0.16, 0.05, 0.9)), (0.78, thump(110, 40, 0.6, 0.2) * 0.8)), 0.45, 2.2)),
    "lose": (1, lambda v: finish(mix((0, take("explosionCrunch_004", 0.7) * 0.8), *[(0.1 + i * 0.30, fade(bell(f, 1.8, 1.2, 2.0) + 0.3 * band(tone(f / 2 * 1.004, 1.8, "saw"), None, 900), 0.02, 0.6)) for i, f in enumerate((330, 294, 247, 220, 165))], (1.3, fade(sum(tone(f, 2.4, "saw") for f in (55, 82.6, 110.4, 130.8)) * 0.3, 0.2, 1.0))), 0.5, 2.4)),
    # ── the powers ──
    "lance_call": (1, lambda v: finish(mix((0, fade(tone(sweep(2600, 620, 0.7), 0.7) * 0.4 + tone(sweep(1300, 310, 0.7), 0.7) * 0.5, 0.05, 0.6)), (0, take("teleport_02", 1.6, 0.9) * 0.5), *[(k * 0.11, fade(tone(1980, 0.05), 0.002, 0.02) * 0.35) for k in range(6)]), 0.4, 1.2)),
    "lance": (1, lambda v: finish(mix((0, take("laserLarge_002", 0.5)), (0, take("laserLarge_000", 0.45) * 0.8), (0, take("explosionCrunch_004", 0.75) * 1.2), (0, take("explosion_01", 0.6)), (0, fade(tone(sweep(3600, 70, 0.9, 0.3), 0.9, "saw"), 0.001, 0.14) * 0.6), (0, thump(95, 20, 1.8, 0.5) * 1.6), (0.25, take("sfx100v2_thunder_01", 1.3, 2.2, 0.5) * 0.5), (0.1, take("sfx100v2_stones_03", 0.7) * 0.2)), 0.45, 2.4, 2.0)),
    "stasis": (1, lambda v: finish(mix((0, take("forceField_003", 0.8) * 0.8), (0, take("glass_04", 0.6) * 0.5), (0, fade(tone(sweep(1900, 190, 0.9, 0.5), 0.9), 0.004, 0.3) * 0.6), (0.05, shimmer(22, 1300, 4600, 0.6, 1.4, 0.3) * 0.35), (0, fade(noise(1.0, 2600), 0.02, 0.25) * 0.3)), 0.5, 2.0)),
    "surge": (1, lambda v: finish(mix((0, fade(tone(sweep(55, 330, 0.8, 1.6), 0.8, "saw"), 0.5, 1.2) * 0.5), (0, take("explosionCrunch_003", 1.0, 0.8, back=True) * 0.5), (0.78, take("explosionCrunch_002", 0.9, 1.1, 0.2)), (0.78, thump(180, 45, 0.9, 0.25) * 1.2), (0.78, fade(sum(tone(f, 1.6, "saw") for f in (110, 165, 220.7, 330)) * 0.25, 0.01, 0.5)), (0.78, fade(crackle(0.6, 0.88), 0.001, 0.2) * 0.4)), 0.4, 1.6)),
    "aegis": (1, lambda v: finish(mix((0, take("forceField_000", 0.6)), (0, take("forceField_002", 0.9) * 0.6), *[(i * 0.05, fade(bell(f, 2.0, 0.8, 2.0) * 0.5 + 0.2 * band(tone(f * 1.003, 2.0, "saw"), None, 1600), 0.08, 0.6)) for i, f in enumerate((147, 220, 294, 440, 587))]), 0.5, 1.8)),
    "ward": (2, lambda v: finish(mix((0, take("forceField_004", 1.8 + 0.2 * v) * 0.8), (0, fade(crackle(0.3, 0.85), 0.001, 0.08) * 0.6), (0, thump(700, 180, 0.25, 0.06) * 0.6)), 0.35, 0.8)),
}


# ── music ──
def hz(n):
    return 440 * 2 ** ((n - 69) / 12)


class Song:
    """A piece that repeats without a gap: whatever rings past its end is folded back to its start."""

    def __init__(self, bpm, bars):
        self.beat = 60 / bpm
        self.long = int(bars * 4 * self.beat * RATE)
        self.dry, self.wet, self.echo = (np.zeros((self.long, 2)) for _ in range(3))

    def put(self, beat, x, loud=1.0, side=0.0, wet=0.2, echo=0.0):
        """`side` is from -1, left, to 1, right."""
        at = int(beat * self.beat * RATE)
        both = x if x.ndim == 2 else np.stack([x * np.sqrt((1 - side) / 2), x * np.sqrt((1 + side) / 2)], 1) * 1.4
        where = np.arange(at, at + len(both)) % self.long
        for bus, much in ((self.dry, 1 - wet * 0.5), (self.wet, wet), (self.echo, echo)):
            if much:
                np.add.at(bus, where, both * loud * much)

    def done(self, name, loud=0.12, hall=3.0):
        # an echo that goes from side to side, three quarters of a beat apart
        gap, echo = int(0.75 * self.beat * RATE), np.zeros_like(self.echo)
        for k in range(1, 6):
            again = np.roll(self.echo, gap * k, 0) * 0.52**k
            echo += again if k % 2 == 0 else again[:, ::-1]
        echo = band(echo, 300, 4200)
        tail = rng.standard_normal((int(hall * RATE), 2)) * np.exp(-t(hall) / (hall / 5.5))[:, None]
        tail = band(tail, 200, 4500)
        send = self.wet + 0.4 * echo
        w = np.fft.irfft(np.fft.rfft(send, axis=0) * np.fft.rfft(self.fit(tail), axis=0), self.long, axis=0)
        w *= 0.55 * np.sqrt((send**2).mean() / ((w**2).mean() + 1e-12))
        x = self.dry + 0.8 * echo + w
        x = band(np.concatenate([x[-RATE:], x]), 30)[RATE:]
        x = x / np.sqrt((x**2).mean()) * loud
        write(name, 0.98 * np.tanh(x * 1.05), 4)

    def fit(self, x):
        out = np.zeros((self.long, x.shape[1]))
        out[: len(x)] = x[: self.long]
        return out


def pad(notes, seconds, bright, swell=1.2, stir=0.35):
    """Many saws slightly out of tune, under a lid that opens and closes."""
    n = len(t(seconds))
    out = np.zeros((n, 2))
    for f in map(hz, notes):
        for k, off in enumerate((-0.0045, -0.0021, 0.0, 0.0026, 0.0049)):
            x = tone(f * (1 + off), seconds, "saw") if k != 2 else tone(f, seconds, "saw") * 0.8
            x = np.roll(x, int(rng.random() * 400))
            out[:, 0] += x * (1.0 if k % 2 else 0.45)
            out[:, 1] += x * (0.45 if k % 2 else 1.0)
    low, high = band(out, 70, bright * 0.6), band(out, 70, bright * 1.7)
    open_ = (0.5 - 0.5 * np.cos(2 * np.pi * np.arange(n) / n)) * stir + 0.15
    env = np.minimum(1, t(seconds) / swell) * np.minimum(1, (seconds - t(seconds)) / swell)
    return (low * (1 - open_)[:, None] + high * open_[:, None]) * env[:, None] / (5 * len(notes)) * 2


def choir(notes, seconds, vowel=(600, 1040, 2250)):
    """Voices, more or less: a buzz through the hollows of a mouth."""
    n = len(t(seconds))
    out = np.zeros((n, 2))
    for f in map(hz, notes):
        for side in (0, 1):
            wobble = 1 + 0.006 * np.sin(2 * np.pi * rng.uniform(4.4, 5.6) * t(seconds) + rng.random() * 6)
            x = tone(f * wobble * rng.uniform(0.997, 1.003), seconds, "saw")
            out[:, side] += sum(band(x, v * 0.86, v * 1.16) * g for v, g in zip(vowel, (1.0, 0.7, 0.3)))
    env = np.minimum(1, t(seconds) / 0.9) * np.minimum(1, (seconds - t(seconds)) / 0.9)
    return out * env[:, None] / len(notes) * 2.2


def pluck(n, seconds=0.8, bright=1.4, decay=0.2):
    f = hz(n)
    return fade(bell(f, seconds, bright, 2.0) * 0.8 + band(tone(f * 1.003, seconds, "saw"), None, f * 4) * 0.25 * np.exp(-t(seconds) * 9), 0.003, decay)


def felt(n, seconds, decay=0.32):
    """A struck string under a cloth: it begins and ends softly."""
    f = hz(n)
    return fade(sum(tone(f * k, seconds) * g for k, g in ((1, 1.0), (2, 0.45), (3, 0.14), (4, 0.05))), 0.022, decay)


def glass(n, seconds=2.4, decay=0.7):
    f = hz(n)
    return fade(np.sin(2 * np.pi * f * t(seconds)) + 0.35 * np.sin(2 * np.pi * f * 2.76 * t(seconds)) * np.exp(-t(seconds) * 5) + 0.15 * np.sin(2 * np.pi * f * 5.4 * t(seconds)) * np.exp(-t(seconds) * 11), 0.004, decay)


def bass(n, seconds, bright=420, push=1.0):
    f = hz(n)
    x = tone(f, seconds, "saw") * 0.6 + tone(f * 0.5, seconds) * 0.8 + tone(f * 1.004, seconds, "square") * 0.25
    return np.tanh(fade(band(x, None, bright), 0.005, seconds * 0.45) * 1.8 * push)


def brass(n, seconds, bright=1500):
    f = hz(n)
    x = sum(tone(f * o, seconds, "saw") for o in (0.996, 1.0, 1.005, 0.5))
    n_ = len(x)
    lid = np.minimum(1, t(seconds) / 0.12) * np.exp(-t(seconds) / seconds)
    env = np.minimum(1, t(seconds) / 0.05) * np.minimum(1, (seconds - t(seconds)) / 0.12)
    return (band(x, 80, 500) * (1 - lid) + band(x, 80, bright) * lid)[:n_] * env * 0.4


kick = cache(lambda: thump(150, 42, 0.45, 0.11) * 1.3 + fade(noise(0.45, 1500, 6000), 0.0005, 0.004) * 0.5)
hat = cache(lambda: fade(noise(0.09, 7000), 0.001, 0.017))
ride = cache(lambda: fade(noise(0.4, 5500), 0.001, 0.09))
clap = cache(lambda: mix(*[(k * 0.011, fade(noise(0.3, 900, 6500), 0.001, 0.012 if k < 3 else 0.09)) for k in range(4)]) + thump(210, 150, 0.31, 0.05)[: int(0.3 * RATE)].sum() * 0)
tom = cache(lambda: thump(150, 70, 0.6, 0.16) + fade(noise(0.6, 100, 900), 0.001, 0.03) * 0.4)
boom = cache(lambda: thump(70, 28, 2.2, 0.55) * 1.4 + fade(noise(2.2, 40, 400), 0.002, 0.2))
anvil = cache(lambda: fade(take("metal_05", 0.8), 0.001, 0.3))

# what is behind all the pieces: a small tune, (beat, how long, note above the first of the scale)
THEME = [(0, 1.5, 0), (1.5, 0.5, 3), (2, 2, 7), (4, 1.5, 5), (5.5, 0.5, 3), (6, 2, 2), (8, 1.5, 0), (9.5, 0.5, 3), (10, 1.5, 8), (11.5, 0.5, 7), (12, 3, 5)]
MINOR = [(45, 52, 57, 60), (41, 48, 57, 60), (48, 52, 55, 64), (43, 50, 55, 59)]
TURN = [(38, 45, 53, 57), (41, 48, 57, 60), (40, 47, 56, 59), (40, 47, 52, 56)]


def menu():
    s = Song(66, 24)
    for i, chord in enumerate(MINOR + TURN + MINOR):
        s.put(i * 8, pad(chord, 8 * s.beat + 2.2, 900, 2.0), 0.55, wet=0.5)
        s.put(i * 8, bass(chord[0] - 12, 6 * s.beat, 200), 0.32)
        for k, step in enumerate((0, 1, 2, 3, 2, 1, 3, 2)):
            if (k + i) % 3:
                s.put(i * 8 + k, pluck(chord[step] + 12, 1.4, 0.9, 0.4), 0.16, 0.6 * (-1) ** k, 0.5, 0.5)
    for turn, sound in ((1, 0.30), (3, 0.24), (4, 0.34)):
        for at, long, n in THEME:
            s.put(turn * 16 + at, glass(69 + n), sound, 0.15, 0.6, 0.35)
    s.put(64, choir((57, 64, 69), 16 * s.beat), 0.30, wet=0.6)
    s.put(80, choir((57, 60, 65), 8 * s.beat), 0.26, wet=0.6)
    s.put(0, boom(), 0.5, wet=0.6)
    s.put(64, boom(), 0.5, wet=0.6)
    s.done("menu", 0.13, 4.0)


def drive(name, bpm, chords, bright, sound, seed, half=False, loud=0.15):
    """A piece to fight to: it builds up, breaks off in the middle, and comes back with the tune."""
    s = Song(bpm, len(chords) * 2)
    n = len(chords)
    pick = np.random.default_rng(seed)
    pattern = pick.permutation([0, 1, 2, 3, 1, 2, 3, 2])
    beats = (0, 1.5, 3, 4, 5.5, 6.5) if half else (0, 0.75, 1.5, 2.5, 3, 4, 4.75, 5.5, 6.5, 7.25)
    for i, chord in enumerate(chords):
        at, part = i * 8, i / n
        calm = 0.45 <= part < 0.6
        full = part >= 0.6 or 0.25 <= part < 0.45
        s.put(at, pad(chord, 8 * s.beat + 1.2, bright, 0.7), 0.42, wet=0.4)
        for b in beats:
            if not calm:
                s.put(at + b, bass(chord[0] - 12, 0.55 * s.beat * (1.6 if half else 1), 380), 0.46, wet=0.05)
        if calm:
            s.put(at, bass(chord[0] - 12, 7 * s.beat, 180), 0.5)
        for k in range(16):
            note = chord[pattern[k % 8]] + 12 + (12 if k % 8 == 6 else 0)
            if part > 0.06 and (k * 5 + i) % 8 < (3 if calm else 6):
                s.put(at + k / 2, sound(note), 0.20 if k % 4 else 0.27, 0.5 * (-1) ** k, 0.3, 0.45)
        for b in range(8):
            if calm:
                continue
            if not half or b % 4 in (0, 3):
                s.put(at + b, kick(), 0.62 if b % 4 == 0 else 0.5, wet=0.03)
            if b % 4 == 2 if half else b % 2 == 1:
                s.put(at + b, clap(), 0.26 if full else 0.16, 0.05, 0.35)
            for q in (0.5, 0.25, 0.75) if full else (0.5,):
                s.put(at + b + q, hat(), 0.13 if q == 0.5 else 0.06, 0.3, 0.1)
        if i % 4 == 3 and not calm:  # a fill into the next four
            for k in range(5):
                s.put(at + 6 + k * 0.4, tom(), 0.3 + 0.04 * k, -0.5 + k * 0.25, 0.3)
        if full and i % 2 == 0:
            s.put(at, ride(), 0.2, -0.3, 0.4)
    for turn in range(int(n * 0.6) * 8, n * 8 - 15, 16):
        for at, long, note in THEME:
            s.put(turn + at, brass(57 + note, long * s.beat * 0.95), 0.20, -0.1, 0.5, 0.15)
            s.put(turn + at, glass(81 + note, 1.4, 0.35), 0.08, 0.3, 0.5, 0.3)
    s.put(int(n * 0.45) * 8, boom(), 0.7, wet=0.6)
    s.put(int(n * 0.6) * 8, boom(), 0.7, wet=0.5)
    s.done(name, loud)


def cold():
    """For the glass desert and the root: wide, slow and not from here."""
    s = Song(84, 32)
    chords = [(45, 52, 57, 58), (46, 53, 58, 62), (45, 52, 57, 60), (43, 50, 58, 62), (45, 52, 57, 58), (41, 48, 56, 60), (40, 47, 53, 56), (40, 47, 52, 56)] * 2
    for i, chord in enumerate(chords):
        at, second = i * 8, i >= 8
        s.put(at, pad(chord, 8 * s.beat + 2.0, 620, 1.6, 0.5), 0.45, wet=0.55)
        if i % 2 == 0 or second:
            s.put(at, choir((chord[2], chord[3] + 12), 8 * s.beat + 0.8, (420, 1500, 2500)), 0.16, wet=0.7)
        for k, b in enumerate((0, 1.5, 2.25, 3.75, 5, 6.5)):
            s.put(at + b, glass(chord[(k * 3 + i) % 4] + 24, 2.2, 0.5), 0.16, (-1) ** k * 0.7, 0.6, 0.6)
        for b in (0, 3.5) if not second else (0, 1.5, 3.5, 5, 6.5):
            s.put(at + b, bass(chord[0] - 12, 1.3 * s.beat, 240), 0.5, wet=0.1)
        for b in range(8):
            if b in (0, 3, 6) or (second and b in (4,)):
                s.put(at + b + (0.5 if b == 3 else 0), kick(), 0.5, wet=0.1)
            if b == 4:
                s.put(at + b, tom(), 0.35, 0.3, 0.5)
            if second:
                s.put(at + b + 0.5, hat(), 0.09, -0.4, 0.2)
        if i % 4 == 2:
            s.put(at + 6, anvil(), 0.22, 0.6, 0.7, 0.5)
    for at, long, n in THEME:
        s.put(64 + 16 + at, glass(69 + n - (1 if n == 2 else 0), 2.6, 0.8), 0.26, 0, 0.7, 0.5)
        s.put(64 + 40 + at * 1.0, choir((57 + n,), long * s.beat + 0.9), 0.20, wet=0.7)
    s.put(0, boom(), 0.6, wet=0.7)
    s.put(64, boom(), 0.7, wet=0.7)
    s.done("cold", 0.135, 4.5)


def boss(name, bpm, chords, voices, loud):
    s = Song(bpm, len(chords) * 2)
    for i, chord in enumerate(chords):
        at, late = i * 8, i >= len(chords) // 2
        root = chord[0] - 12
        s.put(at, pad(chord, 8 * s.beat + 0.8, 1300, 0.4), 0.36, wet=0.35)
        for k in range(16):
            up = {3: 12, 6: 1, 11: 12, 14: 3}.get(k, 0)
            s.put(at + k / 2, bass(root + up, 0.46 * s.beat, 620, 1.3), 0.44 if k % 4 == 0 else 0.34, wet=0.04)
        for k in range(32) if late else range(0, 32, 2):
            s.put(at + k / 4, pluck(chord[(k * 3) % 4] + 12, 0.35, 1.9, 0.07), 0.12, 0.6 * (-1) ** (k // 2), 0.2, 0.25)
        for b in range(8):
            s.put(at + b, kick(), 0.62, wet=0.03)
            if late:
                s.put(at + b + 0.75, kick(), 0.3, wet=0.03)
            if b % 2 == 1:
                s.put(at + b, clap(), 0.30, 0, 0.35)
            s.put(at + b + 0.5, hat(), 0.15, 0.3, 0.1)
            s.put(at + b + 0.25, hat(), 0.07, 0.3, 0.1)
            s.put(at + b + 0.75, hat(), 0.07, 0.3, 0.1)
        for k, b in enumerate((0, 0.75, 1.5) if i % 2 == 0 else (0, 0.75, 1.5, 3, 4.5, 6)):
            s.put(at + b, brass(chord[1], 0.6 * s.beat, 2200), 0.24, -0.3, 0.4)
            s.put(at + b, brass(chord[0], 0.6 * s.beat, 1800), 0.24, 0.3, 0.4)
        if voices:
            s.put(at, choir((chord[2], chord[3], chord[2] + 12), 8 * s.beat + 0.7), 0.42 if late else 0.28, wet=0.6)
        if i % 4 == 3:
            for k in range(8):
                s.put(at + 6 + k / 4, tom(), 0.28 + 0.03 * k, -0.6 + k * 0.17, 0.3)
        if i % 4 == 0:
            s.put(at, boom(), 0.5, wet=0.5)
            s.put(at, ride(), 0.3, -0.3, 0.5)
    for turn in range(len(chords) // 2 * 8, len(chords) * 8 - 15, 16):
        for at, long, n in THEME:
            s.put(turn + at, brass(69 + n, long * s.beat * 0.95, 2400), 0.22, 0, 0.45, 0.2)
            if voices:
                s.put(turn + at, choir((69 + n, 57 + n), long * s.beat + 0.7), 0.30, wet=0.6)
    s.done(name, loud, 2.6)


DARK = [(45, 52, 57, 60), (46, 53, 58, 62), (45, 52, 57, 60), (41, 48, 53, 56)]
END = [(38, 45, 53, 57), (41, 48, 53, 60), (43, 50, 58, 62), (40, 47, 52, 56)]
SONGS = {
    "menu": menu,
    "field": lambda: drive("field", 100, MINOR + MINOR + TURN + MINOR + TURN, 1100, lambda n: pluck(n, 0.7, 1.5, 0.16), 3),
    "deep": lambda: drive("deep", 92, DARK + DARK + END + DARK + END, 760, lambda n: pluck(n, 0.9, 0.8, 0.24), 8, half=True),
    "cold": cold,
    "boss_music": lambda: boss("boss_music", 132, DARK + DARK + END + DARK, False, 0.16),
    "finale": lambda: boss("finale", 140, DARK + END + MINOR + TURN, True, 0.165),
}


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    wanted = sys.argv[1:]
    for name, (count, make) in EFFECTS.items():
        for v in range(count):
            rng = np.random.default_rng(zlib.crc32(f"{name}{v}".encode()))
            if not wanted or name in wanted:
                write(name if count == 1 else f"{name}_{v}", make(v), 3)
    for name, make in SONGS.items():
        rng = np.random.default_rng(zlib.crc32(name.encode()))
        if not wanted or name in wanted:
            make()
