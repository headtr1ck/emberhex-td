"""How the people of the station move.

A movement is a handful of lines over time: where the hips, the chest and the head are turned, where the hands are and what they do.
Each line goes softly from key to key and then through a spring, slower for what is heavy, so that nothing starts or stops at the
same moment. Arms and legs are worked out from where hands and feet are. All is said as the person stands at rest: x to
their right, y forward, z up; angles in degrees: `bend` forward, `lean` to their right, `turn` to their left.
"""
import math

import bpy
import numpy as np
from mathutils import Matrix, Quaternion, Vector

FPS = 24
STEP = 2  # a key every so many pictures

# how the fingers are bent: first to last finger, thumb across, thumb bent, spread
HANDS = {
    "calm": (16, 24, 29, 32, 14, 12, 0),
    "open": (4, 6, 8, 10, 4, 4, 9),
    "flat": (3, 3, 3, 4, 6, 6, 1),
    "point": (6, 62, 68, 70, 38, 34, 0),
    "tap": (24, 62, 68, 70, 38, 34, 0),
    "pinch": (44, 34, 24, 18, 40, 24, 3),
    "small": (46, 58, 62, 64, 40, 22, 0),
    "grip": (58, 62, 66, 68, 42, 30, 0),
    "fist": (76, 80, 82, 82, 48, 40, 0),
    "hold": (34, 38, 42, 46, 30, 18, 2),
    "tucked": (52, 56, 60, 62, 20, 20, 0),
    "claw": (28, 30, 32, 34, 22, 16, 10),
}
FINGERS = ("index", "middle", "ring", "pinky")


def soft_keys(keys, t, period=None):
    """Values at times `t` from (time, value) pairs, resting at each. With `period` the last goes over into the first."""
    keys = sorted(keys, key=lambda k: k[0])
    v = [np.atleast_1d(np.array(k[1], float)) for k in keys]
    at = [k[0] for k in keys]
    if period:
        at = [at[-1] - period] + at + [at[0] + period]
        v = [v[-1]] + v + [v[0]]
    out = np.zeros((len(t), len(v[0])))
    for i, x in enumerate(t):
        k = np.searchsorted(at, x, side="right") - 1
        if k < 0:
            out[i] = v[0]
        elif k >= len(at) - 1:
            out[i] = v[-1]
        else:
            q = (x - at[k]) / max(1e-6, at[k + 1] - at[k])
            q = q * q * q * (q * (q * 6 - 15) + 10)
            out[i] = v[k] * (1 - q) + v[k + 1] * q
    return out


def spring(x, hertz, damp=0.8, loop=True):
    """Follows `x` like a weight on a spring: late, and a little too far."""
    w, dt, fine = 2 * math.pi * hertz, 1 / FPS / 4, 4
    y, speed = x[0].copy(), np.zeros_like(x[0])
    out = np.zeros_like(x)
    for lap in range(3 if loop else 1):
        for i in range(len(x)):
            for _ in range(fine):
                speed += (w * w * (x[i] - y) - 2 * damp * w * speed) * dt
                y += speed * dt
            out[i] = y
    return out


def drift(t, period, size, seed, slow=3):
    """A small wandering that comes back to where it began."""
    r = np.random.default_rng(seed)
    out = np.zeros(len(t))
    for n in range(1, slow + 1):
        out += np.sin(2 * math.pi * n * t / period + r.uniform(0, 7)) * r.uniform(0.5, 1) / n
    return out * size


def turned(axis, degrees):
    return Quaternion(Vector(axis), math.radians(degrees)).to_matrix()


def basis(a, b):
    """A turn whose first axis is a, whose second is b as far as that goes."""
    a = Vector(a).normalized()
    b = Vector(b)
    b = (b - a * a.dot(b)).normalized()
    return Matrix((a, b, a.cross(b))).transposed()


