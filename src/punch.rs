//! A pop of the mod's own: a short, hard blast made from numbers when the title starts, in front of the title's exhaust sound
//! or instead of it. That one is soft, has its bass come late and an echo of half a second, as in a hall. It goes through the
//! host into the title's own output, so it is as loud against the title at any volume.

use crate::pops::{AS_MADE, Config, Kind, Shot};
use crate::street::Echo;
use pengvin_mod::{Host, LogLevel};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const RATE: usize = 48_000;
/// What is kept written ahead, and how much is made at once, in frames.
const AHEAD: usize = 1200;
const BLOCK: usize = 240;
/// Milliseconds from asking the title for a pop until its sound comes out of the mix: what it keeps queued (40 and a few),
/// and the way there. Set by ear in the running title.
const LAG: f32 = 100.0;
/// As many at once; more would be a wall of noise.
const VOICES: usize = 96;
const VARIANTS: usize = 6;
/// How loud the open answers a bang.
const OPEN: f32 = 0.7;
/// Without a word from the script for so long nothing is written any more.
const ASLEEP: u64 = 3000;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

struct Dice(u32);
impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }
    fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.roll()
    }
}

/// One pole, low pass.
#[derive(Clone, Copy, Default)]
struct Low(f32);
impl Low {
    /// How far each sample goes for a corner at `hz`.
    fn part(hz: f32) -> f32 {
        1.0 - (-std::f32::consts::TAU * hz / RATE as f32).exp()
    }
    fn go(&mut self, x: f32, part: f32) -> f32 {
        self.0 += part * (x - self.0);
        self.0
    }
    fn step(&mut self, x: f32, hz: f32) -> f32 {
        self.go(x, Self::part(hz))
    }
}

/// What a blast is made of. Times in seconds, levels against each other.
#[derive(Clone, Copy)]
struct Shape {
    long: f32,
    /// The pressure wave: at its highest from the first sample on.
    blast: f32,
    wave: f32,
    /// More fronts after the first, as the gas goes on burning along the pipe: ragged instead of one clean knock.
    fronts: f32,
    /// The pipe ringing: the lowest of its notes, how loud, how long.
    pipe: f32,
    body: f32,
    ring: f32,
    /// The bass falls from the first to the second.
    bass: (f32, f32),
    deep: f32,
    boom: f32,
    /// Hiss at the front, for how long, and how much of it stays a while.
    crack: f32,
    snap: f32,
    rasp: f32,
    /// How hard all of it runs into the ceiling: louder at the same peak.
    drive: f32,
}

impl Shape {
    /// `part` of the way to one that hits differently, 0: as it is.
    fn toward(self, to: &Self, part: f32) -> Self {
        let on = |a: f32, b: f32| a + (b - a) * part;
        Self {
            blast: on(self.blast, to.blast),
            wave: on(self.wave, to.wave),
            fronts: on(self.fronts, to.fronts),
            body: on(self.body, to.body),
            deep: on(self.deep, to.deep),
            crack: on(self.crack, to.crack),
            snap: on(self.snap, to.snap),
            rasp: on(self.rasp, to.rasp),
            drive: on(self.drive, to.drive),
            ..self
        }
    }
}

/// `punch`: 0 soft, `AS_MADE` as the player found them just right, 100 hard. A brap doesn't care.
fn shape(kind: Kind, punch: i64) -> Shape {
    let made = match kind {
        Kind::Bang => Shape {
            long: 0.32,
            blast: 0.0018,
            wave: 1.0,
            fronts: 0.5,
            pipe: 210.0,
            body: 0.75,
            ring: 0.008,
            bass: (185.0, 52.0),
            deep: 0.65,
            boom: 0.017,
            crack: 1.6,
            snap: 0.0045,
            rasp: 0.3,
            drive: 2.2,
        },
        Kind::Pop | Kind::Brap | Kind::Crackle => Shape {
            long: 0.16,
            blast: 0.0013,
            wave: 1.0,
            fronts: 0.0,
            pipe: 215.0,
            body: 0.8,
            ring: 0.009,
            bass: (150.0, 75.0),
            deep: 0.4,
            boom: 0.02,
            crack: 1.2,
            snap: 0.003,
            rasp: 0.08,
            drive: 1.8,
        },
    };
    let (soft, hard) = match kind {
        Kind::Bang => (
            Shape { blast: 0.0036, wave: 0.5, fronts: 0.1, body: 0.9, crack: 0.12, drive: 1.2, ..made },
            Shape { blast: 0.0016, fronts: 0.95, body: 0.6, crack: 2.9, snap: 0.005, rasp: 0.4, drive: 3.4, ..made },
        ),
        _ => (
            Shape { blast: 0.0028, wave: 0.5, body: 0.9, crack: 0.1, drive: 1.1, ..made },
            Shape { blast: 0.0011, fronts: 0.6, body: 0.7, crack: 2.6, snap: 0.0042, rasp: 0.32, drive: 2.6, ..made },
        ),
    };
    let part = (punch.clamp(0, 100) - AS_MADE) as f32 / AS_MADE as f32;
    let made = match kind {
        Kind::Brap => made,
        _ if part < 0.0 => made.toward(&soft, -part),
        _ => made.toward(&hard, part),
    };
    if kind == Kind::Crackle {
        // The pop's little brother: the same sound, lighter and higher. One of its own was "a bit off" twice.
        Shape { long: 0.13, blast: 0.8 * made.blast, pipe: 275.0, ring: 0.0075, bass: (190.0, 98.0), deep: 0.9 * made.deep, boom: 0.016, ..made }
    } else {
        made
    }
}

