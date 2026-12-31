use super::*;
use crate::fuel::{Bounce, STEADY, Want};
use crate::launch::Limiter;

struct Rig {
    c: Config,
    e: Engine,
    x: Input,
    frame: u64,
    heard: Vec<(u64, Shot)>,
    limiter: Limiter,
    /// The test sets the beats.
    fixed: bool,
}

/// Setups to try the rules with: a few quiet pops, a middling one that needs a hot exhaust, and one where a lot goes on.
const QUIET: i64 = 101;
const HOT: i64 = 102;
const BUSY: i64 = 103;
/// The player's first one.
const FULL_SEND: i64 = 104;
fn setup(which: i64) -> Config {
    let base = Config { preset: CUSTOM, ..Config::default() };
    match which {
        QUIET => Config {
            up: shift(OFF, 60, POPS, 2, 80),
            down: shift(OFF, 60, POPS, 2, 80),
            limiter: false,
            until: 50,
            gap: 110,
            bangs: 5,
            loud: -4,
            bang_loud: -4,
            flames: NO_FLAMES,
            ..base
        },
        HOT => base,
        BUSY => Config {
            warm: false,
            up: shift(OWN, 40, BRAP, 8, 15),
            down: shift(OWN, 40, BANG_POPS, 6, 60),
            until: 25,
            gap: 60,
            bangs: 35,
            loud: 4,
            bang_loud: 4,
            flames: ALL_FLAMES,
            flame_size: 150,
            ..base
        },
        FULL_SEND => Config::default().full(CUSTOM),
        _ => Config::default().choose(which),
    }
}

impl Rig {
    fn new(preset: i64) -> Self {
        let x = Input { time: 1000, speed: 25.0, idle: 900.0, redline: 7000.0, rpm: 3000.0, gear: 3, ..Input::default() };
        Self { c: setup(preset), e: Engine::default(), x, frame: 16, heard: vec![], limiter: Limiter::default(), fixed: false }
    }
    fn run(&mut self, ms: u64, gas: f32, rpm: f32) -> usize {
        self.test(ms, gas, rpm, None)
    }
    fn test(&mut self, ms: u64, gas: f32, rpm: f32, mut test: Option<Test>) -> usize {
        let before = self.heard.len();
        let until = self.x.time + ms;
        while self.x.time < until {
            self.x.time += self.frame;
            self.x.gas = gas;
            self.x.rpm = rpm;
            // The limiter: fuel off every third tick.
            self.x.cut = gas > 0.75 && rpm >= 0.99 * self.x.redline && (self.x.time / self.frame).is_multiple_of(3);
            // As the mod's tick does it without a hard cut.
            if !self.fixed {
                self.x.limit = self.limiter.tick(&self.x, false, self.c.up.sound != OFF) && !self.x.launch;
                (self.x.bounce, self.x.span) = (self.x.limit, STEADY as u32);
                self.x.beats = [self.limiter.native(&self.x).then_some(0), None];
            }
            // Now and then the title ticks twice within a millisecond: recorded, one in nine.
            for _ in 0..if (self.x.time / self.frame).is_multiple_of(8) { 2 } else { 1 } {
                for s in self.e.tick(&self.c, &self.x, false, test.take()) {
                    self.heard.push((self.x.time + u64::from(s.wait), s));
                }
                self.x.beats = [None; 2];
            }
        }
        self.heard.len() - before
    }
    /// Off the pedal, the revs falling evenly.
    fn coast(&mut self, ms: u64, from: f32, to: f32) -> usize {
        let steps = ms / self.frame;
        (0..steps).map(|i| self.run(self.frame, 0.0, from + (to - from) * i as f32 / steps as f32)).sum()
    }
    fn count(&self, kind: Kind) -> usize {
        self.heard.iter().filter(|h| h.1.kind == kind).count()
    }
    fn limits(&self) {
        for h in &self.heard {
            assert!((-30.0..=LOUDEST).contains(&h.1.db) && (-1300..=400).contains(&h.1.cents) && (0.0..=3.0).contains(&h.1.flame), "{h:?}");
        }
        for w in self.heard.windows(2) {
            assert!(w[1].0 - w[0].0 >= SHORTEST);
        }
    }
    fn gaps(&self) -> Vec<u64> {
        self.heard.windows(2).map(|w| w[1].0 - w[0].0).collect()
    }
}

#[test]
fn a_lift_pops_and_ends() {
    for (preset, least) in [(QUIET, 3), (HOT, 10), (BUSY, 20)] {
        let mut r = Rig::new(preset);
        assert_eq!(r.run(9000, 1.0, 6000.0), 0, "never under load");
        let from = r.x.time;
        assert!(r.coast(6000, 5900.0, 900.0) >= least);
        // As long as the revs take to get to the set level, and no longer.
        let down = 6000.0 * (5900.0 - 70.0 * r.c.until as f32) / 5000.0;
        let last = (r.heard.last().unwrap().0 - from) as f32;
        assert!((down - 250.0..=down + 40.0).contains(&last), "{preset}: {last} of {down}");
        r.limits();
        if preset == BUSY {
            assert!(r.count(Kind::Bang) >= 3 && r.count(Kind::Crackle) >= 5);
        }
        if preset == QUIET {
            assert!(r.heard.iter().all(|h| h.1.flame == 0.0));
        }
    }
}

/// What the player asked for: set to 5000 and 3000 it pops between 5000 and 3000 rpm, always and nowhere else.
#[test]
fn a_lift_pops_between_the_two_levels_only() {
    let mut r = Rig::new(BUSY);
    r.c = Config { preset: CUSTOM, from: 70, until: 45, gap: 100, random: 0, up: Shift { sound: OFF, ..r.c.up }, ..r.c };
    let (high, low) = (4900.0, 3150.0);
    for (top, stab) in [(6900.0, 3000), (6000.0, 16), (4800.0, 3000), (4000.0, 16), (3300.0, 500)] {
        r.run(stab, 1.0, top);
        r.heard.clear();
        let start = r.x.time;
        r.coast(6000, top, 1000.0);
        // When the revs came past `rpm`, in this straight fall.
        let at = |rpm: f32| start as f32 + 6000.0 * ((top - rpm) / (top - 1000.0)).max(0.0);
        let (first, last) = (r.heard.first().unwrap().0 as f32, r.heard.last().unwrap().0 as f32);
        assert!((at(high)..=at(high) + 100.0).contains(&first), "{top}: first {first}, due {}", at(high));
        assert!((at(low) - 120.0..=at(low) + 17.0).contains(&last), "{top}: last {last}, due {}", at(low));
        assert!(r.gaps().iter().all(|&g| g <= 117), "no holes: {:?}", r.gaps());
    }
    // Let go of below it: quiet, until a downshift brings the revs back between them; above them again: quiet.
    r.run(1000, 1.0, 2500.0);
    assert_eq!(r.run(2000, 0.0, 2500.0), 0);
    assert!((9..=11).contains(&r.run(1000, 0.0, 4000.0)));
    assert_eq!(r.run(2000, 0.0, 5500.0), 0);
    assert!((9..=11).contains(&r.run(1000, 0.0, 4500.0)));
    // Eased off as slowly as they like, and nothing without the accelerator before.
    r.run(1000, 1.0, 6000.0);
    assert_eq!(r.run(3000, 0.15, 4500.0), 0);
    assert!(r.run(1000, 0.0, 4500.0) >= 9);
    let mut r = Rig { c: r.c, ..Rig::new(BUSY) };
    assert_eq!(r.run(3000, 0.0, 4500.0), 0);
}

