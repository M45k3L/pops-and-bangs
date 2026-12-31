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

#[derive(Clone, Copy, Debug)]
struct Wall {
    at: V,
    way: V,
    far: f32,
    /// How squarely it faces the car, 0 to 1: a wall at an angle sends the sound elsewhere.
    square: f32,
    seen: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Echo {
    /// Milliseconds after the bang itself.
    pub wait: f32,
    pub ear: Ear,
}

#[derive(Default)]
pub struct Street {
    walls: [Option<Wall>; WAYS],
    next: usize,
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
    /// Whether there are buildings around, not just one somewhere: then what comes back takes longer to fade.
    pub fn built_up(&self, now: u64) -> bool {
        self.walls.iter().flatten().filter(|w| now < w.seen + OLD && w.far < 80.0).count() >= 3
    }
    /// How far the walls are, for the log.
    pub fn distances(&self) -> Vec<i32> {
        (0..WAYS).map(|i| self.walls[i * 5 % WAYS].map_or(-1, |w| w.far as i32)).collect()
    }
    /// The echoes of a bang at `at` for a camera at `from`, the first one first. `part`: how loud, 1 as it is.
    pub fn echoes(&self, kind: Kind, part: f32, (from, heading, at, inside): (V, f32, V, bool), now: u64) -> Vec<Echo> {
        let most = match kind {
            Kind::Bang => 9,
            Kind::Pop => 5,
            Kind::Brap | Kind::Crackle => 1,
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
        let e = s.echoes(Kind::Bang, 1.0, PLACE, 1100);
        assert!((3..=9).contains(&e.len()), "{e:?}");
        assert!(s.built_up(1100) && !s.built_up(9000) && !Street::default().built_up(0));
        // Out and back over 12 m, less the way straight to the camera.
        assert!((50.0..62.0).contains(&e[0].wait) && e[0].ear.left > 1.5 * e[0].ear.right, "{:?}", e[0]);
        let right = e.iter().find(|e| e.ear.right > e.ear.left).unwrap();
        assert!((98.0..112.0).contains(&right.wait), "{right:?}");
        assert!(e.iter().all(|e| e.ear.left.max(e.ear.right) < 0.45 && e.ear.treble < 5500.0), "well below the bang: {e:?}");
        assert!(e.windows(2).all(|w| w[1].wait - w[0].wait >= APART));
        assert!(s.echoes(Kind::Pop, 1.0, PLACE, 1100).len() <= 5 && s.echoes(Kind::Crackle, 1.0, PLACE, 1100).len() == 1);
        let soft = s.echoes(Kind::Bang, 0.5, PLACE, 1100);
        assert!((soft[0].ear.left / e[0].ear.left - 0.5).abs() < 0.01);
    }
    #[test]
    fn no_walls_no_echo_and_never_a_room() {
        assert!(Street::default().echoes(Kind::Bang, 1.0, PLACE, 0).is_empty(), "the open road");
        let s = street(12.0, 20.0);
        assert!(s.echoes(Kind::Bang, 0.0, PLACE, 1100).is_empty() && s.echoes(Kind::Bang, 1.0, PLACE, 9000).is_empty(), "off, and long gone");
        for wide in [2.0, 4.0, 6.0, 9.0, 30.0, 80.0] {
            let e = street(wide, wide).echoes(Kind::Bang, 2.0, PLACE, 1100);
            assert!(e.iter().all(|e| e.wait >= SOON), "{wide}: {e:?}");
        }
        // Further away: later, softer, duller.
        let (near, far) = (street(12.0, 12.0).echoes(Kind::Bang, 1.0, PLACE, 1100)[0], street(50.0, 50.0).echoes(Kind::Bang, 1.0, PLACE, 1100)[0]);
        assert!(far.wait > 3.0 * near.wait && far.ear.left < 0.4 * near.ear.left && far.ear.treble < near.ear.treble);
        let mut s = Street::default();
        s.saw([0.0; 3], Some(([f32::NAN; 3], [0.0; 3])), 1);
        s.saw([0.0; 3], Some(([10.0, 0.0, -1.0], [0.0, 0.0, 1.0])), 1);
        assert_eq!(s.distances(), [-1; WAYS], "nonsense and the ground");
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