/// One of a kind, its peak at 1. No two seeds sound the same.
fn make(kind: Kind, punch: i64, seed: u32) -> Vec<f32> {
    use std::f32::consts::TAU;
    let (s, mut dice) = (shape(kind, punch), Dice(seed.wrapping_mul(0x9e37_79b9) | 1));
    let tune = dice.between(0.9, 1.12);
    // Notes of a pipe with a muffler on it: not in tune with each other.
    let notes = [(1.0, 1.0, 1.0), (1.72, 0.8, 0.8), (2.63, 0.6, 0.6), (4.1, 0.42, 0.42)]
        .map(|(note, loud, long)| (s.pipe * tune * note * dice.between(0.95, 1.05), loud * dice.between(0.8, 1.2), s.ring * long));
    let mut late = 0.0;
    let fronts: Vec<(f32, f32)> = [-0.8, 0.7, -0.5, 0.4]
        .iter()
        .filter(|_| s.fronts > 0.0)
        .map(|loud| {
            late += dice.between(0.0013, 0.0034);
            (late, s.fronts * loud * dice.between(0.7, 1.2))
        })
        .collect();
    let (mut turn, mut hiss, mut soft) = (0.0f32, Low::default(), [Low::default(); 2]);
    let n = (s.long * RATE as f32) as usize;
    let mut out: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let noise = dice.between(-1.0, 1.0);
            let front = |t: f32| if t < 0.0 { 0.0 } else { (1.0 - t / s.blast) * (-t / s.blast).exp() };
            let wave = s.wave * front(t) + fronts.iter().map(|(late, loud)| loud * front(t - late)).sum::<f32>();
            let body: f32 = notes.iter().map(|(hz, loud, long)| loud * (TAU * hz * t).cos() * (-t / long).exp()).sum();
            turn += TAU * tune * (s.bass.1 + (s.bass.0 - s.bass.1) * (-t / (0.35 * s.boom)).exp()) / RATE as f32;
            let deep = turn.sin() * (-t / s.boom).exp();
            // Between about 900 and 5000 Hz: more would hiss.
            let sharp = noise - hiss.step(noise, 900.0);
            let sharp = soft[0].step(sharp, 4200.0);
            let sharp = soft[1].step(sharp, 6500.0);
            let torn: f32 = fronts.iter().filter(|f| t >= f.0).map(|(late, loud)| loud.abs() * (-(t - late) / (0.4 * s.snap)).exp()).sum();
            let crack = sharp * ((-t / s.snap).exp() + torn + s.rasp * (-t / (4.0 * s.snap)).exp());
            let all = wave + 0.5 * s.body * body + s.deep * deep + 1.6 * s.crack * crack;
            (s.drive * all).tanh()
        })
        .collect();
    // No step at the end, and none of the pressure that would only push the speaker aside.
    let mut rest = Low::default();
    for (i, v) in out.iter_mut().enumerate() {
        *v = (*v - rest.step(*v, 28.0)) * ((n - i) as f32 / (0.2 * n as f32)).min(1.0);
    }
    let peak = out.iter().fold(1e-6f32, |p, v| p.max(v.abs()));
    out.iter_mut().for_each(|v| *v /= peak);
    out
}

/// What a wall sends back of a blast: a few at once, as a front isn't flat, without the lowest and highest of it.
fn slap(blast: &[f32], seed: u32) -> Vec<f32> {
    let mut dice = Dice(seed.wrapping_mul(0x85eb_ca6b) | 1);
    let parts: Vec<(usize, f32)> =
        (0..5).map(|i| ((i as f32 * dice.between(1.5, 4.0) * 48.0) as usize, if i == 0 { 1.0 } else { dice.between(0.25, 0.6) })).collect();
    let (mut low, mut high) = (Low::default(), Low::default());
    let mut out: Vec<f32> = (0..blast.len() + 800)
        .map(|i| {
            let all: f32 = parts.iter().filter_map(|&(late, loud)| Some(loud * blast.get(i.checked_sub(late)?)?)).sum();
            let v = high.step(all, 4000.0);
            v - low.step(v, 110.0)
        })
        .collect();
    let peak = out.iter().fold(1e-6f32, |p, v| p.max(v.abs()));
    out.iter_mut().for_each(|v| *v /= peak);
    out
}

/// The bass under a bang: one falling note, felt more than heard, and over before it booms.
fn thump(seed: u32) -> Vec<f32> {
    let mut dice = Dice(seed.wrapping_mul(0x1656_67b1) | 1);
    let (tune, n) = (dice.between(0.94, 1.07), (0.3 * RATE as f32) as usize);
    let mut turn = 0.0f32;
    let mut out: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            turn += std::f32::consts::TAU * tune * (46.0 + 62.0 * (-t / 0.018).exp()) / RATE as f32;
            let loud = (1.0 - (-t / 0.0012).exp()) * (-t / 0.05).exp();
            (1.7 * turn.sin() * loud).tanh() * ((n - i) as f32 / (0.3 * n as f32)).min(1.0)
        })
        .collect();
    let peak = out.iter().fold(1e-6f32, |p, v| p.max(v.abs()));
    // The other way round it would take away from the bang's own bass first.
    out.iter_mut().for_each(|v| *v /= -peak);
    out
}

/// How what comes back fades. Times in seconds.
struct Fade {
    long: f32,
    quick: f32,
    late: f32,
    /// How much of it fades late.
    much: f32,
    dull: f32,
}
const OPEN_AIR: Fade = Fade { long: 0.9, quick: 0.05, late: 0.24, much: 1.0, dull: 0.15 };
/// Half as long again was "the same" to the player: over the engine only its first 0.3 s are heard. So there's more of the late
/// part too. Much more would be a hall.
const BUILDINGS: Fade = Fade { long: 1.5, quick: 0.07, late: 0.5, much: 1.8, dull: 0.25 };

/// What comes back from the open: the ground, kerbs, parked cars, houses far away. Quiet, duller and duller, and not from
/// anywhere. So many answers that none is heard alone: that would crackle. Without it a bang sounds as if in a room that
/// swallows everything.
fn open(seed: u32, f: &Fade) -> Vec<f32> {
    let mut dice = Dice(seed.wrapping_mul(0x27d4_eb2f) | 1);
    let n = (f.long * RATE as f32) as usize;
    let (mut low, mut high, mut roll, mut goal) = (Low::default(), [Low::default(); 2], 1.0f32, 1.0f32);
    let mut out: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let many = 16_000.0;
            let answer = if dice.roll() < many / RATE as f32 { dice.between(-1.0, 1.0) * (RATE as f32 / many).sqrt() } else { 0.0 };
            if i % 1500 == 0 {
                goal = dice.between(0.45, 1.55);
            }
            roll += 0.0012 * (goal - roll);
            let fade = (t / 0.01).min(1.0) * ((-t / f.quick).exp() + f.much * (-t / f.late).exp());
            let part = Low::part(800.0 + 3400.0 * (-t / f.dull).exp());
            let first = high[0].go(answer * fade * roll, part);
            let v = high[1].go(first, part);
            (v - low.step(v, 190.0)) * ((n - i) as f32 / (0.4 * n as f32)).min(1.0)
        })
        .collect();
    let some = &out[RATE / 50..RATE * 6 / 100];
    let by = 0.1 / (some.iter().map(|v| v * v).sum::<f32>() / some.len() as f32).sqrt().max(1e-6);
    out.iter_mut().for_each(|v| *v = (*v * by).clamp(-1.0, 1.0));
    out
}

