//! Launch control: how far the accelerator may be open to keep the revs where they were set. No title code.

use crate::fuel::STEADY;
use crate::pops::Input;

/// How far the title sees the accelerator open: `limit` at most, but never less than it is while the brake is down. At a
/// standstill the brake alone is the title's reverse, and a cut of 60 ms was enough for it.
pub fn pedal(limit: f32, brake: f32, gas: f32) -> f32 {
    if brake > 0.02 { gas } else { gas.min(limit) }
}

/// How far down the accelerator has to be for the rev limiter's pops and its hard cut: the player's wish.
const FLOORED: f32 = 0.9;

/// Whether the engine is held on its rev limiter, not just on it before the next gear.
#[derive(Default)]
pub struct Limiter {
    gear: i32,
    since: u64,
    /// When this stay there began and when the revs last touched it, 0: they haven't.
    first: u64,
    last: u64,
    on: bool,
    /// RPM for each metre a second with grip, for each gear: the least seen under power. 0: not seen yet.
    grip: [f32; 12],
    /// This stay's wait is over in this tick: how long it was, in milliseconds.
    pub waited: Option<u64>,
    /// No fuel in the last tick, and when `native` last said yes.
    dry: bool,
    beat: u64,
}

impl Limiter {
    /// The driven wheels turn a good deal faster than the car moves: the automatic, which goes by the road, stays in its gear.
    pub fn spins(&self, x: &Input) -> bool {
        let grip = self.grip.get(x.gear.max(0) as usize).copied().unwrap_or(0.0);
        // No car is up there in a gear it drives in at 25 km/h.
        x.speed < 7.0 || (grip > 0.0 && x.rpm > 1.15 * grip * x.speed)
    }
    fn learn(&mut self, x: &Input) {
        // Under power the wheels turn as fast as the road at least, so the least is what they do with grip.
        let steady = x.gas > 0.3 && !x.cut && !x.there && self.first == 0 && x.time > self.since + 400;
        if steady
            && x.speed > 5.0
            && x.revs() > 0.3
            && !x.hand
            && !x.braked()
            && !x.sliding
            && let Some(grip) = self.grip.get_mut(x.gear.max(0) as usize)
        {
            let now = x.rpm / x.speed;
            *grip = if *grip == 0.0 { now } else { grip.min(now) };
        }
    }
    /// `shifting`: the gearbox is busy. `clean`: nothing may spoil the next upshift.
    pub fn tick(&mut self, x: &Input, shifting: bool, clean: bool) -> bool {
        let now = x.time;
        self.waited = None;
        if x.gear != self.gear {
            (self.gear, self.since) = (x.gear, now);
        }
        // The hard cut takes the revs a long way down, so then only the pedal and the touches count.
        let gone = now > self.last + if self.on { 500 } else { 250 };
        // What was read right after a gear change can be from before it.
        let off = x.gas < FLOORED || shifting || now < self.since + 60;
        if off || gone {
            (self.first, self.on) = (0, false);
        }
        if !shifting {
            self.learn(x);
        }
        if off {
            return false;
        }
        if x.there || (x.cut && (self.on || x.revs() >= 0.9)) {
            self.first = if self.first == 0 { now } else { self.first };
            self.last = now;
        }
        // With grip an upshift is on its way and comes a few frames later (90 ms, recorded). With the wheels spinning it takes
        // 1.4 to 2.2 s or never comes, so that's being on the limiter like in the last gear, in a burnout or on the handbrake.
        let stays = !x.higher || x.braked() || x.hand || x.sliding || self.spins(x);
        let long = if stays {
            0
        } else if clean {
            400
        } else {
            120
        };
        if !self.on && self.first != 0 && now >= self.first + long {
            (self.on, self.waited) = (true, Some(now - self.first));
        }
        self.on
    }
    /// One of the title's own cuts to pop on began in this tick.
    pub fn native(&mut self, x: &Input) -> bool {
        let dry = std::mem::replace(&mut self.dry, x.cut);
        let hit = x.cut && !dry && (self.beat == 0 || x.time + 8 >= self.beat + STEADY);
        if hit {
            self.beat = x.time;
        }
        hit
    }
}

