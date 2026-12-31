//! A pop of the mod's own: a short, hard blast made from numbers when the title starts, in front of the title's exhaust sound
//! or instead of it. That one is soft, has its bass come late and an echo of half a second, as in a hall. It goes through the
//! host into the title's own output, so it is as loud against the title at any volume.

use crate::pops::{AS_MADE, BRAP_LOUD, Config, Kind, Shot};
use crate::street::Echo;
use crate::torch;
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
const VOICES: usize = 256;
const VARIANTS: usize = 6;
/// How loud the open answers a bang.
const OPEN: f32 = 0.7;
/// And each of a loud brap's beats that it answers. All in all it's as much as for a bang, more would be a hall.
const BRAP_OPEN: f32 = 0.8;
/// Milliseconds after it: a brap goes on for some 100, and an answer in between would blur its beats.
const BRAP_LATE: f32 = 40.0;
/// How loud a tunnel rings on after a bang.
const TUNNEL: f32 = 1.5;
/// How hard its walls and roof hit back before that, and how much of its bass it adds: one wash alone was "kinda flat, it needs
/// a little punch".
const SLAPS: f32 = 0.75;
const TUNNEL_BASS: f32 = 0.4;
const SLAPS_FADE: f32 = 0.03;
/// And how much louder the blast itself is in there, with nowhere to go.
const PRESSED: f32 = 0.25;
/// How loud a bridge above answers, the first time, and what is left of it each time after. With a tunnel's bass and slaps it was
/// "too muffled, loosing that clarity": the blast stays as in the open, and nothing comes back sooner than `DECK_SOON` ms.
const DECK: f32 = 0.43;
const DECK_LEFT: f32 = 0.5;
const DECK_SOON: f32 = 28.0;
const DECK_RING: f32 = 0.43;
/// That alone was thin, with the open sky as loud as ever behind it: "almost like the bridge isnt solid". So it answers with all
/// of the slab. The player found it right under one of `RIGHT_AT` m, and wanted a lower one a little louder: it's a shorter way.
const RIGHT_AT: f32 = 8.8;
const SLAB: f32 = 1.15;
const COVERED: f32 = 0.6;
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

/// `punch`: 0 soft, `AS_MADE` as the player found them just right, 100 hard. Of a brap how much edge it has: 0 the pops it was just
/// right with, 100 still pops, a third of the way to a bang.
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
        Kind::Brap => made.toward(&Shape { fronts: 0.15, deep: 0.45, crack: 1.6, rasp: 0.06, drive: 1.9, ..made }, 0.01 * punch.clamp(0, 100) as f32),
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

/// How long a tunnel goes on, in seconds.
const TUNNEL_LONG: f32 = 3.2;
/// And a bridge: much of it is gone at the sides.
const BRIDGE_LONG: f32 = 1.1;
/// What a tunnel makes of a blast: its walls, roof and road send it to and fro, each time a little less of it, with first the
/// treble gone. Every way there is on which it gets to somebody behind the car is in here, as if the walls were mirrors. First
/// the few that come straight to and fro, each a slap of its own, then all the others, which ring on behind them.
fn tunnel(blast: &[f32], seed: u32) -> [Vec<f32>; 2] {
    let mut dice = Dice(seed.wrapping_mul(0x2545_f491) | 1);
    let n = (TUNNEL_LONG * RATE as f32) as usize;
    // Metres: how wide and high it is, how far from its middle and floor the exhausts are, and where the ears are.
    let (wide, high) = (dice.between(9.5, 12.5), dice.between(5.3, 6.6));
    let (side, floor, back) = (dice.between(-2.5, 2.5), 0.4, 6.0);
    let (ear_side, ear_floor) = (side + dice.between(-0.8, 0.8), 1.8);
    let kept = 0.966f32;
    let mut all = vec![0.0f32; n];
    let mut slaps = vec![0.0f32; RATE / 5 + blast.len()];
    let far = back + 343.0 * TUNNEL_LONG;
    let (across, upward) = ((far / wide) as i32 + 1, (far / (2.0 * high)) as i32 + 1);
    for a in -across..=across {
        let x = a as f32 * wide + if a % 2 == 0 { side } else { -side } - ear_side;
        for u in -upward..=upward {
            // Off the road first, and not.
            for (z, times) in [(2.0 * u as f32 * high + floor, 2 * u.abs()), (2.0 * u as f32 * high - floor, (2 * u - 1).abs())] {
                let times = times + a.abs();
                // Rough walls: after a few of them nothing is where a mirror would have it.
                let rough = 0.12 * times.min(12) as f32;
                let way = (x * x + (z - ear_floor).powi(2) + back * back).sqrt() + rough * dice.between(-1.0, 1.0);
                let late = (way - back) / 343.0;
                // What comes at once with the blast isn't heard as an answer.
                if late < 0.012 {
                    continue;
                }
                if times <= 5 && (a == 0 || u == 0) && late < 0.18 {
                    // The next pop of the limiter comes after some 80 ms, and has to stand out.
                    let by = (-late / SLAPS_FADE).exp() * (0.8 * times as f32 + 0.6).recip().min(1.0) * dice.between(0.8, 1.2);
                    slaps[(late * RATE as f32) as usize..].iter_mut().zip(blast).for_each(|(s, b)| *s += by * b);
                    continue;
                }
                let turned = if times > 3 && dice.roll() < 0.5 { -1.0 } else { 1.0 };
                if let Some(v) = all.get_mut((late * RATE as f32) as usize) {
                    *v += turned * kept.powi(times) * back / way;
                }
            }
        }
    }
    let mut soft = [Low::default(); 2];
    for (i, v) in all.iter_mut().enumerate() {
        let part = Low::part(1000.0 + 4800.0 * (-(i as f32) / (0.4 * RATE as f32)).exp());
        // Not at once: it would drown the slaps.
        let there = 1.0 - (-(i as f32 / (0.07 * RATE as f32)).powi(2)).exp();
        *v = soft.iter_mut().fold(*v, |v, l| l.go(v, part)) * there;
    }
    // The hit of the blast itself is enough, the rest of it would only blur.
    let hit: Vec<f32> = blast.iter().take(RATE / 40).enumerate().map(|(i, v)| v * (1.0 - i as f32 / (RATE / 40) as f32)).collect();
    let mut out = vec![0.0f32; n];
    for (i, &by) in all.iter().enumerate() {
        out[i..].iter_mut().zip(&hit).for_each(|(o, h)| *o += by * h);
    }
    let mut low = [Low::default(); 2];
    for (i, v) in out.iter_mut().enumerate() {
        *v = low.iter_mut().fold(*v, |v, l| v - l.step(v, 90.0)) * ((n - i) as f32 / (0.3 * n as f32)).min(1.0);
    }
    let some = &out[RATE / 5..RATE * 4 / 10];
    let by = 0.052 / (some.iter().map(|v| v * v).sum::<f32>() / some.len() as f32).sqrt().max(1e-6);
    out.iter_mut().for_each(|v| *v = (*v * by).clamp(-1.0, 1.0));
    let (mut high, mut low, m) = (Low::default(), Low::default(), slaps.len());
    for (i, v) in slaps.iter_mut().enumerate() {
        let s = high.step(*v, 6500.0);
        *v = (s - low.step(s, 35.0)) * ((m - i) as f32 / (0.3 * m as f32)).min(1.0);
    }
    let peak = slaps.iter().fold(1e-6f32, |p, v| p.max(v.abs()));
    slaps.iter_mut().for_each(|v| *v /= peak);
    [slaps, out]
}