/// How loud, 1: as loud as it gets. The title's own pops peak at 0.13 or so. 0: none.
pub fn level(c: &Config, shot: &Shot) -> f32 {
    let loud = c.loudness(shot.kind) as f32;
    // What `pops` puts on top of the loudness, and this one's level at 0 dB.
    let (own, base) = match shot.kind {
        Kind::Bang => (5.0, -5.0),
        Kind::Pop => (0.0, -12.0),
        Kind::Brap => (1.0, -23.03),
        Kind::Crackle => (-4.0, -15.0),
    };
    let varies = (shot.db - loud - own).clamp(-9.0, 3.0);
    // A harder hit is louder to the ear at the same peak, by more than it should be: most of that is taken back.
    let (punch, soft, hard) = match shot.kind {
        Kind::Bang => (c.bang_punch, 7.0, 3.5),
        Kind::Pop | Kind::Crackle => (c.pop_punch, 3.0, 5.0),
        Kind::Brap => (AS_MADE, 0.0, 0.0),
    };
    let part = (punch.clamp(0, 100) - AS_MADE) as f32 / AS_MADE as f32;
    let even = if part < 0.0 { -part * soft } else { -part * hard };
    let db = base + varies + even + if loud > 0.0 { 0.3 * loud } else { loud };
    10f32.powf(0.05 * db.min(3.0))
}

/// How fast a blast is played for a pop this many cents higher. Not all the way: slower it's deeper, but not as sharp.
fn pitch(cents: i32) -> f32 {
    2f32.powf(0.55 * cents as f32 / 1200.0)
}

/// Where a sound is for whoever hears it: how loud on the left and right, and what is left of its treble in Hz.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ear {
    pub left: f32,
    pub right: f32,
    pub treble: f32,
}

/// The camera `from`, looking to `heading` (0: along y, more: to the left), `at` the exhausts. `inside`: the camera is in the car.
pub fn ear(from: [f32; 3], heading: f32, at: [f32; 3], inside: bool) -> Ear {
    let d = [at[0] - from[0], at[1] - from[1], at[2] - from[2]];
    let far = d.iter().map(|v| v * v).sum::<f32>().sqrt();
    if !(far.is_finite() && heading.is_finite()) {
        return Ear { left: 0.7, right: 0.7, treble: 20_000.0 };
    }
    let side = if far < 0.1 { 0.0 } else { (d[0] * heading.cos() + d[1] * heading.sin()) / far };
    // Never on one side alone.
    let angle = (1.0 + 0.6 * side.clamp(-1.0, 1.0)) * 0.25 * std::f32::consts::PI;
    let loud = (6.0 / far.max(6.0)) * if inside { 0.5 } else { 1.0 };
    let treble = if inside { 1400.0 } else { (20_000.0 * 10.0 / far.max(10.0)).max(1500.0) };
    // In the middle both are at 1.
    Ear { left: loud * angle.cos() * std::f32::consts::SQRT_2, right: loud * angle.sin() * std::f32::consts::SQRT_2, treble }
}

/// Straight up to 0.85, then ever closer to 1. `Limit` keeps everything below it; this is for what nobody thought of.
fn ceiling(x: f32) -> f32 {
    let over = x.abs() - 0.85;
    if over <= 0.0 { x } else { x.signum() * (0.85 + 0.14 * (over / 0.14).tanh()) }
}

/// As loud as it gets: the title's own sound comes on top, and beyond 1 the host cuts it off, which crackles.
const TOP: f32 = 0.8;
/// Frames it looks ahead, which is also how much later all of it comes out.
const LOOK: usize = 96;
/// Frames until it lets go after a peak.
const HOLD: usize = 720;
/// Turns down in time what would be too loud, all of it for a moment, instead of bending its peaks: that would crackle.
struct Limit {
    /// The frames on their way out, and how far each has to be turned down.
    frames: VecDeque<([f32; 2], f32)>,
    /// What the last `LOOK` frames asked for, and their sum.
    asked: VecDeque<f32>,
    sum: f64,
    now: f32,
    rest: usize,
}

impl Limit {
    fn new() -> Self {
        Self { frames: vec![([0.0; 2], 1.0); LOOK].into(), asked: vec![1.0; LOOK].into(), sum: LOOK as f64, now: 1.0, rest: 0 }
    }
    fn go(&mut self, frame: &mut [f32; 2]) {
        let peak = frame[0].abs().max(frame[1].abs());
        self.frames.push_back((*frame, if peak > TOP { TOP / peak } else { 1.0 }));
        let least = self.frames.iter().fold(1.0f32, |m, f| m.min(f.1));
        // Down at once, kept there for the whole hit, then back up within some 50 ms. The average of it moves softly and is
        // there when the peak is.
        self.rest = if least < 1.0 && least <= self.now { HOLD } else { self.rest.saturating_sub(1) };
        self.now = least.min(if self.rest > 0 { self.now } else { self.now + (1.0 - self.now) * 0.0006 });
        self.asked.push_back(self.now);
        self.sum += f64::from(self.now) - f64::from(self.asked.pop_front().unwrap_or(1.0));
        let by = (self.sum / LOOK as f64) as f32;
        *frame = self.frames.pop_front().map_or([0.0; 2], |(f, _)| f.map(|v| v * by));
    }
}

struct Voice {
    kind: usize,
    which: usize,
    /// The frame it starts at, counted from the first ever written.
    start: u64,
    /// Where it is in its samples, and how far each frame goes.
    at: f64,
    step: f64,
    ear: Ear,
    /// What of the treble goes: `Low::part`, 0: nothing.
    treble: f32,
    dull: [Low; 2],
}

/// Where the `Mixer` keeps what.
mod set {
    pub const BANG: usize = 0;
    pub const POP: usize = 1;
    pub const CRACKLE: usize = 2;
    pub const BANG_WALL: usize = 3;
    pub const POP_WALL: usize = 4;
    pub const THUMP: usize = 5;
    pub const OPEN: usize = 6;
    /// The same between buildings.
    pub const LONG: usize = 7;
    /// Pops as they were made, and what a wall makes of them.
    pub const BRAP: usize = 8;
    pub const BRAP_WALL: usize = 9;
    pub const ALL: usize = 10;
}

