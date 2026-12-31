//! Each exact car's (model and plate) own settings, and the ones every other car uses. No title code.
//!
//! The file has a line each: `default|…`, `page|<who>|…` (what the settings page showed last), `car|<model>__<plate>|…` and
//! `mine|<who>|…` (the Custom setup of a car that is on another preset now) `fit|<who>|…` (where the car's
//! flames are) and `saved|<number>|<name>|…` (a preset of the player's own), with `<key>=<value>` separated by commas.

use crate::fit::Fit;
use crate::pops::{ALL_FLAMES, BANG_FLAMES, BAZOOKA, CUSTOM, Config, DEFAULT, HARD, LIGHT, MID, NO_FLAMES, OFF, SAVED, SLOTS, Shift, TORCH};
use crate::torch::{ALWAYS, Torch};
use pengvin_mod::vehicles::VEHICLES;
use std::collections::BTreeMap;

#[derive(Debug, PartialEq)]
pub struct Book {
    pub default: Config,
    cars: BTreeMap<String, Config>,
    /// Each car's Custom setup (empty: the default's), also while another preset is on.
    mine: BTreeMap<String, Config>,
    /// Where the flames of a car are, if that was changed. Each of the setups above has none.
    fits: BTreeMap<String, Fit>,
    /// The player's own presets by their number, `SAVED` and up: name and setup.
    saved: BTreeMap<i64, (String, Config)>,
    /// Whose settings the page showed last (empty: the default's), and what it said.
    pub page: Option<(String, Config)>,
}

/// "Preset 'Default' set as just default, when player hops into a car that he has never been in before."
impl Default for Book {
    fn default() -> Self {
        Self { default: fresh(), cars: BTreeMap::new(), mine: BTreeMap::new(), fits: BTreeMap::new(), saved: BTreeMap::new(), page: None }
    }
}
/// What a car has that nothing was set for.
pub fn fresh() -> Config {
    Config::default().choose(DEFAULT)
}

/// Every setting, in the menu's order: its key, its smallest, largest and step (0 to 1: a switch).
pub const FIELDS: [(&str, i64, i64, i64); COUNT] = [
    ("style", 0, SAVED + SLOTS - 1, 1),
    ("lift", 0, 1, 1),
    ("arm", 0, 100, 5),
    ("from", 20, 100, 5),
    ("until", 15, 90, 5),
    ("gap", 45, 1000, 5),
    ("random", 0, 100, 5),
    ("bangs", 0, 100, 5),
    ("shifts", 0, 1, 1),
    ("up_sound", 0, 3, 1),
    ("up_rpm", 20, 95, 5),
    ("up_mix", 0, 3, 1),
    ("up_count", 1, 20, 1),
    ("up_gap", 10, 200, 5),
    ("down_sound", 0, 3, 1),
    ("down_rpm", 20, 95, 5),
    ("down_mix", 0, 3, 1),
    ("down_count", 1, 20, 1),
    ("down_gap", 10, 200, 5),
    ("limiter", 0, 1, 1),
    ("hold", 0, 1, 1),
    ("hold_rpm", 35, 95, 5),
    ("hard", 0, 3, 1),
    ("hard_ms", 40, 250, 10),
    ("launch_ms", 40, 250, 10),
    ("turbo", 0, 1, 1),
    ("fast", 0, 1, 1),
    ("warm", 0, 1, 1),
    ("sharp", 0, 1, 1),
    ("loud", -12, 24, 1),
    ("bang_loud", -12, 24, 1),
    ("brap_loud", -12, 18, 1),
    ("pop_punch", 0, 100, 5),
    ("bang_punch", 0, 100, 5),
    ("bang_bass", 0, 100, 10),
    ("flames", 0, 2, 1),
    ("flame_size", 25, 250, 5),
    ("torch", 0, 1, 1),
    // How it behaves.
    ("torch_arm", 10, 100, 5),
    ("torch_from", 0, 95, 5),
    ("torch_rest", 0, 3000, 100),
    ("torch_time", 0, 5000, 100),
    ("torch_rpm", 0, 95, 5),
    ("torch_off", 10, 100, 5),
    ("torch_bang", 0, 2, 1),
    ("torch_mix", 0, 3, 1),
    ("torch_gap", 45, 1000, 5),
    ("torch_random", 0, 100, 5),
    ("torch_bangs", 0, 100, 5),
    // How it looks and sounds.
    ("torch_bright", 10, 100, 5),
    ("torch_flames", 1, 5, 1),
    ("torch_size", 25, 250, 5),
    ("torch_reach", 60, 400, 10),
    ("torch_low", 20, 100, 5),
    ("torch_speed", 40, 200, 10),
    ("torch_follow", 0, 100, 5),
    ("torch_loud", 0, 300, 10),
    // Where this car's flames are.
    ("fit_down", -90, 90, 2),
    ("fit_side", -90, 90, 2),
    ("fit_back", -30, 60, 2),
    ("fit_out", -40, 40, 1),
    ("fit_up", -40, 40, 1),
];
pub const COUNT: usize = 62;
pub type Values = [i64; COUNT];

pub fn values(c: &Config) -> Values {
    let b = i64::from;
    [
        c.preset,
        b(c.lift),
        c.arm,
        c.from,
        c.until,
        c.gap,
        c.random,
        c.bangs,
        b(c.shifts),
        c.up.sound,
        c.up.rpm,
        c.up.mix,
        c.up.count,
        c.up.gap,
        c.down.sound,
        c.down.rpm,
        c.down.mix,
        c.down.count,
        c.down.gap,
        b(c.limiter),
        b(c.hold),
        c.hold_rpm,
        c.hard,
        c.hard_ms,
        c.launch_ms,
        b(c.turbo),
        b(c.fast),
        b(c.warm),
        b(c.sharp),
        c.loud,
        c.bang_loud,
        c.brap_loud,
        c.pop_punch,
        c.bang_punch,
        c.bang_bass,
        c.flames,
        c.flame_size,
        b(c.torch.on),
        c.torch.arm,
        c.torch.from,
        c.torch.rest,
        c.torch.burn,
        c.torch.rpm,
        c.torch.off,
        c.torch.bang,
        c.torch.pops,
        c.torch.gap,
        c.torch.random,
        c.torch.bangs,
        c.torch.bright,
        c.torch.flames,
        c.torch.size,
        c.torch.long,
        c.torch.low,
        c.torch.speed,
        c.torch.follow,
        c.torch.loud,
        c.fit.down,
        c.fit.side,
        c.fit.back,
        c.fit.out,
        c.fit.up,
    ]
}

/// Out of range or between two steps: the nearest value allowed.
pub fn config(v: Values) -> Config {
    let mut v = v;
    for (v, f) in v.iter_mut().zip(&FIELDS) {
        let steps = ((*v).clamp(f.1, f.2) - f.1 + f.3 / 2) / f.3;
        *v = (f.1 + steps * f.3).min(f.2);
    }
    let shift = |i: usize| Shift { sound: v[i], rpm: v[i + 1], mix: v[i + 2], count: v[i + 3], gap: v[i + 4] };
    Config {
        preset: v[0],
        lift: v[1] != 0,
        arm: v[2],
        from: v[3],
        until: v[4],
        gap: v[5],
        random: v[6],
        bangs: v[7],
        shifts: v[8] != 0,
        up: shift(9),
        down: shift(14),
        limiter: v[19] != 0,
        hold: v[20] != 0,
        hold_rpm: v[21],
        hard: v[22],
        hard_ms: v[23],
        launch_ms: v[24],
        turbo: v[25] != 0,
        fast: v[26] != 0,
        warm: v[27] != 0,
        sharp: v[28] != 0,
        loud: v[29],
        bang_loud: v[30],
        brap_loud: v[31],
        pop_punch: v[32],
        bang_punch: v[33],
        bang_bass: v[34],
        flames: v[35],
        flame_size: v[36],
        torch: Torch {
            on: v[37] != 0,
            arm: v[38],
            from: v[39],
            rest: v[40],
            burn: v[41],
            rpm: v[42],
            off: v[43],
            bang: v[44],
            pops: v[45],
            gap: v[46],
            random: v[47],
            bangs: v[48],
            bright: v[49],
            flames: v[50],
            size: v[51],
            long: v[52],
            low: v[53],
            speed: v[54],
            follow: v[55],
            loud: v[56],
        },
        fit: Fit { down: v[57], side: v[58], back: v[59], out: v[60], up: v[61] },
    }
}