class Body:
    """The skeleton at rest, and how to put it somewhere."""

    def __init__(self, arm):
        self.arm = arm
        bones = arm.data.bones
        self.names = [b.name for b in bones]
        self.parent = {b.name: b.parent.name if b.parent else None for b in bones}
        self.head = {b.name: b.head_local.copy() for b in bones}
        self.tail = {b.name: b.tail_local.copy() for b in bones}
        self.rest = {b.name: b.matrix_local.to_3x3() for b in bones}
        self.display = None  # what the right forefinger can touch: the bone it is on, its middle, and three ways: to the side, up, out of it
        self.hands = {}
        for s, x in (("l", -1), ("r", 1)):
            w = self.head[f"hand_{s}"]
            f = (self.head[f"middle_01_{s}"] - w).normalized()
            n = (self.head[f"index_01_{s}"] - w).cross(self.head[f"pinky_01_{s}"] - w).normalized() * x
            self.hands[s] = (f, n)

    def limb(self, a, b, c, target, pole):
        """Turns two bones so that the end of the second comes to `target`; the middle joint goes towards `pole`."""
        root, mid, end = self.head[a], self.head[b], self.head[c]
        l1, l2 = (mid - root).length, (end - mid).length
        start = self.at[a]
        way = Vector(target) - start
        d = min(way.length, (l1 + l2) * 0.995)
        way.normalize()
        k = (l1 * l1 - l2 * l2 + d * d) / (2 * d)
        up = Vector(pole) - way * way.dot(Vector(pole))
        up.normalize()
        joint = start + way * k + up * math.sqrt(max(0, l1 * l1 - k * k))
        tip = start + way * d
        rest_n = (mid - root).cross(end - mid)
        if rest_n.length < 0.02 * l1 * l2 * 20:
            rest_n = (mid - root).cross(Vector((0, 1, 0)) if "arm" in a else Vector((0, -1, 0)))
        n = (joint - start).cross(tip - joint)
        if n.length < 1e-6:
            n = (tip - start).cross(up)
        self.turn[a] = basis(joint - start, n) @ basis(mid - root, rest_n).transposed()
        self.at[b] = joint
        self.turn[b] = basis(tip - joint, n) @ basis(end - mid, rest_n).transposed()
        self.at[c] = tip

    def pose(self, p):
        """`p` has everything for one moment. Fills in where each bone is and how it is turned."""
        self.turn, self.at = {}, {}
        E = lambda b, l, t: turned((0, 0, 1), t) @ turned((0, 1, 0), l) @ turned((1, 0, 0), -b)

        def go(name, own):
            up = self.parent[name]
            self.turn[name] = self.turn[up] @ own if up else own
            if name not in self.at:
                self.at[name] = self.at[up] + self.turn[up] @ (self.head[name] - self.head[up]) if up else self.head[name].copy()

        go("Root", Matrix.Identity(3))
        self.at["pelvis"] = self.head["pelvis"] + Vector(p["hips"][:3])
        go("pelvis", E(*p["hips"][3:6]))
        b, l, t = p["chest"]
        go("spine_01", E(b * 0.36, l * 0.36, t * 0.25))
        go("spine_02", E(b * 0.34, l * 0.34, t * 0.35))
        go("spine_03", E(b * 0.30 - p["breath"][0] * 0.9, l * 0.30, t * 0.40))
        b, l, t = p["head"]
        back = float(p["neck"][0]) if "neck" in p else 0.0  # upright: the neck goes back, and the head stays level
        go("neck_01", E(b * 0.42 - back + p["breath"][0] * 0.5, l * 0.45, t * 0.42))
        go("head", E(b * 0.58 + back, l * 0.55, t * 0.58))
        for s, x in (("l", -1), ("r", 1)):
            lift, fore = p["shoulder_" + s]
            go("clavicle_" + s, turned((0, 1, 0), -x * (lift + p["breath"][0] * 0.8)) @ turned((0, 0, 1), x * fore))
            up = "clavicle_" + s
            self.at["upperarm_" + s] = self.at[up] + self.turn[up] @ (self.head["upperarm_" + s] - self.head[up])
            # hands go with the chest as far as `with` says; at a bench they stay where they are
            want = Vector(p["hand_" + s][:3])
            f, n = Vector(p["hand_" + s][3:6]), Vector(p["hand_" + s][6:9])
            k = float(p["with"][0])
            c = "spine_03"
            free = self.at[c] + self.turn[c] @ (want - self.head[c])
            want = want.lerp(free, k)
            q = Quaternion().slerp(self.turn[c].to_quaternion(), k).to_matrix()
            f0, n0 = self.hands[s]
            hand = q @ basis(f, n) @ basis(f0, n0).transposed()
            if s == "r" and "touch" in p and p["touch"][0] > 1e-4:
                want, hand = self.touching(p, want, hand)
            self.limb("upperarm_" + s, "lowerarm_" + s, "hand_" + s, want, q @ Vector(p["elbow_" + s]))
            self.turn["hand_" + s] = hand
            # half of what the hand is turned the forearm does
            arm = self.turn["lowerarm_" + s]
            rel = (arm.transposed() @ self.turn["hand_" + s]).to_quaternion()
            axis = (self.head["hand_" + s] - self.head["lowerarm_" + s]).normalized()
            along = Vector((rel.x, rel.y, rel.z)).dot(axis)
            a = 2 * math.atan2(along, rel.w)
            a = (a + math.pi) % (2 * math.pi) - math.pi
            self.turn["lowerarm_" + s] = arm @ Quaternion(axis, a * 0.30).to_matrix()
            self.turn["twist_" + s] = arm @ Quaternion(axis, a * 0.72).to_matrix()
            self.at["twist_" + s] = self.at["lowerarm_" + s] + arm @ (self.head["twist_" + s] - self.head["lowerarm_" + s])
            self.fingers(s, p["fingers_" + s])
            foot = self.head["foot_" + s] + Vector(p["foot_" + s][:3])
            self.at["thigh_" + s] = self.at["pelvis"] + self.turn["pelvis"] @ (self.head["thigh_" + s] - self.head["pelvis"])
            out = x * p["foot_" + s][3]
            self.limb("thigh_" + s, "calf_" + s, "foot_" + s, foot, (0.10 * x + math.sin(math.radians(out)) , 1, 0))
            self.turn["foot_" + s] = turned((0, 0, 1), -out)
        # both eyes turn by the same angle, only for what is near a little inwards
        look, mid = Vector(p["eyes"]), Vector()
        for e in ("eye_l", "eye_r"):
            self.at[e] = self.at["head"] + self.turn["head"] @ (self.head[e] - self.head["head"])
            mid += self.at[e] / 2
        d = self.turn["head"].transposed() @ (look - mid)
        near = min(2.0, math.degrees(math.atan2(0.03, d.length)))
        d.normalize()
        turn = max(-24, min(24, math.degrees(math.atan2(-d.x, d.y))))
        up = max(-17, min(13, math.degrees(math.asin(d.z))))
        for e, x in (("eye_l", -1), ("eye_r", 1)):
            self.turn[e] = self.turn["head"] @ turned((0, 0, 1), turn + x * near) @ turned((1, 0, 0), up)
        for n in self.names:
            if n.startswith("coat_"):
                s, x = n[-1], -1 if n[-1] == "l" else 1
                thigh = (self.turn["thigh_" + s] @ (self.head["calf_" + s] - self.head["thigh_" + s])).normalized()
                rest = (self.head["calf_" + s] - self.head["thigh_" + s]).normalized()
                go(n, Matrix.Identity(3))
                q = Quaternion().slerp(rest.rotation_difference(thigh), 0.55 if n[5] == "f" else 0.3)
                b, l = p["swing"]
                self.turn[n] = q.to_matrix() @ turned((1, 0, 0), b) @ turned((0, 1, 0), l) @ Quaternion().slerp(self.turn["pelvis"].to_quaternion(), 0.6).to_matrix()
        for n in self.names:
            if n not in self.turn:
                go(n, Matrix.Identity(3))

    def touching(self, p, want, hand):
        """Where the right hand is and how it is turned when the tip of its forefinger is over the display. `touch`: how far that counts, from 0
        (the hand goes its own way) to 1; where the tip is, to the side and up from the middle, and how high above it; then the ways
        of fingers and palm as seen on the display. The left arm has its place already, so the finger goes wherever the display goes."""
        k, tip, f, n = float(p["touch"][0]), Vector(p["touch"][1:4]), p["touch"][4:7], p["touch"][7:10]
        bone, middle, *ways = self.display
        on = self.turn[bone] @ Matrix(ways).transposed()
        hand = hand.to_quaternion().slerp((basis(on @ Vector(f), on @ Vector(n)) @ basis(*self.hands["r"]).transposed()).to_quaternion(), k).to_matrix()
        self.at["hand_r"], self.turn["hand_r"] = Vector(), hand
        self.fingers("r", p["fingers_r"])
        b = "index_03_r"
        reach = self.at[b] + self.turn[b] @ (self.tail[b] - self.head[b])
        return want.lerp(self.at[bone] + self.turn[bone] @ (Vector(middle) - self.head[bone]) + on @ tip - reach, k), hand

    def fingers(self, s, bent):
        n0 = self.hands[s][1]
        out = (self.head[f"index_01_{s}"] - self.head[f"pinky_01_{s}"]).normalized()
        for k, name in enumerate(FINGERS):
            for j, share in ((1, 0.95), (2, 1.05), (3, 0.62)):
                b = f"{name}_0{j}_{s}"
                way = (self.tail[b] - self.head[b]).normalized()
                own = turned(way.cross(n0).normalized(), bent[k] * share)
                if j == 1:
                    own = turned(n0, (1.5 - k) * bent[6] * (1 if s == "l" else -1)) @ own
                self.join(b, own)
        for j, (across, bend) in ((1, (0.9, 0.35)), (2, (0.25, 0.8)), (3, (0.0, 1.1))):
            b = f"thumb_0{j}_{s}"
            way = (self.tail[b] - self.head[b]).normalized()
            own = turned(way.cross(n0).normalized(), bent[4] * across) @ turned(way.cross(-out * 0.85 + n0 * 0.35).normalized(), bent[5] * bend)
            self.join(b, own)

    def join(self, b, own):
        up = self.parent[b]
        self.turn[b] = self.turn[up] @ own
        self.at[b] = self.at[up] + self.turn[up] @ (self.head[b] - self.head[up])

    def write(self, frame, last):
        """Puts what `pose` found into the armature."""
        for n in self.names:
            b = self.arm.pose.bones[n]
            up = self.parent[n]
            m = Matrix.LocRotScale(self.at[n], self.turn[n] @ self.rest[n], None)
            if up:
                own = Matrix.LocRotScale(self.at[up], self.turn[up] @ self.rest[up], None)
                rest = Matrix.LocRotScale(self.head[up], self.rest[up], None).inverted() @ Matrix.LocRotScale(self.head[n], self.rest[n], None)
                m = rest.inverted() @ own.inverted() @ m
            else:
                m = Matrix.LocRotScale(self.head[n], self.rest[n], None).inverted() @ m
            q = m.to_quaternion()
            if n in last and last[n].dot(q) < 0:
                q.negate()
            last[n] = q
            b.rotation_mode = "QUATERNION"
            b.rotation_quaternion = q
            b.keyframe_insert("rotation_quaternion", frame=frame, group=n)
            if n == "pelvis":
                b.location = m.to_translation()
                b.keyframe_insert("location", frame=frame, group=n)