#[derive(Default)]
pub struct Hold {
    on: bool,
    revs: f32,
    /// Of redline a millisecond.
    rate: f32,
    /// What the engine needs to stay there.
    trim: f32,
}

impl Hold {
    /// With the brake down too it's the driver revving to the limiter. `target`: of redline, `None` without launch control. `hard`: the hard cut bounces the revs off it. 1: the accelerator
    /// as it is.
    pub fn tick(&mut self, target: Option<f32>, x: &Input, ms: f32, hard: bool) -> f32 {
        let revs = x.revs();
        let Some(target) = target.filter(|_| x.hand && !x.braked() && x.gas > 0.5 && x.speed < if self.on { 6.0 } else { 2.0 }) else {
            *self = Self { revs, ..Self::default() };
            return 1.0;
        };
        self.on = true;
        // A second tick in the same millisecond says nothing about how fast they move.
        if ms > 0.0 {
            self.rate += 0.5 * ((revs - self.revs) / ms.clamp(1.0, 100.0) - self.rate);
            self.revs = revs;
        }
        if hard {
            return 1.0;
        }
        // The title answers to the pedal a few frames later: act on where the revs will be by then.
        let off = target - (revs + 45.0 * self.rate);
        if off.abs() < 0.1 {
            self.trim = (self.trim + 0.004 * off * ms.min(100.0)).clamp(0.0, 0.8);
        }
        (off / 0.08 + self.trim).clamp(0.0, 1.0)
    }
    pub fn on(&self) -> bool {
        self.on
    }
}

/// What Kerosene does to a car itself.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Rival {
    /// Its drivetrain has the gearbox.
    pub drives: bool,
    pub launch: bool,
    pub fast: bool,
}

