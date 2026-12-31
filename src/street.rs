//! What a bang bounces off: the walls around the car, looked for one direction a tick, and the echo each of them gives. In the
//! open there are none, and a wall so near that its echo runs into the bang is left out: that is what a room sounds like.

use crate::pops::Kind;
use crate::punch::Ear;

/// Directions looked in, all around and a little up, over cars and hedges.
pub const WAYS: usize = 12;
/// How far a wall is looked for, in metres.
pub const FAR: f32 = 110.0;
/// Metres a millisecond.
const SOUND: f32 = 0.343;
/// An echo sooner than this isn't heard as one, in milliseconds.
const SOON: f32 = 38.0;
/// And no two of them closer than this.
const APART: f32 = 14.0;
/// Once there's a roof, directions looked in for its sides, all around at an angle: where in a tunnel there's roof or wall everywhere,
/// and under a bridge there's daylight on two sides or more.
const SIDES: usize = 8;
/// How long until a pop is heard, in milliseconds.
const SOON_THERE: f32 = 100.0;
/// How far up a roof is one, and how far away the rest of it, in metres.
pub const HIGH: f32 = 18.0;
pub const NEAR: f32 = 45.0;
/// As far to the side of a roof nothing is heard of it any more, in metres, and as many places of roofs are kept in mind.
const AROUND: f32 = 10.5;
/// And up to here all of it: the place that was seen is some way in from its edge. What felt like 2 to 3 m from a bridge to the
/// player was 6.8 m from there, and three quarters of it 9.2 m away was "a little too far".
const BESIDE: f32 = 5.5;
/// The same for a tunnel, from the last place in there that was closed all around.
const RINGS: f32 = 10.0;
const RUNG_OUT: f32 = 30.0;
const ROOFS: usize = 32;
/// Milliseconds after which a wall that wasn't seen again is forgotten.
const OLD: u64 = 1500;

