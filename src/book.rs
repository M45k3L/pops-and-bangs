//! Each exact car's (model and plate) own settings, and the ones every other car uses. No title code.
//!
//! The file has a line each: `default|…`, `page|<who>|…` (what the settings page showed last), `car|<model>__<plate>|…` and
//! `mine|<who>|…` (the Custom setup of a car that is on another preset now), with `<key>=<value>` separated by commas.

use crate::pops::{ALL_FLAMES, BANG_FLAMES, CUSTOM, Config, FULL_SEND, OFF, Shift};
use std::collections::BTreeMap;

#[derive(Default, Debug, PartialEq)]
pub struct Book {
    pub default: Config,
    cars: BTreeMap<String, Config>,
    /// Each car's Custom setup (empty: the default's), also while another preset is on.
    mine: BTreeMap<String, Config>,
    /// Whose settings the page showed last (empty: the default's), and what it said.
    pub page: Option<(String, Config)>,
}

/// Every setting, in the menu's order: its key, its smallest, largest and step (0 to 1: a switch).
pub const FIELDS: [(&str, i64, i64, i64); COUNT] = [
    ("setup", 0, 5, 1),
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
    ("pop_punch", 0, 100, 5),
    ("bang_punch", 0, 100, 5),
    ("bang_bass", 0, 100, 10),
    ("flames", 0, 2, 1),
    ("flame_size", 25, 250, 5),
];
pub const COUNT: usize = 36;
pub type Values = [i64; COUNT];

pub fn values(c: &Config) -> Values {
    let b = i64::from;
    [
        c.preset, b(c.lift), c.arm, c.from, c.until, c.gap, c.random, c.bangs, b(c.shifts), c.up.sound, c.up.rpm, c.up.mix, c.up.count, c.up.gap,
        c.down.sound, c.down.rpm, c.down.mix, c.down.count, c.down.gap, b(c.limiter), b(c.hold), c.hold_rpm, c.hard, c.hard_ms, c.launch_ms, b(c.turbo),
        b(c.fast), b(c.warm), b(c.sharp), c.loud, c.bang_loud, c.pop_punch, c.bang_punch, c.bang_bass, c.flames, c.flame_size,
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
        pop_punch: v[31],
        bang_punch: v[32],
        bang_bass: v[33],
        flames: v[34],
        flame_size: v[35],
    }
}