/// Kerosene's settings for `who` (`<model>__<plate>`), from its two files: the shared one and the one with a line for each
/// car that has its own.
pub fn kerosenes(shared: &str, cars: &str, who: &str) -> Rival {
    let Some((model, plate)) = who.split_once("__") else { return Rival::default() };
    let key = format!("car.{model}__{}=1|", plate.bytes().map(|b| format!("{b:02x}")).collect::<String>());
    let own = cars.lines().find_map(|l| l.strip_prefix(&key)).and_then(|l| l.split_once('|')).map_or("", |l| l.1);
    let is_on = |name: &str| {
        let mine = own.split(',').filter_map(|p| p.split_once(':')).find(|p| p.0 == name);
        let all = || shared.lines().filter_map(|l| l.split_once('=')).find(|p| p.0.trim() == name);
        mine.or_else(all).is_some_and(|p| p.1.trim() == "1")
    };
    let drives = is_on("enabled");
    Rival { drives, launch: drives && is_on("launch_control"), fast: drives && is_on("trans_mode") && is_on("auto_fast") }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An engine that answers `late` frames after the pedal. Returns the revs' range over the last second.
    fn run(target: f32, pull: f32, drag: f32, frame: f32, late: usize) -> (f32, f32) {
        let mut h = Hold::default();
        let mut x = Input { gas: 1.0, hand: true, redline: 7000.0, idle: 900.0, rpm: 900.0, ..Input::default() };
        let mut pedal = vec![0.0; late];
        let (mut low, mut high) = (f32::MAX, 0f32);
        for i in 0..(4000.0 / frame) as usize {
            pedal.push(h.tick(Some(target), &x, frame, false));
            let gas = pedal[i];
            x.rpm = (x.rpm + (gas * pull - drag * x.rpm / 7000.0) * frame * 0.001).clamp(900.0, 7000.0);
            if i as f32 * frame > 3000.0 {
                (low, high) = (low.min(x.revs()), high.max(x.revs()));
            }
        }
        (low, high)
    }

    #[test]
    fn it_keeps_the_revs_where_they_were_set() {
        for target in [0.4, 0.6, 0.85] {
            for (pull, drag) in [(4000.0, 2000.0), (9000.0, 4000.0), (14000.0, 6000.0)] {
                for (frame, late) in [(8.0, 3), (16.7, 2), (25.0, 2)] {
                    let (low, high) = run(target, pull, drag, frame, late);
                    assert!(low > target - 0.06 && high < target + 0.06, "{target} {pull} {frame}: {low} to {high}");
                }
            }
        }
    }
    #[test]
    fn held_on_the_limiter() {
        // The title cuts for 24 ms of every 120 at redline. How long after the start the engine counts as held there.
        let after = |clean, change: &dyn Fn(u64, &mut Input)| {
            let mut l = Limiter::default();
            (0..3000).step_by(8).find(|&t| {
                let mut x = Input { time: 5000 + t, gas: 1.0, gear: 3, speed: 20.0, redline: 7000.0, rpm: 6950.0, higher: true, ..Input::default() };
                x.cut = t % 120 < 24;
                change(t, &mut x);
                l.tick(&x, false, clean)
            })
        };
        let soon = |t: Option<u64>| t.is_some_and(|t| (60..=130).contains(&t));
        assert!(soon(after(true, &|_, x| x.higher = false)), "the last gear");
        assert!(soon(after(true, &|_, x| (x.brake, x.speed) = (1.0, 1.0))), "a burnout");
        assert!(soon(after(true, &|_, x| (x.hand, x.speed) = (true, 0.0))), "on the handbrake");
        assert!(soon(after(true, &|_, x| x.speed = 5.0)), "off the line with the wheels spinning");
        assert!(soon(after(true, &|_, x| x.sliding = true)) && soon(after(true, &|_, x| x.hand = true)), "a drift");
        assert!(after(true, &|_, _| {}).is_some_and(|t| (460..=580).contains(&t)), "with grip");
        assert!(after(false, &|_, _| {}).is_some_and(|t| (180..=260).contains(&t)), "with no shift to spoil");
        assert_eq!(after(true, &|t, x| x.gear = 1 + (t / 300) as i32), None, "it shifts in time");
        // Only with the pedal down at least 90 %, wherever the car is.
        for change in
            [|x: &mut Input| x.speed = 5.0, |x: &mut Input| x.sliding = true, |x: &mut Input| (x.hand, x.speed) = (true, 0.0), |x: &mut Input| x.higher = false]
        {
            let at = |gas: f32| after(true, &|_, x| (change(x), x.gas = gas).0);
            assert!([0.1, 0.35, 0.5, 0.75, 0.89].iter().all(|&g| at(g).is_none()) && [0.9, 0.95, 1.0].iter().all(|&g| soon(at(g))));
        }
        assert_eq!(after(false, &|_, x| x.rpm = 6000.0), None, "cut for another reason");
        // Cuts too short to be seen, once every 180 ms or so: it's enough that the revs were there.
        assert_eq!(after(true, &|_, x| x.cut = false), None);
        assert!(soon(after(true, &|t, x| (x.cut, x.there, x.speed) = (false, t % 176 == 72, 5.0))));
        // Once held it stays that however deep the hard cut goes, until the pedal, a shift or no more cuts.
        let mut l = Limiter::default();
        let x = Input { gas: 1.0, gear: 1, redline: 7000.0, rpm: 6950.0, cut: true, ..Input::default() };
        l.tick(&Input { time: 4000, ..x }, false, true);
        assert!(l.tick(&Input { time: 4300, ..x }, false, true));
        assert!(l.tick(&Input { time: 4500, rpm: 4000.0, ..x }, false, true) && l.tick(&Input { time: 4900, cut: false, ..x }, false, true));
        assert!(!l.tick(&Input { time: 5010, cut: false, ..x }, false, true));
        assert!(l.tick(&Input { time: 5020, ..x }, false, true) && !l.tick(&Input { time: 5030, ..x }, true, true));
        assert!(l.tick(&Input { time: 5040, ..x }, false, true) && !l.tick(&Input { time: 5050, gas: 0.85, ..x }, false, true), "at once off it");
    }
    #[test]
    fn spinning_wheels() {
        let mut l = Limiter::default();
        let mut time = 1000;
        // In third with grip it does 250 RPM for each metre a second.
        let mut drive = |l: &mut Limiter, speed: f32, rpm: f32, there: bool, ms: u64| {
            let mut on = 0;
            for _ in 0..ms / 16 {
                time += 16;
                on += u64::from(l.tick(&Input { time, gas: 1.0, gear: 3, speed, rpm, redline: 7000.0, higher: true, there, ..Input::default() }, false, true))
                    * 16;
            }
            on
        };
        let fast = Input { gear: 3, speed: 20.0, rpm: 6950.0, redline: 7000.0, ..Input::default() };
        assert!(!l.spins(&fast) && l.spins(&Input { speed: 3.0, ..fast }), "not known yet, but no car is that slow up there");
        drive(&mut l, 20.0, 6500.0, false, 1000);
        assert!(!l.spins(&fast), "spinning all along, so far that looks like grip");
        drive(&mut l, 16.0, 4000.0, false, 1000);
        assert!(l.spins(&fast) && !l.spins(&Input { speed: 27.0, ..fast }) && !l.spins(&Input { gear: 4, ..fast }));
        assert_eq!(drive(&mut l, 27.5, 6950.0, true, 64), 0, "about to shift up");
        drive(&mut l, 24.0, 6000.0, false, 400);
        assert!(drive(&mut l, 20.0, 6950.0, true, 64) >= 48, "at once");
        drive(&mut l, 20.0, 5000.0, false, 1000);
        let mut l2 = Limiter::default();
        let slide = |sliding, hand, time| Input { time, gas: 1.0, gear: 3, speed: 20.0, rpm: 2500.0, redline: 7000.0, sliding, hand, ..Input::default() };
        (0..100).for_each(|i| _ = l2.tick(&slide(i < 50, i >= 50, 1000 + 16 * i), false, true));
        assert_eq!(l2.grip, [0.0; 12], "nothing to learn from sideways or with the clutch open");
    }
    #[test]
    fn the_brake_is_never_alone() {
        for limit in [0.0, 0.3, 1.0] {
            for gas in [0.0, 0.4, 1.0] {
                assert_eq!((pedal(limit, 1.0, gas), pedal(limit, 0.03, gas), pedal(limit, 0.0, gas)), (gas, gas, gas.min(limit)));
            }
        }
    }
    #[test]
    fn only_on_the_handbrake_with_the_pedal_down_at_a_standstill() {
        let held = Input { gas: 1.0, hand: true, redline: 7000.0, idle: 900.0, rpm: 6500.0, ..Input::default() };
        let one = |target, x: Input| Hold::default().tick(target, &x, 16.0, false);
        assert_eq!(one(Some(0.6), held), 0.0);
        for x in [Input { hand: false, ..held }, Input { brake: 1.0, ..held }, Input { gas: 0.4, ..held }, Input { speed: 3.0, ..held }] {
            assert_eq!(one(Some(0.6), x), 1.0);
        }
        assert_eq!(one(None, held), 1.0);
        let mut h = Hold::default();
        h.tick(Some(0.6), &held, 16.0, false);
        assert!(h.on() && h.tick(Some(0.6), &Input { speed: 4.0, ..held }, 16.0, false) == 0.0, "spinning on the spot it creeps");
        assert_eq!(h.tick(Some(0.6), &Input { hand: false, ..held }, 16.0, false), 1.0, "let go: all of it at once");
        assert!(!h.on());
        assert!(h.tick(Some(0.6), &held, 16.0, true) == 1.0 && h.on(), "the hard cut does it, not the pedal");
    }
    #[test]
    fn kerosenes_own_goes_first() {
        let shared = "# x\nenabled=1\nlaunch_control=0\n";
        let cars = "car.d3a19cece719c563__424f4220205255=1|Elegy (1990)|enabled:1,trans_mode:1,auto_fast:1,launch_control:1\n\
                    car.aa__41=0|Off|enabled:1,launch_control:1\ncar.bb__41=1|X|enabled:0,launch_control:1\n";
        let of = |who| kerosenes(shared, cars, who);
        assert_eq!(of("d3a19cece719c563__BOB  RU"), Rival { drives: true, launch: true, fast: true });
        assert_eq!((of("d3a19cece719c563__OTHER"), of("aa__A")), (Rival { drives: true, ..Rival::default() }, of("x__")));
        assert_eq!((of("bb__A"), of(""), kerosenes("", "", "cc__B")), Default::default());
        assert!(kerosenes("enabled=1\nlaunch_control=1\n", "", "cc__B").launch);
    }
}
