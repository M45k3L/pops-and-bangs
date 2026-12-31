//! When an exhaust pops, how hard and in what rhythm. Pure rules, no title code.

use crate::fuel::Beats;

pub const OFF: i64 = 0;
pub const FULL_SEND: i64 = 1;
pub const CUSTOM: i64 = 2;
/// After Custom, so that the numbers in files from before stay right.
pub const BOMBA: i64 = 3;
pub const MID: i64 = 4;
pub const SOFT: i64 = 5;
pub const NO_FLAMES: i64 = 0;
pub const BANG_FLAMES: i64 = 1;
pub const ALL_FLAMES: i64 = 2;
/// What a gear change sounds like; 0 (`OFF`) nothing. Two ready-made ones, and the player's own.
pub const DSG: i64 = 1;
pub const ONE_BANG: i64 = 2;
pub const OWN: i64 = 3;
/// And what that is made of.
pub const POPS: i64 = 0;
pub const BANGS: i64 = 1;
pub const BANG_POPS: i64 = 2;
pub const BRAP: i64 = 3;
/// The brap was "just right" with this, and stays so whatever is set for pops and bangs.
const BRAP_LOUD: i64 = 6;
/// The punch at which pops and bangs sound as they were made: softer below, harder above.
pub const AS_MADE: i64 = 50;

/// Milliseconds between two shots, except in a gear change's burst.
pub const SHORTEST: u64 = 45;
/// Up to this `loud` every pop gets what it asks for.
const LOUD: i64 = 12;
/// The most a shot adds to the title's own level, in dB. The title takes up to 24.
pub const LOUDEST: f32 = 30.0;
/// A lift has no end in time: it goes on until the revs are down.
const OPEN_END: u64 = u64::MAX;