#[test]
fn a_long_pull_through_the_gears_still_pops() {
    let mut r = Rig::new(BUSY);
    (r.c.until, r.c.gap, r.c.up.sound) = (45, 125, OFF);
    r.run(2000, 1.0, 6500.0);
    r.x.gear = 4;
    assert_eq!(r.run(20_000, 1.0, 5000.0), 0);
    assert!(r.coast(3000, 5000.0, 3200.0) >= 18, "{}", r.heard.len());
}

#[test]
fn the_two_levels_push_each_other() {
    let c = Config { preset: CUSTOM, from: 70, until: 50, ..Config::default() };
    let up = c.edited(Config { until: 70, ..c });
    assert_eq!((up.from, up.until), (75, 70));
    let down = c.edited(Config { from: 50, ..c });
    assert_eq!((down.from, down.until), (50, 45));
    let ends = (c.edited(Config { until: 90, ..c }).from, c.edited(Config { from: 20, ..c }).until);
    assert_eq!(ends, (95, 15));
}

#[test]
fn settings_changed_during_a_lift_dont_end_it() {
    let mut r = Rig::new(BUSY);
    r.run(1000, 1.0, 6500.0);
    assert!(r.coast(500, 6400.0, 6000.0) >= 3);
    r.c = Config { gap: 100, ..r.c };
    assert!(r.coast(1000, 6000.0, 5000.0) >= 6);
    r.c.lift = false;
    assert_eq!(r.coast(1000, 5000.0, 4000.0), 0, "switched off it ends");
}

#[test]
fn a_lift_goes_on_while_the_revs_are_up() {
    let mut r = Rig::new(BUSY);
    r.run(1000, 1.0, 6000.0);
    r.run(20_000, 0.0, 4000.0);
    assert!(r.x.time - r.heard.last().unwrap().0 < 700, "down a long hill");
    assert_eq!(r.run(3000, 0.0, 1700.0), 0, "25 % of 7000 is 1750");
    // Set below idle it still ends.
    r.c.until = 15;
    r.run(1000, 1.0, 6000.0);
    assert!(r.run(1000, 0.0, 3000.0) > 0);
    assert_eq!(r.run(3000, 0.0, 1100.0), 0);
    // Let go of below the level: nothing to pop down to.
    r.c.until = 90;
    r.run(1000, 1.0, 6000.0);
    assert_eq!(r.run(2000, 0.0, 6000.0), 0);
}

#[test]
fn a_lift_fires_all_the_way_down_every_time() {
    // The player's own settings: down to 40 %, all bangs.
    for (bangs, gap) in [(100, 120), (63, 120), (0, 60), (30, 200)] {
        let mut r = Rig::new(BUSY);
        r.c = Config { preset: CUSTOM, from: 100, until: 40, gap, bangs, ..r.c };
        let mut counts = vec![];
        for _ in 0..40 {
            r.run(2000, 1.0, 6600.0);
            r.heard.clear();
            let from = r.x.time;
            counts.push(r.coast(5000, 6500.0, 2000.0));
            assert!(r.gaps().iter().all(|&g| g <= gap as u64 * 5 / 4 + 17), "no holes: {:?}", r.gaps());
            // 2800 rpm comes after 4111 ms.
            let last = r.heard.last().unwrap().0 - from;
            assert!((4111 - gap as u64 * 5 / 4 - 17..=4128).contains(&last), "{last}");
            r.limits();
        }
        let (low, high) = (*counts.iter().min().unwrap() as f32, *counts.iter().max().unwrap() as f32);
        assert!(high <= low * 1.25 && low >= 4000.0 / (gap as f32 * 1.2), "{gap}: {low} to {high}");
    }
}

#[test]
fn spacing_and_how_uneven_it_is() {
    for frame in [7, 16, 33] {
        for gap in [100, 400, 1000] {
            for random in [0, 25, 60, 100] {
                let mut r = Rig { frame, ..Rig::new(BUSY) };
                r.c = Config { preset: CUSTOM, gap, random, bangs: 100, ..r.c };
                r.run(500, 1.0, 6500.0);
                r.run(300_000, 0.0, 6000.0); // rolling downhill: the revs stay
                let g = r.gaps();
                let mean = g.iter().sum::<u64>() as f32 / g.len() as f32;
                assert!((mean / gap as f32 - 1.0).abs() < 0.13, "{frame} {gap} {random}: {mean}");
                let off = (gap * random / 100) as u64 + frame;
                let far = g.iter().map(|g| g.abs_diff(gap as u64)).max().unwrap();
                assert!(far <= off, "{frame} {gap} {random}: {far}");
                assert!(random == 0 || far as f32 > 0.8 * (gap * random / 100) as f32 - 45.0, "{gap} {random}: only {far}");
                r.limits();
            }
        }
    }
}

#[test]
fn a_dip_a_stutter_or_no_room_doesnt_end_a_lift() {
    let mut r = Rig::new(BUSY);
    r.c.until = 40;
    r.run(1000, 1.0, 6600.0);
    r.run(500, 0.0, 6000.0);
    assert_eq!(r.run(96, 0.0, 2000.0), 0, "between two gears");
    assert!(r.run(500, 0.0, 5000.0) >= 4);
    r.x.time += 400;
    assert!(r.run(500, 0.0, 5000.0) >= 4, "a frame that took long");
    // Refused: the next tick tries again.
    let n = (0..30)
        .filter(|_| {
            let n = r.run(16, 0.0, 5000.0);
            r.e.refused();
            n > 0
        })
        .count();
    assert!(n >= 28, "{n}");
    assert_eq!(r.run(2000, 0.0, 2000.0), 0, "down there it's quiet");
}

#[test]
fn every_lift_counts() {
    // Short stabs, and a pedal let go of over half a second.
    let mut r = Rig::new(BUSY);
    for _ in 0..50 {
        r.run(100, 0.8, 5000.0);
        assert!(r.run(400, 0.0, 4800.0) >= 1);
        r.run(1000, 1.0, 5000.0);
        r.run(500, 0.2, 4900.0);
        assert!(r.run(400, 0.0, 4800.0) >= 1);
    }
    r.limits();
}

#[test]
fn all_bangs_or_none() {
    for warm in [false, true] {
        let mut r = Rig::new(BUSY);
        (r.c.bangs, r.c.warm) = (100, warm);
        for _ in 0..20 {
            r.run(3000, 1.0, 6000.0);
            assert!(r.coast(3000, 6000.0, 1500.0) >= 8);
        }
        r.run(2000, 1.0, 6950.0);
        assert_eq!(r.count(Kind::Bang), r.heard.len());
        r.limits();
        r.heard.clear();
        r.c.bangs = 0;
        r.run(3000, 1.0, 6950.0);
        r.coast(3000, 6000.0, 1500.0);
        assert!(r.heard.len() > 20 && r.count(Kind::Bang) == 0);
    }
}

#[test]
fn copies_add_up() {
    let mut last = 0;
    for db in -30..=18 {
        let (n, each) = copies(db as f32, 0.0, 12);
        assert!((10.0 * (n as f32).log10() + each - db as f32).abs() < 0.01, "together it's what was asked for");
        assert!(n >= last && (n == 1) == (db <= 0) && (n == 12 || each <= 0.05), "{db}: {n} at {each}");
        last = n;
    }
    assert_eq!((last, copies(12.0, 0.0, 6).0, copies(5.0, 6.0, 12).0), (12, 6, 1));
    assert!(
        [Kind::Crackle, Kind::Pop, Kind::Bang, Kind::Brap]
            .iter()
            .all(|k| k.most(12) <= 4 && k.most(12) == k.usual() && k.most(24) <= 8 && k.most(24) > k.usual())
    );
    // One step louder is never the same.
    for kind in [Kind::Crackle, Kind::Pop, Kind::Bang] {
        let mean = |loud: i64| {
            let mut e = Engine::default();
            let c = Config { loud, bang_loud: loud, ..setup(BUSY) };
            (0..200).map(|i| e.make(&c, kind, i, 0.0).db).sum::<f32>() / 200.0
        };
        assert!((-12..12).all(|l| mean(l + 1) > mean(l) + 0.3), "{kind:?}");
    }
}