/// All of a kind.
fn some(kind: Kind, punch: i64) -> Vec<Vec<f32>> {
    (0..VARIANTS).map(|i| make(kind, punch, 1 + i as u32)).collect()
}
fn walls(blasts: &[Vec<f32>]) -> Vec<Vec<f32>> {
    blasts.iter().enumerate().map(|(i, s)| slap(s, 1 + i as u32)).collect()
}

/// Adds up what sounds. No host in here.
struct Mixer {
    sets: [Vec<Vec<f32>>; set::ALL],
    /// The punch of pops and bangs in them.
    made: [i64; 2],
    voices: Vec<Voice>,
    written: u64,
    /// Where the output is and when that was looked at: the queue empties in steps, the sound doesn't.
    heard: Option<(Instant, f64)>,
    dice: Dice,
    last: [usize; set::ALL],
    limit: Limit,
    late: u32,
}

impl Mixer {
    fn new() -> Self {
        let (bangs, pops) = (some(Kind::Bang, AS_MADE), some(Kind::Pop, AS_MADE));
        let open = |fade| (0..2 * VARIANTS).map(|i| open(1 + i as u32, fade)).collect();
        let (bang_wall, pop_wall) = (walls(&bangs), walls(&pops));
        let thumps = (0..VARIANTS).map(|i| thump(1 + i as u32)).collect();
        Self {
            sets: [bangs, pops.clone(), some(Kind::Crackle, AS_MADE), bang_wall, pop_wall.clone(), thumps, open(&OPEN_AIR), open(&BUILDINGS), pops, pop_wall],
            made: [AS_MADE; 2],
            voices: Vec::new(),
            written: 0,
            heard: None,
            dice: Dice(0x5eed_1e55),
            last: [0; set::ALL],
            limit: Limit::new(),
            late: 0,
        }
    }
    /// Makes pops and bangs again for another punch, one of the two at a time and not while one of them sounds.
    fn tune(&mut self, want: [i64; 2]) {
        use set::{BANG, BANG_WALL, CRACKLE, POP, POP_WALL};
        let busy = |voices: &[Voice], sets: &[usize]| voices.iter().any(|v| sets.contains(&v.kind));
        if self.made[0] != want[0] && !busy(&self.voices, &[POP, CRACKLE, POP_WALL]) {
            self.sets[POP] = some(Kind::Pop, want[0]);
            self.sets[CRACKLE] = some(Kind::Crackle, want[0]);
            self.sets[POP_WALL] = walls(&self.sets[POP]);
            self.made[0] = want[0];
        } else if self.made[1] != want[1] && !busy(&self.voices, &[BANG, BANG_WALL]) {
            self.sets[BANG] = some(Kind::Bang, want[1]);
            self.sets[BANG_WALL] = walls(&self.sets[BANG]);
            self.made[1] = want[1];
        }
    }
    /// `queued`: how many of the frames written haven't been taken yet.
    fn look(&mut self, now: Instant, queued: usize) {
        let taken = self.written.saturating_sub(queued as u64) as f64;
        let at = self.heard.map_or(taken, |(then, at)| {
            let on = at + now.saturating_duration_since(then).as_secs_f64() * RATE as f64;
            on.clamp(taken, taken + 768.0)
        });
        self.heard = Some((now, at));
    }
    fn hit(&mut self, h: &Hit) {
        let Some((then, at)) = self.heard else { return };
        let kind = match (h.kind, h.part) {
            (_, Part::Open) => set::OPEN,
            (_, Part::Long) => set::LONG,
            (_, Part::Thump) => set::THUMP,
            (Kind::Bang, Part::Wall) => set::BANG_WALL,
            (Kind::Bang, Part::Blast) => set::BANG,
            (Kind::Brap, Part::Wall) => set::BRAP_WALL,
            (Kind::Brap, Part::Blast) => set::BRAP,
            (Kind::Pop | Kind::Crackle, Part::Wall) => set::POP_WALL,
            (Kind::Pop, Part::Blast) => set::POP,
            (Kind::Crackle, Part::Blast) => set::CRACKLE,
        };
        let since = h.when.saturating_duration_since(then).as_secs_f64() - then.saturating_duration_since(h.when).as_secs_f64();
        let start = at + (since + 0.001 * f64::from(h.wait)) * RATE as f64 - LOOK as f64;
        if start < self.written as f64 {
            self.late += 1;
        }
        // Many close together would pile up to a hall: one answer from the open does for them.
        let open = |kind: usize| kind == set::OPEN || kind == set::LONG;
        let near = |v: &Voice| open(v.kind) && (start - v.start as f64).abs() < 0.07 * RATE as f64;
        if open(kind) && self.voices.iter().any(|v| near(v) && (v.ear.left > v.ear.right) == (h.ear.left > h.ear.right) && v.ear.left + v.ear.right > 0.99 * (h.ear.left + h.ear.right)) {
            return;
        }
        let all = self.sets[kind].len();
        let which = (self.last[kind] + 1 + (self.dice.roll() * (all - 1) as f32) as usize) % all;
        self.last[kind] = which;
        if self.voices.len() >= VOICES {
            self.voices.remove(0);
        }
        self.voices.push(Voice {
            kind,
            which,
            start: (start.max(0.0) as u64).max(self.written),
            at: 0.0,
            step: f64::from(h.pitch * self.dice.between(0.98, 1.03)),
            ear: h.ear,
            treble: if h.ear.treble < 15_000.0 { Low::part(h.ear.treble) } else { 0.0 },
            dull: [Low::default(); 2],
        });
    }
    /// The next frames, left and right in turn.
    fn mix(&mut self, out: &mut [f32]) {
        out.fill(0.0);
        let from = self.written;
        for v in &mut self.voices {
            let samples = &self.sets[v.kind][v.which];
            let skip = v.start.saturating_sub(from) as usize;
            for frame in out.as_chunks_mut::<2>().0.iter_mut().skip(skip) {
                let (i, part) = (v.at as usize, v.at.fract() as f32);
                let Some(&a) = samples.get(i) else { break };
                let mut s = a + (samples.get(i + 1).unwrap_or(&0.0) - a) * part;
                if v.treble > 0.0 {
                    s = v.dull[0].go(s, v.treble);
                    s = v.dull[1].go(s, v.treble);
                }
                frame[0] += s * v.ear.left;
                frame[1] += s * v.ear.right;
                v.at += v.step;
            }
        }
        self.voices.retain(|v| (v.at as usize) < self.sets[v.kind][v.which].len());
        for frame in out.as_chunks_mut::<2>().0 {
            self.limit.go(frame);
            *frame = frame.map(ceiling);
        }
        self.written += (out.len() / 2) as u64;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Blast,
    /// A wall's answer.
    Wall,
    /// What comes back from the open, and from between buildings.
    Open,
    Long,
    /// The bass under a bang.
    Thump,
}

#[derive(Clone, Copy, Debug)]
struct Hit {
    kind: Kind,
    when: Instant,
    /// Milliseconds from then on.
    wait: f32,
    ear: Ear,
    part: Part,
    /// 1: as made, less: deeper.
    pitch: f32,
}

#[derive(Default)]
struct Shared {
    hits: Mutex<Vec<Hit>>,
    wake: Condvar,
    /// Until when the script wants it to be ready, in milliseconds since the start.
    until: AtomicU64,
    stop: AtomicBool,
    broken: AtomicBool,
    /// The punch pops and bangs should have.
    punch: [AtomicI64; 2],
}

pub struct Punch {
    shared: Arc<Shared>,
    started: Instant,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Punch {
    pub fn new(host: Host) -> Self {
        let (shared, started) = (Arc::new(Shared { punch: [AS_MADE, AS_MADE].map(AtomicI64::new), ..Shared::default() }), Instant::now());
        let its = Arc::clone(&shared);
        let thread = std::thread::Builder::new().name("pops punch".into()).spawn(move || work(host, &its, started));
        if let Err(why) = &thread {
            host.log(LogLevel::Warn, &format!("no punch: {why}"));
            shared.broken.store(true, Ordering::Relaxed);
        }
        Self { shared, started, thread: Mutex::new(thread.ok()) }
    }
    /// Pops may come: the output is kept ready, and they hit as hard as said. Each tick.
    pub fn ready(&self, pops: i64, bangs: i64) {
        self.shared.punch[0].store(pops, Ordering::Relaxed);
        self.shared.punch[1].store(bangs, Ordering::Relaxed);
        let until = self.started.elapsed().as_millis() as u64 + ASLEEP;
        if self.shared.until.swap(until, Ordering::AcqRel) + ASLEEP < until + ASLEEP / 2 {
            drop(lock(&self.shared.hits));
            self.shared.wake.notify_all();
        }
    }
    /// Whether there's an output.
    pub fn works(&self) -> bool {
        !self.shared.broken.load(Ordering::Acquire)
    }
    /// `level` of `shot` as it's heard `around`, `shift` milliseconds later than usual. `bass`: how much of it under a bang.
    pub fn play(&self, shot: &Shot, level: f32, bass: f32, around: &Around, shift: i64) {
        let hits = parts(shot, level, bass, around, shift);
        lock(&self.shared.hits).extend(hits);
    }
    pub fn stop(&self) {
        self.shared.stop.store(true, Ordering::Release);
        drop(lock(&self.shared.hits));
        self.shared.wake.notify_all();
        if let Some(thread) = lock(&self.thread).take() {
            let _ = thread.join();
        }
    }
}

/// How a shot is heard where the player is.
pub struct Around<'a> {
    pub ear: Ear,
    pub echoes: &'a [Echo],
    /// How much comes back from the open, 1 as it is, and whether there are buildings, where it goes on for longer.
    pub open: f32,
    pub long: bool,
}

/// All that is heard of a shot from now on.
fn parts(shot: &Shot, level: f32, bass: f32, around: &Around, shift: i64) -> Vec<Hit> {
    let &Around { ear, echoes, open, long } = around;
    let (when, wait) = (Instant::now(), LAG + shift as f32 + shot.wait as f32);
    let hit = |ear: Ear, later: f32, part: Part| {
        let ear = Ear { left: ear.left * level, right: ear.right * level, ..ear };
        let pitch = if matches!(part, Part::Blast | Part::Wall) { pitch(shot.cents) } else { 1.0 };
        Hit { kind: shot.kind, when, wait: wait + later, ear, part, pitch }
    };
    let mut hits = vec![hit(ear, 0.0, Part::Blast)];
    if bass > 0.0 && shot.kind == Kind::Bang {
        hits.push(hit(Ear { left: ear.left * bass, right: ear.right * bass, ..ear }, 0.0, Part::Thump));
    }
    hits.extend(echoes.iter().map(|e| hit(e.ear, e.wait, Part::Wall)));
    let open = open
        * match shot.kind {
            Kind::Bang => OPEN,
            Kind::Pop => 0.6 * OPEN,
            Kind::Crackle => 0.6 * OPEN,
            // So close together that it would only blur them.
            Kind::Brap => 0.0,
        };
    if open > 0.0 {
        // From all around, and not as much less further away as the bang itself.
        let by = open * ear.left.max(ear.right).max(0.0).sqrt();
        for (left, right) in [(by, 0.3 * by), (0.3 * by, by)] {
            hits.push(hit(Ear { left, right, treble: ear.treble }, 5.0, if long { Part::Long } else { Part::Open }));
        }
    }
    hits
}

fn work(host: Host, shared: &Shared, started: Instant) {
    let mut mixer = Mixer::new();
    let audio = host.audio();
    let made = started.elapsed().as_millis();
    let asleep = || shared.until.load(Ordering::Acquire) < started.elapsed().as_millis() as u64;
    let stop = || shared.stop.load(Ordering::Acquire);
    let (mut stream, mut tries, mut block) = (None, 0, [0f32; 2 * BLOCK]);
    while !stop() {
        if asleep() && mixer.voices.is_empty() {
            if let Some(id) = stream {
                audio.stream_set_paused(id, true);
            }
            let mut hits = lock(&shared.hits);
            while asleep() && !stop() {
                hits = shared.wake.wait_timeout(hits, Duration::from_millis(500)).map_or_else(|e| e.into_inner().0, |r| r.0);
            }
            hits.clear();
            drop(hits);
            mixer.heard = None;
            if let Some(id) = stream {
                audio.stream_set_paused(id, false);
            }
            continue;
        }
        let Some(id) = stream else {
            stream = audio.stream_open(RATE as u32, 2, 1.0);
            tries += 1;
            if stream.is_some() {
                host.log(LogLevel::Info, &format!("ready: the punch's sounds were made in {made} ms, its output is open"));
            } else if tries >= 5 {
                shared.broken.store(true, Ordering::Release);
                return host.log(LogLevel::Warn, "no punch: the host gave no sound output");
            } else {
                std::thread::sleep(Duration::from_secs(2));
            }
            continue;
        };
        let mut queued = audio.stream_queued(id);
        mixer.tune([0, 1].map(|i| shared.punch[i].load(Ordering::Relaxed)));
        mixer.look(Instant::now(), queued);
        for hit in std::mem::take(&mut *lock(&shared.hits)) {
            mixer.hit(&hit);
        }
        while queued < AHEAD {
            mixer.mix(&mut block);
            let taken = audio.stream_write(id, &block);
            if taken != block.len() {
                mixer.written -= (BLOCK - (taken / 2).min(BLOCK)) as u64;
                break;
            }
            queued += BLOCK;
        }
        std::thread::sleep(Duration::from_millis(3));
    }
    if let Some(id) = stream {
        audio.stream_close(id);
    }
    if mixer.late != 0 {
        host.log(LogLevel::Info, &format!("punch: {} came late", mixer.late));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pops::FULL_SEND;

    /// Its average level between two times in milliseconds, against its peak.
    fn power(s: &[f32], from: f32, to: f32) -> f32 {
        let (a, b) = ((from * 48.0) as usize, ((to * 48.0) as usize).min(s.len()));
        10.0 * (s[a..b].iter().map(|v| v * v).sum::<f32>() / (b - a) as f32).log10()
    }

    /// For the ears and `model` scripts: `PUNCH_WAVS=<folder> cargo test`.
    fn keep(name: &str, s: &[f32], channels: u16) {
        let Some(to) = std::env::var_os("PUNCH_WAVS") else { return };
        let (bytes, frame) = (2 * s.len() as u32, 2 * channels);
        let mut wav = Vec::new();
        for part in [&b"RIFF"[..], &(36 + bytes).to_le_bytes(), b"WAVEfmt ", &16u32.to_le_bytes(), &1u16.to_le_bytes(), &channels.to_le_bytes()] {
            wav.extend(part);
        }
        for part in [&48_000u32.to_le_bytes()[..], &(48_000 * u32::from(frame)).to_le_bytes(), &frame.to_le_bytes(), &16u16.to_le_bytes(), b"data", &bytes.to_le_bytes()] {
            wav.extend(part);
        }
        wav.extend(s.iter().flat_map(|v| ((v * 32_767.0) as i16).to_le_bytes()));
        std::fs::write(std::path::Path::new(&to).join(format!("{name}.wav")), wav).unwrap();
    }
    /// What comes out for one shot, from the moment it hits, left and right.
    fn heard(kind: Kind, loud: f32, open: f32) -> [Vec<f32>; 2] {
        with(kind, loud, open, 0.0, false)
    }
    fn with(kind: Kind, loud: f32, open: f32, bass: f32, long: bool) -> [Vec<f32>; 2] {
        let mut m = Mixer::new();
        let now = Instant::now();
        m.look(now, 0);
        let shot = Shot { kind, db: 0.0, cents: 0, flame: 0.0, wait: 0, most: 1 };
        let ear = Ear { left: 1.0, right: 1.0, treble: 20_000.0 };
        for hit in parts(&shot, loud, bass, &Around { ear, echoes: &[], open, long }, 0) {
            m.hit(&Hit { when: now, wait: hit.wait - LAG + LOOK as f32 / 48.0, ..hit });
        }
        let mut out = vec![0.0; 4 * RATE];
        m.mix(&mut out);
        assert!(m.voices.is_empty());
        out.drain(..2 * LOOK);
        keep(&(format!("{kind:?}-open-{open}{}", if loud == 0.6 { String::new() } else { format!("-loud-{loud}") }) + &if bass > 0.0 { format!("-bass-{bass}") } else { String::new() } + if long { "-long" } else { "" }).to_lowercase(), &out, 2);
        [0, 1].map(|side| out.iter().skip(side).step_by(2).copied().collect())
    }
    /// The player: "a balloon popping in a perfectly echo proof room". In the recordings it stays 15 to 20 dB down for a while.
    #[test]
    fn the_open_answers() {
        for (kind, least, most) in [(Kind::Bang, -25.0, -15.0), (Kind::Pop, -30.0, -17.0), (Kind::Crackle, -30.0, -17.0)] {
            let [left, right] = heard(kind, 0.6, 1.0);
            let hit = power(&left, 0.0, 10.0);
            let after = [(60.0, 100.0), (150.0, 250.0), (350.0, 450.0), (800.0, 900.0)].map(|(a, b)| power(&left, a, b) - hit);
            assert!((least..most).contains(&after[0]), "{kind:?} {after:?}");
            assert!(after[1] < after[0] - 3.0 && after[2] < after[1] - 4.0 && after[2] > -50.0 && after[3] < -48.0, "it rolls away: {kind:?} {after:?}");
            let (a, b) = (&left[4800..14_400], &right[4800..14_400]);
            let of = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>();
            assert!(of(a, b) / (of(a, a) * of(b, b)).sqrt() < 0.75, "from all around");
            assert!(power(&heard(kind, 0.6, 0.0)[0], 150.0, 250.0) < hit - 45.0, "switched off");
        }
        assert!(power(&heard(Kind::Brap, 0.6, 1.0)[0], 150.0, 250.0) < -60.0, "a brap stays as it is");
        // One after the other they don't pile up.
        let mut m = Mixer::new();
        let now = Instant::now();
        m.look(now, 0);
        for i in 0..20 {
            let shot = Shot { kind: Kind::Bang, db: 0.0, cents: 0, flame: 0.0, wait: 15 * i, most: 1 };
            parts(&shot, 0.6, 0.0, &Around { ear: Ear { left: 1.0, right: 1.0, treble: 20_000.0 }, echoes: &[], open: 1.0, long: i % 2 == 0 }, 0).iter().for_each(|h| m.hit(&Hit { when: now, ..*h }));
        }
        assert_eq!(m.voices.iter().filter(|v| v.kind == set::OPEN || v.kind == set::LONG).count(), 2 * 4);
    }
    #[test]
    fn they_hit_at_once_and_fade() {
        for (name, kind) in [("bang", Kind::Bang), ("pop", Kind::Pop), ("crackle", Kind::Crackle)] {
            for seed in 1..=VARIANTS as u32 {
                let s = make(kind, AS_MADE, seed);
                let at = s.iter().position(|v| v.abs() > 0.7).unwrap();
                assert!(at < 48, "{name} {seed}: within a millisecond, not after {at}");
                assert!(s.iter().all(|v| v.is_finite() && v.abs() <= 1.0) && s.last().unwrap().abs() < 0.001);
                let (first, end) = (power(&s, 0.0, 8.0), power(&s, 0.7 * s.len() as f32 / 48.0, s.len() as f32 / 48.0));
                // A crackle is over sooner.
                let least = if kind == Kind::Crackle { -11.0 } else { -7.0 };
                assert!(first > least && end < first - 25.0, "{name} {seed}: {first} {end}");
                keep(&format!("{name}-{seed}"), &s, 1);
            }
        }
        assert_ne!(make(Kind::Bang, AS_MADE, 1), make(Kind::Bang, AS_MADE, 2));
        assert!((0.5..0.6).contains(&pitch(-1900)) && pitch(0) == 1.0 && pitch(200) > 1.0);
        for n in 1..=VARIANTS as u32 {
            // The bang is the bazooka: fuller than a pop. And dry: what stays behind would sound like a room.
            let bang = make(Kind::Bang, AS_MADE, n);
            let fuller = power(&bang, 0.0, 40.0) - power(&make(Kind::Pop, AS_MADE, n), 0.0, 40.0);
            // Not by more: driven harder it was "a little too raw".
            assert!(fuller > 2.0, "{n}: {fuller}");
            assert!(power(&bang, 60.0, 100.0) < power(&bang, 0.0, 10.0) - 13.0 && power(&bang, 100.0, 150.0) < power(&bang, 0.0, 10.0) - 23.0);
        }
    }

    /// The player: "when setting the sound loud with echo etc. i think the sound is cracking".
    #[test]
    fn loud_ones_dont_crackle() {
        for open in [0.0, 2.0] {
            let (soft, loud) = (heard(Kind::Bang, 0.3, open), heard(Kind::Bang, 1.41, open));
            for (soft, loud) in soft.iter().zip(&loud) {
                assert!(loud.iter().all(|v| v.abs() <= TOP + 0.001));
                // The same blast, only louder: what is left without it is what a bent peak adds.
                for (from, to) in [(0, 240), (240, 480), (480, 960)] {
                    let (a, b) = (&soft[from..to], &loud[from..to]);
                    let of = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>();
                    let same = of(a, b) / (of(a, a) * of(b, b)).sqrt();
                    assert!(same > 0.999, "{open} {from}: {same}");
                }
                assert!(power(loud, 60.0, 100.0) > power(soft, 60.0, 100.0) + 8.0, "and what follows is louder");
            }
        }
        // Many at once, and nothing at all.
        let mut l = Limit::new();
        let mut dice = Dice(7);
        for i in 0..40_000 {
            let mut f = [dice.between(-6.0, 6.0) * if i % 9000 < 3000 { 1.0 } else { 0.1 }, 0.0];
            l.go(&mut f);
            assert!(f[0].abs() <= TOP + 0.001, "{i}: {}", f[0]);
        }
        let mut last = [1.0; 2];
        (0..30_000).for_each(|_| {
            last = [0.5; 2];
            l.go(&mut last);
        });
        assert!((last[0] - 0.5).abs() < 0.001, "back to normal: {last:?}");
    }
    /// Of all of it, how much is above `hz`, in dB.
    fn bright(s: &[f32], hz: f32) -> f32 {
        let mut low = [Low::default(); 2];
        let high: Vec<f32> = s.iter().map(|&v| low.iter_mut().fold(v, |v, l| v - l.step(v, hz))).collect();
        power(&high, 0.0, 60.0) - power(s, 0.0, 60.0)
    }
    /// The player: "would be nice if i could set punch for pop and bang separately".
    #[test]
    fn punch_makes_them_harder() {
        for kind in [Kind::Bang, Kind::Pop, Kind::Crackle] {
            for seed in 1..=VARIANTS as u32 {
                let of = |punch| bright(&make(kind, punch, seed), 1500.0);
                let all = [0, 25, 50, 75, 100].map(of);
                assert!(all.windows(2).all(|w| w[1] > w[0] + 0.3) && all[4] > all[0] + 7.0, "{kind:?} {seed}: {all:?}");
            }
        }
        for (name, kind) in [("bang", Kind::Bang), ("pop", Kind::Pop)] {
            for (p, seed) in [0, 100].iter().flat_map(|&p| (1..=VARIANTS as u32).map(move |seed| (p, seed))) {
                keep(&format!("{name}-punch{p}-{seed}"), &make(kind, p, seed), 1);
            }
        }
        assert_eq!(make(Kind::Brap, 0, 3), make(Kind::Pop, AS_MADE, 3), "a brap is made of the pops it was just right with");
        let mut m = Mixer::new();
        let was = m.sets.clone();
        m.tune([80, 20]);
        assert_eq!((m.made, m.sets[set::BANG] == was[set::BANG]), ([80, 50], true), "one at a time");
        m.tune([80, 20]);
        assert_eq!(m.made, [80, 20]);
        for (i, (a, b)) in was.iter().zip(&m.sets).enumerate() {
            assert_eq!(a == b, matches!(i, set::THUMP | set::OPEN | set::LONG | set::BRAP | set::BRAP_WALL), "{i}");
        }
        m.look(Instant::now(), 0);
        m.hit(&Hit { kind: Kind::Pop, when: Instant::now(), wait: 0.0, ear: Ear { left: 1.0, right: 1.0, treble: 20_000.0 }, part: Part::Blast, pitch: 1.0 });
        m.tune([50, 20]);
        assert_eq!(m.made, [80, 20], "not while one sounds");
        m.tune([50, 50]);
        assert_eq!(m.made, [80, 50]);
    }
    /// The slider before this one was "unnoticable".
    #[test]
    fn bass_can_be_heard() {
        let low = |bass: f32| {
            let [left, _] = with(Kind::Bang, 0.5, 1.0, bass, false);
            let mut under = [Low::default(); 3];
            let deep: Vec<f32> = left.iter().map(|&v| under.iter_mut().fold(v, |v, l| l.step(v, 110.0))).collect();
            (power(&deep, 0.0, 80.0), power(&deep, 200.0, 300.0))
        };
        let (none, half, full) = (low(0.0), low(0.5), low(1.0));
        assert!(half.0 > none.0 + 4.0 && full.0 > half.0 + 2.5, "{none:?} {half:?} {full:?}");
        assert!(full.1 < full.0 - 25.0, "and it doesn't boom");
    }
    /// "it could last a little longer with buildings". What counts is how long it stays above an idling engine, 30 dB down.
    #[test]
    fn it_takes_longer_between_buildings() {
        let last = |long| {
            let [left, _] = with(Kind::Bang, 0.6, 1.0, 0.0, long);
            let hit = power(&left, 0.0, 10.0);
            (3..60).find(|&i| power(&left, 20.0 * i as f32, 20.0 * (i + 3) as f32) < hit - 30.0).unwrap()
        };
        let (open, built) = (last(false), last(true));
        assert!((1.6..2.3).contains(&(built as f32 / open as f32)), "{open} {built}");
    }
    #[test]
    fn how_loud() {
        let c = Config { loud: 0, bang_loud: 0, ..Config::default().choose(FULL_SEND) };
        let shot = |kind, db| Shot { kind, db, cents: 0, flame: 0.0, wait: 0, most: 1 };
        let bang = level(&c, &shot(Kind::Bang, 5.0));
        assert!((0.5..0.6).contains(&bang), "{bang}");
        assert!(level(&c, &shot(Kind::Pop, 0.0)) < 0.5 * bang && level(&c, &shot(Kind::Crackle, -4.0)) < 0.75 * level(&c, &shot(Kind::Pop, 0.0)));
        for other in [Config { loud: -12, ..c }, Config { loud: 24, bang_loud: 24, ..c }, Config { pop_punch: 0, bang_punch: 100, ..c }] {
            assert_eq!(level(&other, &shot(Kind::Brap, 7.0)), level(&c, &shot(Kind::Brap, 7.0)), "a brap is always the same");
        }
        let punched = |bang_punch| level(&Config { bang_punch, ..c }, &shot(Kind::Bang, 5.0));
        assert!(punched(0) > punched(AS_MADE) && punched(AS_MADE) == bang && punched(100) < bang, "as loud, not louder");
        assert!((20.0 * level(&c, &shot(Kind::Brap, 7.0)).log10() + 21.2).abs() < 0.1, "as on 2026-12-30, when it was just right");
        let (loud, soft) = (Config { bang_loud: 24, ..c }, Config { bang_loud: -12, ..c });
        assert!(level(&loud, &shot(Kind::Bang, 29.0)) > 1.2 && level(&soft, &shot(Kind::Bang, -7.0)) < 0.3 * bang);
        assert!(level(&loud, &shot(Kind::Bang, 30.0)) <= 1.42);
        assert!([0.5f32, 0.9, 1.5, 3.0, 40.0].iter().all(|&x| ceiling(x) < 1.0 && ceiling(-x) == -ceiling(x)));
    }

    #[test]
    fn where_it_is() {
        let behind = ear([0.0, -6.0, 1.5], 0.0, [0.0, -2.0, 0.4], false);
        assert!((behind.left - 1.0).abs() < 0.01 && (behind.right - 1.0).abs() < 0.01);
        // The car to the right of a camera that looks north, then of one that looks west.
        let right = ear([0.0; 3], 0.0, [5.0, 0.0, 0.0], false);
        assert!(right.right > 1.2 && right.left > 0.4 && right.left < 0.6);
        assert!(ear([0.0; 3], std::f32::consts::FRAC_PI_2, [0.0, 5.0, 0.0], false).right > 1.2);
        let far = ear([0.0; 3], 0.0, [0.0, 48.0, 0.0], false);
        assert!(far.left < 0.2 && far.treble < 5000.0);
        let inside = ear([0.0; 3], 0.0, [0.0, -2.0, 0.0], true);
        assert!(inside.left < 0.6 && inside.treble < 2000.0);
        assert_eq!(ear([f32::NAN; 3], 0.0, [0.0; 3], false).left, 0.7);
    }

    /// An output that takes 512 frames at a time, a thread that wakes up when it likes: each blast is where it should be.
    #[test]
    fn they_come_on_time() {
        let zero = Instant::now();
        let at = |ms: f64| zero + Duration::from_secs_f64(0.001 * ms);
        let mut m = Mixer::new();
        // One sharp sample instead.
        m.sets = [(); set::ALL].map(|()| vec![vec![1.0]; VARIANTS]);
        let ear = Ear { left: 0.5, right: 0.5, treble: 20_000.0 };
        // A brap, and two ticks apart.
        let asked = [(300.0, 0), (300.0, 15), (300.0, 30), (417.0, 0), (433.0, 0), (700.0, 0)];
        let (mut out, mut taken, mut now, mut next, mut block) = (Vec::new(), 0usize, 0.0, 0, [0.0; 2 * BLOCK]);
        while now < 1000.0 {
            now += [3.1, 3.4, 3.2, 9.0, 3.3][out.len() / 2 % 5];
            taken = taken.max(((now / 10.667) as usize * 512).min(out.len() / 2));
            let mut queued = out.len() / 2 - taken;
            m.look(at(now), queued);
            while next < asked.len() && asked[next].0 <= now {
                m.hit(&Hit { kind: Kind::Pop, when: at(asked[next].0), wait: LAG + asked[next].1 as f32, ear, part: Part::Blast, pitch: 1.0 });
                next += 1;
            }
            while queued < AHEAD {
                m.mix(&mut block);
                out.extend(block);
                queued += BLOCK;
            }
        }
        let heard: Vec<f64> = out.chunks(2).enumerate().filter(|f| f.1[0] > 0.3).map(|f| f.0 as f64 / 48.0).collect();
        assert_eq!((heard.len(), m.late), (asked.len(), 0), "{heard:?}");
        for (h, a) in heard.iter().zip(asked) {
            let off = h - (a.0 + f64::from(LAG) + a.1 as f64);
            assert!((-3.0..=14.0).contains(&off), "{off} ms off: {heard:?}");
        }
        assert!((heard[1] - heard[0] - 15.0).abs() < 0.1 && (heard[2] - heard[1] - 15.0).abs() < 0.1);
    }

    #[test]
    fn a_crowd_stays_below_the_ceiling() {
        let mut m = Mixer::new();
        let now = Instant::now();
        m.look(now, 0);
        let ear = Ear { left: 1.4, right: 1.4, treble: 20_000.0 };
        for i in 0..130 {
            m.hit(&Hit { kind: Kind::Bang, when: now, wait: i as f32, ear, part: if i % 3 != 0 { Part::Wall } else { Part::Blast }, pitch: 0.8 });
        }
        assert!(m.voices.len() == VOICES);
        let mut out = vec![0.0; 2 * RATE];
        m.mix(&mut out);
        assert!(out.iter().all(|v| v.abs() < 1.0) && m.voices.is_empty());
    }
}