/// What rings on in a tunnel, as it is under a bridge.
fn bridge(ring: &[f32]) -> Vec<f32> {
    let n = (BRIDGE_LONG * RATE as f32) as usize;
    let left = |i: usize| (-(i as f32) / (0.2 * RATE as f32)).exp() * ((n - i) as f32 / (0.3 * n as f32)).min(1.0);
    let mut low = [Low::default(); 2];
    ring.iter().take(n).enumerate().map(|(i, v)| 1.6 * low.iter_mut().fold(*v, |v, l| v - l.step(v, 280.0)) * left(i)).collect()
}
/// What all of a bridge sends back: not from one place but from all over the slab, one close after the other, and with its body.
fn slab(blast: &[f32], seed: u32) -> Vec<f32> {
    let mut dice = Dice(seed.wrapping_mul(0x7f4a_7c15) | 1);
    let mut late = 0.0;
    let parts: Vec<(usize, f32)> = (0..11)
        .map(|i| {
            late += if i == 0 { 0.0 } else { dice.between(1.2, 4.2) };
            ((late * 48.0) as usize, 0.86f32.powi(i) * dice.between(0.7, 1.0) * if i > 4 && dice.roll() < 0.4 { -1.0 } else { 1.0 })
        })
        .collect();
    let (mut low, mut high, n) = ([Low::default(); 2], Low::default(), RATE / 7);
    let mut out: Vec<f32> = (0..n)
        .map(|i| {
            let all: f32 = parts.iter().filter_map(|&(late, loud)| Some(loud * blast.get(i.checked_sub(late)?)?)).sum();
            let all = high.step(all, 3000.0);
            low.iter_mut().fold(all, |v, l| v - l.step(v, 85.0)) * ((n - i) as f32 / (0.4 * n as f32)).min(1.0)
        })
        .collect();
    let peak = out.iter().fold(1e-6f32, |p, v| p.max(v.abs()));
    out.iter_mut().for_each(|v| *v /= peak);
    out
}
/// What a bridge sends straight back down: the hit without its bass, as sharp as it was.
fn deck(blast: &[f32], seed: u32) -> Vec<f32> {
    let mut dice = Dice(seed.wrapping_mul(0x9e37_79b1) | 1);
    let (late, loud) = ((dice.between(1.6, 3.2) * 48.0) as usize, dice.between(0.3, 0.5));
    let (mut low, n) = ([Low::default(); 2], blast.len().min(RATE / 12));
    let mut out: Vec<f32> = (0..n)
        .map(|i| {
            let all = blast[i] + loud * i.checked_sub(late).map_or(0.0, |i| blast[i]);
            low.iter_mut().fold(all, |v, l| v - l.step(v, 280.0)) * ((n - i) as f32 / (0.5 * n as f32)).min(1.0)
        })
        .collect();
    let peak = out.iter().fold(1e-6f32, |p, v| p.max(v.abs()));
    out.iter_mut().for_each(|v| *v /= peak);
    out
}