#[test]
fn pops_and_bangs_each_have_their_loudness() {
    let level = |kind, loud, bang_loud| {
        let c = Config { loud, bang_loud, ..setup(BUSY) };
        (Engine::default().make(&c, kind, 1, 0.0).db, kind.most(c.loudness(kind)))
    };
    for other in [-12, 0, 24] {
        assert_eq!(level(Kind::Brap, other, other), level(Kind::Brap, 6, 6), "the player: the brap stays as it is");
        for kind in [Kind::Crackle, Kind::Pop] {
            assert_eq!(level(kind, 6, other), level(kind, 6, 6), "{kind:?}");
            assert!(level(kind, -12, other).0 < level(kind, 6, other).0 - 17.0);
        }
        assert_eq!(level(Kind::Bang, other, 6), level(Kind::Bang, 6, 6));
        assert!(level(Kind::Bang, other, -12).0 < level(Kind::Bang, other, 6).0 - 17.0);
    }
}

#[test]
fn quiet_when_off_cold_or_low() {
    let mut r = Rig::new(OFF);
    assert_eq!(r.run(9000, 1.0, 6500.0) + r.run(3000, 0.0, 6000.0), 0);
    let mut r = Rig::new(HOT);
    assert_eq!(r.run(400, 0.5, 4000.0) + r.run(3000, 0.0, 4000.0), 0);
    r.c.warm = false;
    assert!(r.run(400, 0.5, 4000.0) + r.run(3000, 0.0, 4000.0) > 0);
    let mut r = Rig::new(BUSY);
    assert_eq!(r.run(5000, 1.0, 1700.0) + r.run(3000, 0.0, 1700.0), 0);
    assert_eq!(r.run(5000, 1.0, 6000.0) + r.run(5000, 0.15, 5500.0), 0, "the pedal is still down a little");
}

#[test]
fn the_pedal_low_revs_or_a_pause_end_it() {
    for end in 0..3 {
        let mut r = Rig::new(BUSY);
        r.run(5000, 1.0, 6000.0);
        assert!(r.run(300, 0.0, 5800.0) >= 1);
        let more = match end {
            0 => r.run(2000, 0.8, 5800.0),
            1 => r.run(3000, 0.0, 1000.0),
            _ => {
                r.x.time += 4000;
                r.run(3000, 0.0, 5000.0)
            }
        };
        assert_eq!(more, 0, "{end}");
    }
}

#[test]
fn launch_control_and_limiter() {
    let mut r = Rig::new(HOT);
    (r.x.speed, r.x.hand, r.x.launch) = (0.0, true, true);
    assert!((15..=60).contains(&r.run(3000, 1.0, 5000.0)), "held still");
    r.x.launch = false;
    assert_eq!(r.run(3000, 1.0, 5000.0), 0, "the handbrake and the accelerator alone are nothing");
    assert!(r.run(1500, 0.0, 4800.0) >= 4, "off the held throttle the lift follows");
    // On the limiter, whatever the car does.
    for (speed, hand, brake, sliding) in [
        (25.0, false, 0.0, false),
        (0.0, true, 0.0, false),
        (0.0, true, 1.0, false),
        (0.5, false, 1.0, false),
        (12.0, false, 0.0, true),
        (12.0, true, 0.0, true),
    ] {
        let mut r = Rig::new(BUSY);
        (r.x.speed, r.x.hand, r.x.brake, r.x.sliding) = (speed, hand, brake, sliding);
        assert!((28..=33).contains(&r.run(3000, 1.0, 6950.0)), "{speed} {hand} {brake} {sliding}");
        assert!(r.count(Kind::Bang) > 0 && r.count(Kind::Pop) > 0);
        assert!(r.run(1500, 0.0, 6000.0) >= 5, "off the limiter too");
        r.limits();
        r.c.limiter = false;
        assert_eq!(r.run(3000, 1.0, 6950.0), 0);
    }
}

/// A gear change at `rpm` with the pedal at `gas`; what it fired in the second after.
fn change(c: Config, up: bool, gas: f32, rpm: f32, frame: u64) -> Rig {
    let mut r = Rig::new(BUSY);
    (r.c, r.frame) = (Config { lift: false, limiter: false, ..c }, frame);
    r.run(2000, gas, rpm);
    assert!(r.heard.is_empty());
    r.x.gear += if up { 1 } else { -1 };
    r.run(100, gas, rpm * if up { 0.9 } else { 1.1 });
    r.run(4000, gas, rpm * if up { 0.75 } else { 1.2 });
    r
}

#[test]
fn a_gear_change_fires_what_was_set() {
    let full = Config { preset: CUSTOM, ..setup(BUSY) };
    for frame in [7, 16, 33, 50] {
        for up in [true, false] {
            for gap in [10, 15, 25, 60, 120, 200] {
                for (sound, count) in [(POPS, 1), (POPS, 5), (BANGS, 3), (BANG_POPS, 4), (BRAP, 12), (BRAP, 20)] {
                    let shift = Shift { sound: OWN, mix: sound, rpm: 60, count, gap };
                    // The other direction must not matter.
                    let c = if up {
                        Config { up: shift, down: Shift { sound: OFF, ..full.down }, ..full }
                    } else {
                        Config { down: shift, up: Shift { sound: OFF, ..full.up }, ..full }
                    };
                    let r = change(c, up, if up { 1.0 } else { 0.0 }, 5000.0, frame);
                    assert_eq!(r.heard.len(), count as usize, "{frame} {up} {shift:?}");
                    // As set, whatever the frame rate.
                    assert!(r.gaps().iter().all(|&g| g.abs_diff(gap as u64) <= 1), "{frame} {shift:?}: {:?}", r.gaps());
                    let (bangs, braps) = (r.count(Kind::Bang), r.count(Kind::Brap));
                    let want = match sound {
                        BANGS => (count as usize, 0),
                        BANG_POPS => (1, 0),
                        BRAP => (0, count as usize),
                        _ => (0, 0),
                    };
                    assert_eq!((bangs, braps), want);
                    assert!(sound != BANG_POPS || r.heard[0].1.kind == Kind::Bang);
                    assert!(r.heard.iter().all(|h| (-1300..=400).contains(&h.1.cents) && h.1.db <= LOUDEST));
                    let below = change(c, up, if up { 1.0 } else { 0.0 }, 3400.0, frame);
                    assert!(below.heard.is_empty(), "below 60 % of 7000: {up}");
                }
            }
        }
    }
}

#[test]
fn which_gear_changes_count() {
    let c = Config { lift: false, limiter: false, ..setup(BUSY) };
    let fired = |up, gas| !change(c, up, gas, 5000.0, 16).heard.is_empty();
    assert!(fired(true, 1.0) && !fired(true, 0.0) && fired(false, 0.0) && fired(false, 1.0));
    // Down a gear the revs are over the mark only once it's in: 3800 before, 4560 after, the mark at 4200.
    let late = Config { down: Shift { rpm: 60, ..c.down }, ..c };
    assert_eq!(change(late, false, 0.0, 3800.0, 16).heard.len(), 6);
    let mut r = Rig::new(BUSY);
    r.c = c;
    r.run(1000, 1.0, 6000.0);
    // Through neutral, and from reverse to first.
    r.x.gear = 0;
    r.run(200, 1.0, 5000.0);
    r.x.gear = 4;
    assert_eq!(r.run(1000, 1.0, 5000.0), 8);
    r.x.gear = -1;
    r.run(200, 1.0, 5000.0);
    r.x.gear = 1;
    assert_eq!(r.run(1000, 1.0, 5000.0), 0);
}

