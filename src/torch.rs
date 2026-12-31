//! The torch: fuel that goes on burning behind the exhausts while the car is off the accelerator, until a bang blows it out. When it
//! burns, how big it is, and what to draw and play of it. No title code.

/// The accelerator ends one that burned for less than this without a bang.
pub const BRIEF: u64 = 250;
/// It's made of the title's burning gas leak: one steady jet, wider behind the exhaust. Once lit that burns for
/// seconds whatever the revs do, so it's lit in short pieces, each until the next: they run into one another, each can be
/// smaller than the one before, and the last ends with the bang.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// Milliseconds of a piece, and how much longer it burns than until the next: a frame, or there'd be a hole.
    pub piece: f32,
    pub lap: f32,
    /// Radians to each side at a size of 100 %: "i want them to go sideways not up and down".
    pub fan: f32,
    /// Metres it gets behind the exhaust at scale 1.
    pub reach: f32,
    /// With the white cone at the exhaust the title made it with.
    pub cone: bool,
}
impl Default for Look {
    fn default() -> Self {
        Self { piece: 250.0, lap: 20.0, fan: 0.14, reach: 1.6, cone: false }
    }
}
/// Not worth lighting for less than this before the bang.
const LEAST: u64 = 30;
/// Milliseconds between two pieces of its sound; each is four times as long, so they melt together.
pub const GRAIN: u64 = 100;

/// Values of `Torch::bang`.
pub const NEVER: i64 = 0;
pub const ALWAYS: i64 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Torch {
    pub on: bool,
    /// What lights it: letting go of the accelerator from at least so many percent, at so many percent of redline or more, and then
    /// so many milliseconds.
    pub arm: i64,
    pub from: i64,
    pub rest: i64,
    /// What puts it out: its time in milliseconds (0: none), for good until the accelerator lights it again, revs below so many percent of redline (0: idle), or the accelerator
    /// beyond so many percent.
    pub burn: i64,
    pub rpm: i64,
    pub off: i64,
    /// When that's with a bang: `NEVER`, not when the revs got too low (1), or `ALWAYS`.
    pub bang: i64,
    /// Percent: how strong each flame is, and how wide they are together.
    pub bright: i64,
    /// How many come out of one exhaust.
    pub flames: i64,
    pub size: i64,
    /// Centimetres at the redline, and how many percent of that are left at the lowest revs.
    pub long: i64,
    pub low: i64,
    /// Percent of how fast the title made it fly out. It gets as far, only sooner or later.
    pub speed: i64,
    /// Percent of the car's own movement its fire makes: "when im driving it stretches a bit too much".
    pub follow: i64,
    pub loud: i64,
    /// Its own pops: while it's out (1), while it burns (2), or both (3). How far apart, how uneven, and how many of those while
    /// it's out are bangs.
    pub pops: i64,
    pub gap: i64,
    pub random: i64,
    pub bangs: i64,
}
impl Default for Torch {
    fn default() -> Self {
        Self {
            on: false,
            arm: 90,
            from: 0,
            rest: 800,
            burn: 0,
            rpm: 0,
            off: 20,
            bang: 1,
            bright: 60,
            flames: 2,
            size: 100,
            long: 130,
            low: 50,
            speed: 100,
            follow: 95,
            loud: 100,
            pops: 0,
            gap: 150,
            random: 50,
            bangs: 0,
        }
    }
}
/// The flame at this moment: for how many milliseconds it has burned and how many are left, how much of its time is over, and how high
/// the revs are between where the torch ends and the redline, both 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fire {
    pub age: u64,
    pub left: u64,
    pub part: f32,
    pub revs: f32,
    /// What of its size is left at no revs, 0 to 1.
    pub low: f32,
}
impl Fire {
    /// It bursts out within a tenth of a second and burns down a little before the bang. Above all it follows the revs: long at the
    /// redline and shorter below.
    pub fn size(&self) -> f32 {
        let up = (self.age as f32 / 120.0).min(1.0);
        (0.6 + 0.4 * up) * (1.15 - 0.3 * self.part.clamp(0.0, 1.0)) * (self.low + (1.05 - self.low) * self.revs.clamp(0.0, 1.0))
    }
}