SPRINGS = {"hips": (1.1, 0.95), "chest": (1.7, 0.85), "head": (2.4, 0.80), "shoulder": (2.2, 0.8), "hand": (2.9, 0.78), "elbow": (1.6, 0.9), "fingers": (3.6, 0.85), "foot": (3, 1), "with": (2, 1), "touch": (8, 1)}


def act(body, name, seconds, lines, rest, loop=True, breath=4.0, calm=1.0, seed=1):
    """One animation. `lines`: channel to list of (time, value); what isn't there stays as in `rest`."""
    n = int(round(seconds * FPS))
    t = np.arange(n + (0 if loop else 1)) / FPS
    c = {}
    for key, value in rest.items():
        k = lines.get(key)
        if k is None:
            c[key] = np.tile(np.atleast_1d(np.array(value, float)), (len(t), 1))
        else:
            k = [(a, shape(key, b, value)) for a, b in k]
            c[key] = soft_keys(k, t, seconds if loop else None)
    beats = max(1, round(seconds / breath))
    air = np.sin(2 * math.pi * beats * t / seconds - 0.6)
    c["breath"] = (air + 0.25 * np.sin(4 * math.pi * beats * t / seconds))[:, None] * 0.75
    for key, (hertz, damp) in SPRINGS.items():
        for k in c:
            if k.startswith(key):
                c[k] = spring(c[k], hertz, damp, loop)
    # nobody stands quite still
    if loop:
        c["hips"][:, 0] += drift(t, seconds, 0.0035 * calm, seed)
        c["hips"][:, 1] += drift(t, seconds, 0.0025 * calm, seed + 1)
        for i in range(3):
            c["chest"][:, i] += drift(t, seconds, 0.55 * calm, seed + 2 + i)
            c["head"][:, i] += drift(t, seconds, 0.8 * calm, seed + 5 + i, 4)
            left, right = (drift(t, seconds, 0.0028 * calm, seed + 9 + i + k, 4) for k in (0, 3))
            # hands that lie on each other wander together
            c["hand_l"][:, i] += left + (right - left) * (c["folded"][:, 0] if "folded" in c else 0)
            c["hand_r"][:, i] += right
        for s, k in (("l", 0), ("r", 1)):
            c["fingers_" + s][:, :4] += drift(t, seconds, 1.6 * calm, seed + 20 + k, 5)[:, None] * (1 - 0.8 * c["folded"] if "folded" in c else 1)
    # what hangs follows the hips late
    c["swing"] = np.zeros((len(t), 2))
    late = spring(c["hips"], 0.8, 0.35, loop) - c["hips"]
    c["swing"][:, 0], c["swing"][:, 1] = late[:, 1] * 300 - late[:, 3], -late[:, 0] * 300 + late[:, 4]
    arm = body.arm
    arm.animation_data_create()
    a = bpy.data.actions.new(name)
    a.use_fake_user = True
    arm.animation_data.action = a
    last = {}
    for i in list(range(0, n, STEP)) + [n]:
        j = i % n if loop else min(i, len(t) - 1)
        body.pose({k: v[j] for k, v in c.items()})
        body.write(i, last)
    for curve in curves(a):
        for k in curve.keyframe_points:
            k.interpolation = "LINEAR"
    track = arm.animation_data.nla_tracks.new()
    track.name = name
    track.strips.new(name, 0, a)
    track.mute = True
    arm.animation_data.action = None
    return a


def curves(action):
    for layer in action.layers:
        for s in layer.strips:
            for bag in s.channelbags:
                yield from bag.fcurves


def shape(key, value, rest):
    """Hands can be given by name, places by the first three numbers only; the rest stays as it was."""
    if isinstance(value, str):
        return HANDS[value]
    if isinstance(value, tuple) and len(value) == 3 and isinstance(value[0], str):  # between two of them
        a, b, k = value
        return tuple(x * (1 - k) + y * k for x, y in zip(HANDS[a], HANDS[b]))
    value = tuple(np.atleast_1d(value))
    return value + tuple(np.atleast_1d(rest))[len(value) :]
