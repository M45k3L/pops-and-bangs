//! A turbo or supercharger under launch control: how far it has spooled up, and how its whine dips each time the revs bounce.
//! The title goes by the pedal, which stays down there, so by itself it wouldn't. No title code.

/// Milliseconds until it's two thirds of the way up, and until what a bounce took is back by as much.
const SPOOL: f32 = 600.0;
const BUILD: f32 = 250.0;
/// Of the pressure, after a bounce.
const KEPT: f32 = 0.55;
/// Bounces closer together than this, in milliseconds, are too fast for it: it dips on every other one.
const FAST: u32 = 60;

pub struct Turbo {
    spool: f32,
    boost: f32,
    skip: bool,
}
impl Default for Turbo {
    fn default() -> Self {
        Self { spool: 0.0, boost: 1.0, skip: false }
    }
}

impl Turbo {
    /// `ms` more on the launch. How loud and high it whines, 1: as much as it can.
    pub fn tick(&mut self, ms: f32) -> f32 {
        let nearer = |v: f32, slow: f32| v + (1.0 - v) * (1.0 - (-ms.clamp(0.0, 100.0) / slow).exp());
        self.spool = nearer(self.spool, SPOOL);
        self.boost = nearer(self.boost, BUILD);
        self.spool * (0.6 + 0.4 * self.boost)
    }
    /// The revs bounce, as they do every `span` milliseconds.
    pub fn bounce(&mut self, span: u32) {
        self.skip = span < FAST && !self.skip;
        if !self.skip {
            self.boost *= KEPT;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The last second of three on a launch that bounces every `span` milliseconds: how often the whine dips, and its range.
    fn run(span: u32, frame: u32) -> (u32, f32, f32) {
        let mut t = Turbo::default();
        let (mut dips, mut low, mut high) = (0, f32::MAX, 0f32);
        let mut due = 0;
        for now in (0..3000).step_by(frame as usize) {
            let was = t.boost;
            if now >= due {
                due += span;
                t.bounce(span);
            }
            let dip = t.boost < was;
            let level = t.tick(frame as f32);
            if now >= 2000 {
                dips += u32::from(dip);
                (low, high) = (low.min(level), high.max(level));
            }
        }
        (dips, low, high)
    }

    #[test]
    fn it_dips_on_every_bounce() {
        for frame in [8, 16, 22] {
            for span in [60, 80, 100, 150, 250] {
                let (dips, low, high) = run(span, frame);
                assert!(dips.abs_diff(1000 / span) <= 1, "{span} at {frame}: {dips}");
                assert!(low > 0.6 && high <= 1.0 && high - low > 0.02, "{span} at {frame}: {low} {high}");
            }
            for span in [40, 50] {
                assert!(run(span, frame).0.abs_diff(500 / span) <= 1, "every other one at {span}");
            }
        }
    }
    #[test]
    fn it_has_to_spool_up_first() {
        let mut t = Turbo::default();
        let early = t.tick(100.0);
        for _ in 0..200 {
            t.tick(16.0);
        }
        assert!(early < 0.2 && t.tick(0.0) > 0.99, "{early}");
        t.bounce(100);
        assert!((0.75..0.9).contains(&t.tick(0.0)));
    }
}