/// How loud the torch is at 100 %: on film it's some 18 dB below its bang, but there the engine idles.
const ROAR: f32 = 0.032;
const WHOOSH: f32 = 0.3;
/// A piece of the torch's roar, four times `torch::GRAIN` long and soft at both ends: one after another they melt together. Low,
/// and it flutters, as the flame does. Its average in the middle is 1.
fn roar(seed: u32) -> Vec<f32> {
    let mut dice = Dice(seed.wrapping_mul(0x2545_f491) | 1);
    let n = 4 * torch::GRAIN as usize * RATE / 1000;
    let (mut low, mut deep, mut hiss) = ([Low::default(); 2], Low::default(), [Low::default(); 2]);
    let (mut flutter, mut goal) = (1.0f32, 1.0f32);
    let mut out: Vec<f32> = (0..n)
        .map(|i| {
            if i % (RATE / 28) == 0 {
                goal = dice.between(0.35, 1.3);
            }
            flutter += (goal - flutter) * 0.0022;
            let noise = dice.between(-1.0, 1.0);
            let body = low[0].step(noise, 330.0);
            let body = low[1].step(body, 480.0);
            let body = body - deep.step(body, 55.0);
            let air = hiss[0].step(noise, 2600.0);
            let air = air - hiss[1].step(air, 900.0);
            (body + 0.05 * air) * flutter
        })
        .collect();
    let mean = (out.iter().map(|v| v * v).sum::<f32>() / n as f32).sqrt().max(1e-6);
    for (i, v) in out.iter_mut().enumerate() {
        let edge = (std::f32::consts::PI * i as f32 / n as f32).sin();
        *v *= edge * edge / mean;
    }
    out
}
/// The gas catching fire: a soft push of air, no bang.
fn whoosh(seed: u32) -> Vec<f32> {
    let mut dice = Dice(seed.wrapping_mul(0x1b87_3593) | 1);
    let (n, tune) = ((0.36 * RATE as f32) as usize, dice.between(0.92, 1.08));
    let (mut low, mut deep, mut turn) = ([Low::default(); 2], Low::default(), 0.0f32);
    let mut out: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let loud = (1.0 - (-t / 0.016).exp()) * (-t / 0.075).exp();
            let to = 260.0 + 900.0 * (-t / 0.05).exp();
            let noise = low[0].step(dice.between(-1.0, 1.0), to);
            let noise = low[1].step(noise, 1.4 * to);
            turn += std::f32::consts::TAU * tune * (52.0 + 38.0 * (-t / 0.05).exp()) / RATE as f32;
            (4.0 * (noise - deep.step(noise, 60.0)) + 0.45 * turn.sin()) * loud * ((n - i) as f32 / (0.3 * n as f32)).min(1.0)
        })
        .collect();
    let peak = out.iter().fold(1e-6f32, |p, v| p.max(v.abs()));
    out.iter_mut().for_each(|v| *v /= peak);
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
    let up = |loud: f32| if loud > 0.0 { 0.3 * loud } else { loud };
    // A brap is far from as loud as it gets, so each step of its own loudness is a whole dB.
    let up = if shot.kind == Kind::Brap { up(BRAP_LOUD as f32) + c.brap_loud as f32 } else { up(loud) };
    let db = base + varies + even + up;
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
/// And as loud as a tunnel gets, however many pops ring on in it: more, and the next one would be pushed under.
const TUNNEL_TOP: f32 = 0.25;
/// Frames it looks ahead, which is also how much later all of it comes out.
const LOOK: usize = 96;
/// Frames until it lets go after a peak.
const HOLD: usize = 720;
/// Turns down in time what would be too loud, all of it for a moment, instead of bending its peaks: that would crackle.
struct Limit {
    top: f32,
    /// The frames on their way out, and how far each has to be turned down.
    frames: VecDeque<([f32; 2], f32)>,
    /// What the last `LOOK` frames asked for, and their sum.
    asked: VecDeque<f32>,
    sum: f64,
    now: f32,
    rest: usize,
}

impl Limit {
    fn new(top: f32) -> Self {
        Self { top, frames: vec![([0.0; 2], 1.0); LOOK].into(), asked: vec![1.0; LOOK].into(), sum: LOOK as f64, now: 1.0, rest: 0 }
    }
    fn go(&mut self, frame: &mut [f32; 2]) {
        let peak = frame[0].abs().max(frame[1].abs());
        self.frames.push_back((*frame, if peak > self.top { self.top / peak } else { 1.0 }));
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
    /// The beats of a brap, and what a wall makes of them.
    pub const BRAP: usize = 8;
    pub const BRAP_WALL: usize = 9;
    /// What a tunnel makes of a bang, and of anything smaller.
    pub const TUNNEL_BANG: usize = 10;
    pub const TUNNEL_POP: usize = 11;
    /// And the slaps before that.
    pub const SLAP_BANG: usize = 12;
    pub const SLAP_POP: usize = 13;
    /// What rings on under a bridge.
    pub const BRIDGE_BANG: usize = 14;
    pub const BRIDGE_POP: usize = 15;
    pub const DECK_BANG: usize = 16;
    pub const DECK_POP: usize = 17;
    pub const SLAB_BANG: usize = 18;
    pub const SLAB_POP: usize = 19;
    /// The torch: a piece of its roar, and how it lights.
    pub const ROAR: usize = 20;
    pub const WHOOSH: usize = 21;
    pub const ALL: usize = 22;
}

/// `Mixer::made` to begin with.
const AS_THEY_WERE: [i64; 3] = [AS_MADE, AS_MADE, 0];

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
    /// The punch of pops and bangs in them, and how much edge a brap has.
    made: [i64; 3],
    voices: Vec<Voice>,
    written: u64,
    /// Where the output is and when that was looked at: the queue empties in steps, the sound doesn't.
    heard: Option<(Instant, f64)>,
    dice: Dice,
    last: [usize; set::ALL],
    limit: Limit,
    /// What rings on in a tunnel, before it comes to the rest.
    ringing: Vec<f32>,
    ring_limit: Limit,
    late: u32,
}