/// Whether it burns now, for `pops::Engine`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Burning {
    /// Since when, 0: it doesn't, and until when.
    lit: u64,
    until: u64,
    /// Milliseconds it had burned when a gear change blew it out: its time goes on from there.
    pub spent: u64,
    /// Not before this.
    pub again: u64,
}
impl Burning {
    pub fn on(&self) -> bool {
        self.lit != 0
    }
    pub fn fire(&self, t: &Torch, now: u64, revs: f32) -> Option<Fire> {
        let age = now.saturating_sub(self.lit);
        self.on().then(|| Fire {
            age,
            left: self.until.saturating_sub(now),
            part: age as f32 / self.until.saturating_sub(self.lit).max(1) as f32,
            revs,
            low: 0.01 * t.low as f32,
        })
    }
    /// Exactly as long as set. Not for a flash that is left of that: then it's over.
    pub fn light(&mut self, t: &Torch, now: u64) -> bool {
        let left = if t.burn == 0 { 1 << 40 } else { (t.burn as u64).saturating_sub(self.spent) };
        if self.spent > 0 && left < BRIEF {
            return false;
        }
        (self.lit, self.until) = (now.max(1), now + left);
        true
    }
    /// Its time is over.
    pub fn over(&self, now: u64) -> bool {
        now >= self.until
    }
    /// Goes out, and comes back after a while.
    pub fn out(&mut self, t: &Torch, now: u64, vary: f32) {
        let spent = self.spent + now.saturating_sub(self.lit);
        *self = Self { again: now + (t.rest as f32 * vary) as u64, spent, ..Self::default() };
    }
}

/// One piece of the flame, to be lit now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub exhaust: usize,
    /// Radians to the side.
    pub side: f32,
    pub scale: f32,
    /// How strong, 0 to 1, and for how many milliseconds.
    pub alpha: f32,
    pub last: u64,
}
/// Where the flames of one exhaust point to, and how strong each is. They start in the same place and spread, so it stays narrow at
/// the exhaust. One is as wide as the title made it, more share the width evenly, and each is weaker, or they'd be white together.
pub fn fan(t: &Torch, look: &Look) -> (Vec<f32>, f32) {
    let wide = look.fan * 0.01 * t.size as f32;
    let n = t.flames.clamp(1, 5) as usize;
    let each = [1.5, 1.0, 0.8, 0.65, 0.55][n - 1];
    let sides = (0..n).map(|i| if n == 1 { 0.0 } else { wide * (2.0 * i as f32 / (n - 1) as f32 - 1.0) }).collect();
    (sides, (0.01 * t.bright as f32 * each).min(1.0))
}