#[test]
fn a_gear_change_during_other_pops() {
    // From the limiter it isn't lost.
    let mut r = Rig::new(BUSY);
    r.run(2000, 1.0, 6950.0);
    r.x.gear = 4;
    r.run(200, 1.0, 6900.0);
    assert_eq!(r.count(Kind::Brap), 8);
    // Down a gear in the middle of a lift: its own six, then the lift goes on to its end.
    let mut r = Rig::new(BUSY);
    r.run(2000, 1.0, 6500.0);
    r.run(300, 0.0, 6000.0);
    r.x.gear = 2;
    assert!((6..=8).contains(&r.run(400, 0.0, 6300.0)));
    assert!(r.coast(5000, 6000.0, 1000.0) >= 40);
    assert_eq!(r.run(3000, 0.0, 1000.0), 0);
}

/// The player's: all bangs, shifting right at redline. Only the brap may be heard, and it's made of pops.
#[test]
fn nothing_but_the_brap_on_a_pull_through_the_gears() {
    for climb in [300, 1500, 3000] {
        let mut r = Rig::new(BUSY);
        (r.c.bangs, r.c.loud, r.c.bang_loud) = (100, 12, 12);
        for gear in 1..6 {
            (r.x.gear, r.x.higher) = (gear, true);
            for i in 0..climb / 16 {
                let rpm = 4500.0 + 2490.0 * (i * 16) as f32 / climb as f32;
                r.x.speed = rpm / [480.0, 290.0, 215.0, 170.0, 140.0][gear as usize - 1]; // with grip
                r.run(16, 1.0, rpm);
            }
            // The title stays on the limiter for a while before it shifts. Longer only with the wheels spinning.
            r.run(350, 1.0, 6990.0);
        }
        assert_eq!(r.count(Kind::Brap), r.heard.len(), "{climb}: {:?}", r.heard.iter().map(|h| h.1.kind).collect::<Vec<_>>());
        assert_eq!(r.heard.len(), 4 * 8);
        assert!(r.heard.iter().all(|h| (-230..=0).contains(&h.1.cents)), "a pop's pitch");
    }
    // Kept there it pops: soon in the last gear or without an upshift sound, else once an upshift would have come.
    for (higher, sound, quiet) in [(false, DSG, 48), (true, OFF, 160), (true, DSG, 390)] {
        let mut r = Rig::new(BUSY);
        (r.x.higher, r.c.up.sound) = (higher, sound);
        assert_eq!(r.run(quiet, 1.0, 6990.0), 0);
        assert!(r.run(2000, 1.0, 6990.0) >= 12);
    }
}

/// It used to end lifts: two or three pops, then nothing for as long as the pedal stayed up.
#[test]
fn two_ticks_in_a_millisecond_end_nothing() {
    let mut r = Rig::new(BUSY);
    (r.c.from, r.c.until, r.c.gap, r.c.random) = (100, 45, 145, 25);
    r.run(2000, 1.0, 6000.0);
    let n = r.heard.len();
    r.coast(4000, 6500.0, 3300.0);
    let at: Vec<u64> = r.heard[n..].iter().map(|h| h.0).collect();
    assert!(at.len() >= 20, "{}", at.len());
    assert!(at.windows(2).all(|w| w[1] - w[0] <= 400), "no hole: {at:?}");
}

#[test]
fn only_enough_accelerator_arms_a_lift() {
    for arm in (0..=100).step_by(5) {
        for gas in [0.12, 0.3, 0.52, 0.77, 0.98, 1.0] {
            let mut r = Rig::new(BUSY);
            (r.c.arm, r.c.up.sound, r.c.down.sound) = (arm, OFF, OFF);
            r.run(800, gas, 6000.0);
            let pops = r.coast(1500, 6000.0, 4000.0);
            let enough = gas >= 0.01 * arm as f32 || gas > 0.97;
            assert_eq!(pops >= 5, enough, "{arm} %, pressed to {gas}: {pops}");
            assert!(enough || pops == 0);
            // Eased off slowly it stays armed; and each lift needs it again.
            r.run(500, 1.0, 6000.0);
            r.run(1500, 0.15, 6000.0);
            assert!(r.coast(1500, 6000.0, 4000.0) >= 5, "{arm}");
            r.run(500, 0.3, 6000.0);
            assert_eq!(r.coast(1500, 6000.0, 4000.0) >= 5, arm <= 30, "{arm}");
        }
    }
}

/// From the engine through the cuts to the sounds: set to 40 ms the revs bounce every 40 ms and so do the pops.
#[test]
fn the_length_sets_the_revs_and_the_pops() {
    use crate::fuel::{Bounce, Want};
    for (launch, target) in [(false, 6930.0), (true, 4200.0)] {
        for span in (40..=250).step_by(10) {
            for bangs in [0, 30, 100] {
                let mut r = Rig { fixed: true, frame: 22, ..Rig::new(BUSY) };
                (r.c.bangs, r.x.launch, r.x.limit, r.x.bounce, r.x.span) = (bangs, launch, !launch, true, span);
                let (mut b, mut rpm, mut cuts) = (Bounce::new(), target - 500.0, 0);
                for _ in 0..200 {
                    r.x.beats = b.tick(Some(Want { limit: target, span: span as f32, rise: 0.5 }));
                    cuts += r.x.beats.iter().flatten().count();
                    r.run(22, 1.0, rpm);
                    for _ in 0..4 {
                        rpm += if b.step(rpm, 1.0, 5.5) { -16.5 } else { 63.0 };
                    }
                }
                assert_eq!(r.heard.len(), cuts, "one for each cut");
                let late: Vec<u64> = r.heard.iter().map(|h| h.0).filter(|t| *t > 2000).collect();
                let apart = (late[late.len() - 1] - late[0]) as f32 / (late.len() - 1) as f32;
                assert!((apart / span as f32 - 1.0).abs() < 0.08, "{span}: {apart}");
                assert!(r.heard.iter().all(|h| h.1.most == (span / 20).max(1)));
                assert!(match bangs {
                    0 => r.count(Kind::Bang) == 0,
                    100 => r.count(Kind::Bang) == cuts,
                    _ => r.count(Kind::Bang) > 0,
                });
                if !launch {
                    r.c.limiter = false;
                    r.x.beats = [Some(0), None];
                    assert_eq!(r.run(22, 1.0, rpm), 0, "switched off");
                }
            }
        }
    }
}

#[test]
fn a_brap_swells_and_dies_away() {
    let r = change(setup(BUSY), true, 1.0, 5000.0, 16);
    let db: Vec<f32> = r.heard.iter().map(|h| h.1.db).collect();
    assert!(db[2] > db[0] && db[7] < db[2] - 4.0 && r.heard[0].1.flame > 0.0 && r.heard[1].1.flame == 0.0, "{db:?}");
    assert!(r.heard[0].1.cents > r.heard[7].1.cents);
}

