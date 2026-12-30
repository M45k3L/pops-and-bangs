//! The hard cut: takes the engine's fuel away again and again, so that its revs bounce off a limit once every so many
//! milliseconds. It runs in the title's own fuel calculation, once a physics step (about four a frame), and leaves the
//! pedals alone. No title code; `title` has the hook.

use std::sync::Mutex;

/// What the player's engine should do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Want {
    /// Where it bounces, in the title's unit (radians a second).
    pub limit: f32,
    /// Milliseconds from one cut to the next.
    pub span: f32,
}

/// The cuts of one tick, in milliseconds from the last one.
pub type Beats = [Option<u32>; 2];

pub struct Bounce {
    want: Option<Want>,
    /// Milliseconds of physics so far, and since the mod last said what it wants.
    clock: f64,
    age: f32,
    /// What is left of this cut, how long it was, and for how long there has been fuel since.
    left: f32,
    off: f32,
    on: f32,
    /// When the next cut should begin.
    due: f64,
    /// How long the revs take to come back, for each millisecond without fuel.
    rise: f32,
    /// The cuts the mod hasn't heard of, and when it last asked.
    fresh: [Option<f64>; 2],
    asked: f64,
    /// Since the last `sum`: cuts, the first and the last one, physics steps.
    cuts: u32,
    first: f64,
    last: f64,
    steps: u32,
    since: f64,
}

/// How the bouncing went, for the log.
#[derive(Clone, Copy, Debug)]
pub struct Sum {
    pub cuts: u32,
    /// Milliseconds: between cuts on average, a physics step, and all of it.
    pub apart: f64,
    pub step: f64,
    pub time: f64,
}

impl Bounce {
    pub const fn new() -> Self {
        Self {
            want: None,
            clock: 0.0,
            age: 0.0,
            left: 0.0,
            off: 0.0,
            on: 0.0,
            due: 0.0,
            rise: 0.5,
            fresh: [None; 2],
            asked: 0.0,
            cuts: 0,
            first: 0.0,
            last: 0.0,
            steps: 0,
            since: 0.0,
        }
    }
    /// The mod's tick: what it wants from here on, and how long after the last tick each cut since then began.
    pub fn tick(&mut self, want: Option<Want>) -> Beats {
        if want.is_none() || self.want.is_none() {
            (self.left, self.fresh) = (0.0, [None; 2]);
            (self.cuts, self.steps, self.since) = (0, 0, self.clock);
        }
        (self.want, self.age) = (want, 0.0);
        let asked = std::mem::replace(&mut self.asked, self.clock);
        std::mem::take(&mut self.fresh).map(|at| at.map(|at| (at - asked).clamp(0.0, 100.0).round() as u32))
    }
    pub fn sum(&self) -> Sum {
        let (n, time) = (f64::from(self.cuts.max(2) - 1), self.clock - self.since);
        Sum { cuts: self.cuts, apart: (self.last - self.first) / n, step: time / f64::from(self.steps.max(1)), time }
    }
    /// One physics step of `ms`, with the engine at `revs` and the accelerator at `gas`. Whether it gets no fuel in it.
    pub fn step(&mut self, revs: f32, gas: f32, ms: f32) -> bool {
        if !(ms > 0.0 && ms < 100.0) {
            return false;
        }
        self.clock += f64::from(ms);
        self.age += ms;
        self.steps += 1;
        // If the mod has gone quiet the engine is the title's again.
        let Some(want) = self.want.filter(|_| self.age < 500.0) else {
            self.left = 0.0;
            return false;
        };
        if self.left > 0.0 {
            self.left -= ms;
            // To the nearest step.
            if self.left > 0.5 * ms {
                self.off += ms;
                return true;
            }
            (self.left, self.on) = (0.0, 0.0);
        }
        if revs < want.limit || gas < 0.2 {
            self.on += ms;
            return false;
        }
        let late = (self.clock - self.due) as f32;
        let span = want.span;
        // Still the same bouncing: how it went says how long this cut may be, so that the revs are back in time for the next.
        let next = if self.off > 0.0 && self.clock - self.last < 1000.0 {
            self.rise += 0.4 * ((self.on / self.off).clamp(0.0, 12.0) - self.rise);
            span - late.clamp(-0.5 * span, 0.5 * span)
        } else {
            self.rise = 0.5;
            span
        };
        self.due = self.clock + f64::from(next);
        self.left = (next / (1.0 + self.rise)).max(ms);
        self.off = ms;
        if self.cuts == 0 {
            self.first = self.clock;
        }
        // Two in one tick at a low frame rate, never more that matter.
        let free = usize::from(self.fresh[0].is_some());
        self.fresh[free] = Some(self.clock);
        self.last = self.clock;
        self.cuts += 1;
        true
    }
}