pub fn write(c: &Config) -> String {
    some(c, |_| true)
}
fn some(c: &Config, which: impl Fn(&str) -> bool) -> String {
    FIELDS.iter().zip(values(c)).filter(|(f, _)| which(f.0)).map(|(f, v)| format!("{}={v}", f.0)).collect::<Vec<_>>().join(",")
}
/// A setup, without where the flames of a car are, and only that.
fn setup(c: &Config) -> String {
    some(c, |key| !key.starts_with("fit_"))
}
fn place(fit: Fit) -> String {
    some(&Config { fit, ..Config::default() }, |key| key.starts_with("fit_"))
}

/// What a car's settings in the file are now. Not for what the page said: it still does.
fn kept(text: &str) -> Config {
    let mut c = read(text);
    if c.stock() && c.preset < SAVED {
        return c;
    }
    // Up to 0.16.12 revs that had to be set always came with a bang.
    if c.torch.rpm != 0 && !text.contains("torch_bang=") {
        c.torch.bang = ALWAYS;
    }
    // Up to 0.16.15 the width said how many flames there were.
    if !text.contains("torch_flames=") {
        c.torch.flames = if c.torch.size < 50 {
            1
        } else if c.torch.size <= 160 {
            2
        } else {
            3
        };
    }
    // Up to 0.16.11 both could be on: what played was the torch, if there were flames.
    if c.lift && c.torch.on {
        (c.lift, c.torch.on) = if c.flames == NO_FLAMES { (true, false) } else { (false, true) };
    }
    c
}
/// Unknown or missing keys: the default's value. A preset's values are always today's.
fn read(text: &str) -> Config {
    let mut v = values(&Config::default());
    let (mut up, mut down, mut punch, mut bass) = (None, None, None, None);
    for (key, value) in text.split(',').filter_map(|p| p.split_once('=')) {
        match (key, value.trim().parse()) {
            ("up", Ok(n)) => up = Some(n),
            ("down", Ok(n)) => down = Some(n),
            ("punch", Ok(n)) => punch = Some(n),
            ("bass", Ok(n)) => bass = Some(n),
            _ => {}
        }
        let name = match key {
            // Up to 0.6.0 the revs a lift had to reach, now where its pops begin.
            "min_rpm" => "from",
            "preset" | "setup" => "style",
            _ => key,
        };
        if let (Some(i), Ok(n)) = (FIELDS.iter().position(|f| f.0 == name), value.trim().parse::<i64>()) {
            // Up to 0.14.2 there were two more presets, 1 and 2: a car on one keeps its sound as Custom.
            let now = |of: &[i64]| usize::try_from(n).ok().and_then(|n| of.get(n).copied());
            v[i] = match key {
                "preset" => now(&[OFF, CUSTOM, CUSTOM, HARD]).unwrap_or(CUSTOM),
                // Up to 0.17.2 there were Full Send, Bomba, Mid and Soft: what the player made in place of each. Then came the saved ones.
                "setup" => now(&[OFF, HARD, CUSTOM, BAZOOKA, MID, LIGHT]).unwrap_or(n - 6 + SAVED),
                _ => n,
            };
        }
    }
    let mut c = config(v);
    c.up = up.map_or(c.up, |n| c.up.was(n));
    c.down = down.map_or(c.down, |n| c.down.was(n));
    if !text.contains(",up=") {
        // Up to 0.3.0 gear changes had one switch, and the lifts' lowest RPM.
        if text.contains("min_rpm=") {
            (c.up.rpm, c.down.rpm) = (c.from.min(95), c.from.min(95));
        }
        if text.contains(",shift=0") {
            (c.up.sound, c.down.sound) = (OFF, OFF);
        }
    }
    // Then these two could be any way round, and a car that was off had what is now a narrow window.
    if c.from <= c.until || (!text.contains(",from=") && (c.preset, c.from, c.until) == (OFF, 50, 35)) {
        c.from = 100;
    }
    // Up to 0.9.1 one loudness was for everything.
    if !text.contains(",bang_loud=") {
        c.bang_loud = c.loud;
    }
    // And up to 0.10.0 one length for the rev limiter and launch control.
    if !text.contains(",launch_ms=") {
        c.launch_ms = c.hard_ms;
    }
    // Up to 0.14.5 one punch was for everything, and all it did was turn it down; and more bass was on or off.
    if let Some(punch) = punch {
        (c.loud, c.bang_loud) = (quieter(c.loud, punch), quieter(c.bang_loud, punch));
    }
    if bass == Some(1) {
        c.bang_bass = 40;
    }
    // Till then only bangs had a flame unless asked for, and pops without one looked broken.
    if !text.contains(",shifts=") && c.flames == BANG_FLAMES {
        c.flames = ALL_FLAMES;
    }
    if c.stock() { c.choose(c.preset) } else { c }
}

/// The loudness that sounds as `loud` did with the punch at so many percent: above 0 a step counts for less.
fn quieter(loud: i64, punch: i64) -> i64 {
    let l = loud as f64;
    let db = if l > 0.0 { 0.3 * l } else { l } + 30.0 * (0.01 * punch.max(1) as f64).log10();
    ((if db > 0.0 { db / 0.3 } else { db }).round() as i64).clamp(-12, 24)
}

/// The plate as the title stores it; anything but capitals, digits and spaces: none.
pub fn plate(raw: &[u8]) -> Option<String> {
    let text: Vec<u8> = raw.iter().copied().take_while(|&b| b != 0).map(|b| b.to_ascii_uppercase()).collect();
    if !text.iter().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b' ') {
        return None;
    }
    let text = String::from_utf8(text).ok()?.trim().to_owned();
    (!text.is_empty()).then_some(text)
}