pub fn write(c: &Config) -> String {
    FIELDS.iter().zip(values(c)).map(|(f, v)| format!("{}={v}", f.0)).collect::<Vec<_>>().join(",")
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
            "preset" => "setup",
            _ => key,
        };
        if let (Some(i), Ok(n)) = (FIELDS.iter().position(|f| f.0 == name), value.trim().parse::<i64>()) {
            // Up to 0.14.2 there were two more presets, 1 and 2: a car on one keeps its sound as Custom.
            v[i] = if key == "preset" { usize::try_from(n).ok().and_then(|n| [OFF, CUSTOM, CUSTOM, FULL_SEND].get(n).copied()).unwrap_or(CUSTOM) } else { n };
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

pub fn key(model: u64, plate: &str) -> String {
    format!("{model:016x}__{plate}")
}

impl Book {
    /// Whether 0.14.5 or an older one wrote it: the settings page doesn't know today's settings and presets yet.
    pub fn old(text: &str) -> bool {
        text.contains('|') && !text.contains(",shifts=")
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
                ["default", v] => book.default = read(v),
                ["page", who, v] => book.page = Some((who.to_owned(), read(v))),
                ["car", who, v] if !who.is_empty() => {
                    book.cars.insert(who.to_owned(), read(v));
                }
                ["mine", who, v] => {
                    book.mine.insert(who.to_owned(), Config { preset: CUSTOM, ..read(v) });
                }
                _ => {}
            }
        }
        // A car on a preset that is gone goes back to its own setup, if it has one.
        for who in gone {
            if let Some(mine) = book.mine.get(who).copied() {
                if who.is_empty() { book.default = mine } else { _ = book.cars.insert(who.to_owned(), mine) }
            }
        }
        // Where Custom is on that is the setup.
        for (who, c) in book.cars.iter().filter(|c| c.1.preset == CUSTOM) {
            book.mine.insert(who.clone(), *c);
        }
        if book.default.preset == CUSTOM {
            book.mine.insert(String::new(), book.default);
        }
        book
    }
    pub fn text(&self) -> String {
        let mut out = format!("default|{}\n", write(&self.default));
        if let Some((who, c)) = &self.page {
            out += &format!("page|{who}|{}\n", write(c));
        }
        for (who, c) in &self.cars {
            out += &format!("car|{who}|{}\n", write(c));
        }
        for (who, c) in &self.mine {
            let on = if who.is_empty() { Some(&self.default) } else { self.cars.get(who) };
            if on != Some(c) {
                out += &format!("mine|{who}|{}\n", write(c));
            }
        }
        out
    }
    /// The settings for `who` (empty: no car).
    pub fn of(&self, who: &str) -> Config {
        *self.cars.get(who).unwrap_or(&self.default)
    }
    pub fn own(&self, who: &str) -> bool {
        self.cars.contains_key(who)
    }
    /// A change on the page: the car's own from now on, or the default's without a car.
    pub fn set(&mut self, who: &str, c: Config) {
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
        if old.preset == CUSTOM {
            self.mine.insert(who.to_owned(), old);
        }
        let mine = self.mine.get(who).copied();
        // Custom was picked: the car's own setup again, or Full Send's to start from. Full Send switched off goes altogether,
        // its launch control and fast shifts too.
        let back = match says.preset {
            CUSTOM if old.preset != CUSTOM => {
                mine.or_else(|| (old == Config::default()).then(|| Config { preset: CUSTOM, ..Config::default().choose(FULL_SEND) }))
            }
            OFF if old.stock() => Some(Config { preset: OFF, ..mine.unwrap_or_default() }),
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
            back.edited(config(v))
        } else {
            old.edited(says)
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
    use crate::pops::{BANG_POPS, BANGS, BOMBA, BRAP, DSG, FULL_SEND, MID, NO_FLAMES, ONE_BANG, OWN, POPS, SOFT};

    #[test]
    fn the_file_comes_back_as_it_was() {
        let mut b = Book::default();
        b.set("", Config { gap: 60, ..Config::default() });
        b.set("a__X", Config::default().choose(FULL_SEND));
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
        let six = Book::parse("default|preset=0,min_rpm=50,until=35,up=3\ncar|a|preset=4,min_rpm=70,until=50,up=4\ncar|b|preset=4,min_rpm=40,until=60,up=4\ncar|c|preset=3,min_rpm=40,until=25,up=4\n");
        assert_eq!((six.default, six.of("a").from, six.of("a").until), (Config::default(), 70, 50), "0.6.0's: the numbers stay");
        assert_eq!((six.of("b").from, six.of("b").until, six.of("c")), (100, 60, Config::default().choose(FULL_SEND)));
        assert_eq!((five.gap, five.random, five.bangs, five.up.rpm), (115, 25, 100, 85), "0.5.0's: as uneven as it was");
        let nine = "car|a|preset=4,from=90,until=60,up=4,loud=12,depth=8\ncar|b|preset=4,from=90,up=4,loud=12,bang_loud=-3,depth=8\n";
        let both = |who: &str| (Book::parse(nine).of(who).loud, Book::parse(nine).of(who).bang_loud);
        assert_eq!((both("a"), both("b")), ((12, 12), (12, -3)), "0.9.1's: bangs stay as loud as they were");
        assert!(Book::old("default|preset=0,lift=1,from=100,until=35,loud=0,depth=4\n"));
        let ten = Book::parse("car|a|preset=4,from=90,up=4,limiter=0,launch=1,hold=1,hold_rpm=60,hard=2,hard_ms=60,loud=12,bang_loud=21\n").of("a");
        assert_eq!((ten.limiter, ten.hold, ten.hold_rpm, ten.hard, ten.hard_ms, ten.bang_loud), (false, true, 60, 2, 60, 21), "0.9.3's, which had a switch more");
        let last = "car|a|preset=4,from=90,up=4,hard=3,hard_ms=190,bang_loud=21\ncar|b|preset=4,from=90,up=4,hard=3,hard_ms=40,launch_ms=170,bang_loud=21\n";
        let both = |who: &str| (Book::parse(last).of(who).hard_ms, Book::parse(last).of(who).launch_ms);
        assert_eq!((both("a"), both("b")), ((190, 190), (40, 170)), "0.10.0's: launch control stays as fast as it was");
        assert!(last.lines().all(Book::old));
        assert_eq!(Book::parse("car|z|setup=1,loud=9").of("z"), Config::default().choose(FULL_SEND), "a preset is today's");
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
        b.set("", Config::default().choose(FULL_SEND));
        assert!(b.of("a").preset == 0 && b.of("b").preset == FULL_SEND);
        assert!(b.forget("a") && !b.forget("a") && b.of("a").preset == FULL_SEND);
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
            for preset in [FULL_SEND, BOMBA, MID, SOFT, OFF] {
                assert!(pick(&mut b, who, preset).preset == preset);
                assert_eq!(pick(&mut b, who, CUSTOM), setup, "from {preset}");
            }
            // One after the other, as the menu goes through them.
            for preset in [FULL_SEND, BOMBA, OFF, MID, SOFT, BOMBA, FULL_SEND] {
                assert_eq!(pick(&mut b, who, preset), setup.choose(preset), "Off is the setup, silent");
            }
            // Another preset changed becomes Custom, and says what it replaces.
            let full = pick(&mut b, who, FULL_SEND);
            let louder = Config { preset: CUSTOM, loud: 7, ..full };
            assert_eq!(b.edit(who, full, Config { loud: 7, ..full }), (louder, Some(setup)));
            assert_eq!(b.edit(who, louder, Config { loud: 8, ..louder }), (Config { loud: 8, ..louder }, None), "once");
            pick(&mut b, who, FULL_SEND);
            assert_eq!(pick(&mut b, who, CUSTOM).loud, 8);
            assert_eq!(b.of("other").gap, 500);
        }
        // Without a setup Custom starts from what was on, and with Off the values can be changed.
        let mut b = Book::default();
        b.set("a", Config::default().choose(FULL_SEND));
        assert_eq!(pick(&mut b, "a", CUSTOM), Config { preset: CUSTOM, ..Config::default().choose(FULL_SEND) });
        let off = pick(&mut b, "a", OFF);
        b.edit("a", off, Config { gap: 700, ..off });
        pick(&mut b, "a", FULL_SEND);
        assert_eq!(pick(&mut b, "a", CUSTOM).gap, 700);
        // In the launcher Custom and a value can change together.
        let full = pick(&mut b, "a", FULL_SEND);
        let both = b.edit("a", full, Config { preset: CUSTOM, loud: 9, ..full }).0;
        assert_eq!((both.gap, both.loud, both.bangs), (700, 9, 25));
        // A car nothing was set for: Custom starts as Full Send, and Off after Full Send leaves nothing of it on.
        let full = Config::default().choose(FULL_SEND);
        assert!(pick(&mut b, "new", CUSTOM) == Config { preset: CUSTOM, ..full });
        assert!(pick(&mut b, "tried", FULL_SEND) == full && pick(&mut b, "tried", OFF) == Config::default() && !b.mine.contains_key("tried"));
        // A car that followed the default keeps what it had, and forgetting a car forgets that too.
        let mut b = Book::default();
        b.set("", setup);
        assert_eq!((pick(&mut b, "a", OFF).preset, pick(&mut b, "a", CUSTOM)), (OFF, setup));
        pick(&mut b, "a", FULL_SEND);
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
        let was = format!("default|preset=0,up=3\npage|m|preset=1,up=0,gap=110\ncar|m|preset=1,up=0,gap=110\ncar|n|preset=2,up=3,gap=80\ncar|f|preset=3,up=4,gap=60\ncar|p|preset=4,{player}\nmine|n|preset=4,up=1,gap=500\n");
        let b = Book::parse(&was);
        let full = Config::default().choose(FULL_SEND);
        assert!(Book::old(&was) && !Book::old(&b.text()) && b.default == Config::default());
        assert_eq!((b.of("m").preset, b.of("m").gap, b.of("n").preset, b.of("n").gap), (CUSTOM, 110, CUSTOM, 500), "its sound, or its own setup");
        assert_eq!((b.of("f"), b.of("p")), (full, Config { preset: CUSTOM, loud: 7, bang_loud: 19, bang_bass: 40, ..full }), "Full Send is the player's setup, with the sound they found just right");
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
    /// The player: "set my custom preset as 'bomba'", "now current custom set as 'mid'", then 'soft'. Their setups as they were in the file.
    #[test]
    fn the_players_own_presets() {
        // "in bomba preset, change the hardcut from launch control to both".
        let bomba = "lift=1,arm=100,from=90,until=40,gap=300,random=100,bangs=35,shifts=1,up_sound=1,up_rpm=90,up_mix=3,up_count=8,up_gap=15,down_sound=3,down_rpm=65,down_mix=0,down_count=1,down_gap=60,limiter=1,hold=1,hold_rpm=60,hard=3,hard_ms=80,launch_ms=210,turbo=0,blow_loud=-2,fast=1,warm=0,sharp=0,loud=12,bang_loud=0,pop_punch=50,bang_punch=50,bang_bass=20,flames=2,flame_size=120";
        let mid = "lift=1,arm=100,from=90,until=60,gap=505,random=90,bangs=10,shifts=1,up_sound=3,up_rpm=80,up_mix=0,up_count=1,up_gap=15,down_sound=3,down_rpm=80,down_mix=0,down_count=1,down_gap=15,limiter=1,hold=1,hold_rpm=60,hard=2,hard_ms=80,launch_ms=220,turbo=0,blow_loud=0,fast=0,warm=0,sharp=0,loud=3,bang_loud=0,pop_punch=50,bang_punch=50,bang_bass=0,flames=2,flame_size=150";
        let soft = "lift=1,arm=100,from=90,until=60,gap=505,random=90,bangs=0,shifts=1,up_sound=3,up_rpm=80,up_mix=0,up_count=1,up_gap=15,down_sound=3,down_rpm=80,down_mix=0,down_count=1,down_gap=15,limiter=1,hold=0,hold_rpm=60,hard=1,hard_ms=160,launch_ms=220,turbo=0,blow_loud=0,fast=0,warm=0,sharp=0,loud=3,bang_loud=0,pop_punch=50,bang_punch=50,bang_bass=0,flames=2,flame_size=150";
        for (preset, name, was) in [(BOMBA, "Bomba", bomba), (MID, "Mid", mid), (SOFT, "Soft", soft)] {
            let b = Book::parse(&format!("car|a|setup=2,{was}\ncar|b|setup={preset},{was}\ncar|c|setup={preset},lift=0\n"));
            let its = Config::default().choose(preset);
            assert_eq!((b.of("a"), b.of("b"), b.of("c")), (Config { preset: CUSTOM, ..its }, its, its), "{name}");
            assert_eq!(Book::parse(&b.text()), b);
            assert_eq!(its.edited(Config { gap: 200, ..its }), Config { preset: CUSTOM, gap: 200, ..its });
            assert_eq!((its.edited(Config { preset: FULL_SEND, ..its }), crate::rows::PRESETS[preset as usize]), (Config::default().choose(FULL_SEND), name));
        }
    }
    #[test]
    fn every_preset_fits_the_page() {
        for p in OFF..=SOFT {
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