/// The player's engine.
pub static BOUNCE: Mutex<Bounce> = Mutex::new(Bounce::new());

#[cfg(test)]
mod tests {
    use super::*;

    /// An engine that gains `up` RPM a millisecond with fuel and loses `down` without. When its cuts began, by the title's
    /// clock, when their pops sound, and the revs' range, all after the first second.
    fn run(span: f32, up: f32, down: f32, steps: usize, frame: f32) -> (Vec<f64>, Vec<f64>, (f32, f32)) {
        let mut b = Bounce::new();
        let ms = frame / steps as f32;
        let (mut rpm, mut now, mut cuts, mut heard, mut range) = (6500.0f32, 0.0f64, vec![], vec![], (f32::MAX, 0f32));
        while now < 6000.0 {
            heard.extend(b.tick(Some(Want { limit: 6930.0, span })).iter().flatten().map(|&wait| now + f64::from(wait)));
            for _ in 0..steps {
                now += f64::from(ms);
                let before = b.cuts;
                // The title itself gives none up there.
                let dry = b.step(rpm, 1.0, ms) || rpm >= 6930.0;
                if b.cuts > before {
                    cuts.push(now);
                }
                rpm = (rpm + if dry { -down } else { up } * ms).clamp(800.0, 7000.0);
                if now > 1000.0 {
                    range = (range.0.min(rpm), range.1.max(rpm));
                }
            }
        }
        cuts.retain(|t| *t > 1000.0);
        heard.retain(|t| *t > 1000.0);
        (cuts, heard, range)
    }
    /// Gains and losses as measured in the title: free on the handbrake, in a burnout; and a heavy one in a high gear.
    const ENGINES: [(f32, f32); 4] = [(11.5, 3.0), (19.0, 36.0), (12.0, 12.0), (1.5, 3.0)];

    #[test]
    fn it_bounces_as_often_as_set() {
        for (up, down) in ENGINES {
            for span in (40..=250).step_by(10) {
                for (steps, frame) in [(4, 22.0), (4, 33.0), (3, 16.7), (2, 11.0)] {
                    let (cuts, heard, range) = run(span as f32, up, down, steps, frame);
                    let gaps = |t: &[f64]| (t.last().unwrap() - t[0]) / (t.len() - 1) as f64;
                    let what = format!("{span} ms, +{up} -{down}, {steps} steps in {frame}: cuts every {:.1}, pops every {:.1}, {range:?}", gaps(&cuts), gaps(&heard));
                    assert!((gaps(&cuts) / f64::from(span) - 1.0).abs() < 0.08, "{what}");
                    assert!((gaps(&heard) / f64::from(span) - 1.0).abs() < 0.08, "{what}");
                    // Even: no pop much closer to the last or further from it than another.
                    let step = f64::from(frame) / steps as f64;
                    assert!(heard.windows(2).all(|w| (w[1] - w[0] - f64::from(span)).abs() <= 0.25 * f64::from(span) + 2.0 * step), "{what}: {heard:?}");
                    assert!(range.1 >= 6900.0 && range.0 < 6915.0, "back up every time: {what}");
                }
            }
        }
    }
    #[test]
    fn a_longer_one_goes_deeper() {
        let depth = |span| {
            let r = run(span, 11.5, 3.0, 4, 22.0).2;
            r.1 - r.0
        };
        assert!(depth(40.0) < depth(100.0) && depth(100.0) < depth(250.0) && depth(250.0) > 400.0);
    }
    #[test]
    fn only_when_and_for_as_long_as_wanted() {
        let mut b = Bounce::new();
        let want = Some(Want { limit: 100.0, span: 100.0 });
        assert!(!b.step(200.0, 1.0, 5.0), "nothing asked for");
        b.tick(want);
        assert!(!b.step(99.0, 1.0, 5.0) && !b.step(200.0, 0.0, 5.0), "below the limit; off the pedal");
        assert!(b.step(100.0, 1.0, 5.0) && b.step(50.0, 1.0, 5.0));
        assert_eq!(b.tick(want), [Some(15), None]);
        assert_eq!(b.tick(want), [None; 2], "told once");
        b.tick(None);
        assert!(!b.step(200.0, 1.0, 5.0), "the fuel is back at once");
        b.tick(want);
        assert!(b.step(200.0, 1.0, 5.0));
        assert!((0..200).filter(|_| b.step(200.0, 1.0, 5.0)).count() < 100, "the mod stopped asking");
        assert!(!b.step(200.0, 1.0, 5.0) && !b.step(f32::NAN, 1.0, f32::NAN));
    }
}