/// What gear changes in one direction sound like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shift {
    /// `OFF`, `DSG`, `ONE_BANG` or `OWN`.
    pub sound: i64,
    /// Only from here, percent of redline.
    pub rpm: i64,
    /// `OWN`'s: `POPS`, `BANGS`, `BANG_POPS` or `BRAP`, how many, and
    pub mix: i64,
    pub count: i64,
    /// Milliseconds from one to the next.
    pub gap: i64,
}
const fn shift(sound: i64, rpm: i64, mix: i64, count: i64, gap: i64) -> Shift {
    Shift { sound, rpm, mix, count, gap }
}
impl Shift {
    /// With what it really plays.
    pub fn played(self) -> Self {
        match self.sound {
            DSG => Self { mix: BRAP, count: 8, gap: 15, ..self },
            ONE_BANG => Self { mix: BANGS, count: 1, gap: 60, ..self },
            _ => self,
        }
    }
    /// What it's made of can be changed for `OWN` only, and is kept while another one is on.
    fn edited(self, now: Self) -> Self {
        if now.sound == OWN { now } else { Self { mix: self.mix, count: self.count, gap: self.gap, ..now } }
    }
    /// Up to 0.14.3 `sound` was one of five: nothing, pops, bangs, a bang and pops, a brap.
    pub fn was(self, sound: i64) -> Self {
        match (sound, self.count, self.gap) {
            (..=OFF, ..) => Self { sound: OFF, ..self },
            (4, 8, 15) => Self { sound: DSG, mix: BRAP, ..self },
            (2, 1, _) => Self { sound: ONE_BANG, mix: BANGS, ..self },
            _ => Self { sound: OWN, mix: (sound - 1).min(BRAP), ..self },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub preset: i64,
    pub lift: bool,
    /// How far down the accelerator has to go before letting go of it pops, in percent.
    pub arm: i64,
    pub limiter: bool,
    /// Launch control: held on the handbrake the engine stays at `hold_rpm`, percent of redline, and pops.
    pub hold: bool,
    pub hold_rpm: i64,
    /// The revs bounce, a cut and a pop every `hard_ms` on the rev limiter (1), every `launch_ms` in launch control (2), or both (3).
    pub hard: i64,
    pub hard_ms: i64,
    pub launch_ms: i64,
    /// Launch control spools up the car's turbo or supercharger.
    pub turbo: bool,
    /// The automatic changes gears at once.
    pub fast: bool,
    /// Off: gear changes are silent, whatever `up` and `down` say.
    pub shifts: bool,
    pub up: Shift,
    pub down: Shift,
    /// Only after driving hard; off: always.
    pub warm: bool,
    /// Crackles use the exhaust's sharp layer alone.
    pub sharp: bool,
    /// A lift pops while the revs are between this and `until`, both in percent of redline. `from` is the higher.
    pub from: i64,
    pub until: i64,
    pub gap: i64,
    /// How far from `gap` each wait may be, in percent of it: 0 even, 100 from none to twice as long.
    pub random: i64,
    pub bangs: i64,
    /// Of pops and crackles; bangs have `bang_loud`, and a brap is always as loud.
    pub loud: i64,
    pub bang_loud: i64,
    /// How hard they hit, in percent: `AS_MADE`, softer or harder.
    pub pop_punch: i64,
    pub bang_punch: i64,
    /// A deep thump under every bang, in percent.
    pub bang_bass: i64,
    pub flames: i64,
    pub flame_size: i64,
}

/// Nothing set yet: off. A setting missing in an older file has its value from here.
impl Default for Config {
    fn default() -> Self {
        Self {
            preset: OFF,
            lift: true,
            arm: 25,
            limiter: true,
            hold: false,
            hold_rpm: 60,
            hard: 0,
            hard_ms: 100,
            launch_ms: 100,
            turbo: true,
            fast: false,
            shifts: true,
            up: shift(OWN, 50, BANG_POPS, 3, 60),
            down: shift(OWN, 50, POPS, 4, 80),
            warm: true,
            sharp: true,
            from: 100,
            until: 35,
            gap: 80,
            random: 25,
            bangs: 20,
            loud: 0,
            bang_loud: 0,
            pop_punch: AS_MADE,
            bang_punch: AS_MADE,
            bang_bass: 0,
            flames: ALL_FLAMES,
            flame_size: 100,
        }
    }
}

impl Config {
    pub fn on(&self) -> bool {
        self.preset != OFF
    }
    pub fn loudness(&self, kind: Kind) -> i64 {
        match kind {
            Kind::Bang => self.bang_loud,
            Kind::Brap => BRAP_LOUD,
            Kind::Pop | Kind::Crackle => self.loud,
        }
    }
    /// What a gear change plays.
    pub fn gear(&self, up: bool) -> Shift {
        let shift = if up { self.up } else { self.down }.played();
        Shift { sound: if self.shifts { shift.sound } else { OFF }, ..shift }
    }
    pub fn stock(&self) -> bool {
        !matches!(self.preset, OFF | CUSTOM)
    }
    /// Whether only the preset's name may differ.
    pub fn same(&self, other: &Self) -> bool {
        Self { preset: other.preset, ..*self } == *other
    }
    /// What a preset stands for. Off and Custom keep the values as they are; the others are setups of the player's own, all of it.
    pub fn choose(self, preset: i64) -> Self {
        let preset = preset.clamp(OFF, SOFT);
        let full = Self {
            preset,
            lift: true,
            arm: 100,
            from: 90,
            until: 60,
            gap: 300,
            random: 100,
            bangs: 25,
            shifts: true,
            up: shift(DSG, 90, BRAP, 8, 15),
            down: shift(ONE_BANG, 80, BANGS, 1, 60),
            limiter: true,
            hold: true,
            hold_rpm: 60,
            hard: 3,
            hard_ms: 190,
            launch_ms: 190,
            turbo: true,
            fast: true,
            warm: false,
            sharp: false,
            loud: 0,
            bang_loud: 0,
            pop_punch: AS_MADE,
            bang_punch: AS_MADE,
            bang_bass: 0,
            flames: ALL_FLAMES,
            flame_size: 150,
        };
        match preset {
            FULL_SEND => full,
            // Longer lift-offs with louder pops, and a faster hard cut on the limiter than on the launch.
            BOMBA => Self {
                until: 40,
                bangs: 35,
                down: shift(OWN, 65, POPS, 1, 60),
                hard_ms: 80,
                launch_ms: 210,
                turbo: false,
                loud: 12,
                bang_bass: 20,
                flame_size: 120,
                ..full
            },
            // A few pops, now and then a bang, one pop for a gear change.
            MID => Self {
                gap: 505,
                random: 90,
                bangs: 10,
                up: shift(OWN, 80, POPS, 1, 15),
                down: shift(OWN, 80, POPS, 1, 15),
                hard: 2,
                hard_ms: 80,
                launch_ms: 220,
                turbo: false,
                fast: false,
                loud: 3,
                ..full
            },
            // The same without bangs, and nothing holds the revs for a launch.
            SOFT => Self { preset, bangs: 0, hold: false, hard: 1, hard_ms: 160, ..self.choose(MID) },
            _ => Self { preset, ..self },
        }
    }
    /// The page went from `self` to `now`: another preset brings its values, another value makes it Custom.
    pub fn edited(self, now: Self) -> Self {
        let mut now = Self { up: self.up.edited(now.up), down: self.down.edited(now.down), ..now };
        // A lift-off pops between these two, so one pushes the other along.
        if now.from <= now.until {
            if now.until != self.until {
                now.from = now.until + 5;
            } else {
                now.until = now.from - 5;
            }
        }
        if now.preset != self.preset {
            now.choose(now.preset)
        } else if now.stock() && now != now.choose(now.preset) {
            Self { preset: CUSTOM, ..now }
        } else {
            now
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Crackle,
    Pop,
    Bang,
    /// One beat of a brap: a pop, and only the first ones hit hard.
    Brap,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub kind: Kind,
    /// On top of the title's own level, all copies together.
    pub db: f32,
    /// 1200 an octave, below zero is deeper.
    pub cents: i32,
    /// 0 none, 1 the title's own size. A crackle's is another one, see `small`.
    pub flame: f32,
    /// Milliseconds from now until it sounds.
    pub wait: u32,
    /// No more copies than this: where pops go on and on the title's places for sounds would run out, and some be lost.
    pub most: u32,
}

impl Shot {
    /// Whether its flame is the title's short flash of a quick gear change, not that of a backfire.
    pub fn small(&self) -> bool {
        self.kind == Kind::Crackle
    }
    /// Which of two flames is seen when both come at once.
    pub fn outshines(&self, other: &Self) -> bool {
        (!self.small(), self.flame) > (!other.small(), other.flame)
    }
}

/// How many copies of a sound to start at once for `db` more than its own level, and the level of each. A single one
/// doesn't get audibly louder than `room` over its own level, however much more is asked for; several together do.
pub fn copies(db: f32, room: f32, most: u32) -> (u32, f32) {
    let n = (10f32.powf(0.1 * (db - room)) - 0.01).ceil().clamp(1.0, most.max(1) as f32);
    // In f64: the f32 log10 needs glibc 2.43, newer than most systems have.
    (n as u32, db - 10.0 * f64::from(n).log10() as f32)
}
impl Kind {
    /// The title has room for some 800 sounds in each of five places, its own included, and a pop is about nine of them:
    /// with many more copies than these a lift runs out and falls silent. More than the usual ones, for a loudness above
    /// `LOUD`, only while there's a lot of room.
    pub fn most(self, loud: i64) -> u32 {
        let more = ((loud - LOUD).max(0) / 3) as u32;
        self.usual()
            + match self {
                Kind::Brap => more / 4,
                Kind::Crackle => more / 2,
                Kind::Pop => more * 3 / 4,
                Kind::Bang => more,
            }
    }
    pub fn usual(self) -> u32 {
        match self {
            Kind::Crackle | Kind::Brap => 2,
            Kind::Pop => 3,
            Kind::Bang => 4,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// Milliseconds.
    pub time: u64,
    /// Metres a second.
    pub speed: f32,
    pub gas: f32,
    pub brake: f32,
    pub rpm: f32,
    pub idle: f32,
    pub redline: f32,
    pub hand: bool,
    /// -1 reverse, 0 none, 1 first.
    pub gear: i32,
    /// The engine gets no fuel and isn't changing gears: with the pedal down that's the rev limiter.
    pub cut: bool,
    /// There is a gear above this one.
    pub higher: bool,
    /// It slides sideways.
    pub sliding: bool,
    /// Held on its rev limiter, or by launch control.
    pub limit: bool,
    pub launch: bool,
    /// Pops come with the engine's `beats` here, in milliseconds from now, every `span` milliseconds or so.
    pub bounce: bool,
    pub beats: Beats,
    pub span: u32,
}

impl Input {
    /// Accelerator and brake together, as in a burnout.
    pub fn braked(&self) -> bool {
        self.brake > 0.05
    }
    pub fn parked(&self) -> bool {
        self.speed < 0.35 && self.gas < 0.05
    }
    pub fn revs(&self) -> f32 {
        if self.redline > 0.0 { (self.rpm / self.redline).clamp(0.0, 1.2) } else { 0.0 }
    }
    /// Held on the handbrake with the throttle open.
    pub fn held(&self) -> bool {
        self.hand && self.gas > 0.5 && self.speed < 2.0 && self.revs() > 0.3
    }
    fn limited(&self) -> bool {
        self.revs() >= 0.975 && self.gas > 0.4
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Test {
    Bang,
    Lift,
    Up,
    Down,
}

/// What a gear change still has to fire.
#[derive(Clone, Copy)]
struct Burst {
    shift: Shift,
    done: i64,
    /// When the next one sounds, in milliseconds.
    next: f64,
    test: bool,
}

pub struct Engine {
    last: u64,
    shot_at: u64,
    bang_at: u64,
    shift_at: u64,
    geared_at: u64,
    geared_up: bool,
    /// The next shot while launch control holds the revs still.
    beat: u64,
    /// The accelerator was down: letting go of it is a lift.
    armed: bool,
    begin: u64,
    /// 0: no lift pops.
    end: u64,
    next: u64,
    heat: f32,
    revs: f32,
    /// The most in the last moments: revs drop while the gears change.
    high: f32,
    high_at: u64,
    /// The revs a lift fades from, and where its pops end.
    top: f32,
    stop: f32,
    /// The last forward gear, and when the car was last in it.
    gear: i32,
    gear_at: u64,
    /// A gear change (up?) that may still reach its RPM, until then.
    change: Option<(bool, u64)>,
    burst: Option<Burst>,
    preview: bool,
    noise: u32,
}

impl Default for Engine {
    fn default() -> Self {
        Self {
            last: 0,
            shot_at: 0,
            bang_at: 0,
            shift_at: 0,
            geared_at: 0,
            geared_up: false,
            beat: 0,
            armed: false,
            begin: 0,
            end: 0,
            next: 0,
            heat: 0.0,
            revs: 0.0,
            high: 0.0,
            high_at: 0,
            top: 0.0,
            stop: 0.0,
            gear: 0,
            gear_at: 0,
            change: None,
            burst: None,
            preview: false,
            noise: 0x51f1_5ead,
        }
    }
}

impl Engine {
    fn roll(&mut self) -> f32 {
        self.noise = self.noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.noise >> 8) as f32 / 16_777_216.0
    }
    fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.roll()
    }
    /// Ends what plays now and forgets the throttle; the heat stays.
    pub fn quiet(&mut self) {
        self.stop();
        self.disarm();
        (self.change, self.burst) = (None, None);
    }
    fn stop(&mut self) {
        (self.begin, self.end, self.next) = (0, 0, 0);
        self.preview = false;
    }
    fn disarm(&mut self) {
        self.armed = false;
    }
    fn playing(&self) -> bool {
        self.end != 0
    }
    pub fn previewing(&self) -> bool {
        self.preview
    }
    /// The title had no room for the last shot: a lift tries again right away.
    pub fn refused(&mut self) {
        if self.playing() {
            (self.next, self.shot_at) = (self.last, 0);
        }
    }
    /// 0 a cold or gently driven car (no pops), 1 driven hard.
    fn warmth(&self, c: &Config) -> f32 {
        if !c.warm {
            1.0
        } else if self.heat < 0.12 {
            0.0
        } else {
            (0.4 + 0.6 * (self.heat - 0.12) / 0.45).min(1.0)
        }
    }
    fn heat_up(&mut self, gas: f32, rel: f32, ms: f32) {
        self.heat += if gas > 0.5 && rel > 0.45 { ms / 6000.0 * gas * rel } else { -ms / 30000.0 };
        self.heat = self.heat.clamp(0.0, 1.0);
    }
    fn make(&mut self, c: &Config, kind: Kind, now: u64, progress: f32) -> Shot {
        let loud = c.loudness(kind) as f32;
        let every = c.flames == ALL_FLAMES;
        let (db, cents, flame) = match kind {
            Kind::Bang => {
                self.bang_at = now;
                let db = loud + 5.0 + self.between(0.0, 1.5) - 2.0 * progress;
                (db, self.between(-80.0, 80.0), if c.flames == NO_FLAMES { 0.0 } else { 1.25 })
            }
            Kind::Pop => {
                let db = loud + self.between(-2.0, 1.5) - 5.0 * progress;
                (db, -40.0 + self.between(-200.0, 150.0), if every { 0.8 } else { 0.0 })
            }
            Kind::Crackle => {
                let db = loud - 4.0 + self.between(-3.0, 2.0) - 5.0 * progress;
                (db, self.between(-100.0, 200.0), if every { 0.8 } else { 0.0 })
            }
            Kind::Brap => {
                // The pops' own sound and pitch. Swells for a moment, then dies away and falls.
                let db = loud + 1.0 + if progress < 0.25 { 12.0 * progress - 3.0 } else { -8.0 * (progress - 0.25) };
                let flame = if progress > 0.0 || c.flames == NO_FLAMES { 0.0 } else { 1.0 };
                (db, -40.0 - 150.0 * progress + self.between(-40.0, 40.0), flame)
            }
        };
        let flame = (flame * 0.01 * c.flame_size as f32 * self.between(0.85, 1.15)).min(3.0);
        self.shot_at = now;
        Shot { kind, db: db.clamp(-30.0, LOUDEST), cents: cents as i32, flame, wait: 0, most: u32::MAX }
    }
    /// How long until the next one: `scale` times the set spacing on average, `rough` times as uneven as set.
    fn wait(&mut self, c: &Config, scale: f32, rough: f32) -> u64 {
        let off = (0.01 * c.random as f32 * rough).min(1.0);
        (c.gap as f32 * scale * self.between(1.0 - off, 1.0 + off)).round().max(SHORTEST as f32) as u64
    }
    fn ready(&self, now: u64) -> bool {
        self.shot_at == 0 || now >= self.shot_at + SHORTEST
    }
    /// `scale`: likelier or less likely here than set. All or none stay that everywhere.
    fn roll_bang(&mut self, c: &Config, now: u64, scale: f32) -> bool {
        let chance = 0.01 * c.bangs as f32;
        let rest = 280.0 - (280.0 - SHORTEST as f32) * (2.0 * chance - 1.0).clamp(0.0, 1.0);
        let rested = chance >= 1.0 || self.bang_at == 0 || now >= self.bang_at + rest as u64;
        self.roll() < 1.0 - (1.0 - chance).powf(scale) && rested
    }
    /// Never so low that an idling engine pops on.
    fn floor(c: &Config, x: &Input) -> f32 {
        let idle = if x.redline > 0.0 { x.idle / x.redline } else { 0.0 };
        (0.01 * c.until as f32).max(1.25 * idle).min(0.95)
    }

    /// `blocked`: the title is paused, fading or the car isn't driven. `test`: on a parked car only.
    pub fn tick(&mut self, c: &Config, x: &Input, blocked: bool, test: Option<Test>) -> Vec<Shot> {
        let now = x.time;
        let ms = if self.last != 0 && now > self.last { (now - self.last) as f32 } else { 0.0 };
        // A stutter doesn't end anything, and neither does a second tick in the same millisecond: the title does that often.
        let interrupted = self.last == 0 || now < self.last || ms > 1000.0;
        self.last = now;
        self.revs = x.revs();
        if self.revs >= self.high || now > self.high_at + 250 {
            (self.high, self.high_at) = (self.revs, now);
        }
        self.geared(x);
        let running = x.rpm >= 0.7 * x.idle && x.redline > x.idle;
        if !c.on() || interrupted || blocked || !running {
            self.quiet();
            return vec![];
        }
        self.heat_up(x.gas, self.revs, ms);
        if let (Some(test), true) = (test, x.parked()) {
            self.quiet();
            match test {
                Test::Bang => return vec![self.make(c, Kind::Bang, now, 0.0)],
                Test::Lift => {
                    // As if the revs fell from the one level to the other.
                    (self.begin, self.next) = (now, now);
                    self.end = now + (4500.0 * (0.01 * c.from as f32 - Self::floor(c, x)).max(0.05)) as u64;
                    self.preview = true;
                }
                Test::Up | Test::Down => {
                    let shift = c.gear(test == Test::Up);
                    self.burst = Some(Burst { shift, done: 0, next: now as f64, test: true });
                }
            }
        }
        if self.preview {
            if !x.parked() {
                self.stop();
            }
            return self.sequence(c, now, 1.0);
        }
        let hot = self.warmth(c);
        self.shifted(c, x, hot);
        self.lift(c, x, hot);
        self.stop = Self::floor(c, x);
        if self.playing() && x.gas > 0.2 {
            self.stop();
        }
        if self.burst.is_some_and(|b| b.test && !x.parked()) {
            self.burst = None;
        }
        // A gear change's own pops go first.
        if self.burst.is_some() {
            return self.volley(c, now, ms);
        }
        // The rev limiter, wherever and however the car is, and launch control.
        if !self.playing() && (x.launch || (c.limiter && x.limit)) {
            if x.bounce {
                return x.beats.iter().flatten().map(|&wait| self.held(c, x, wait)).collect();
            }
            // The revs stay where they are: anti-lag, the rougher one.
            if now < self.beat || !self.ready(now) {
                return vec![];
            }
            self.beat = now + self.wait(c, 1.2, 1.7);
            return vec![Shot { most: u32::MAX, ..self.held(c, x, 0) }];
        }
        self.sequence(c, now, hot)
    }

    /// Notices a gear change, also one with neutral in between.
    fn geared(&mut self, x: &Input) {
        if x.gear < 0 {
            self.gear = 0;
        }
        if x.gear <= 0 {
            return;
        }
        let (from, seen) = (self.gear, self.gear_at);
        (self.gear, self.gear_at) = (x.gear, x.time);
        if from > 0 && from != x.gear && x.time <= seen + 700 {
            let up = x.gear > from;
            (self.geared_at, self.geared_up) = (x.time, up);
            // Down a gear the revs come up only once it's in.
            self.change = Some((up, x.time + if up { 0 } else { 250 }));
        }
    }

    fn shifted(&mut self, c: &Config, x: &Input, hot: f32) {
        let now = x.time;
        let Some((up, until)) = self.change else { return };
        let shift = c.gear(up);
        // Up a gear only under power.
        let quiet = shift.sound == OFF || hot <= 0.0 || (self.shift_at != 0 && now < self.shift_at + 150) || (up && x.gas < 0.3);
        if !quiet && self.high >= 0.01 * shift.rpm as f32 {
            self.shift_at = now;
            self.burst = Some(Burst { shift, done: 0, next: now as f64, test: false });
        } else if !quiet && now < until {
            return;
        }
        self.change = None;
    }

    /// The shots that sound before the next tick, each with its own wait: the spacing doesn't depend on the frame rate.
    fn volley(&mut self, c: &Config, now: u64, ms: f32) -> Vec<Shot> {
        let Some(mut b) = self.burst.take() else { return vec![] };
        let (at, gap) = (now as f64, b.shift.gap.max(1) as f64);
        let end = at + 1.25 * f64::from(ms.clamp(8.0, 60.0));
        if b.next < at - gap {
            b.next = at; // a stutter
        }
        let mut out = vec![];
        while b.done < b.shift.count && b.next < end {
            let progress = b.done as f32 / (b.shift.count - 1).max(1) as f32;
            let (kind, progress) = match b.shift.mix {
                BRAP => (Kind::Brap, progress),
                BANGS => (Kind::Bang, 0.5 * progress),
                BANG_POPS if b.done == 0 => (Kind::Bang, 0.0),
                _ => (Kind::Pop, 0.5 * progress),
            };
            let wait = (b.next - at).max(0.0).round() as u32;
            out.push(Shot { wait, ..self.make(c, kind, now, progress) });
            self.shot_at = now + u64::from(wait);
            b.next += gap;
            b.done += 1;
        }
        if b.done < b.shift.count {
            self.burst = Some(b);
        } else {
            self.next = self.next.max(self.shot_at + (c.gap as u64).min(120));
        }
        out
    }

    /// One of the pops that go on for as long as the engine is held.
    fn held(&mut self, c: &Config, x: &Input, wait: u32) -> Shot {
        let kind = if self.roll_bang(c, x.time, if x.launch { 1.2 } else { 0.8 }) {
            Kind::Bang
        } else if !x.launch || self.roll() < 0.6 {
            Kind::Pop
        } else {
            Kind::Crackle
        };
        Shot { wait, most: (x.span / 20).max(1), ..self.make(c, kind, x.time, 0.0) }
    }

    /// The accelerator, then off it, however long either took.
    fn lift(&mut self, c: &Config, x: &Input, hot: f32) {
        if !c.lift {
            self.disarm();
            return self.stop();
        }
        // Never so little that it counts as let go, and flat out also with a trigger that doesn't quite reach its end.
        self.armed |= x.gas >= (0.01 * c.arm as f32).clamp(0.1, 0.97);
        if !self.armed || x.gas > 0.08 {
            return;
        }
        self.disarm();
        if hot <= 0.0 {
            return;
        }
        self.stop = Self::floor(c, x);
        let from = 0.01 * c.from as f32;
        // Where it begins to fade: at the upper level, or below it where the pedal was let go.
        self.top = if self.revs > self.stop { self.revs.min(from) } else { from };
        (self.begin, self.end) = (x.time, OPEN_END);
        self.next = x.time + self.between(25.0, 80.0) as u64;
    }

    /// A lift's next shot: as many a second at its end as at its start.
    fn sequence(&mut self, c: &Config, now: u64, hot: f32) -> Vec<Shot> {
        if self.playing() && now >= self.end {
            self.stop();
        }
        if !self.playing() {
            return vec![];
        }
        // Only between the two levels, and again whenever a gear change brings the revs back there.
        if self.end == OPEN_END && (self.revs <= self.stop || self.revs > 0.01 * c.from as f32) {
            self.next = self.next.max(now);
            return vec![];
        }
        if now < self.next || !self.ready(now) {
            return vec![];
        }
        let p = if self.end == OPEN_END {
            (self.top - self.revs) / (self.top - self.stop).max(0.05)
        } else {
            (now - self.begin) as f32 / (self.end - self.begin) as f32
        };
        let kind = if self.roll_bang(c, now, hot) {
            Kind::Bang
        } else if self.roll() < 0.5 {
            Kind::Pop
        } else {
            Kind::Crackle
        };
        // From when this one was due, so that the frames in between don't add up.
        let due = if now < self.next + 50 { self.next } else { now };
        self.next = due + self.wait(c, 1.6 - 0.6 * hot, 1.0);
        vec![self.make(c, kind, now, 0.4 * p.clamp(0.0, 1.0))]
    }

    /// Whether a pop another mod asks for now is for something this one answers.
    pub fn covers(&self, c: &Config, x: &Input) -> bool {
        if !c.on() || x.parked() {
            false
        } else if x.launch {
            true
        } else if x.limit || x.limited() {
            c.limiter
        } else if x.held() {
            false
        } else if self.geared_at != 0 && x.time < self.geared_at + 1200 {
            c.gear(self.geared_up).sound != OFF
        } else {
            c.lift
        }
    }
}

#[cfg(test)]
#[path = "pops_tests.rs"]
mod tests;