/// What is due to be drawn and played of a fire.
#[derive(Clone, Debug, Default)]
pub struct Stream {
    /// When each flame's next piece is due, one exhaust after the other; empty while it's out.
    due: Vec<u64>,
    grain: u64,
    noise: u32,
}
impl Stream {
    fn between(&mut self, a: f32, b: f32) -> f32 {
        self.noise = self.noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        a + (b - a) * (self.noise >> 8) as f32 / 16_777_216.0
    }
    /// The pieces due now.
    pub fn pieces(&mut self, t: &Torch, look: &Look, fire: &Fire, exhausts: usize, now: u64) -> Vec<Piece> {
        let (sides, alpha) = fan(t, look);
        let (n, piece) = (sides.len(), look.piece.max(60.0) as u64);
        let new = self.due.len() != n * exhausts || self.due.iter().any(|d| *d > now + 2 * piece);
        if new {
            self.due = vec![now; n * exhausts];
        }
        let size = fire.size();
        let mut out = vec![];
        for i in 0..self.due.len() {
            if now < self.due[i] {
                continue;
            }
            // The first ones are not equally long, so that later never all of them change at once.
            let long = if new { piece - piece * (i % n) as u64 / (2 * n as u64) } else { piece };
            let next = self.due[i] + long;
            self.due[i] = if next > now { next } else { now + long };
            let last = (self.due[i] - now + look.lap as u64).min(fire.left);
            if last < LEAST {
                continue;
            }
            let scale = (0.01 * t.long as f32 / look.reach * size * self.between(0.94, 1.06)).clamp(0.1, 3.5);
            out.push(Piece { exhaust: i / n, side: sides[i % n], scale, alpha, last });
        }
        out
    }
    /// The next time it burns, it starts anew.
    pub fn out(&mut self) {
        self.due.clear();
    }
    /// When the next pieces of its sound begin, in milliseconds from now: the sound doesn't depend on the frame rate.
    pub fn grains(&mut self, now: u64) -> Vec<u32> {
        if self.grain + 2 * GRAIN < now {
            self.grain = now;
        }
        let mut out = vec![];
        while self.grain < now + GRAIN / 2 {
            out.push(self.grain.saturating_sub(now) as u32);
            self.grain += GRAIN;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HIGH: Fire = Fire { age: 300, left: 5000, part: 0.2, revs: 1.0, low: 0.5 };

    #[test]
    fn it_bursts_out_and_burns_down() {
        let size = |age, part, revs| Fire { age, left: 100, part, revs, low: 0.5 }.size();
        assert!(size(0, 0.0, 1.0) < 0.8 && size(150, 0.1, 1.0) > 1.1 && size(1200, 1.0, 1.0) < 0.95);
    }
    #[test]
    fn it_gets_smaller_as_the_revs_fall() {
        let scale = |revs, long| Stream::default().pieces(&Torch { long, ..Torch::default() }, &Look::default(), &Fire { revs, ..HIGH }, 1, 1000)[0].scale;
        let (high, mid, low) = (scale(1.0, 130), scale(0.5, 130), scale(0.0, 130));
        assert!((0.75..1.0).contains(&high) && mid < 0.85 * high && low < 0.6 * high && low > 0.3, "{high} {mid} {low}");
        assert!(scale(1.0, 260) > 1.8 * high, "as long as set");
        assert!((Fire { low: 1.0, revs: 0.0, ..HIGH }.size() - HIGH.size()).abs() < 0.1, "or as long at any revs");
    }
    #[test]
    fn it_never_goes_dark_and_never_piles_up() {
        for (exhausts, frame, flames) in [(1, 7, 2), (2, 7, 2), (2, 16, 2), (2, 33, 3), (4, 16, 1), (4, 16, 5)] {
            let (t, look, mut s) = (Torch { flames, ..Torch::default() }, Look::default(), Stream::default());
            let n = fan(&t, &look).0.len();
            let mut until = vec![0u64; n * exhausts];
            let mut most = 0;
            for now in (1000..4000u64).step_by(frame) {
                let pieces = s.pieces(&t, &look, &HIGH, exhausts, now);
                if now > 1000 {
                    most = most.max(pieces.len());
                }
                for p in pieces {
                    let k = p.exhaust * n + fan(&t, &look).0.iter().position(|w| *w == p.side).unwrap();
                    let over = until[k] as i64 - now as i64;
                    assert!(until[k] == 0 || (-16..=20).contains(&over), "{exhausts} {frame} {flames}: {over} ms of both");
                    until[k] = now + p.last;
                }
                assert!(until.iter().all(|u| *u + 16 >= now), "{exhausts} {frame} {flames}: a hole at {now}");
            }
            assert!(most <= exhausts * n.div_ceil(2).max(1), "never all at once: {most}");
        }
        assert!(Stream::default().pieces(&Torch::default(), &Look::default(), &HIGH, 0, 5000).is_empty(), "no exhaust, no flame");
    }
    #[test]
    fn it_ends_with_the_bang() {
        let (mut s, end) = (Stream::default(), 2200);
        for now in (1000..end).step_by(16) {
            for p in s.pieces(&Torch::default(), &Look::default(), &Fire { left: end - now, ..HIGH }, 2, now) {
                assert!(now + p.last <= end, "{} ms after it", now + p.last - end);
            }
        }
    }
    #[test]
    fn a_wide_one_spreads_to_both_sides() {
        for (size, flames) in [(100, 1), (100, 2), (160, 2), (250, 3), (250, 4), (250, 5)] {
            let (sides, alpha) = fan(&Torch { size, flames, bright: 100, ..Torch::default() }, &Look::default());
            assert!(sides.len() == flames as usize && sides.iter().sum::<f32>().abs() < 1e-6 && (0.5..=1.0).contains(&alpha), "{size}: {sides:?} {alpha}");
            assert!(sides.windows(2).all(|w| w[1] - w[0] < 0.46), "{size}: {sides:?} come apart");
            let ends = if flames == 1 { 0.0 } else { 0.0014 * size as f32 };
            assert!((sides[0] + ends).abs() < 1e-5 && (sides[flames as usize - 1] - ends).abs() < 1e-5, "the width is what's set: {sides:?}");
        }
    }
    #[test]
    fn its_sound_has_no_gaps() {
        for frame in [4, 16, 33, 70] {
            let mut s = Stream::default();
            let at: Vec<u64> = (5000..7000u64).step_by(frame).flat_map(|now| s.grains(now).into_iter().map(move |w| now + u64::from(w))).collect();
            assert!((19..=21).contains(&at.len()) && at.windows(2).all(|w| w[1] - w[0] <= GRAIN + 25), "{frame}: {at:?}");
        }
    }
}