const MAKERS: [&str; 64] = [
    "Albany",
    "AML",
    "Annis",
    "Ascot",
    "Benefactor",
    "BF",
    "Bottcher",
    "Bravado",
    "Brute",
    "Buckingham",
    "Calder",
    "Canis",
    "Cartright",
    "Classique",
    "Coil",
    "Declasse",
    "Dingus",
    "Dinka",
    "Dundreary",
    "DZY",
    "Emperor",
    "Fathom",
    "Gallivanter",
    "Granforma",
    "Grotti",
    "Hauners",
    "Hulls",
    "HVY",
    "Imponte",
    "Interstate",
    "Invetero",
    "Jack Sheepe",
    "JoBuilt",
    "Karin",
    "Lapwing",
    "LCC",
    "Maibatsu",
    "Mammoth",
    "Mer-Can",
    "MTL",
    "Nagasaki",
    "Obey",
    "Ocelot",
    "Osprey",
    "Pegassi",
    "Pfister",
    "Piccia",
    "Principe",
    "Progen",
    "Reynolds",
    "Rugger",
    "Schyster",
    "Shift-E",
    "Shitzu",
    "Sirius",
    "Taci",
    "Truffade",
    "Ubermacht",
    "Vapid",
    "Walter",
    "Western",
    "Whiffler",
    "Willard",
    "Decker",
];
/// The model of `who`, as a `key`, without its year and maker: "'64 Invetero Coquette" is a Coquette. `None`: a car that isn't known.
fn model_name(who: &str) -> Option<&'static str> {
    let model = u64::from_str_radix(who.split_once("__")?.0, 16).ok()?;
    let full = VEHICLES.iter().find(|v| v.key == model)?.name;
    let name = full.strip_prefix('\'').and_then(|n| n.split_once(' ')).map_or(full, |n| n.1);
    let name = MAKERS.iter().find_map(|m| name.strip_prefix(m)?.strip_prefix(' ')).unwrap_or(name);
    // With room for a number.
    let room = crate::desk::LONGEST - 3;
    Some(if name.len() <= room { name } else { name.get(..=room).and_then(|n| n.rsplit_once(' ')).map_or(name, |n| n.0) })
}
pub fn key(model: u64, plate: &str) -> String {
    format!("{model:016x}__{plate}")
}