impl Mixer {
    fn new() -> Self {
        let (bangs, pops) = (some(Kind::Bang, AS_MADE), some(Kind::Pop, AS_MADE));
        let open = |fade| (0..2 * VARIANTS).map(|i| open(1 + i as u32, fade)).collect();
        let (bang_wall, pop_wall) = (walls(&bangs), walls(&pops));
        let thumps = (0..VARIANTS).map(|i| thump(1 + i as u32)).collect();
        // By far the most work of all of them, so side by side. A pop's own treble is gone after a few walls, and it would be dull.
        let sharp = some(Kind::Pop, 85);
        let [tunnel_bang, tunnel_pop] = std::thread::scope(|s| {
            let all = [&bangs, &sharp].map(|of| of.iter().zip(1..=4).map(|(blast, seed)| s.spawn(move || tunnel(blast, seed))).collect::<Vec<_>>());
            all.map(|of| of.into_iter().filter_map(|t| t.join().ok()).map(|[slaps, ring]| (slaps, ring)).unzip::<_, _, Vec<_>, Vec<_>>())
        });
        let ((slap_bang, tunnel_bang), (slap_pop, tunnel_pop)) = (tunnel_bang, tunnel_pop);
        let [deck_bang, deck_pop] = [&bangs, &sharp].map(|of| of.iter().zip(1..).map(|(s, i)| deck(s, i)).collect::<Vec<_>>());
        let [slab_bang, slab_pop] = [&bangs, &sharp].map(|of| of.iter().zip(1..).map(|(s, i)| slab(s, i)).collect::<Vec<_>>());
        let [bridge_bang, bridge_pop] = [&tunnel_bang, &tunnel_pop].map(|of: &Vec<Vec<f32>>| of.iter().map(|s| bridge(s)).collect::<Vec<_>>());
        Self {
            sets: [
                bangs,
                pops.clone(),
                some(Kind::Crackle, AS_MADE),
                bang_wall,
                pop_wall.clone(),
                thumps,
                open(&OPEN_AIR),
                open(&BUILDINGS),
                pops,
                pop_wall,
                tunnel_bang,
                tunnel_pop,
                slap_bang,
                slap_pop,
                bridge_bang,
                bridge_pop,
                deck_bang,
                deck_pop,
                slab_bang,
                slab_pop,
                (1..=8).map(roar).collect(),
                (1..=4).map(whoosh).collect(),
            ],
            made: AS_THEY_WERE,
            voices: Vec::new(),
            written: 0,
            heard: None,
            dice: Dice(0x5eed_1e55),
            last: [0; set::ALL],
            limit: Limit::new(TOP),
            ringing: Vec::new(),
            ring_limit: Limit::new(TUNNEL_TOP),
            late: 0,
        }
    }
    /// Makes them again for another punch, one kind at a time and not while one of it sounds.
    fn tune(&mut self, want: [i64; 3]) {
        use set::{BANG, BANG_WALL, BRAP, BRAP_WALL, CRACKLE, POP, POP_WALL};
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
        } else if self.made[2] != want[2] && !busy(&self.voices, &[BRAP, BRAP_WALL]) {
            self.sets[BRAP] = some(Kind::Brap, want[2]);
            self.sets[BRAP_WALL] = walls(&self.sets[BRAP]);
            self.made[2] = want[2];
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
            (_, Part::Roar) => set::ROAR,
            (_, Part::Whoosh) => set::WHOOSH,
            (Kind::Bang, Part::Tunnel) => set::TUNNEL_BANG,
            (_, Part::Tunnel) => set::TUNNEL_POP,
            (Kind::Bang, Part::Slab) => set::SLAB_BANG,
            (_, Part::Slab) => set::SLAB_POP,
            (Kind::Bang, Part::Deck) => set::DECK_BANG,
            (_, Part::Deck) => set::DECK_POP,
            (Kind::Bang, Part::Bridge) => set::BRIDGE_BANG,
            (_, Part::Bridge) => set::BRIDGE_POP,
            (Kind::Bang, Part::Slaps) => set::SLAP_BANG,
            (_, Part::Slaps) => set::SLAP_POP,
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
        let open = |kind: usize| {
            matches!(kind, set::OPEN | set::LONG | set::TUNNEL_BANG | set::TUNNEL_POP | set::BRIDGE_BANG | set::BRIDGE_POP)
                || h.kind == Kind::Brap && matches!(kind, set::SLAP_POP | set::DECK_POP | set::SLAB_POP)
        };
        let near = |v: &Voice| open(v.kind) && (start - v.start as f64).abs() < 0.07 * RATE as f64;
        if open(kind)
            && self
                .voices
                .iter()
                .any(|v| near(v) && (v.ear.left > v.ear.right) == (h.ear.left > h.ear.right) && v.ear.left + v.ear.right > 0.99 * (h.ear.left + h.ear.right))
        {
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
        self.ringing.clear();
        self.ringing.resize(out.len(), 0.0);
        let from = self.written;
        for v in &mut self.voices {
            let samples = &self.sets[v.kind][v.which];
            let skip = v.start.saturating_sub(from) as usize;
            let to = if matches!(v.kind, set::TUNNEL_BANG | set::TUNNEL_POP | set::BRIDGE_BANG | set::BRIDGE_POP) { &mut self.ringing[..] } else { &mut *out };
            for frame in to.as_chunks_mut::<2>().0.iter_mut().skip(skip) {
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
        for (frame, ring) in out.as_chunks_mut::<2>().0.iter_mut().zip(self.ringing.as_chunks_mut::<2>().0) {
            self.ring_limit.go(ring);
            *frame = [frame[0] + ring[0], frame[1] + ring[1]];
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
    /// What a tunnel makes of it: its walls and roof one by one, and all of it ringing on.
    Slaps,
    Tunnel,
    /// The bridge itself, right above and all of its slab, and what rings on under it, for less long.
    Deck,
    Slab,
    Bridge,
    /// The torch burning, and how it lights.
    Roar,
    Whoosh,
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
    /// What `Mixer::made` should be.
    punch: [AtomicI64; 3],
}

pub struct Punch {
    shared: Arc<Shared>,
    started: Instant,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Punch {
    pub fn new(host: Host) -> Self {
        let (shared, started) = (Arc::new(Shared { punch: AS_THEY_WERE.map(AtomicI64::new), ..Shared::default() }), Instant::now());
        let its = Arc::clone(&shared);
        let thread = std::thread::Builder::new().name("pops punch".into()).spawn(move || work(host, &its, started));
        if let Err(why) = &thread {
            host.log(LogLevel::Warn, &format!("no punch: {why}"));
            shared.broken.store(true, Ordering::Relaxed);
        }
        Self { shared, started, thread: Mutex::new(thread.ok()) }
    }
    /// Pops may come: the output is kept ready, and they hit as hard as said. Each tick.
    pub fn ready(&self, c: &Config) {
        for (to, want) in self.shared.punch.iter().zip([c.pop_punch, c.bang_punch, (100.0 * c.bite()).round() as i64]) {
            to.store(want, Ordering::Relaxed);
        }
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
    /// `level` of `shot` as it's heard `around`, `shift` milliseconds later than usual. `more`: see `more`.
    pub fn play(&self, shot: &Shot, level: f32, more: f32, around: &Around, shift: i64) {
        let hits = parts(shot, level, more, around, shift);
        lock(&self.shared.hits).extend(hits);
    }
    /// A torch: the pieces of its roar that begin so many milliseconds from now, and whether it has just been lit. `loud` 1: as made.
    pub fn torch(&self, ear: Ear, loud: f32, grains: &[u32], lit: bool, shift: i64) {
        lock(&self.shared.hits).extend(burning(ear, loud, grains, lit, shift));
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

fn burning(ear: Ear, loud: f32, grains: &[u32], lit: bool, shift: i64) -> Vec<Hit> {
    let when = Instant::now();
    let hit = |wait: u32, by: f32, part: Part| {
        let ear = Ear { left: ear.left * by * loud, right: ear.right * by * loud, ..ear };
        Hit { kind: Kind::Pop, when, wait: LAG + shift as f32 + wait as f32, ear, part, pitch: 1.0 }
    };
    lit.then(|| hit(0, WHOOSH, Part::Whoosh)).into_iter().chain(grains.iter().map(|&wait| hit(wait, ROAR, Part::Roar))).collect()
}

/// What a kind has besides its loudness, 0 to 1: how much bass is under a bang, how much edge and echo a brap has.
pub fn more(c: &Config, kind: Kind) -> f32 {
    match kind {
        Kind::Bang => 0.01 * c.bang_bass as f32,
        Kind::Brap => c.bite(),
        Kind::Pop | Kind::Crackle => 0.0,
    }
}

/// How a shot is heard where the player is.
pub struct Around<'a> {
    pub ear: Ear,
    pub echoes: &'a [Echo],
    /// How much comes back from the open, 1 as it is, and whether there are buildings, where it goes on for longer.
    pub open: f32,
    pub long: bool,
    /// How much a tunnel answers instead, 1 as it is, and a roof, which a tunnel has and a bridge too.
    pub tunnel: f32,
    pub roof: f32,
    /// How many metres up that is.
    pub high: f32,
}

/// All that is heard of a shot from now on. `more`: see there.
fn parts(shot: &Shot, level: f32, more: f32, around: &Around, shift: i64) -> Vec<Hit> {
    let &Around { ear, echoes, open, long, tunnel, roof, high } = around;
    let (when, wait) = (Instant::now(), LAG + shift as f32 + shot.wait as f32);
    let hit = |ear: Ear, later: f32, part: Part| {
        let ear = Ear { left: ear.left * level, right: ear.right * level, ..ear };
        let pitch = if matches!(part, Part::Blast | Part::Wall) { pitch(shot.cents) } else { 1.0 };
        Hit { kind: shot.kind, when, wait: wait + later, ear, part, pitch }
    };
    let times = |by: f32| Ear { left: ear.left * by, right: ear.right * by, ..ear };
    let single = matches!(shot.kind, Kind::Bang | Kind::Pop);
    // One as loud as it gets has no room for more.
    let room = (0.95 / level.max(0.01) - 1.0).clamp(0.0, 1.0);
    let mut hits = vec![hit(if tunnel > 0.0 && single { times(1.0 + (PRESSED * tunnel.min(1.0)).min(room)) } else { ear }, 0.0, Part::Blast)];
    let bass = match shot.kind {
        Kind::Bang => more + TUNNEL_BASS * tunnel * room.max(0.4),
        Kind::Pop => 0.8 * TUNNEL_BASS * tunnel,
        Kind::Brap | Kind::Crackle => 0.0,
    };
    if bass > 0.0 {
        hits.push(hit(times(bass.min(1.2)), 0.0, Part::Thump));
    }
    hits.extend(echoes.iter().map(|e| hit(e.ear, e.wait, Part::Wall)));
    // There's less sky under a bridge.
    let under = (roof - tunnel).clamp(0.0, 1.0);
    let open = open
        * (1.0 - COVERED * under)
        * match shot.kind {
            Kind::Bang => OPEN,
            Kind::Pop => 0.6 * OPEN,
            Kind::Crackle => 0.6 * OPEN,
            // So close together that one or two answers do for all of them, see `Mixer::hit`. A quiet one has none.
            Kind::Brap => BRAP_OPEN * more,
        };
    if open > 0.0 {
        // From all around, and not as much less further away as the bang itself.
        let by = open * ear.left.max(ear.right).max(0.0).sqrt();
        let later = if shot.kind == Kind::Brap { BRAP_LATE } else { 5.0 };
        for (left, right) in [(by, 0.3 * by), (0.3 * by, by)] {
            hits.push(hit(Ear { left, right, treble: ear.treble }, later, if long { Part::Long } else { Part::Open }));
        }
    }
    if roof > 0.0 {
        let much = match shot.kind {
            Kind::Bang => 1.0,
            Kind::Pop | Kind::Crackle => 0.8,
            // One answer for a few of its beats.
            Kind::Brap => 1.1,
        };
        let all = much * ear.left.max(ear.right).max(0.0).sqrt();
        for (part, by) in [(Part::Slaps, SLAPS * tunnel), (Part::Tunnel, TUNNEL * tunnel), (Part::Bridge, DECK_RING * TUNNEL * (roof - tunnel))] {
            // Next to nothing of one isn't worth two voices.
            if by > 0.03 {
                let by = by * all;
                hits.extend([(by, 0.35 * by), (0.35 * by, by)].map(|(left, right)| hit(Ear { left, right, treble: ear.treble }, 0.0, part)));
            }
        }
        // To the bridge and back, and again: down to the road and up.
        let once = 2.0 * (high.clamp(1.0, 30.0) + 1.0) / 0.343;
        let most = if shot.kind == Kind::Brap { 1 } else { 3 };
        let nearer = ((RIGHT_AT + 1.0) / (high.max(0.0) + 1.0)).powf(1.2).clamp(1.0, 1.6);
        let mut by = DECK * nearer * (roof - tunnel) * all;
        for i in (1..8).filter(|i| *i as f32 * once >= DECK_SOON).take(most) {
            if by < 0.02 {
                break;
            }
            let (left, right) = if i % 2 == 0 { (by, 0.7 * by) } else { (0.7 * by, by) };
            hits.push(hit(Ear { left, right, treble: ear.treble }, i as f32 * once, Part::Deck));
            if under > 0.05 {
                let by = SLAB * under;
                hits.push(hit(Ear { left: by * right, right: by * left, treble: ear.treble }, i as f32 * once, Part::Slab));
            }
            by *= DECK_LEFT;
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
        mixer.tune([0, 1, 2].map(|i| shared.punch[i].load(Ordering::Relaxed)));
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
    use crate::pops::CUSTOM;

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
        for part in [
            &48_000u32.to_le_bytes()[..],
            &(48_000 * u32::from(frame)).to_le_bytes(),
            &frame.to_le_bytes(),
            &16u16.to_le_bytes(),
            b"data",
            &bytes.to_le_bytes(),
        ] {
            wav.extend(part);
        }
        wav.extend(s.iter().flat_map(|v| ((v * 32_767.0) as i16).to_le_bytes()));
        std::fs::write(std::path::Path::new(&to).join(format!("{name}.wav")), wav).unwrap();
    }
    /// The player's film: it burns quietly, and the bang that blows it out is by far louder.
    #[test]
    fn a_torch_burns_softly_until_its_bang() {
        let mut m = Mixer::new();
        let (now, mut out) = (Instant::now(), vec![0.0; 6 * RATE]);
        m.look(now, 0);
        let ear = Ear { left: 0.7, right: 0.7, treble: 20_000.0 };
        let grains: Vec<u32> = (0..14).map(|i| i * torch::GRAIN as u32).collect();
        let bang = Shot { kind: Kind::Bang, db: 5.0, cents: 0, flame: 0.0, wait: 1400, most: 1 };
        let around = Around { ear, echoes: &[], open: 1.2, long: false, tunnel: 0.0, roof: 0.0, high: 0.0 };
        let level = level(&Config::default(), &bang);
        for hit in burning(ear, 1.0, &grains, true, 0).into_iter().chain(parts(&bang, level, 0.0, &around, 0)) {
            m.hit(&Hit { when: now, wait: hit.wait - LAG + LOOK as f32 / 48.0, ..hit });
        }
        m.mix(&mut out);
        let left: Vec<f32> = out.iter().step_by(2).copied().collect();
        keep("torch", &out, 2);
        let (burns, bangs) = (power(&left, 300.0, 1300.0), power(&left, 1400.0, 1425.0));
        assert!((14.0..24.0).contains(&(bangs - burns)), "{burns} {bangs}");
        // It neither stops nor pulses.
        let steps: Vec<f32> = (0..20).map(|i| power(&left, 300.0 + 50.0 * i as f32, 350.0 + 50.0 * i as f32)).collect();
        assert!(steps.iter().all(|s| (s - burns).abs() < 6.5), "{steps:?}");
        assert!(power(&left, 20.0, 120.0) > burns + 3.0, "you hear it light: {} {burns}", power(&left, 20.0, 120.0));
        let low = |s: &[f32]| {
            let (mut a, mut b) = (Low::default(), Low::default());
            s.iter().map(|&v| b.step(a.step(v, 700.0), 700.0)).collect::<Vec<_>>()
        };
        assert!(power(&low(&left), 300.0, 1300.0) > burns - 3.0, "low, no hiss");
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
        for hit in parts(&shot, loud, bass, &Around { ear, echoes: &[], open, long, tunnel: 0.0, roof: 0.0, high: 0.0 }, 0) {
            m.hit(&Hit { when: now, wait: hit.wait - LAG + LOOK as f32 / 48.0, ..hit });
        }
        let mut out = vec![0.0; 4 * RATE];
        m.mix(&mut out);
        assert!(m.voices.is_empty());
        out.drain(..2 * LOOK);
        keep(
            &(format!("{kind:?}-open-{open}{}", if loud == 0.6 { String::new() } else { format!("-loud-{loud}") })
                + &if bass > 0.0 { format!("-bass-{bass}") } else { String::new() }
                + if long { "-long" } else { "" })
            .to_lowercase(),
            &out,
            2,
        );
        [0, 1].map(|side| out.iter().skip(side).step_by(2).copied().collect())
    }
    /// The player: "when im going into the tunnel, the pops are lacking that tunnelish reverb to it".
    #[test]
    fn a_tunnel_answers_long_and_loud() {
        assert!(Mixer::new().sets.iter().all(|s| s.len() >= 4));
        let high = std::cell::Cell::new(7.0);
        let of = |kind, [tunnel, roof]: [f32; 2], open: f32, long| {
            let mut m = Mixer::new();
            let now = Instant::now();
            m.look(now, 0);
            let c = Config { bang_loud: 0, ..Config::default().full(CUSTOM) };
            let beats = if kind == Kind::Brap { 8 } else { 1 };
            for i in 0..beats {
                let shot = Shot { kind, db: c.loudness(kind) as f32, cents: 0, flame: 0.0, wait: 14 * i, most: 1 };
                let ear = Ear { left: 1.0, right: 1.0, treble: 20_000.0 };
                for hit in parts(&shot, level(&c, &shot), more(&c, kind), &Around { ear, echoes: &[], open, long, tunnel, roof, high: high.get() }, 0) {
                    m.hit(&Hit { when: now, wait: hit.wait - LAG + LOOK as f32 / 48.0, ..hit });
                }
            }
            let mut out = vec![0.0; 6 * RATE];
            m.mix(&mut out);
            keep(
                &format!(
                    "in-{kind:?}-{}{tunnel}-open{open}{}",
                    if roof > tunnel && high.get() > 8.0 {
                        "high"
                    } else if roof > tunnel {
                        "bridge"
                    } else {
                        "tunnel"
                    },
                    if long { "-long" } else { "" }
                )
                .to_lowercase(),
                &out,
                2,
            );
            [0, 1].map(|side| out.iter().skip(side + 2 * LOOK).step_by(2).copied().collect::<Vec<f32>>())
        };
        for kind in [Kind::Bang, Kind::Pop, Kind::Crackle, Kind::Brap] {
            let ([left, right], [street, _]) = (of(kind, [1.0; 2], 0.0, false), of(kind, [0.0; 2], 1.2, true));
            let hit = power(&left, 0.0, 50.0);
            let after = [(100.0, 200.0), (250.0, 350.0), (500.0, 600.0), (1000.0, 1100.0), (2300.0, 2500.0)].map(|(a, b)| power(&left, a, b) - hit);
            // The last beats of a brap are in the first of them, and a crackle is over sooner.
            let more = if matches!(kind, Kind::Brap | Kind::Crackle) { 5.0 } else { 0.0 };
            assert!((-14.0..-6.0 + more).contains(&after[0]) && (-19.0..-10.0 + more).contains(&after[1]), "{kind:?} {after:?}");
            assert!(after.windows(2).all(|w| w[1] < w[0] - 2.0) && after[3] > -40.0 && after[4] < -45.0, "it rolls away: {kind:?} {after:?}");
            assert!(power(&left, 250.0, 350.0) > power(&street, 250.0, 350.0) + 6.0, "{kind:?}: more than a street");
            // "same thing should apply while under the bridges", but there with "that clarity as in the open".
            let ([under, _], [open, _]) = (of(kind, [0.0, 1.0], 1.2, false), of(kind, [0.0; 2], 1.2, false));
            let more = |a, b| power(&under, a, b) - power(&open, a, b);
            assert!(more(0.0, 40.0).abs() < 1.0, "{kind:?}: the hit is as in the open, {}", more(0.0, 40.0));
            assert!(more(45.0, 75.0) > 0.8 && more(100.0, 200.0) > 0.4, "{kind:?} {} {}", more(45.0, 75.0), more(100.0, 200.0));
            assert!(power(&under, 700.0, 800.0) < power(&under, 0.0, 40.0) - 30.0, "{kind:?}: and it's over soon");
            // "a bit taller than the previous one, almost like the bridge isnt solid".
            high.set(8.8);
            let [tall, _] = of(kind, [0.0, 0.93], 1.2, false);
            high.set(7.0);
            let body = |s: &[f32]| {
                let mut under = [Low::default(); 2];
                let low: Vec<f32> = s.iter().map(|&v| under.iter_mut().fold(v, |v, l| l.step(v, 500.0))).collect();
                power(&low, 57.0, 110.0)
            };
            // Of a brap there are still beats to come then.
            assert!(kind == Kind::Brap || body(&tall) > body(&open) + 5.0, "{kind:?}: it has a body, {} {}", body(&tall), body(&open));
            // And a lower one: "amplify it a little, less distance for the soundwave to hit the concrete slab".
            let (low, high) = (power(&under, 48.0, 78.0), power(&tall, 57.0, 87.0));
            assert!(kind == Kind::Brap || (1.0..4.0).contains(&(low - high)), "{kind:?}: {low} {high}");
            let first = |s: &[f32]| {
                (30..70).max_by(|&a, &b| {
                    let rise = |i: i32| power(s, i as f32, i as f32 + 3.0) - power(s, i as f32 - 4.0, i as f32);
                    rise(a).total_cmp(&rise(b))
                })
            };
            assert!(kind == Kind::Brap || first(&under) < first(&tall), "{kind:?}: and sooner, {:?} {:?}", first(&under), first(&tall));
            assert!((power(&tall, 0.0, 40.0) - power(&open, 0.0, 40.0)).abs() < 1.0, "{kind:?}: and the hit is as clear");
            let (a, b) = (&left[4800..19_200], &right[4800..19_200]);
            let of = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>();
            assert!(of(a, b) / (of(a, a) * of(b, b)).sqrt() < 0.8, "from all around");
        }
        // Launch control in there, as loud as it gets: how far all of it has to be turned down.
        let least = |tunnel: f32, loud: f32| {
            let (mut m, now) = (Mixer::new(), Instant::now());
            m.look(now, 0);
            for i in 0..25 {
                let shot = Shot { kind: if i % 3 == 0 { Kind::Bang } else { Kind::Pop }, db: 0.0, cents: 0, flame: 0.0, wait: 80 * i, most: 1 };
                let ear = Ear { left: 1.0, right: 1.0, treble: 20_000.0 };
                parts(
                    &shot,
                    loud * if i % 3 == 0 { 1.41 } else { 0.7 },
                    0.0,
                    &Around { ear, echoes: &[], open: 1.2 * (1.0 - tunnel), long: true, tunnel, roof: tunnel, high: 7.0 },
                    0,
                )
                .iter()
                .for_each(|h| m.hit(&Hit { when: now, ..*h }));
            }
            let (mut out, mut least) = (vec![0.0; 480], 1.0f32);
            let mut all = Vec::new();
            for _ in 0..480 {
                m.mix(&mut out);
                all.extend(&out);
                least = least.min(m.limit.now);
            }
            assert!(all.iter().all(|v: &f32| v.abs() <= TOP + 0.001));
            keep(&format!("in-launch-tunnel{tunnel}-loud{loud}"), &all, 2);
            20.0 * least.log10()
        };
        let (street, tunnel) = (least(0.0, 1.0), least(1.0, 1.0));
        assert!(least(1.0, 0.5) > -4.0 && least(0.0, 0.5) > -4.0);
        assert!(tunnel > street - 3.0, "what rings on leaves the next pop its kick: {street} {tunnel}");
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
            parts(
                &shot,
                0.6,
                0.0,
                &Around { ear: Ear { left: 1.0, right: 1.0, treble: 20_000.0 }, echoes: &[], open: 1.0, long: i % 2 == 0, tunnel: 0.0, roof: 0.0, high: 0.0 },
                0,
            )
            .iter()
            .for_each(|h| m.hit(&Hit { when: now, ..*h }));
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
        let mut l = Limit::new(TOP);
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
        m.tune([80, 20, 0]);
        assert_eq!((m.made, m.sets[set::BANG] == was[set::BANG]), ([80, 50, 0], true), "one at a time");
        m.tune([80, 20, 0]);
        assert_eq!(m.made, [80, 20, 0]);
        for (i, (a, b)) in was.iter().zip(&m.sets).enumerate() {
            assert_eq!(
                a == b,
                matches!(
                    i,
                    set::ROAR
                        | set::WHOOSH
                        | set::THUMP
                        | set::OPEN
                        | set::LONG
                        | set::BRAP
                        | set::BRAP_WALL
                        | set::TUNNEL_BANG
                        | set::TUNNEL_POP
                        | set::SLAP_BANG
                        | set::SLAP_POP
                        | set::BRIDGE_BANG
                        | set::BRIDGE_POP
                        | set::DECK_BANG
                        | set::DECK_POP
                        | set::SLAB_BANG
                        | set::SLAB_POP
                ),
                "{i}"
            );
        }
        m.look(Instant::now(), 0);
        m.hit(&Hit { kind: Kind::Pop, when: Instant::now(), wait: 0.0, ear: Ear { left: 1.0, right: 1.0, treble: 20_000.0 }, part: Part::Blast, pitch: 1.0 });
        m.tune([50, 20, 0]);
        assert_eq!(m.made, [80, 20, 0], "not while one sounds");
        m.tune([50, 50, 0]);
        assert_eq!(m.made, [80, 50, 0]);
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
        let c = Config { loud: 0, bang_loud: 0, ..Config::default().full(CUSTOM) };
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

    /// The upshift's brap as it comes out, with the settings `c`. How loud its loudest 50 ms are, and how much the limit took.
    fn brap(c: &Config) -> (f32, f32) {
        let mut m = Mixer::new();
        let now = Instant::now();
        m.look(now, 0);
        let mut last = 0;
        let mut all = vec![];
        for (i, shot) in crate::pops::one_brap(c).into_iter().enumerate() {
            let ear = Ear { left: 1.0, right: 1.0, treble: 20_000.0 };
            m.tune([AS_MADE, AS_MADE, (100.0 * c.bite()).round() as i64]);
            last = shot.wait;
            assert_eq!(shot.wait, 15 * i as u32);
            all.extend(
                parts(&shot, level(c, &shot), more(c, shot.kind), &Around { ear, echoes: &[], open: 1.2, long: false, tunnel: 0.0, roof: 0.0, high: 0.0 }, 0)
                    .into_iter()
                    .map(|h| Hit { when: now, ..h }),
            );
        }
        all.iter().for_each(|h| m.hit(h));
        assert_eq!(last, 105);
        let mut out = vec![0.0; RATE];
        let mut least = 1f32;
        for block in out.chunks_mut(256) {
            m.mix(block);
            least = least.min(m.limit.now);
        }
        keep(&format!("one-brap-{}", c.brap_loud), &out, 2);
        let left: Vec<f32> = out.iter().step_by(2).copied().collect();
        ((0..30).map(|i| power(&left, 10.0 * i as f32, 10.0 * i as f32 + 50.0)).fold(-99.0, f32::max), 20.0 * least.log10())
    }
    /// The player: "with my current loud pops the brap is too quiet".
    #[test]
    fn a_brap_as_loud_as_wanted() {
        let full = Config::default().full(CUSTOM);
        let at = |brap_loud| brap(&Config { brap_loud, loud: 12, ..full });
        let pop = |loud| {
            let c = Config { loud, ..full };
            power(
                &with(Kind::Pop, level(&c, &Shot { kind: Kind::Pop, db: loud as f32, cents: 0, flame: 0.0, wait: 0, most: 1 }), 1.2, 0.0, false)[0],
                0.0,
                50.0,
            )
        };
        let all: Vec<_> = (-12..=18).map(at).collect();
        assert_eq!(at(0), brap(&full), "however loud pops are");
        for loud in -12..18 {
            let (now, more) = (all[(loud + 12) as usize], all[(loud + 13) as usize]);
            assert!((0.35..1.6).contains(&(more.0 - now.0)) && more.1 > -0.2, "every step is heard, none is held back: {loud} {now:?} {more:?}");
        }
        // Louder it has some of a bang's edge, but it's still made of pops; and it rolls away like one.
        let sharp = |kind, punch| {
            let of = |hz: f32| {
                (1..=VARIANTS as u32)
                    .map(|seed| {
                        let (mut l, s) = (Low::default(), make(kind, punch, seed));
                        s.iter().map(|&v| (v - l.step(v, hz)).powi(2)).sum::<f32>() / s.iter().map(|v| v * v).sum::<f32>()
                    })
                    .sum::<f32>()
            };
            of(1500.0)
        };
        let (plain, edge, bang) = (sharp(Kind::Brap, 0), sharp(Kind::Brap, 100), sharp(Kind::Bang, AS_MADE));
        assert!(edge > 1.1 * plain && edge < 0.5 * (plain + bang), "{plain} {edge} {bang}");
        let shot = Shot { kind: Kind::Brap, db: 7.0, cents: 0, flame: 0.0, wait: 0, most: 1 };
        let ear = Ear { left: 1.0, right: 1.0, treble: 20_000.0 };
        let count = |c: &Config| {
            parts(&shot, 0.5, more(c, Kind::Brap), &Around { ear, echoes: &[], open: 1.2, long: false, tunnel: 0.0, roof: 0.0, high: 0.0 }, 0).len()
        };
        assert_eq!([-6, 0, 1, 18].map(|brap_loud| count(&Config { brap_loud, ..full })), [1, 1, 3, 3], "no answer to the quiet one");
        assert!(at(0).0 < pop(12) - 9.0 && at(6).0 < pop(0) && at(8).0 > pop(0) && at(12).0 > pop(12) && at(18).0 > pop(24) + 3.0);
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
        for i in 0..VOICES as i32 + 30 {
            m.hit(&Hit { kind: Kind::Bang, when: now, wait: 0.5 * i as f32, ear, part: if i % 3 != 0 { Part::Wall } else { Part::Blast }, pitch: 0.8 });
        }
        assert!(m.voices.len() == VOICES);
        let mut out = vec![0.0; 2 * RATE];
        m.mix(&mut out);
        assert!(out.iter().all(|v| v.abs() < 1.0) && m.voices.is_empty());
    }
}