#[test]
fn tests_need_a_parked_car() {
    for preset in [QUIET, HOT, BUSY] {
        let mut r = Rig::new(preset);
        assert_eq!(r.test(500, 0.0, 900.0, Some(Test::Bang)), 0, "driving");
        r.x.speed = 0.0;
        r.run(100, 0.0, 900.0);
        assert_eq!(r.test(1000, 0.0, 900.0, Some(Test::Bang)), 1);
        assert_eq!(r.heard[0].1.kind, Kind::Bang);
        assert!(r.test(5000, 0.0, 900.0, Some(Test::Lift)) >= 5);
        assert_eq!(r.test(1000, 0.0, 900.0, Some(Test::Up)), if r.c.up.sound == OFF { 2 } else { r.c.up.played().count as usize });
        assert!(r.test(300, 0.0, 900.0, Some(Test::Lift)) >= 1);
        r.x.speed = 5.0;
        assert_eq!(r.run(3000, 0.0, 900.0), 0, "pulling away ends it");
    }
}

#[test]
fn slow_frames_and_extremes_stay_in_bounds() {
    let mut r = Rig::new(BUSY);
    r.frame = 50;
    r.run(6000, 1.0, 6000.0);
    r.run(4000, 0.0, 5000.0);
    r.limits();
    let mut r = Rig::new(CUSTOM);
    r.c = Config {
        warm: false,
        up: shift(OWN, 20, BRAP, 20, 10),
        from: 100,
        until: 15,
        gap: 45,
        bangs: 100,
        loud: 24,
        bang_loud: 24,
        flames: ALL_FLAMES,
        flame_size: 250,
        ..r.c
    };
    r.run(3000, 1.0, 6950.0);
    r.run(5000, 0.0, 5000.0);
    r.limits();
    assert!(r.count(Kind::Bang) > 5);
}

/// The player's own setup: a full throttle lift pops from 90 to 60 % of redline, and all the rest is on.
#[test]
fn full_send() {
    let mut r = Rig::new(FULL_SEND);
    assert_eq!(r.run(3000, 1.0, 6000.0), 0, "never under load");
    let mut pops = 0;
    for _ in 0..10 {
        r.run(1500, 1.0, 6000.0);
        pops += r.coast(3000, 6200.0, 4250.0);
        assert_eq!(r.coast(1500, 4100.0, 1500.0), 0, "below the window");
    }
    assert!((50..=160).contains(&pops), "{pops}");
    assert!((5..=pops / 2).contains(&r.count(Kind::Bang)));
    r.limits();
    assert!(change(r.c, true, 1.0, 6600.0, 16).count(Kind::Brap) == 8 && change(r.c, false, 0.0, 6000.0, 16).count(Kind::Bang) == 1);
    r.x.speed = 0.0;
    r.run(100, 0.0, 900.0);
    assert_eq!(r.test(1000, 0.0, 900.0, Some(Test::Bang)), 1);
}

/// The player: "would be nice to have master switch for upshift and downshift sound".
#[test]
fn all_gear_changes_can_be_silent() {
    let c = setup(BUSY);
    let off = Config { shifts: false, ..c };
    for up in [true, false] {
        let pops = |c| change(c, up, if up { 1.0 } else { 0.0 }, 5000.0, 16).heard.iter().filter(|h| up || h.1.kind == Kind::Bang).count();
        assert!(pops(c) > 0 && (!up || pops(off) == 0));
        assert_eq!((off.gear(up).sound, c.gear(up).sound), (OFF, OWN));
    }
    assert_eq!((off.up, off.down), (c.up, c.down), "what was picked is kept");
}

/// The player: "3 different flames, 1 for crackle, 1 for pop, 1 for bang".
#[test]
fn each_has_its_own_flame() {
    let mut e = Engine::default();
    let c = Config { flames: ALL_FLAMES, flame_size: 100, ..setup(BUSY) };
    for i in 0..200 {
        let [crackle, pop, bang] = [Kind::Crackle, Kind::Pop, Kind::Bang].map(|k| e.make(&c, k, i, 0.0));
        assert_eq!([crackle, pop, bang].map(|s| s.small()), [true, false, false]);
        assert!(crackle.flame > 0.5 && pop.flame > 0.5 && bang.flame > pop.flame, "{crackle:?} {pop:?} {bang:?}");
        assert!(bang.outshines(&pop) && pop.outshines(&crackle) && !crackle.outshines(&pop) && !crackle.outshines(&bang));
        let bangs = Config { flames: BANG_FLAMES, ..c };
        assert_eq!([Kind::Crackle, Kind::Pop, Kind::Bang].map(|k| e.make(&bangs, k, i, 0.0).flame > 0.0), [false, false, true]);
    }
}

#[test]
fn a_changed_value_makes_it_custom() {
    let off = Config::default();
    let full = off.edited(Config { preset: HARD, ..off });
    assert_eq!(full, off.choose(HARD));
    let louder = full.edited(Config { loud: 6, ..full });
    assert_eq!(louder, Config { preset: CUSTOM, loud: 6, ..full });
    assert_eq!(louder.edited(Config { loud: 7, ..louder }).preset, CUSTOM);
    assert_eq!(full.edited(Config { bang_loud: 6, ..full }), Config { preset: CUSTOM, bang_loud: 6, ..full });
    assert_eq!(off.edited(Config { gap: 60, ..off }), Config { gap: 60, ..off }, "off stays off");
    assert_eq!(full.edited(Config { preset: CUSTOM, ..full }), Config { preset: CUSTOM, ..full });
    assert_eq!(full.edited(Config { fast: false, ..full }), Config { preset: CUSTOM, fast: false, ..full }, "how it drives is part of it");
    assert_eq!(louder.edited(Config { preset: HARD, ..louder }), full);
    // The ready-made sounds of a gear change have their own numbers, and Custom's wait for it.
    let mine = Config { preset: CUSTOM, ..off };
    let brap = mine.edited(Config { up: Shift { sound: DSG, ..mine.up }, ..mine });
    assert_eq!((brap.up, brap.down), (Shift { sound: DSG, ..mine.up }, mine.down));
    let played = brap.up.played();
    assert_eq!((played.mix, played.count, played.gap, played.rpm), (BRAP, 8, 15, mine.up.rpm));
    assert_eq!(brap.edited(Config { up: Shift { gap: 20, count: 3, mix: POPS, ..brap.up }, ..brap }), brap, "they can't be changed");
    assert_eq!(brap.edited(Config { up: Shift { rpm: 80, ..brap.up }, ..brap }).up.rpm, 80, "from where on can");
    assert_eq!(brap.edited(Config { up: Shift { sound: OWN, ..brap.up }, ..brap }), mine);
    let one = Shift { sound: ONE_BANG, ..mine.up }.played();
    assert_eq!((one.mix, one.count), (BANGS, 1));
}

#[test]
fn another_mods_pops_are_covered_by_trigger() {
    let mut r = Rig::new(QUIET);
    r.run(3000, 0.5, 5000.0);
    let at = |r: &Rig, x: Input| r.e.covers(&r.c, &x);
    assert!(at(&r, r.x) && !at(&r, Input { rpm: 6950.0, gas: 1.0, ..r.x }));
    assert!(!at(&r, Input { speed: 0.0, gas: 0.0, ..r.x }), "parked: its own test buttons");
    assert!(!at(&r, Input { speed: 0.0, gas: 1.0, hand: true, ..r.x }));
    r.x.gear = 4;
    r.run(100, 0.5, 5000.0);
    assert!(!at(&r, r.x), "a gear change without a sound is left alone");
    r.c = setup(BUSY);
    assert!(at(&r, r.x) && at(&r, Input { rpm: 6950.0, gas: 1.0, ..r.x }));
}