impl Book {
    /// Whether 0.17.2 or an older one wrote it: the settings page doesn't know today's settings and presets yet.
    pub fn old(text: &str) -> bool {
        text.contains('|') && !text.contains("|style=")
    }
    pub fn parse(text: &str) -> Self {
        let mut book = Self::default();
        let mut gone = vec![];
        for line in text.lines() {
            let parts = line.splitn(3, '|').collect::<Vec<_>>();
            if parts[0] != "page" && parts.last().is_some_and(|v| v.starts_with("preset=1,") || v.starts_with("preset=2,")) {
                gone.push(if parts[0] == "car" { parts[1] } else { "" });
            }
            match parts[..] {
                ["default", v] => book.default = kept(v),
                ["page", who, v] => book.page = Some((who.to_owned(), read(v))),
                ["car", who, v] if !who.is_empty() => {
                    book.cars.insert(who.to_owned(), kept(v));
                }
                ["mine", who, v] => {
                    book.mine.insert(who.to_owned(), Config { preset: CUSTOM, ..kept(v) });
                }
                ["saved", slot, v] => {
                    let slot =
                        slot.parse().ok().map(|s: i64| if v.contains("|setup=") { s - 6 + SAVED } else { s }).filter(|s| (SAVED..SAVED + SLOTS).contains(s));
                    if let (Some(slot), Some((name, v))) = (slot, v.split_once('|')) {
                        book.saved.insert(slot, (name.to_owned(), Config { preset: slot, ..kept(v) }));
                    }
                }
                ["fit", who, v] if !who.is_empty() => book.place(who, read(v).fit),
                _ => {}
            }
        }
        // A car on a preset that is gone goes back to its own setup, if it has one.
        for who in gone {
            if let Some(mine) = book.mine.get(who).copied() {
                if who.is_empty() { book.default = mine } else { _ = book.cars.insert(who.to_owned(), mine) }
            }
        }
        // Every other car was Off till there was a preset for that; one with everything off is that preset.
        if Self::old(text) && (book.default.preset == OFF || book.default.same(&fresh())) {
            book.default = fresh();
        }
        // One of the player's own that comes with the mod now, the same under the same name, isn't listed twice.
        for ready in DEFAULT..=TORCH {
            let its = Config::default().choose(ready);
            // The player saved Light pops with the hard cut and had it switched off when it was built in.
            let was = |c: &Config| if ready == LIGHT { Config { hard: c.hard, ..its } } else { its };
            let same = |s: &(String, Config)| s.0 == crate::rows::PRESETS[ready as usize] && s.1.same(&was(&s.1));
            if let Some(slot) = book.saved.iter().find(|s| same(s.1)).map(|s| *s.0) {
                book.saved.remove(&slot);
                book.cars.values_mut().chain([&mut book.default]).filter(|c| c.preset == slot).for_each(|c| *c = its);
            }
        }
        book.settle();
        book
    }
    /// Every car on a preset of the player's own has what that is now; one whose preset is gone its own setup again, or if it has
    /// none, what it had as its own.
    fn settle(&mut self) {
        let (saved, mine) = (&self.saved, &self.mine);
        let now = |who: &str, c: Config| match saved.get(&c.preset) {
            _ if c.preset < SAVED => c,
            Some(s) => s.1,
            None => mine.get(who).copied().unwrap_or(Config { preset: CUSTOM, ..c }),
        };
        self.default = now("", self.default);
        self.cars.iter_mut().for_each(|(who, c)| *c = now(who, *c));
        // Where Custom is on that is the setup.
        for (who, c) in self.cars.iter().filter(|c| c.1.preset == CUSTOM) {
            self.mine.insert(who.clone(), *c);
        }
        if self.default.preset == CUSTOM {
            self.mine.insert(String::new(), self.default);
        }
    }
    pub fn name(&self, preset: i64) -> Option<&str> {
        self.saved.get(&preset).map(|s| s.0.as_str())
    }
    pub fn saved(&self) -> usize {
        self.saved.len()
    }
    /// Which one has that name.
    pub fn taken(&self, name: &str) -> Option<i64> {
        self.saved.iter().find(|s| s.1.0.eq_ignore_ascii_case(name)).map(|s| *s.0)
    }
    /// The name for a new preset from `who`. The player: "instead of custom, it should read the car model for the name".
    pub fn suggestion(&self, who: &str) -> String {
        let free = |n: &String| self.taken(n).is_none();
        match model_name(who) {
            Some(car) => std::iter::once(car.to_owned()).chain((2..).map(|n| format!("{car} {n}"))).find(free),
            None => (1..).map(|n| format!("Custom {n}")).find(free),
        }
        .unwrap_or_default()
    }
    /// What `who` has now is that preset from now on, for every car on it, and `who` is on it. Its own setup stays its Custom.
    pub fn keep(&mut self, slot: i64, name: &str, who: &str) -> Config {
        let setup = Config { preset: slot, fit: Fit::default(), ..self.of(who) };
        self.saved.insert(slot, (name.to_owned(), setup));
        self.settle();
        self.set(who, setup);
        self.of(who)
    }
    pub fn rename(&mut self, slot: i64, name: &str) {
        if let Some(s) = self.saved.get_mut(&slot) {
            name.clone_into(&mut s.0);
        }
    }
    /// Back to the default settings, for every car on it, under the same name.
    pub fn reset(&mut self, slot: i64) {
        if let Some(s) = self.saved.get_mut(&slot) {
            s.1 = Config { preset: slot, ..fresh() };
            self.settle();
        }
    }
    pub fn remove(&mut self, slot: i64) {
        self.saved.remove(&slot);
        self.settle();
    }
    /// Whether that can be chosen.
    pub fn has(&self, preset: i64) -> bool {
        preset < SAVED || self.saved.contains_key(&preset)
    }
    fn choose(&self, c: Config, preset: i64) -> Config {
        self.saved.get(&preset).map_or_else(|| c.choose(preset), |s| Config { fit: c.fit, ..s.1 })
    }
    pub fn text(&self) -> String {
        let mut out = format!("default|{}\n", setup(&self.default));
        if let Some((who, c)) = &self.page {
            out += &format!("page|{who}|{}\n", write(c));
        }
        for (who, c) in &self.cars {
            out += &format!("car|{who}|{}\n", setup(c));
        }
        for (who, c) in &self.mine {
            let on = if who.is_empty() { Some(&self.default) } else { self.cars.get(who) };
            if on != Some(c) {
                out += &format!("mine|{who}|{}\n", setup(c));
            }
        }
        for (slot, (name, c)) in &self.saved {
            out += &format!("saved|{slot}|{name}|{}\n", setup(c));
        }
        for (who, fit) in &self.fits {
            out += &format!("fit|{who}|{}\n", place(*fit));
        }
        out
    }
    /// The settings for `who` (empty: no car).
    pub fn of(&self, who: &str) -> Config {
        Config { fit: self.fits.get(who).copied().unwrap_or_default(), ..*self.cars.get(who).unwrap_or(&self.default) }
    }
    /// Where `who`'s flames are from now on.
    pub fn place(&mut self, who: &str, fit: Fit) {
        if fit == Fit::default() || who.is_empty() {
            self.fits.remove(who);
        } else {
            self.fits.insert(who.to_owned(), fit);
        }
    }
    pub fn own(&self, who: &str) -> bool {
        self.cars.contains_key(who)
    }
    /// A change on the page: the car's own from now on, or the default's without a car.
    pub fn set(&mut self, who: &str, c: Config) {
        let c = Config { fit: Fit::default(), ..c };
        if c.preset == CUSTOM {
            self.mine.insert(who.to_owned(), c);
        }
        if who.is_empty() {
            self.default = c;
        } else if self.own(who) || c != self.default {
            self.cars.insert(who.to_owned(), c);
        }
    }
    /// The page went from `old`, `who`'s settings, to what it `says`. What they are from now on, and the Custom setup that is
    /// gone because another preset was changed into a new one.
    pub fn edit(&mut self, who: &str, old: Config, says: Config) -> (Config, Option<Config>) {
        // That goes to the car alone, whatever setup it's on.
        self.place(who, says.fit);
        let without = |c| Config { fit: Fit::default(), ..c };
        let (new, lost) = self.edit_setup(who, without(old), without(says));
        (Config { fit: self.of(who).fit, ..new }, lost)
    }
    fn edit_setup(&mut self, who: &str, old: Config, mut says: Config) -> (Config, Option<Config>) {
        if !self.has(says.preset) {
            says.preset = old.preset; // an empty one, from the launcher
        }
        // The player: "it's either using torch or pops". The one just switched on stays.
        if says.torch.on && says.lift {
            (says.torch.on, says.lift) = if old.torch.on && !old.lift { (false, true) } else { (true, false) };
        }
        if old.preset == CUSTOM {
            self.mine.insert(who.to_owned(), old);
        }
        let mine = self.mine.get(who).copied();
        // Custom was picked: the car's own setup again, or the default's to start from. A preset switched off goes altogether, its
        // launch control and fast shifts too.
        let back = match says.preset {
            CUSTOM if old.preset != CUSTOM => mine.or_else(|| (old == Config::default()).then(|| Config { preset: CUSTOM, ..fresh() })),
            OFF if old.stock() => Some(Config { preset: OFF, ..mine.unwrap_or(fresh()) }),
            _ => None,
        };
        let new = if let Some(back) = back {
            // And on it whatever else was changed along with it.
            let mut v = values(&back);
            for (v, (was, is)) in v.iter_mut().zip(values(&old).into_iter().zip(values(&says))).skip(1) {
                if was != is {
                    *v = is;
                }
            }
            back.edited_by(config(v), |c, p| self.choose(c, p))
        } else {
            old.edited_by(says, |c, p| self.choose(c, p))
        };
        // With the preset Off the values can be changed too.
        if new.preset == OFF && !old.stock() && !new.same(&old) && mine.is_none_or(|m| m.same(&old)) {
            self.mine.insert(who.to_owned(), Config { preset: CUSTOM, ..new });
        }
        self.set(who, new);
        (new, mine.filter(|m| new.preset == CUSTOM && old.stock() && back.is_none() && !m.same(&new)))
    }
    pub fn forget(&mut self, who: &str) -> bool {
        self.mine.remove(who);
        self.cars.remove(who).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pops::{BANG_POPS, BANGS, BRAP, DSG, ONE_BANG, OWN, POPS};

    #[test]
    fn the_file_comes_back_as_it_was() {
        let mut b = Book::default();
        b.set("", Config { gap: 60, ..Config::default() });
        b.set("a__X", Config::default().choose(HARD));
        b.set("b__Y 1", Config { preset: CUSTOM, loud: -7, ..Config::default() });
        b.page = Some(("a__X".into(), b.of("a__X")));
        assert_eq!(Book::parse(&b.text()), b);
        assert_eq!(Book::parse("rubbish\ncar||x\ncar|z|loud=99,gap=x,new=3,,=\n").of("z"), Config { loud: 24, bang_loud: 24, ..Config::default() });
        let was = Book::parse("car|a|preset=4,lift=1,shift=1,min_rpm=70,until=40,gap=120\ncar|b|preset=4,lift=1,shift=0,min_rpm=70\n");
        let (a, b0) = (was.of("a"), was.of("b"));
        assert_eq!((a.up, a.down.rpm, a.gap, a.until), (Shift { rpm: 70, ..Config::default().up }, 70, 120, 40), "0.3.0's");
        assert_eq!((b0.up.sound, b0.down.sound), (OFF, OFF));
        let five = Book::parse("car|a|preset=4,gap=115,bangs=100,up=4,up_rpm=85").of("a");
        assert_eq!((five.from, five.until), (100, 35));
        let six = Book::parse(
            "default|preset=0,min_rpm=50,until=35,up=3\ncar|a|preset=4,min_rpm=70,until=50,up=4\ncar|b|preset=4,min_rpm=40,until=60,up=4\ncar|c|preset=3,min_rpm=40,until=25,up=4\n",
        );
        assert_eq!((six.default, six.of("a").from, six.of("a").until), (fresh(), 70, 50), "0.6.0's: the numbers stay");
        assert_eq!((six.of("b").from, six.of("b").until, six.of("c")), (100, 60, Config::default().choose(HARD)));
        assert_eq!((five.gap, five.random, five.bangs, five.up.rpm), (115, 25, 100, 85), "0.5.0's: as uneven as it was");
        let nine = "car|a|preset=4,from=90,until=60,up=4,loud=12,depth=8\ncar|b|preset=4,from=90,up=4,loud=12,bang_loud=-3,depth=8\n";
        let both = |who: &str| (Book::parse(nine).of(who).loud, Book::parse(nine).of(who).bang_loud);
        assert_eq!((both("a"), both("b")), ((12, 12), (12, -3)), "0.9.1's: bangs stay as loud as they were");
        assert!(Book::old("default|preset=0,lift=1,from=100,until=35,loud=0,depth=4\n"));
        let ten = Book::parse("car|a|preset=4,from=90,up=4,limiter=0,launch=1,hold=1,hold_rpm=60,hard=2,hard_ms=60,loud=12,bang_loud=21\n").of("a");
        assert_eq!(
            (ten.limiter, ten.hold, ten.hold_rpm, ten.hard, ten.hard_ms, ten.bang_loud),
            (false, true, 60, 2, 60, 21),
            "0.9.3's, which had a switch more"
        );
        let last = "car|a|preset=4,from=90,up=4,hard=3,hard_ms=190,bang_loud=21\ncar|b|preset=4,from=90,up=4,hard=3,hard_ms=40,launch_ms=170,bang_loud=21\n";
        let both = |who: &str| (Book::parse(last).of(who).hard_ms, Book::parse(last).of(who).launch_ms);
        assert_eq!((both("a"), both("b")), ((190, 190), (40, 170)), "0.10.0's: launch control stays as fast as it was");
        assert!(last.lines().all(Book::old));
        assert_eq!(Book::parse("car|z|setup=1,loud=9").of("z"), Config::default().choose(HARD), "a preset is today's");
        let mine = Config { hold: true, hold_rpm: 45, hard: 3, hard_ms: 40, launch_ms: 200, fast: true, preset: CUSTOM, ..Config::default() };
        b.set("c", mine);
        assert_eq!(Book::parse(&b.text()).of("c"), mine);
        assert_eq!(Book::parse(""), Book::default());
        assert!(!Book::old(&b.text()) && !Book::old("") && Book::old("default|preset=0,min_rpm=50,length=1700,gap=80\n"));
    }
    #[test]
    fn a_car_gets_its_own_with_its_first_change() {
        let mut b = Book::default();
        b.set("a", b.default);
        assert!(!b.own("a"));
        b.set("a", Config { preset: CUSTOM, ..Config::default() });
        assert!(b.own("a") && b.of("a").preset == CUSTOM && b.of("b") == b.default);
        b.set("a", b.default);
        assert!(b.own("a"), "back to the default's values by hand stays its own");
        b.set("", Config::default().choose(HARD));
        assert!(b.of("a").preset == DEFAULT && b.of("b").preset == HARD);
        assert!(b.forget("a") && !b.forget("a") && b.of("a").preset == HARD);
    }
    /// The player's: set up a car, try the presets, go back.
    #[test]
    fn custom_is_kept_while_other_presets_are_tried() {
        let setup = Config { preset: CUSTOM, gap: 265, random: 80, bangs: 40, loud: 12, bang_loud: 20, hold: true, hard: 3, hard_ms: 170, ..Config::default() };
        let pick = |b: &mut Book, who: &str, preset| {
            let old = b.of(who);
            let (new, lost) = b.edit(who, old, Config { preset, ..old });
            assert!(new == b.of(who) && lost.is_none());
            *b = Book::parse(&b.text()); // as after a restart
            new
        };
        for who in ["a", ""] {
            let mut b = Book::default();
            b.set(who, setup);
            b.set("other", Config { gap: 500, ..setup });
            for preset in [HARD, BAZOOKA, MID, LIGHT, OFF] {
                assert!(pick(&mut b, who, preset).preset == preset);
                assert_eq!(pick(&mut b, who, CUSTOM), setup, "from {preset}");
            }
            // One after the other, as the menu goes through them.
            for preset in [HARD, BAZOOKA, OFF, MID, LIGHT, BAZOOKA, HARD] {
                assert_eq!(pick(&mut b, who, preset), setup.choose(preset), "Off is the setup, silent");
            }
            // Another preset changed becomes Custom, and says what it replaces.
            let full = pick(&mut b, who, HARD);
            let louder = Config { preset: CUSTOM, loud: 7, ..full };
            assert_eq!(b.edit(who, full, Config { loud: 7, ..full }), (louder, Some(setup)));
            assert_eq!(b.edit(who, louder, Config { loud: 8, ..louder }), (Config { loud: 8, ..louder }, None), "once");
            pick(&mut b, who, HARD);
            assert_eq!(pick(&mut b, who, CUSTOM).loud, 8);
            assert_eq!(b.of("other").gap, 500);
        }
        // Without a setup Custom starts from what was on, and with Off the values can be changed.
        let mut b = Book::default();
        b.set("a", Config::default().choose(HARD));
        assert_eq!(pick(&mut b, "a", CUSTOM), Config { preset: CUSTOM, ..Config::default().choose(HARD) });
        let off = pick(&mut b, "a", OFF);
        b.edit("a", off, Config { gap: 700, ..off });
        pick(&mut b, "a", HARD);
        assert_eq!(pick(&mut b, "a", CUSTOM).gap, 700);
        // In the launcher Custom and a value can change together.
        let full = pick(&mut b, "a", HARD);
        let both = b.edit("a", full, Config { preset: CUSTOM, loud: 9, ..full }).0;
        assert_eq!((both.gap, both.loud, both.bangs), (700, 9, 30), "a copy of the preset it began with, and what was changed since");
        // A car nothing was set for: Custom starts with everything off, and Off after a preset leaves nothing of it on.
        let full = Config::default().choose(HARD);
        assert!(b.of("new") == fresh() && pick(&mut b, "new", CUSTOM) == Config { preset: CUSTOM, ..fresh() });
        assert!(pick(&mut b, "tried", HARD) == full && pick(&mut b, "tried", OFF) == Config { preset: OFF, ..fresh() } && !b.mine.contains_key("tried"));
        // A car that followed the default keeps what it had, and forgetting a car forgets that too.
        let mut b = Book::default();
        b.set("", setup);
        assert_eq!((pick(&mut b, "a", OFF).preset, pick(&mut b, "a", CUSTOM)), (OFF, setup));
        pick(&mut b, "a", HARD);
        assert!(b.forget("a") && !b.text().contains("mine|a"));
        // Files from before.
        let was = Book::parse("car|a|preset=4,from=90,up=4,gap=350,bang_loud=21,launch_ms=190\n");
        assert_eq!(was.mine.get("a"), Some(&was.of("a")));
        assert!(!was.text().contains("mine|"), "only when it isn't on");
    }
    /// Up to 0.14.2: 1 Mild, 2 Stage 2, 3 Full Send, 4 Custom.
    #[test]
    fn the_presets_that_are_gone() {
        let player = "lift=1,arm=100,from=90,until=60,gap=300,random=100,bangs=25,up=4,up_rpm=90,up_count=8,up_gap=15,down=2,down_rpm=80,down_count=1,down_gap=60,limiter=1,hold=1,hold_rpm=60,hard=3,hard_ms=190,launch_ms=190,turbo=1,blow_loud=0,fast=1,warm=0,sharp=0,bass=1,loud=12,bang_loud=24,punch=90,depth=11,flames=1,flame_size=150";
        let was = format!(
            "default|preset=0,up=3\npage|m|preset=1,up=0,gap=110\ncar|m|preset=1,up=0,gap=110\ncar|n|preset=2,up=3,gap=80\ncar|f|preset=3,up=4,gap=60\ncar|p|preset=4,{player}\nmine|n|preset=4,up=1,gap=500\n"
        );
        let b = Book::parse(&was);
        let full = Config::default().choose(HARD);
        assert!(Book::old(&was) && !Book::old(&b.text()) && b.default == fresh());
        assert_eq!((b.of("m").preset, b.of("m").gap, b.of("n").preset, b.of("n").gap), (CUSTOM, 110, CUSTOM, 500), "its sound, or its own setup");
        assert_eq!(
            (b.of("f"), b.of("p")),
            (full, Config { preset: CUSTOM, loud: 7, bang_loud: 19, bang_bass: 40, ..Config::default().full(CUSTOM) }),
            "with the sound they found just right"
        );
        assert_eq!(Book::parse(&b.text()), b);
    }
    /// Up to 0.14.3: 0 nothing, 1 pops, 2 bangs, 3 a bang and pops, 4 a brap, each with its numbers.
    #[test]
    fn older_shift_sounds() {
        let of = |up: &str| {
            let c = Book::parse(&format!("car|a|setup=2,from=90,{up},down=1,down_count=4\n")).of("a");
            assert_eq!((c.down.sound, c.down.mix, c.down.count), (OWN, POPS, 4));
            (c.up.sound, c.up.mix, c.up.count, c.up.gap)
        };
        assert_eq!(of("up=4,up_count=8,up_gap=15"), (DSG, BRAP, 8, 15), "the brap as it comes");
        assert_eq!(of("up=4,up_count=12,up_gap=20"), (OWN, BRAP, 12, 20));
        assert_eq!(of("up=2,up_count=1,up_gap=80"), (ONE_BANG, BANGS, 1, 80));
        assert_eq!(of("up=2,up_count=2,up_gap=80"), (OWN, BANGS, 2, 80));
        assert_eq!((of("up=3,up_count=3,up_gap=60").1, of("up=0,up_count=3,up_gap=60").0), (BANG_POPS, OFF));
        assert!(Book::old("car|a|setup=2,from=90,up=4,up_rpm=90\n"));
    }
    /// Up to 0.14.5 one punch turned everything down: a car that had it lower sounds as loud as it did.
    #[test]
    fn older_punches() {
        let of = |text: &str| {
            let c = Book::parse(&format!("car|a|setup=2,from=90,up_sound=1,launch_ms=90,{text}\n")).of("a");
            (c.loud, c.bang_loud, c.pop_punch, c.bang_punch, c.bang_bass)
        };
        assert_eq!(of("bass=0,loud=0,bang_loud=0,punch=100,depth=0"), (0, 0, 50, 50, 0), "the bang that was just right");
        assert_eq!(of("bass=1,loud=-4,bang_loud=3,punch=50,depth=2"), (-12, -8, 50, 50, 40));
        assert_eq!(of("bass=0,loud=12,bang_loud=24,punch=80,depth=2"), (2, 14, 50, 50, 0));
        assert_eq!(of("shifts=1,loud=5,bang_loud=6,pop_punch=70,bang_punch=20,bang_bass=30"), (5, 6, 70, 20, 30), "today's");
        assert!(Book::old("default|setup=0,up_sound=3,punch=100\n"));
        let flames = |text: &str| Book::parse(&format!("car|a|setup=2,from=90,launch_ms=90,{text}\n")).of("a").flames;
        assert_eq!([0, 1, 2].map(|n| flames(&format!("up_sound=1,punch=100,flames={n}"))), [NO_FLAMES, ALL_FLAMES, ALL_FLAMES]);
        assert_eq!(flames("shifts=1,flames=1"), BANG_FLAMES, "chosen today it stays");
    }
    /// The player: "delete the old ones and use the ones that I just created", as they were in the file.
    #[test]
    fn the_players_own_presets() {
        let saved = [
            "lift=1,arm=100,from=75,until=50,gap=800,random=95,bangs=0,shifts=0,up_sound=1,up_rpm=85,up_mix=3,up_count=8,up_gap=15,down_sound=3,down_rpm=65,down_mix=0,down_count=1,down_gap=60,limiter=0,hold=0,hold_rpm=50,hard=3,hard_ms=140,launch_ms=250,turbo=0,fast=0,warm=0,sharp=0,loud=-6,bang_loud=0,brap_loud=0,pop_punch=35,bang_punch=75,bang_bass=60,flames=2,flame_size=150,torch=0,torch_arm=90,torch_from=40,torch_rest=700,torch_time=3500,torch_rpm=50,torch_off=20,torch_bang=2,torch_mix=0,torch_gap=150,torch_random=50,torch_bangs=0,torch_bright=40,torch_flames=3,torch_size=145,torch_reach=240,torch_low=100,torch_speed=100,torch_follow=75,torch_loud=100",
            "lift=0,arm=95,from=85,until=15,gap=910,random=100,bangs=100,shifts=0,up_sound=1,up_rpm=85,up_mix=3,up_count=8,up_gap=15,down_sound=3,down_rpm=65,down_mix=0,down_count=1,down_gap=60,limiter=0,hold=0,hold_rpm=50,hard=0,hard_ms=130,launch_ms=250,turbo=0,fast=0,warm=0,sharp=0,loud=0,bang_loud=8,brap_loud=0,pop_punch=50,bang_punch=70,bang_bass=50,flames=2,flame_size=150,torch=1,torch_arm=90,torch_from=65,torch_rest=800,torch_time=1700,torch_rpm=30,torch_off=20,torch_bang=2,torch_mix=0,torch_gap=150,torch_random=50,torch_bangs=0,torch_bright=75,torch_flames=3,torch_size=130,torch_reach=170,torch_low=100,torch_speed=100,torch_follow=80,torch_loud=40",
            "lift=1,arm=100,from=90,until=50,gap=620,random=100,bangs=15,shifts=1,up_sound=3,up_rpm=80,up_mix=0,up_count=1,up_gap=60,down_sound=3,down_rpm=70,down_mix=0,down_count=1,down_gap=60,limiter=0,hold=0,hold_rpm=60,hard=0,hard_ms=190,launch_ms=190,turbo=1,fast=0,warm=0,sharp=0,loud=-4,bang_loud=-10,brap_loud=0,pop_punch=50,bang_punch=30,bang_bass=50,flames=2,flame_size=150,torch=0,torch_arm=90,torch_from=0,torch_rest=800,torch_time=0,torch_rpm=0,torch_off=20,torch_bang=1,torch_mix=0,torch_gap=150,torch_random=50,torch_bangs=0,torch_bright=60,torch_flames=2,torch_size=100,torch_reach=130,torch_low=50,torch_speed=100,torch_follow=95,torch_loud=100",
            "lift=1,arm=100,from=90,until=60,gap=515,random=100,bangs=30,shifts=1,up_sound=1,up_rpm=90,up_mix=3,up_count=8,up_gap=15,down_sound=2,down_rpm=80,down_mix=1,down_count=1,down_gap=60,limiter=1,hold=1,hold_rpm=60,hard=3,hard_ms=140,launch_ms=190,turbo=1,fast=1,warm=0,sharp=0,loud=0,bang_loud=-6,brap_loud=0,pop_punch=50,bang_punch=35,bang_bass=30,flames=2,flame_size=150,torch=0,torch_arm=90,torch_from=0,torch_rest=800,torch_time=0,torch_rpm=0,torch_off=20,torch_bang=1,torch_mix=0,torch_gap=150,torch_random=50,torch_bangs=0,torch_bright=60,torch_flames=2,torch_size=100,torch_reach=130,torch_low=50,torch_speed=100,torch_follow=95,torch_loud=100",
            "lift=1,arm=100,from=90,until=60,gap=555,random=100,bangs=45,shifts=1,up_sound=1,up_rpm=90,up_mix=3,up_count=8,up_gap=15,down_sound=2,down_rpm=70,down_mix=1,down_count=1,down_gap=60,limiter=1,hold=1,hold_rpm=60,hard=3,hard_ms=190,launch_ms=190,turbo=1,fast=1,warm=0,sharp=0,loud=5,bang_loud=2,brap_loud=6,pop_punch=65,bang_punch=50,bang_bass=50,flames=2,flame_size=175,torch=0,torch_arm=90,torch_from=0,torch_rest=800,torch_time=0,torch_rpm=0,torch_off=20,torch_bang=1,torch_mix=0,torch_gap=150,torch_random=50,torch_bangs=0,torch_bright=60,torch_flames=2,torch_size=100,torch_reach=130,torch_low=50,torch_speed=100,torch_follow=95,torch_loud=100",
            "lift=0,arm=100,from=90,until=60,gap=300,random=100,bangs=25,shifts=0,up_sound=1,up_rpm=90,up_mix=3,up_count=8,up_gap=15,down_sound=2,down_rpm=80,down_mix=1,down_count=1,down_gap=60,limiter=0,hold=0,hold_rpm=60,hard=0,hard_ms=190,launch_ms=190,turbo=0,fast=0,warm=0,sharp=0,loud=0,bang_loud=0,brap_loud=0,pop_punch=50,bang_punch=50,bang_bass=0,flames=2,flame_size=150,torch=0,torch_arm=90,torch_from=0,torch_rest=800,torch_time=0,torch_rpm=0,torch_off=20,torch_bang=1,torch_mix=0,torch_gap=150,torch_random=50,torch_bangs=0,torch_bright=60,torch_flames=2,torch_size=100,torch_reach=130,torch_low=50,torch_speed=100,torch_follow=95,torch_loud=100",
        ];
        let names = ["Light pops", "Torch with bang", "Mid pops", "Hard pops", "BAZOOKA", "Default"];
        let ready = [LIGHT, TORCH, MID, HARD, BAZOOKA, DEFAULT];
        let mut file = format!("default|setup=2,{}\n", saved[5]);
        for (i, was) in saved.iter().enumerate() {
            let slot = 6 + i;
            file += &format!(
                "car|on{i}|setup={slot},{was}\nmine|on{i}|setup=2,gap=70\ncar|custom{i}|setup=2,{was}\nsaved|{slot}|{}|setup={slot},{was}\n",
                names[i]
            );
        }
        let b = Book::parse(&file);
        for (i, preset) in ready.into_iter().enumerate() {
            let its = Config::default().choose(preset);
            assert_eq!(
                (crate::rows::PRESETS[preset as usize], b.of(&format!("on{i}")), b.of(&format!("custom{i}"))),
                (names[i], its, Config { preset: CUSTOM, hard: if preset == LIGHT { 3 } else { its.hard }, ..its })
            );
            assert_eq!(b.mine[&format!("on{i}")].gap, 70, "its own setup waits");
            assert_eq!(its.edited(Config { gap: 200, ..its }), Config { preset: CUSTOM, gap: 200, ..its });
            assert_eq!(kept(&format!("style={preset},lift=0,gap=60")), its, "always today's");
        }
        // "yes switch it off": the hard cut in Light pops, which was the only one of the quiet ones with it.
        assert_eq!([DEFAULT, LIGHT, MID, TORCH, HARD, BAZOOKA].map(|p| Config::default().choose(p).hard), [0, 0, 0, 0, 3, 3]);
        // They come with the mod now, so all ten places are free, and a car nobody was in has the default.
        assert!(b.saved() == 0 && b.of("never") == fresh() && !Book::old(&b.text()) && Book::old(&file));
        assert_eq!(Book::parse(&b.text()), b);
        // One that was changed since, or has another name, stays the player's own, with the cars on it.
        let other = file.replace("|BAZOOKA|", "|Boom|").replace("|Mid pops|setup=8,lift=1", "|Mid pops|setup=8,lift=0");
        let b = Book::parse(&other);
        assert_eq!((b.saved(), b.name(SAVED + 4), b.name(SAVED + 2)), (2, Some("Boom"), Some("Mid pops")));
        assert_eq!((b.of("on4").preset, b.of("on2").preset, b.of("on2").lift, b.of("on3").preset), (SAVED + 4, SAVED + 2, false, HARD));
        assert_eq!(Book::parse(&b.text()), b);
    }
    /// 0.15.0, the one that's public: Full Send, Bomba, Mid and Soft, and every other car Off.
    #[test]
    fn from_the_public_version() {
        let line = "lift=1,arm=100,from=90,until=60,gap=300,random=100,bangs=25,shifts=1,up_sound=1,up_rpm=90,up_mix=3,up_count=8,up_gap=15,down_sound=2,down_rpm=80,down_mix=1,down_count=1,down_gap=60,limiter=1,hold=1,hold_rpm=60,hard=3,hard_ms=190,launch_ms=190,turbo=1,fast=1,warm=0,sharp=0,loud=0,bang_loud=0,pop_punch=50,bang_punch=50,bang_bass=0,flames=2,flame_size=150";
        let mut file = format!("default|setup=0,{line}\n");
        for i in 0..6 {
            file += &format!("car|{i}|setup={i},{line}\nmine|{i}|setup=2,gap=70\n");
        }
        let b = Book::parse(&file);
        assert_eq!([0, 1, 2, 3, 4, 5].map(|i| b.of(&i.to_string()).preset), [OFF, HARD, CUSTOM, BAZOOKA, MID, LIGHT]);
        assert!([1, 3, 4, 5].iter().all(|i| {
            let c = b.of(&i.to_string());
            c == c.choose(c.preset) && b.mine[&i.to_string()].gap == 70
        }));
        assert!(b.of("2") == Config::default().full(CUSTOM) && b.of("never") == fresh() && Book::parse(&b.text()) == b);
        // Set for every other car, it stays.
        assert_eq!(Book::parse(&format!("default|setup=1,{line}\n")).of("never").preset, HARD);
    }
    #[test]
    fn either_the_torch_or_the_pops() {
        let mut b = Book::default();
        let with = |c: Config, lift, on| Config { lift, torch: Torch { on, ..c.torch }, ..c };
        let is = |c: Config| (c.lift, c.torch.on);
        let start = with(Config { preset: CUSTOM, ..Config::default().choose(HARD) }, true, false);
        b.set("car", start);
        let torch = b.edit("car", start, with(start, true, true)).0;
        assert_eq!(is(torch), (false, true), "the torch switched on");
        let pops = b.edit("car", torch, with(torch, true, true)).0;
        assert_eq!(is(pops), (true, false), "the pops switched on");
        assert_eq!(is(b.edit("car", pops, with(pops, false, false)).0), (false, false), "none is fine");
        // The torch on a preset starts a new Custom setup without the pops.
        let stock = Config::default().choose(HARD);
        b.set("other", stock);
        assert_eq!(is(b.edit("other", stock, with(stock, true, true)).0), (false, true));
        assert_eq!(is(b.edit("car", torch, Config { gap: 200, ..torch }).0), (false, true), "another setting changes neither");
        // Files from before.
        let rpm = |n: i64| kept(&write(&Config { torch: Torch { on: true, rpm: n, ..Torch::default() }, ..start }).replace(",torch_bang=1", "")).torch.bang;
        let flames = |size| kept(&write(&Config { torch: Torch { size, ..Torch::default() }, ..start }).replace(",torch_flames=2", "")).torch.flames;
        assert_eq!([30, 100, 160, 215].map(flames), [1, 2, 2, 3], "as many as before");
        assert_eq!((rpm(55), rpm(0)), (ALWAYS, Torch::default().bang), "the bang at those revs is kept");
        let old = |flames| {
            let both = write(&Config { flames, ..with(start, true, true) });
            let b = Book::parse(&format!("default|{both}\npage|car|{both}\ncar|car|{both}\nmine|car|{both}\n"));
            // The page itself still says both. Taken for a change, it would switch the torch off.
            assert_eq!(b.page.clone().map(|p| is(p.1)), Some((true, true)));
            assert!(is(b.of("")) == is(b.of("car")) && is(b.mine["car"]) == is(b.of("car")));
            is(b.of("car"))
        };
        assert!(old(ALL_FLAMES) == (false, true) && old(NO_FLAMES) == (true, false));
    }
    /// The player: "as default it reads the game data, but I can fine tune it", "since I want to make a few presets for the cars".
    #[test]
    fn where_the_flames_are_belongs_to_the_car() {
        let mut b = Book::default();
        let fit = Fit { down: 6, side: -10, back: 4, out: 3, up: -2 };
        let start = Config::default().choose(HARD);
        b.set("a", start);
        b.set("b", Config { preset: CUSTOM, gap: 200, ..start });
        let (new, lost) = b.edit("a", start, Config { fit, ..start });
        assert!(new == Config { fit, ..start } && lost.is_none(), "still on its preset");
        assert_eq!((b.of("a").fit, b.of("b").fit, b.of("").fit), (fit, Fit::default(), Fit::default()));
        // Whatever preset comes and goes, and with another setting changed.
        for preset in [OFF, BAZOOKA, CUSTOM, MID, HARD] {
            let old = b.of("a");
            assert_eq!(b.edit("a", old, Config { preset, ..old }).0.fit, fit, "{preset}");
        }
        let old = b.of("a");
        assert!(b.edit("a", old, Config { gap: 100, ..old }).0.fit == fit && b.of("a").preset == CUSTOM);
        // Its setup for every other car: without it.
        b.set("", b.of("a"));
        assert!(b.of("c").gap == 100 && b.of("c").fit == Fit::default());
        // A car that has no settings of its own doesn't get any by it.
        let old = b.of("c");
        b.edit("c", old, Config { fit, ..old });
        assert!(!b.own("c") && b.of("c") == Config { fit, ..old });
        let back = Book::parse(&b.text());
        assert!(back == b && back.of("c").fit == fit && b.text().matches("fit_down=").count() == 2, "{}", b.text());
        b.forget("a");
        assert_eq!(b.of("a").fit, fit, "forgetting the settings doesn't move its pipes");
        b.place("a", Fit::default());
        assert!(!b.text().contains("fit|a|"));
    }
    #[test]
    fn a_new_preset_has_the_cars_name() {
        let mut b = Book::default();
        // The player's cars.
        let cars = [
            (0xd71b_36a1_bd18_a62c, "Coquette"),
            (0x006f_b871_5d52_8cae, "Buffalo"),
            (0x89a0_fb6c_8537_830e, "Gauntlet Custom"),
            (0xd13c_8787_9edb_ae35, "Comet"),
            (0xd3a1_9cec_e719_c563, "Elegy"),
            (0xd8ad_81c9_4214_c243, "FR36"),
        ];
        for (model, name) in cars {
            assert_eq!(b.suggestion(&key(model, "BOB  RU")), name);
        }
        // The second and third from the same model; a gap is filled; upper and lower case are the same name.
        let who = key(cars[0].0, "BOB  RU");
        b.keep(SAVED, "coquette", &who);
        assert_eq!(b.suggestion(&who), "Coquette 2");
        b.keep(SAVED + 1, "Coquette 2", &who);
        assert_eq!((b.suggestion(&who), b.suggestion(&key(cars[4].0, ""))), ("Coquette 3".into(), "Elegy".into()));
        b.remove(SAVED);
        assert_eq!(b.suggestion(&who), "Coquette");
        // On foot, or a car nobody has a name for.
        assert_eq!((b.suggestion(""), b.suggestion(&key(1, "BOB  RU"))), ("Custom 1".into(), "Custom 1".into()));
        // Every one of them fits, with a number too, and can be in the file.
        for v in VEHICLES {
            let name = model_name(&key(v.key, "")).unwrap();
            assert!(!name.is_empty() && name.len() + 3 <= crate::desk::LONGEST && name.is_ascii() && !name.contains(['|', '\n']), "{} -> {name}", v.name);
            assert!(!name.starts_with('\'') && v.name.contains(name), "{} -> {name}", v.name);
        }
    }
    #[test]
    fn a_preset_of_ones_own() {
        let mut b = Book::default();
        let fit = Fit { down: 6, ..Fit::default() };
        let mine =
            Config { preset: CUSTOM, gap: 200, torch: Torch { on: true, bright: 10, ..Torch::default() }, lift: false, ..Config::default().choose(HARD) };
        b.set("a", mine);
        b.place("a", fit);
        let theirs = Config { gap: 90, ..mine };
        b.set("b", theirs);
        // Saved in one car, chosen in another: all of it but where the flames are.
        let slot = SAVED + 2;
        assert_eq!(b.keep(slot, "Skyline", "a"), Config { preset: slot, fit, ..mine });
        let old = b.of("b");
        assert_eq!(b.edit("b", old, Config { preset: slot, ..old }), (Config { preset: slot, ..mine }, None));
        // An empty one can't be chosen.
        let old = b.of("b");
        assert_eq!(b.edit("b", old, Config { preset: SAVED, ..old }).0, old);
        assert!(b.has(slot) && !b.has(SAVED) && b.has(BAZOOKA));
        // The file, with the settings of today and a name with everything a name can have.
        b.rename(slot, "A & B_1-2.5!+");
        let back = Book::parse(&b.text());
        assert!(back == b && back.name(slot) == Some("A & B_1-2.5!+"), "{}", b.text());
        // Changed in one car it's that car's Custom, and the preset is as it was.
        let old = b.of("a");
        let (new, _) = b.edit("a", old, Config { gap: 300, ..old });
        assert!(new.preset == CUSTOM && new.gap == 300 && b.of("b").gap == 200);
        // Saved over: every car on it has the new one.
        b.keep(slot, "Skyline", "a");
        assert!(b.of("b") == Config { preset: slot, gap: 300, ..mine } && b.of("a").preset == slot && b.of("a").fit == fit);
        // For every other car, too.
        b.set("", b.of("b"));
        assert_eq!(b.of("c").preset, slot);
        // Back to Custom: what it had before.
        let old = b.of("b");
        assert_eq!(b.edit("b", old, Config { preset: CUSTOM, ..old }).0, theirs);
        let old = b.of("b");
        b.edit("b", old, Config { preset: slot, ..old });
        // Reset: the default settings, its name and the cars on it stay.
        let mut r = Book::parse(&b.text());
        r.reset(slot);
        assert!(r.of("b") == Config { preset: slot, ..fresh() } && r.name(slot) == Some("Skyline") && r.of("c") == r.of("b"));
        assert!(r.of("a").fit == fit && Book::parse(&r.text()) == r);
        // Deleted: cars with a setup of their own have that again, the others keep what they had.
        b.remove(slot);
        assert_eq!((b.of("b"), b.of("c")), (theirs, Config { preset: CUSTOM, gap: 300, ..mine }));
        assert!(b.name(slot).is_none() && Book::parse(&b.text()) == b);
        // A file that lost it.
        let lost = Book::parse(&format!("car|x|{}\n", write(&Config { preset: slot, ..mine })));
        assert_eq!(lost.of("x"), mine);
    }
    #[test]
    fn every_preset_fits_the_page() {
        for p in OFF..=CUSTOM {
            let c = Config::default().choose(p);
            assert_eq!(config(values(&c)), c);
            for (v, f) in values(&c).iter().zip(&FIELDS) {
                assert!((v - f.1) % f.3 == 0 && (f.1..=f.2).contains(v), "{} {v}", f.0);
            }
        }
    }
    /// The bang chance went in steps of 1 up to 0.13.0.
    #[test]
    fn values_between_two_steps() {
        let bangs = |n: i64| Book::parse(&format!("car|a|preset=4,from=90,up=4,bangs={n}\n")).of("a").bangs;
        assert_eq!([0, 2, 3, 18, 41, 63, 98, 100, 300].map(bangs), [0, 0, 5, 20, 40, 65, 100, 100, 100]);
    }
    #[test]
    fn plates() {
        assert_eq!(plate(b"BOB  RU\0").as_deref(), Some("BOB  RU"));
        assert_eq!(plate(b" ab 12 \0").as_deref(), Some("AB 12"));
        assert_eq!((plate(b"\0\0"), plate(b"        "), plate(b"A\x01B")), (None, None, None));
        assert_eq!(key(0xd3a1_9cec_e719_c563, "BOB  RU"), "d3a19cece719c563__BOB  RU");
    }
}