type V = [f32; 3];
fn less(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn long(a: V) -> f32 {
    dot(a, a).sqrt()
}
/// All of it up to `from` metres, nothing from `to` on.
fn fades(far: f32, from: f32, to: f32) -> f32 {
    (1.0 - (far - from) / (to - from)).clamp(0.0, 1.0)
}
/// How far apart on the map. Not with `hypot`, which asks for a newer glibc than the title does.
fn flat(a: &V, b: &V) -> f32 {
    long([a[0] - b[0], a[1] - b[1], 0.0])
}

#[derive(Clone, Copy, Debug)]
struct Wall {
    at: V,
    way: V,
    far: f32,
    /// How squarely it faces the car, 0 to 1: a wall at an angle sends the sound elsewhere.
    square: f32,
    seen: u64,
}

/// A place where there's a roof.
#[derive(Clone, Copy, Debug)]
struct Roof {
    at: V,
    /// It was right above, and not only seen from the side.
    over: bool,
    /// How much of a tunnel it was there.
    tunnel: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Echo {
    /// Milliseconds after the bang itself.
    pub wait: f32,
    pub ear: Ear,
}

/// Where to look: for a wall along the street, for the sides of what is above, or for a roof beside the car.
#[derive(Clone, Copy, Debug)]
pub enum Turn {
    Street(V),
    Side(V),
    Slant(V),
}

#[derive(Default)]
pub struct Street {
    walls: [Option<Wall>; WAYS],
    next: usize,
    /// How far up something was just now, when there was something to which side, and which one is next.
    over: Option<f32>,
    sides: [Option<u64>; SIDES],
    up: usize,
    turn: usize,
    last: Option<(V, u64)>,
    then: u64,
    high: f32,
    roofs: Vec<Roof>,
    slants: usize,
    tunnel: f32,
    roofed: f32,
}

impl Street {
    /// The direction to look in now.
    pub fn way(&self) -> V {
        // Not one after the other, so that all sides are known soon.
        let turn = (self.next * 5 % WAYS) as f32 * std::f32::consts::TAU / WAYS as f32;
        [0.99 * turn.cos(), 0.99 * turn.sin(), 0.14]
    }
    /// What was there: the place and which way it faces.
    pub fn saw(&mut self, from: V, hit: Option<(V, V)>, now: u64) {
        let way = self.way();
        self.walls[self.next] = hit.and_then(|(at, faces)| {
            let far = long(less(at, from));
            let sane = at.iter().chain(&faces).all(|v| v.is_finite()) && (0.2..FAR + 2.0).contains(&far);
            // The ground on a slope is no wall.
            (sane && faces[2].abs() < 0.7).then(|| Wall { at, way, far, square: (-dot(faces, way)).clamp(0.0, 1.0), seen: now })
        });
        self.next = (self.next + 1) % WAYS;
    }
    /// Where to look straight up from, each tick: where the car is when a pop of now is heard. At 300 km/h that's some 8 m on, and
    /// a bridge is gone in a few ticks.
    pub fn ahead(&mut self, from: V, now: u64) -> V {
        let to = self.last.filter(|l| now > l.1 && now < l.1 + 200).map_or([0.0; 3], |(was, then)| {
            let by = SOON_THERE / (now - then) as f32;
            less(from, was).map(|v| v * by)
        });
        self.last = Some((from, now));
        // Not when it was put somewhere else.
        if (0.0..15.0).contains(&long(to)) { [0, 1, 2].map(|i| from[i] + to[i]) } else { from }
    }
    /// How far away something was there.
    pub fn saw_above(&mut self, from: V, hit: Option<(V, V)>, now: u64) {
        let far = hit.map(|(at, _)| long(less(at, from))).filter(|far| (0.2..HIGH).contains(far));
        // Seen once it may be a sign over the road.
        let there = far.filter(|_| self.over.is_some());
        self.over = far;
        let around = self.sides.iter().flatten().filter(|&&seen| now < seen + OLD).count() as f32 / SIDES as f32;
        let tunnel = there.map_or(0.0, |_| ((around - 0.5) / 0.4).clamp(0.0, 1.0));
        if let Some(far) = there {
            // A bridge with a wall or two is half a tunnel, but only a whole one rings out of its mouth.
            let tunnel = if tunnel > 0.8 { tunnel } else { 0.0 };
            self.remember(Roof { at: [from[0], from[1], from[2] + far], over: true, tunnel }, from);
        }
        // Between two bridges, or a few steps outside of one, it still answers: the less the further away it is.
        let (beside, high) = there.map_or_else(|| self.beside(from), |far| (0.0, far));
        let near = fades(beside, BESIDE, AROUND);
        self.high = if near > 0.0 { high } else { self.high };
        // The higher a bridge, the less comes back from it.
        let roof = near * (1.25 - high / 24.0).clamp(0.0, 1.0);
        // At its mouth a tunnel is open to the front, and in front of it there's none: what is behind still rings.
        let behind = self.roofs.iter().filter(|r| (0.2..HIGH).contains(&(r.at[2] - from[2] + 1.0)));
        let tunnel = behind.map(|r| r.tunnel * fades(flat(&r.at, &from), RINGS, RUNG_OUT)).fold(tunnel, f32::max);
        // It's there at once, and goes within a quarter of a second or so, at any frame rate.
        let gone = now.saturating_sub(std::mem::replace(&mut self.then, now)).min(100) as f32;
        let to = |was: f32, goal: f32| was + (goal - was) * (1.0 - (-gone / if goal > was { 20.0 } else { 130.0 }).exp());
        (self.roofed, self.tunnel) = (to(self.roofed, roof), to(self.tunnel, tunnel));
    }
    fn remember(&mut self, roof: Roof, from: V) {
        if let Some(known) = self.roofs.iter_mut().find(|r| flat(&r.at, &roof.at) < 2.0 && (r.at[2] - roof.at[2]).abs() < 3.0) {
            // It stays where it is: moved along with the car there would be only one, and none behind it.
            (known.over, known.tunnel) = (known.over || roof.over, known.tunnel.max(roof.tunnel));
            return;
        }
        if self.roofs.len() == ROOFS {
            let far = |i: usize| flat(&self.roofs[i].at, &from);
            if let Some(i) = (0..ROOFS).max_by(|&a, &b| far(a).total_cmp(&far(b))) {
                self.roofs.swap_remove(i);
            }
        }
        self.roofs.push(roof);
    }
    /// How many metres the nearest roof is to the side, and up.
    fn beside(&self, from: V) -> (f32, f32) {
        let near = || self.roofs.iter().filter(|r| flat(&r.at, &from) < 1.5 * AROUND && (1.5..HIGH).contains(&(r.at[2] - from[2])));
        let by = |a: &&Roof, b: &&Roof, from: &V| flat(&a.at, from).total_cmp(&flat(&b.at, from));
        let Some(first) = near().min_by(|a, b| by(a, b, &from)) else { return (f32::MAX, HIGH) };
        // Only ever seen from the side it has to be wide as well as long: an awning along a street is no bridge.
        let sure = near().any(|r| r.over)
            || near().max_by(|a, b| by(a, b, &first.at)).is_some_and(|last| {
                let (x, y, all) = (last.at[0] - first.at[0], last.at[1] - first.at[1], flat(&last.at, &first.at));
                all > 4.0 && near().any(|r| ((r.at[0] - first.at[0]) * y - (r.at[1] - first.at[1]) * x).abs() > 2.0 * all)
            });
        if sure { (flat(&first.at, &from), first.at[2] - from[2]) } else { (f32::MAX, HIGH) }
    }
    /// Where to look now besides.
    pub fn turn(&mut self) -> Turn {
        self.turn = self.turn.wrapping_add(1);
        if self.over.is_none() {
            // The next one has other sides.
            self.sides = [None; SIDES];
            if self.turn.is_multiple_of(2) {
                return Turn::Street(self.way());
            }
            // Another way each time, with no way left out for long, and in turn steep and not so steep: under a bridge 7 m up
            // these are 4, 5.5, 7, 8.5, 10 and 12 m away, the last to see that it's wide.
            self.slants = self.slants.wrapping_add(1);
            let (turn, up) = ((self.slants % 1000) as f32 * 2.399_963, [0.57f32, 0.79, 0.5, 0.64, 0.87, 0.71][self.slants % 6]);
            let flat = (1.0 - up * up).sqrt();
            return Turn::Slant([flat * turn.cos(), flat * turn.sin(), up]);
        }
        let turn = (self.up * 3 % SIDES) as f32 * std::f32::consts::TAU / SIDES as f32;
        if self.turn.is_multiple_of(3) { Turn::Street(self.way()) } else { Turn::Side([0.906 * turn.cos(), 0.906 * turn.sin(), 0.423]) }
    }
    /// What was there at an angle: a roof is what looks down.
    pub fn saw_slant(&mut self, from: V, hit: Option<(V, V)>) {
        if let Some((at, faces)) = hit
            && faces[2] < -0.5
            && at.iter().all(|v| v.is_finite())
            && (3.5..HIGH).contains(&(at[2] - from[2]))
        {
            self.remember(Roof { at, over: false, tunnel: 0.0 }, from);
        }
    }
    pub fn saw_side(&mut self, from: V, hit: Option<(V, V)>, now: u64) {
        self.sides[self.up] = hit.is_some_and(|(at, _)| (0.2..NEAR).contains(&long(less(at, from)))).then_some(now);
        self.up = (self.up + 1) % SIDES;
    }
    /// How much of a tunnel it is here, 0 to 1. A garage is one too.
    pub fn tunnel(&self) -> f32 {
        if self.tunnel < 0.02 { 0.0 } else { self.tunnel }
    }
    /// How much of a roof there is, 0 to 1, whatever is at its sides: a bridge has one as well.
    pub fn roofed(&self) -> f32 {
        if self.roofed < 0.02 { 0.0 } else { self.roofed.max(self.tunnel) }
    }
    /// How many metres up the roof is, or was.
    pub fn high(&self) -> f32 {
        self.high
    }
    /// How high the roof is, and to how many sides it's closed, for the log.
    pub fn roof(&self) -> (f32, usize) {
        (self.over.unwrap_or(-1.0), self.sides.iter().flatten().count())
    }
    /// Whether there are buildings around, not just one somewhere: then what comes back takes longer to fade.
    pub fn built_up(&self, now: u64) -> bool {
        self.walls.iter().flatten().filter(|w| now < w.seen + OLD && w.far < 80.0).count() >= 3
    }
    /// How far the walls are, for the log.
    pub fn distances(&self) -> Vec<i32> {
        (0..WAYS).map(|i| self.walls[i * 5 % WAYS].map_or(-1, |w| w.far as i32)).collect()
    }
    /// The echoes of a bang at `at` for a camera at `from`, the first one first. `more`: how much echo a brap has. `part`: how
    /// loud, 1 as it is.
    pub fn echoes(&self, kind: Kind, more: f32, part: f32, (from, heading, at, inside): (V, f32, V, bool), now: u64) -> Vec<Echo> {
        let most = match kind {
            Kind::Bang => 9,
            Kind::Pop => 5,
            // Each of its beats has them.
            Kind::Brap => 1 + (2.0 * more).round() as usize,
            Kind::Crackle => 1,
        };
        let direct = long(less(at, from));
        if part <= 0.0 || most == 0 || !direct.is_finite() {
            return Vec::new();
        }
        let walls: Vec<&Wall> = self.walls.iter().flatten().filter(|w| now < w.seen + OLD).collect();
        let mut found: Vec<(f32, Echo)> = Vec::new();
        let mut add = |path: f32, wall: &Wall, kept: f32| {
            let wait = (path - direct) / SOUND;
            // A bang next to the camera is at 1 up to 6 m.
            let loud = part * kept * 6.0 / path.max(6.0);
            if wait >= SOON && loud > 0.008 {
                let side = crate::punch::ear(from, heading, wall.at, inside);
                let even = 0.5 * (side.left * side.left + side.right * side.right);
                let by = loud * if inside { 0.5 } else { 1.0 } / even.sqrt().max(1e-3);
                let treble = (5500.0 * (-path / 150.0).exp()).clamp(900.0, if inside { 1200.0 } else { 5500.0 });
                found.push((loud, Echo { wait, ear: Ear { left: by * side.left, right: by * side.right, treble } }));
            }
        };
        for w in &walls {
            let kept = 0.15 + 0.85 * w.square.powi(4);
            add(long(less(w.at, at)) + long(less(w.at, from)), w, kept);
            // Between two walls that face each other it goes to and fro.
            for o in walls.iter().filter(|o| dot(o.way, w.way) < -0.9 && o.square > 0.8 && w.square > 0.8) {
                add(2.0 * (w.far + o.far), w, 0.5);
                add(2.0 * (w.far + o.far) + long(less(w.at, at)) + long(less(w.at, from)), w, 0.35);
            }
        }
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut out: Vec<Echo> = Vec::new();
        for (_, e) in found {
            if out.len() < most && out.iter().all(|o| (o.wait - e.wait).abs() >= APART) {
                out.push(e);
            }
        }
        out.sort_by(|a, b| a.wait.total_cmp(&b.wait));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Walls along a street that runs north, `left` and `right` metres away; the car in the middle, the camera behind it.
    fn street(left: f32, right: f32) -> Street {
        let mut s = Street::default();
        for _ in 0..WAYS {
            let way = s.way();
            let wall = if way[0] > 0.0 { right } else { -left };
            let t = wall / way[0];
            let hit = (t < FAR && way[0].abs() > 0.05).then(|| ([wall, way[1] * t, 1.0 + way[2] * t], [-way[0].signum(), 0.0, 0.0]));
            s.saw([0.0, 0.0, 1.0], hit, 1000);
        }
        s
    }
    const PLACE: (V, f32, V, bool) = ([0.0, -5.0, 2.0], 0.0, [0.0, 0.0, 1.0], false);

    #[test]
    fn a_street_answers_from_both_sides() {
        let s = street(12.0, 20.0);
        let e = s.echoes(Kind::Bang, 0.0, 1.0, PLACE, 1100);
        assert!((3..=9).contains(&e.len()), "{e:?}");
        assert!(s.built_up(1100) && !s.built_up(9000) && !Street::default().built_up(0));
        // Out and back over 12 m, less the way straight to the camera.
        assert!((50.0..62.0).contains(&e[0].wait) && e[0].ear.left > 1.5 * e[0].ear.right, "{:?}", e[0]);
        let right = e.iter().find(|e| e.ear.right > e.ear.left).unwrap();
        assert!((98.0..112.0).contains(&right.wait), "{right:?}");
        assert!(e.iter().all(|e| e.ear.left.max(e.ear.right) < 0.45 && e.ear.treble < 5500.0), "well below the bang: {e:?}");
        assert!(e.windows(2).all(|w| w[1].wait - w[0].wait >= APART));
        assert!(s.echoes(Kind::Pop, 0.0, 1.0, PLACE, 1100).len() <= 5 && s.echoes(Kind::Crackle, 0.0, 1.0, PLACE, 1100).len() == 1);
        let soft = s.echoes(Kind::Bang, 0.0, 0.5, PLACE, 1100);
        assert!((soft[0].ear.left / e[0].ear.left - 0.5).abs() < 0.01);
    }
    #[test]
    fn no_walls_no_echo_and_never_a_room() {
        assert!(Street::default().echoes(Kind::Bang, 0.0, 1.0, PLACE, 0).is_empty(), "the open road");
        let s = street(12.0, 20.0);
        assert!(s.echoes(Kind::Bang, 0.0, 0.0, PLACE, 1100).is_empty() && s.echoes(Kind::Bang, 0.0, 1.0, PLACE, 9000).is_empty(), "off, and long gone");
        for wide in [2.0, 4.0, 6.0, 9.0, 30.0, 80.0] {
            let e = street(wide, wide).echoes(Kind::Bang, 0.0, 2.0, PLACE, 1100);
            assert!(e.iter().all(|e| e.wait >= SOON), "{wide}: {e:?}");
        }
        // Further away: later, softer, duller.
        let (near, far) = (street(12.0, 12.0).echoes(Kind::Bang, 0.0, 1.0, PLACE, 1100)[0], street(50.0, 50.0).echoes(Kind::Bang, 0.0, 1.0, PLACE, 1100)[0]);
        assert!(far.wait > 3.0 * near.wait && far.ear.left < 0.4 * near.ear.left && far.ear.treble < near.ear.treble);
        let mut s = Street::default();
        s.saw([0.0; 3], Some(([f32::NAN; 3], [0.0; 3])), 1);
        s.saw([0.0; 3], Some(([10.0, 0.0, -1.0], [0.0, 0.0, 1.0])), 1);
        assert_eq!(s.distances(), [-1; WAYS], "nonsense and the ground");
    }
    /// The player: "when im going into the tunnel, the pops are lacking that tunnelish reverb".
    #[test]
    fn a_tunnel_is_one_and_a_bridge_isnt() {
        // `wide` and `high` for ever along y, or a roof only from `from` to `to` of it.
        let look = |s: &mut Street, ticks: usize, wide: f32, high: Option<f32>, (from, to): (f32, f32), walls: bool| {
            for i in 0..ticks {
                let now = 1000 + 16 * i as u64;
                let up = high.filter(|_| from < 0.0 && to > 0.0).map(|h| ([0.0, 0.0, h], [0.0, 0.0, -1.0]));
                // Without a roof it's somewhere else.
                s.saw_above(if high.is_some() { [0.0; 3] } else { [500.0, 0.0, 0.0] }, up, now);
                let Turn::Side(way) = s.turn() else { continue };
                assert!((long(way) - 1.0).abs() < 0.001);
                let wall = if walls && way[0].abs() > 0.01 { 0.5 * wide / way[0].abs() } else { f32::MAX };
                let roof = high.map(|h| h / way[2]).filter(|t| (from..to).contains(&(way[1] * t)) && (walls || way[0].abs() * t < 0.5 * wide));
                let t = roof.unwrap_or(f32::MAX).min(wall);
                s.saw_side([0.0; 3], (t < NEAR).then(|| (way.map(|v| v * t), [0.0, 0.0, -1.0])), now);
            }
            s.tunnel()
        };
        let ever = (f32::MIN, f32::MAX);
        for (wide, high) in [(8.0, 4.5), (12.0, 5.0), (16.0, 6.5), (24.0, 7.0)] {
            assert!(look(&mut Street::default(), 60, wide, Some(high), ever, true) > 0.95, "{wide} by {high}");
        }
        assert_eq!(look(&mut Street::default(), 60, 12.0, None, ever, true), 0.0, "a narrow street");
        assert_eq!(look(&mut Street::default(), 60, 12.0, None, ever, false), 0.0, "the open");
        // The player: "same thing should apply while under the bridges".
        for (wide, high, long) in [(60.0, 6.0, 7.0), (8.0, 5.0, 4.0), (80.0, 12.0, 9.0)] {
            let mut s = Street::default();
            assert!(look(&mut s, 60, wide, Some(high), (-long, long), false) < 0.05 && s.roofed() > 0.7, "{wide} by {high}: {}", s.roofed());
            assert!(look(&mut s, 60, wide, None, ever, false) < 0.05 && s.roofed() == 0.0, "and out from under it");
        }
        let mut s = Street::default();
        let (soon, on) = (look(&mut s, 3, 12.0, Some(5.0), ever, true), look(&mut s, 14, 12.0, Some(5.0), ever, true));
        assert!(soon < 0.9 && on > 0.9 && s.roofed() > 0.9, "it comes with the tunnel: {soon} {on}");
        let (soon, on) = (look(&mut s, 3, 12.0, None, ever, false), look(&mut s, 45, 12.0, None, ever, false));
        assert!(soon > 0.5 && on < 0.05, "and goes with it: {soon} {on}");
        s.saw_above([0.0; 3], Some(([f32::NAN; 3], [0.0; 3])), 9000);
        assert!(s.tunnel().is_finite());
    }
    /// The player: "when im driving fast i dont want to skip that echo effect".
    #[test]
    fn no_bridge_is_too_short() {
        for (fps, kmh, long) in [(60.0, 300.0, 12.0), (40.0, 250.0, 12.0), (120.0, 350.0, 10.0), (60.0, 120.0, 8.0), (30.0, 200.0, 15.0)] {
            let (mut s, ms, step) = (Street::default(), 1000.0 / fps, kmh / 3.6 / fps);
            // A pop each tick: how much of a roof those have that are heard under the bridge, from 0 to `long`.
            let mut under = Vec::new();
            for i in 0..200 {
                let (y, now) = (step * i as f32 - 60.0, 1000 + (ms * i as f32) as u64);
                let up = s.ahead([0.0, y, 0.0], now);
                s.saw_above(up, (0.0..long).contains(&up[1]).then_some(([0.0, up[1], 7.0], [0.0, 0.0, -1.0])), now);
                if let Turn::Side(_) = s.turn() {
                    s.saw_side([0.0; 3], None, now);
                }
                if (0.0..long).contains(&(y + kmh / 36.0)) {
                    under.push(s.roofed());
                } else if y > long + AROUND + 0.6 * kmh / 3.6 {
                    assert!(s.roofed() < 0.05, "{fps} {kmh}: gone soon after, {}", s.roofed());
                }
            }
            let most = under.iter().copied().fold(0.0, f32::max);
            assert!(most > 0.5 && under.iter().filter(|r| **r > 0.4).count() as f32 >= 0.5 * under.len() as f32, "{fps} fps {kmh} km/h {long} m: {under:?}");
        }
        let mut s = Street::default();
        s.ahead([0.0; 3], 1000);
        assert_eq!(s.ahead([500.0, 0.0, 0.0], 1016), [500.0, 0.0, 0.0], "put somewhere else");
        s.saw_above([0.0; 3], Some(([0.0, 0.0, 6.0], [0.0; 3])), 1032);
        s.saw_above([0.0; 3], None, 1048);
        assert_eq!(s.roofed(), 0.0, "a sign over the road");
    }
    /// The player: "2 roads next to each other, while standing between them the sound doesnt have that echo", and "2-3 meters
    /// outside the echo isnt playing".
    #[test]
    fn beside_a_bridge_it_still_echoes() {
        // Roofs over these stretches of x, for ever along y; the car stands at `x`. The way there may lead from under one.
        let stand = |s: &mut Street, x: f32, roofs: &[(f32, f32, f32)], ticks: u64| {
            let from = [x, 0.0, 0.0];
            for _ in 0..ticks {
                let now = s.then + 16;
                let hit = |way: V| {
                    roofs.iter().find(|r| (r.0..r.1).contains(&(x + way[0] * r.2 / way[2]))).map(|r| (way.map(|v| v * r.2 / way[2]), [0.0, 0.0, -1.0]))
                };
                let up = s.ahead(from, now);
                s.saw_above(up, hit([0.0, 0.0, 1.0]).map(|(at, f)| ([x, 0.0, at[2]], f)), now);
                match s.turn() {
                    Turn::Slant(way) => s.saw_slant(from, hit(way).map(|(at, f)| ([x + at[0], at[1], at[2]], f))),
                    Turn::Side(_) => s.saw_side(from, None, now),
                    Turn::Street(_) => s.saw(from, None, now),
                }
            }
            s.roofed()
        };
        let two = [(-20.0, -2.0, 7.0), (2.0, 20.0, 7.0)];
        let under = stand(&mut Street::default(), 10.0, &two, 60);
        for x in [-1.5, 0.0, 1.5] {
            let between = stand(&mut Street::default(), x, &two, 90);
            assert!(between > 0.7 * under, "between two, never under one: {x} {between} {under}");
        }
        let one = [(0.0, 20.0, 7.0)];
        for from_under in [false, true] {
            let far = [2.0, 4.0, 7.0, 12.0].map(|out| {
                let mut s = Street::default();
                if from_under {
                    // Out at walking pace.
                    for i in 0..60 {
                        stand(&mut s, 3.0 - 0.05 * i as f32, &one, 1);
                    }
                }
                stand(&mut s, -out, &one, 180)
            });
            assert!(far[0] > 0.9 * under && far[1] > 0.8 * under && (0.1..0.8).contains(&far[2]) && far[3] < 0.02, "{from_under}: {far:?}");
        }
        // A house has walls, and an awning is no bridge.
        let mut s = Street::default();
        for i in 0..200 {
            s.saw_above([0.0; 3], None, 1000 + 16 * i);
            if let Turn::Slant(way) = s.turn() {
                s.saw_slant([0.0; 3], Some((way.map(|v| 6.0 * v), [-1.0, 0.0, 0.0])));
            }
        }
        s.saw_slant([0.0; 3], Some(([3.0, 0.0, 3.0], [0.0, 0.0, -1.0])));
        s.saw_slant([0.0; 3], Some(([f32::NAN, 0.0, 5.0], [0.0, 0.0, -1.0])));
        assert_eq!(s.roofs.len(), 0);
        for i in 0..12 {
            s.saw_slant([0.0; 3], Some(([4.0 + (i % 2) as f32 * 1.6, 1.5 * i as f32 - 9.0, 4.5], [0.0, 0.0, -1.0])));
        }
        s.saw_above([0.0; 3], None, 5000);
        assert!(s.roofs.len() > 4 && s.roofed() == 0.0, "along a street");
    }
    /// Read out of the running title: where the player missed the echo, and where there was too much of it.
    #[test]
    fn as_far_as_the_player_wants() {
        for (far, least, most) in [(0.0, 0.9, 1.0), (5.0, 0.9, 1.0), (6.8, 0.6, 0.8), (9.2, 0.1, 0.3), (11.0, 0.0, 0.0)] {
            let mut s = Street::default();
            // Under a bridge with walls, closed to 6 of 8 sides.
            for i in 0..60 {
                s.saw_above([0.0; 3], Some(([0.0, 0.0, 6.7], [0.0, 0.0, -1.0])), 1000 + 16 * i);
                if let Turn::Side(way) = s.turn() {
                    let shut = !matches!(s.up, 0 | 1);
                    s.saw_side([0.0; 3], shut.then(|| (way.map(|v| 10.0 * v), [0.0, 0.0, -1.0])), 1000 + 16 * i);
                }
            }
            assert!((0.3..0.8).contains(&s.tunnel()), "{}", s.tunnel());
            (60..160).for_each(|i| s.saw_above([far, 0.0, 0.0], None, 1000 + 16 * i));
            assert!((least..=most).contains(&s.roofed()) && s.tunnel() < 0.05, "{far} m: {} {}", s.roofed(), s.tunnel());
        }
    }
    /// The player, on "a tunnel no longer cuts off right at its mouth": "seems like it doesnt work".
    #[test]
    fn a_tunnel_rings_out_of_its_mouth() {
        // 11 m wide and 7 high, up to y = 0; out of it at `kmh`.
        for kmh in [20.0f32, 90.0, 250.0] {
            let (mut s, mut y) = (Street::default(), -90.0f32);
            for i in 0u64.. {
                y += kmh / 3.6 / 60.0;
                if y > 60.0 {
                    break;
                }
                let (from, now) = ([0.0, y, 0.0], 1000 + i * 50 / 3);
                let hit = |from: V, way: V| {
                    let t = (7.0 / way[2]).min(5.5 / way[0].abs().max(1e-6));
                    (from[1] + way[1] * t < 0.0).then(|| ([0, 1, 2].map(|i| from[i] + way[i] * t), [0.0, 0.0, -1.0]))
                };
                let up = s.ahead(from, now);
                s.saw_above(up, hit(up, [0.0, 0.0, 1.0]), now);
                match s.turn() {
                    Turn::Slant(way) => s.saw_slant(from, hit(from, way)),
                    Turn::Side(way) => s.saw_side(from, hit(from, way), now),
                    Turn::Street(_) => s.saw(from, None, now),
                }
                // Fast it's as far on as a pop takes to be heard.
                let out = y + kmh / 36.0;
                match out {
                    -50.0..=3.0 => assert!(s.tunnel() > 0.75, "{kmh} km/h, {out} m: {}", s.tunnel()),
                    45.0.. => assert!(s.tunnel() < 0.1, "{kmh} km/h, {out} m: {}", s.tunnel()),
                    _ => {}
                }
            }
        }
    }
    #[test]
    fn it_looks_all_around() {
        let mut s = Street::default();
        let mut ways: Vec<i32> = (0..WAYS)
            .map(|_| {
                let w = s.way();
                s.saw([0.0; 3], None, 0);
                assert!((long(w) - 1.0).abs() < 0.01);
                w[1].atan2(w[0]).to_degrees().round() as i32
            })
            .collect();
        ways.sort_unstable();
        ways.dedup_by_key(|w| w.rem_euclid(360));
        assert_eq!(ways.len(), WAYS);
    }
}