/// Recorded in the title at 45 frames a second, with accelerator and brake down: the fuel in each frame of a burnout, and
/// standing on the handbrake.
const BURNOUT: [(u64, bool); 27] = [
    (22, true),
    (22, false),
    (22, true),
    (23, true),
    (21, false),
    (23, true),
    (22, true),
    (23, false),
    (23, true),
    (23, false),
    (24, false),
    (18, true),
    (24, false),
    (21, true),
    (23, true),
    (21, false),
    (24, true),
    (22, true),
    (21, false),
    (26, true),
    (22, true),
    (20, false),
    (24, true),
    (19, false),
    (21, true),
    (24, true),
    (20, false),
];
const STANDING: [(u64, bool); 6] = [(22, false), (22, false), (26, true), (21, true), (23, true), (21, true)];

#[test]
fn the_limiters_pops_follow_the_engine() {
    for (cuts, hand) in [(&BURNOUT[..], false), (&STANDING[..], true)] {
        for (gap, random) in [(45, 0), (350, 100), (1000, 100)] {
            let mut r = Rig::new(BUSY);
            (r.c.gap, r.c.random, r.x.higher, r.x.speed, r.x.hand, r.x.gear) = (gap, random, true, 0.3, hand, 1);
            (r.x.gas, r.x.brake, r.x.rpm) = (1.0, 1.0, 6950.0);
            let (start, mut dry, mut began, mut heard) = (r.x.time, false, vec![], vec![]);
            for &(ms, cut) in cuts.iter().cycle().take(cuts.len() * (6000 / cuts.iter().map(|c| c.0 as usize).sum::<usize>())) {
                (r.x.time, r.x.cut) = (r.x.time + ms, cut);
                if cut && !dry {
                    began.push(r.x.time);
                }
                dry = cut;
                r.x.limit = r.limiter.tick(&r.x, false, true);
                (r.x.bounce, r.x.span) = (r.x.limit, STEADY as u32);
                r.x.beats = [r.limiter.native(&r.x).then_some(0), None];
                heard.extend(r.e.tick(&r.c, &r.x, false, None).iter().map(|_| r.x.time));
            }
            let heard: Vec<u64> = heard.into_iter().filter(|&t| t > start + 200).collect();
            assert!(heard[0] < start + 450, "soon, though there is a higher gear");
            assert!(heard.iter().all(|t| began.contains(t)), "each with a cut");
            assert!(heard.windows(2).all(|w| (92..=160).contains(&(w[1] - w[0]))), "steady: {heard:?}");
        }
    }
}

/// Off the line on grass, as recorded, with launch control or just floored: straight onto the rev limiter, the wheels spinning
/// and the car hardly moving. What is heard after the revs got there, in milliseconds.
fn off_the_line(frame: u64, hard: i64, seen: bool, launch: bool) -> Vec<u64> {
    let mut r = Rig::new(BUSY);
    let mut b = Bounce::new();
    (r.x.higher, r.x.gear, r.x.gas, r.x.speed, r.x.hand, r.x.rpm) = (true, 1, 1.0, 0.0, launch, if launch { 4200.0 } else { 900.0 });
    let (edge, start, mut there, mut heard) = (6923.0, r.x.time, 0, vec![]);
    let mut want = Want { limit: edge, span: 0.0, rise: 1.3 };
    // The title's own limiter: no fuel for one step, once the revs are up there.
    let mut dry;
    while r.x.time < start + 4000 {
        r.x.time += frame;
        r.x.hand = launch && r.x.time < start + 500;
        r.x.launch = r.x.hand;
        let free = !r.x.hand;
        dry = false;
        for _ in 0..3 {
            let ms = frame as f32 / 3.0;
            let mine = b.step(r.x.rpm, 1.0, ms);
            dry = mine || r.x.rpm >= 6930.0;
            if there == 0 && r.x.rpm >= edge {
                there = r.x.time;
            }
            if free {
                r.x.rpm = (r.x.rpm + if dry { -17.0 } else { 13.0 } * ms).clamp(900.0, 7000.0);
                r.x.speed += 0.0045 * ms;
            }
        }
        r.x.cut = dry;
        r.x.there = b.there() && seen;
        r.x.limit = r.limiter.tick(&r.x, false, true) && !r.x.launch;
        let cut = r.x.limit && hard > 0;
        want.span = if cut { hard as f32 } else { 0.0 };
        r.x.beats = b.tick(Some(want));
        (r.x.bounce, r.x.span) = (r.x.limit, if cut { hard as u32 } else { STEADY as u32 });
        heard.extend(r.e.tick(&r.c, &r.x, false, None).iter().filter(|_| free).map(|s| r.x.time + u64::from(s.wait)));
    }
    assert!(there > start + if launch { 500 } else { 300 });
    heard.into_iter().filter(|&t| t >= there).map(|t| t - there).collect()
}

#[test]
fn off_the_line_it_pops_at_once() {
    for frame in [8, 16, 22, 33] {
        for (hard, launch) in [0, 80, 160, 250].into_iter().flat_map(|h| [(h, true), (h, false)]) {
            let heard = off_the_line(frame, hard, true, launch);
            assert!(heard.first().is_some_and(|&t| t <= 4 * frame), "{frame} ms a frame, {hard}: the first after {:?}", heard.first());
            let long = if hard > 0 { hard as u64 } else { 125 };
            assert!(heard.windows(2).all(|w| w[1] - w[0] <= long * 3 / 2 + frame), "and on without a gap, {frame} {hard}: {heard:?}");
        }
    }
    assert!(
        off_the_line(22, 80, true, true)[0] <= off_the_line(22, 80, false, true).first().copied().unwrap_or(9999),
        "seen by the frame alone it's no sooner"
    );
}

type Heard = Vec<(u64, Shot)>;
/// One that a bang blows out after a while.
fn timed() -> Torch {
    Torch { on: true, burn: 1200, ..Torch::default() }
}
/// A lift-off with a torch from 90 % of redline at `per` percent a second: when it burned, and all that was heard.
fn torched(change: impl Fn(&mut Config), per: f32, frame: u64) -> (Vec<(u64, u64)>, Heard) {
    let mut r = Rig::new(FULL_SEND);
    r.c = Config { preset: CUSTOM, from: 90, until: 40, gap: 100, bangs: 20, torch: Torch { rpm: 40, bang: ALWAYS, ..timed() }, ..r.c };
    change(&mut r.c);
    r.frame = frame;
    r.run(1500, 1.0, 6000.0);
    r.heard.clear();
    let (began, mut burned) = (r.x.time, vec![]);
    let mut since = None;
    while r.x.time < began + 9000 {
        let rpm = (6300.0 - 70.0 * per * 0.001 * (r.x.time - began) as f32).max(1000.0);
        r.run(frame, 0.0, rpm);
        match (since, r.e.fire(&r.c)) {
            (None, Some(_)) => since = Some(r.x.time - began),
            (Some(at), None) => {
                burned.push((at, r.x.time - began));
                since = None;
            }
            _ => {}
        }
    }
    assert!(since.is_none(), "it doesn't burn on for ever");
    (burned, r.heard.into_iter().map(|(at, s)| (at - began, s)).collect())
}
/// The player: "after set time of how long the flame exists the flame ends with a bang, and ignites only when I press throttle again".
#[test]
fn a_torch_ends_with_a_bang_after_its_time() {
    for frame in [4, 16, 33] {
        for burn in [600, 1200, 3000] {
            let (burned, heard) = torched(|c| (c.torch.burn, c.torch.pops) = (burn, 1), 6.0, frame);
            assert!(burned.len() == 1 && (600..1000).contains(&burned[0].0), "once: {burned:?}");
            let (from, to) = burned[0];
            assert!((to - from).abs_diff(burn as u64) <= 2 * frame, "exactly as long as set: {burned:?}");
            assert!(heard.iter().any(|h| h.0 < from) && heard.iter().all(|h| h.0 <= from || h.0 + frame >= to), "pops only before it");
            let last = heard.last().unwrap();
            assert!(last.0.abs_diff(to) <= frame && last.1.kind == Kind::Bang && last.1.flame >= 1.3, "and silence after it: {last:?}");
        }
    }
    // The next press lights it again.
    let mut r = Rig::new(FULL_SEND);
    r.c = Config { preset: CUSTOM, limiter: false, lift: false, torch: timed(), ..r.c };
    for i in 1..=3 {
        r.run(500, 1.0, 5000.0);
        r.run(1500, 0.0, 5000.0);
        assert!(r.e.fire(&r.c).is_some(), "{i}");
        r.run(3000, 0.0, 5000.0);
        assert!(r.e.fire(&r.c).is_none() && r.count(Kind::Bang) == i, "{i}: {:?}", r.heard);
        r.run(500, 0.6, 5000.0);
        r.run(1500, 0.0, 5000.0);
        assert!(r.e.fire(&r.c).is_none(), "not enough to light it");
    }
}
/// A gear change that blows it out doesn't start its time anew.
#[test]
fn gear_changes_dont_make_the_torch_last_longer() {
    let mut r = Rig::new(FULL_SEND);
    r.c = Config { preset: CUSTOM, limiter: false, lift: false, torch: Torch { rest: 300, burn: 2000, ..timed() }, ..r.c };
    r.x.gear = 7;
    r.run(1500, 1.0, 6000.0);
    let (mut lit, mut times, mut on) = (0, 0, false);
    for i in 0..500 {
        if i % 60 == 59 && r.x.gear > 1 {
            r.x.gear -= 1;
        }
        r.run(16, 0.0, 6000.0);
        let now = r.e.fire(&r.c).is_some();
        (lit, times) = (lit + 16 * u64::from(now), times + u32::from(now && !on));
        on = now;
    }
    assert!(times >= 2 && (1700..=2050).contains(&lit) && !on, "{times} times, {lit} ms");
}
#[test]
fn the_revs_blow_the_torch_out_too() {
    // From 90 to 60 % in 3 s, long before its time is over, and not again below.
    let (burned, heard) = torched(|c| (c.torch.burn, c.torch.rpm) = (5000, 60), 10.0, 16);
    assert!(burned.len() == 1 && burned[0].1.abs_diff(3000) < 60, "{burned:?}");
    assert!(heard.len() == 1 && heard[0].0.abs_diff(burned[0].1) <= 16 && heard[0].1.kind == Kind::Bang, "{heard:?}");
    // Or without the bang.
    let (quiet, heard) = torched(|c| (c.torch.burn, c.torch.rpm, c.torch.bang) = (5000, 60, 1), 10.0, 16);
    assert!(quiet.len() == 1 && quiet[0].1.abs_diff(3000) < 60 && heard.is_empty(), "{quiet:?} {heard:?}");
}
#[test]
fn pops_can_be_mixed_into_the_torch() {
    let count = |pops, gap, bangs| {
        let (burned, heard) = torched(|c| c.torch = Torch { burn: 3000, rest: 3000, pops, gap, bangs, ..c.torch }, 6.0, 16);
        let within = |h: &&(u64, Shot)| burned.iter().any(|b| h.0 > b.0 && h.0 + 16 < b.1);
        assert!(heard.iter().filter(within).all(|h| h.1.kind != Kind::Bang), "only its own bang ends it");
        let ends = heard.iter().filter(|h| burned.iter().any(|b| h.0.abs_diff(b.1) <= 16)).count();
        let bangs = heard.iter().filter(|h| h.1.kind == Kind::Bang).count() - burned.len();
        let inside = heard.iter().filter(within).count();
        (inside, heard.len() - inside - ends, bangs)
    };
    // The player: "while the torch is active i dont want to have the lift off pops playing", its own are separate.
    assert_eq!(count(0, 100, 100), (0, 0, 0), "nothing but its bangs");
    let (pauses, flame, both) = (count(1, 100, 0), count(2, 100, 0), count(3, 100, 0));
    assert!(pauses.0 == 0 && pauses.1 > 15 && flame.0 > 25 && flame.1 == 0, "{pauses:?} {flame:?}");
    assert!(both.0 > 25 && both.1 > 15 && pauses.2 + flame.2 + both.2 == 0, "{both:?}");
    let (slow, loud) = (count(1, 400, 0), count(1, 100, 100));
    assert!(slow.1 * 2 < pauses.1 && loud.2 > 8, "{slow:?} {loud:?}");
}
#[test]
fn the_accelerator_ends_the_torch() {
    for (burned, bangs) in [(700, 1), (150, 0)] {
        let mut r = Rig::new(FULL_SEND);
        r.c = Config { preset: CUSTOM, limiter: false, torch: Torch { rest: 0, ..timed() }, ..r.c };
        r.run(1500, 1.0, 6000.0);
        r.run(burned, 0.0, 5500.0);
        assert!(r.e.fire(&r.c).is_some());
        r.heard.clear();
        r.run(500, 0.8, 5500.0);
        assert!(r.e.fire(&r.c).is_none() && r.count(Kind::Bang) == bangs && r.heard.len() == bangs, "{:?}", r.heard);
    }
}
#[test]
fn the_torch_gets_smaller_as_the_revs_fall() {
    for parked in [false, true] {
        let mut r = Rig::new(FULL_SEND);
        r.c = Config { preset: CUSTOM, torch: Torch { on: true, rest: 0, ..Torch::default() }, ..r.c };
        if parked {
            r.x.speed = 0.0;
            r.run(100, 0.0, 900.0);
            r.test(16, 0.0, 900.0, Some(Test::Lift));
        } else {
            r.run(1500, 1.0, 6300.0);
        }
        let (mut sizes, began) = (vec![], r.x.time);
        for _ in 0..6 {
            r.run(480, 0.0, if parked { 900.0 } else { 6300.0 - 1.5 * (r.x.time - began) as f32 });
            sizes.push(r.e.fire(&r.c).unwrap().size());
        }
        assert!(sizes[0] > 0.9 && sizes.windows(2).all(|m| m[1] < 0.96 * m[0]), "parked: {parked}, {sizes:?}");
    }
}
#[test]
fn no_torch_unless_wanted() {
    let without = [torched(|c| c.torch.on = false, 6.0, 16), torched(|c| c.flames = NO_FLAMES, 6.0, 16)];
    assert!(!torched(|c| c.lift = false, 6.0, 16).0.is_empty(), "it needs no lift-off pops");
    assert!(without.iter().all(|w| w.0.is_empty()) && !without[0].1.is_empty());
    for preset in [DEFAULT, LIGHT, MID, HARD, BAZOOKA, TORCH] {
        assert_eq!(setup(preset).torches(), preset == TORCH);
    }
}
#[test]
fn the_test_shows_all_of_the_torch() {
    for burn in [600, 5000] {
        let mut r = Rig::new(FULL_SEND);
        r.c = Config { preset: CUSTOM, torch: Torch { burn, ..timed() }, ..r.c };
        r.x.speed = 0.0;
        r.run(100, 0.0, 900.0);
        r.test(16, 0.0, 900.0, Some(Test::Lift));
        let mut lit = 0;
        for _ in 0..500 {
            r.run(16, 0.0, 900.0);
            lit += 16 * i64::from(r.e.fire(&r.c).is_some());
        }
        assert!((lit - burn).abs() <= 48 && r.heard.len() == 1 && r.count(Kind::Bang) == 1, "{burn}: {lit} {:?}", r.heard);
    }
}
/// The player: "I want the flame to burn until I press throttle, when I press throttle there should be bang and the flame disappears",
/// "ignite only when I press the throttle at least to 90 %, the ignition should take around 0.5 to 1 s so I can't spam it".
#[test]
fn it_burns_until_the_accelerator() {
    for frame in [4, 16, 33] {
        let mut r = Rig::new(FULL_SEND);
        // Levels that would stop the usual pops.
        r.c = Config { preset: CUSTOM, arm: 100, from: 90, until: 60, limiter: false, torch: Torch { on: true, ..Torch::default() }, ..r.c };
        r.frame = frame;
        let ignite = |r: &mut Rig, gas| {
            r.run(200, gas, 6900.0);
            let from = r.x.time;
            while r.x.time < from + 2000 {
                r.run(frame, 0.0, 6900.0);
                if r.e.fire(&r.c).is_some() {
                    return Some(r.x.time - from);
                }
            }
            None
        };
        r.run(1500, 1.0, 6900.0);
        r.heard.clear();
        for i in 0..10 {
            let took = ignite(&mut r, 0.92);
            assert!(took.is_some_and(|t| (500..1000).contains(&t)), "{took:?}");
            assert!(r.e.fire(&r.c).is_some() && r.heard.len() == i, "{i}: {:?}", r.heard);
            r.run(400, 0.0, 6900.0);
            assert_eq!(ignite(&mut r, 0.85), None, "out, and not enough to light it");
            assert!(r.count(Kind::Bang) == i + 1 && r.heard.len() == i + 1, "{:?}", r.heard);
        }
        // Spammed, it never lights and never bangs.
        r.heard.clear();
        for _ in 0..20 {
            r.run(150, 1.0, 6000.0);
            r.run(400, 0.0, 6000.0);
            assert!(r.e.fire(&r.c).is_none());
        }
        assert!(r.heard.is_empty(), "{:?}", r.heard);
        assert!(ignite(&mut r, 1.0).is_some());
        for i in 0..80 {
            r.run(100, 0.0, 6900.0 - 65.0 * i as f32);
            assert!(r.e.fire(&r.c).is_some(), "after {i} tenths");
        }
        // Down to idle it's gone without a bang, and comes back with the revs, as after a gear change.
        r.run(1000, 0.0, 950.0);
        assert!(r.e.fire(&r.c).is_none());
        r.run(1500, 0.0, 1200.0);
        assert!(r.e.fire(&r.c).is_none(), "not back and forth there");
        r.run(300, 0.0, 3500.0);
        assert!(r.e.fire(&r.c).is_some() && r.heard.is_empty());
        // It stays out for as long as the pedal is down.
        r.run(3000, 0.6, 4000.0);
        assert!(r.e.fire(&r.c).is_none() && r.heard.len() == 1, "{:?}", r.heard);
    }
}
#[test]
fn the_test_ends_one_that_stays_with_a_bang() {
    let mut r = Rig::new(FULL_SEND);
    r.c = Config { preset: CUSTOM, torch: Torch { on: true, ..Torch::default() }, ..r.c };
    r.x.speed = 0.0;
    r.run(100, 0.0, 900.0);
    r.test(16, 0.0, 900.0, Some(Test::Lift));
    r.run(600, 0.0, 900.0);
    assert!(r.e.fire(&r.c).is_none(), "its ignition is shown too");
    r.run(900, 0.0, 900.0);
    assert!(r.e.fire(&r.c).is_some() && r.heard.is_empty());
    r.run(6000, 0.0, 900.0);
    assert!(r.e.fire(&r.c).is_none() && r.heard.len() == 1 && r.count(Kind::Bang) == 1, "{:?}", r.heard);
}
/// The player: "I want to be able to control how the torch behaves in there".
#[test]
fn the_menu_decides_what_the_torch_does() {
    let rig = |torch: Torch| {
        let mut r = Rig::new(FULL_SEND);
        r.c = Config { preset: CUSTOM, limiter: false, lift: false, torch: Torch { on: true, ..torch }, ..r.c };
        r.run(1500, 0.05, 5000.0);
        r.heard.clear();
        r
    };
    let usual = Torch::default();
    // Pressed so far at these revs and let go: how long until it burns.
    let lights = |torch, gas, rpm| {
        let mut r = rig(torch);
        r.run(400, gas, rpm);
        (0..250).find_map(|i| {
            r.run(16, 0.0, rpm);
            r.e.fire(&r.c).map(|_| 16 * (i + 1))
        })
    };
    for (arm, gas, lit) in [(90, 0.95, true), (90, 0.8, false), (50, 0.6, true), (50, 0.4, false), (10, 0.15, true), (100, 0.99, true), (100, 0.9, false)] {
        assert_eq!(lights(Torch { arm, ..usual }, gas, 5000.0).is_some(), lit, "{arm} {gas}");
    }
    for (from, rpm, lit) in [(0, 2000.0, true), (60, 4000.0, false), (60, 4500.0, true)] {
        assert_eq!(lights(Torch { from, ..usual }, 1.0, rpm).is_some(), lit, "{from} {rpm}");
    }
    for (rest, from, to) in [(0, 0, 40), (500, 400, 620), (2000, 1650, 2350)] {
        let took = lights(Torch { rest, ..usual }, 1.0, 5000.0).unwrap();
        assert!((from..=to).contains(&took), "{rest}: {took}");
    }
    // Burning, and pressed so far.
    let pressed = |torch, gas| {
        let mut r = rig(torch);
        r.run(400, 1.0, 5000.0);
        r.run(1500, 0.0, 5000.0);
        assert!(r.e.fire(&r.c).is_some() && r.heard.is_empty());
        r.run(300, gas, 5000.0);
        (r.e.fire(&r.c).is_some(), r.count(Kind::Bang))
    };
    for (off, gas, left) in
        [(20, 0.15, (true, 0)), (20, 0.3, (false, 1)), (60, 0.5, (true, 0)), (60, 0.7, (false, 1)), (100, 0.9, (true, 0)), (100, 1.0, (false, 1))]
    {
        assert_eq!(pressed(Torch { off, ..usual }, gas), left, "{off} {gas}");
    }
    assert_eq!(pressed(Torch { bang: NEVER, ..usual }, 1.0), (false, 0), "it just goes out");
    // Not lit yet, a touch keeps it out however far it takes to put one out.
    let mut r = rig(Torch { off: 100, ..usual });
    r.run(400, 1.0, 5000.0);
    r.run(300, 0.0, 5000.0);
    r.run(100, 0.3, 5000.0);
    r.run(3000, 0.0, 5000.0);
    assert!(r.e.fire(&r.c).is_none() && r.heard.is_empty());
    // Down to where it ends.
    for (bang, count) in [(NEVER, 0), (1, 0), (ALWAYS, 1)] {
        let mut r = rig(Torch { rpm: 50, bang, ..usual });
        r.run(400, 1.0, 5000.0);
        r.run(1500, 0.0, 4000.0);
        assert!(r.e.fire(&r.c).is_some());
        r.run(1500, 0.0, 3300.0);
        assert!(r.e.fire(&r.c).is_none() && r.heard.len() == count && r.count(Kind::Bang) == count, "{bang}: {:?}", r.heard);
    }
    // And how much smaller it is there.
    let size = |low, rpm| {
        let mut r = rig(Torch { low, ..usual });
        r.run(400, 1.0, 5000.0);
        r.run(1500, 0.0, rpm);
        r.e.fire(&r.c).unwrap().size()
    };
    assert!(size(100, 1700.0) > 0.9 * size(100, 6500.0) && size(20, 1700.0) < 0.4 * size(20, 6500.0));
}
