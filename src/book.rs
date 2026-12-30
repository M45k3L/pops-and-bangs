//! Each exact car's (model and plate) own settings, and the ones every other car uses. No title code.
//!
//! The file has a line each: `default|…`, `page|<who>|…` (what the settings page showed last), `car|<model>__<plate>|…` and
//! `mine|<who>|…` (the Custom setup of a car that is on another preset now), with `<key>=<value>` separated by commas.

use crate::pops::{CUSTOM, Config, OFF, Shift};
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
    ("preset", 0, 4, 1),
    ("lift", 0, 1, 1),
    ("arm", 0, 100, 5),
    ("from", 20, 100, 5),
    ("until", 15, 90, 5),
    ("gap", 45, 1000, 5),
    ("random", 0, 100, 5),
    ("bangs", 0, 100, 1),
    ("up", 0, 4, 1),
    ("up_rpm", 20, 95, 5),
    ("up_count", 1, 20, 1),
    ("up_gap", 10, 200, 5),
    ("down", 0, 4, 1),
    ("down_rpm", 20, 95, 5),
    ("down_count", 1, 20, 1),
    ("down_gap", 10, 200, 5),
    ("limiter", 0, 1, 1),
    ("hold", 0, 1, 1),
    ("hold_rpm", 35, 95, 5),
    ("hard", 0, 3, 1),
    ("hard_ms", 40, 250, 10),
    ("launch_ms", 40, 250, 10),
    ("fast", 0, 1, 1),
    ("warm", 0, 1, 1),
    ("sharp", 0, 1, 1),
    ("bass", 0, 1, 1),
    ("loud", -12, 24, 1),
    ("bang_loud", -12, 24, 1),
    ("depth", 0, 12, 1),
    ("flames", 0, 2, 1),
    ("flame_size", 25, 250, 5),
];
pub const COUNT: usize = 31;
pub type Values = [i64; COUNT];

pub fn values(c: &Config) -> Values {
    let b = i64::from;
    [
        c.preset, b(c.lift), c.arm, c.from, c.until, c.gap, c.random, c.bangs, c.up.sound, c.up.rpm, c.up.count, c.up.gap, c.down.sound,
        c.down.rpm, c.down.count, c.down.gap, b(c.limiter), b(c.hold), c.hold_rpm, c.hard, c.hard_ms, c.launch_ms, b(c.fast), b(c.warm),
        b(c.sharp), b(c.bass), c.loud, c.bang_loud, c.depth, c.flames, c.flame_size,
    ]
}

/// Out of range: the nearest value allowed.
pub fn config(v: Values) -> Config {
    let mut v = v;
    for (v, f) in v.iter_mut().zip(&FIELDS) {
        *v = (*v).clamp(f.1, f.2);
    }
    let shift = |i: usize| Shift { sound: v[i], rpm: v[i + 1], count: v[i + 2], gap: v[i + 3] };
    Config {
        preset: v[0],
        lift: v[1] != 0,
        arm: v[2],
        from: v[3],
        until: v[4],
        gap: v[5],
        random: v[6],
        bangs: v[7],
        up: shift(8),
        down: shift(12),
        limiter: v[16] != 0,
        hold: v[17] != 0,
        hold_rpm: v[18],
        hard: v[19],
        hard_ms: v[20],
        launch_ms: v[21],
        fast: v[22] != 0,
        warm: v[23] != 0,
        sharp: v[24] != 0,
        bass: v[25] != 0,
        loud: v[26],
        bang_loud: v[27],
        depth: v[28],
        flames: v[29],
        flame_size: v[30],
    }
}

pub fn write(c: &Config) -> String {
    FIELDS.iter().zip(values(c)).map(|(f, v)| format!("{}={v}", f.0)).collect::<Vec<_>>().join(",")
}

/// Unknown or missing keys: the default's value. A preset's values are always today's.
fn read(text: &str) -> Config {
    let mut v = values(&Config::default());
    for (key, value) in text.split(',').filter_map(|p| p.split_once('=')) {
        // Up to 0.6.0 the revs a lift had to reach, now where its pops begin.
        let key = if key == "min_rpm" { "from" } else { key };
        if let (Some(i), Ok(n)) = (FIELDS.iter().position(|f| f.0 == key), value.trim().parse()) {
            v[i] = n;
        }
    }
    let mut c = config(v);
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
    if c.stock() { c.choose(c.preset) } else { c }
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
    /// Whether 0.10.0 or an older one wrote it: the settings page doesn't know today's settings yet.
    pub fn old(text: &str) -> bool {
        text.contains("|preset=") && !text.contains(",launch_ms=")
    }
    pub fn parse(text: &str) -> Self {
        let mut book = Self::default();
        for line in text.lines() {
            match line.splitn(3, '|').collect::<Vec<_>>()[..] {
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
        let back = mine.filter(|_| says.preset == CUSTOM && old.preset != CUSTOM);
        let new = if let Some(mine) = back {
            // Custom was picked: its own sound again, and on it whatever else was changed along with it.
            let mine = mine.driving(&old);
            let mut v = values(&mine);
            for (v, (was, is)) in v.iter_mut().zip(values(&old).into_iter().zip(values(&says))).skip(1) {
                if was != is {
                    *v = is;
                }
            }
            mine.edited(config(v))
        } else {
            old.edited(says)
        };
        // With the preset Off the values can be changed too.
        if new.preset == OFF && !new.sounds_like(&old) && mine.is_none_or(|m| m.sounds_like(&old)) {
            self.mine.insert(who.to_owned(), Config { preset: CUSTOM, ..new });
        }
        self.set(who, new);
        (new, mine.filter(|m| new.preset == CUSTOM && old.stock() && back.is_none() && !m.sounds_like(&new)))
    }
    pub fn forget(&mut self, who: &str) -> bool {
        self.mine.remove(who);
        self.cars.remove(who).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pops::{CUSTOM, FULL_SEND, STAGE_2};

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
        assert!(Book::old(last.lines().next().unwrap()) && !Book::old(last.lines().nth(1).unwrap()));
        assert_eq!(Book::parse("car|z|preset=2,loud=9").of("z"), Config::default().choose(STAGE_2), "a preset is today's");
        let mine = Config { hold: true, hold_rpm: 45, hard: 3, hard_ms: 40, launch_ms: 200, fast: true, ..Config::default().choose(STAGE_2) };
        b.set("c", mine);
        assert_eq!(Book::parse(&b.text()).of("c"), mine, "how the car drives isn't the preset's");
        assert_eq!(Book::parse(""), Book::default());
        assert!(!Book::old(&b.text()) && !Book::old("") && Book::old("default|preset=0,min_rpm=50,length=1700,gap=80\n"));
    }
    #[test]
    fn a_car_gets_its_own_with_its_first_change() {
        let mut b = Book::default();
        b.set("a", b.default);
        assert!(!b.own("a"));
        b.set("a", Config::default().choose(STAGE_2));
        assert!(b.own("a") && b.of("a").preset == STAGE_2 && b.of("b") == b.default);
        b.set("a", b.default);
        assert!(b.own("a"), "back to the default's values by hand stays its own");
        b.set("", Config::default().choose(FULL_SEND));
        assert!(b.of("a").preset == 0 && b.of("b").preset == FULL_SEND);
        assert!(b.forget("a") && !b.forget("a") && b.of("a").preset == FULL_SEND);
    }
    /// The player's: set up a car, try the presets, go back.
    #[test]
    fn custom_is_kept_while_other_presets_are_tried() {
        let setup = Config { preset: CUSTOM, gap: 265, random: 80, bangs: 41, loud: 12, bang_loud: 20, hold: true, hard: 3, hard_ms: 170, ..Config::default() };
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
            for preset in [FULL_SEND, STAGE_2, 1, OFF] {
                assert!(pick(&mut b, who, preset).preset == preset);
                assert_eq!(pick(&mut b, who, CUSTOM), setup, "from {preset}");
            }
            // One after the other, as the menu goes through them.
            for preset in [FULL_SEND, STAGE_2, 1, OFF, 1, STAGE_2, FULL_SEND] {
                assert!(pick(&mut b, who, preset) == setup.choose(preset) || preset == OFF);
            }
            // How the car drives is no preset's: it stays as it was set last.
            let old = b.of(who);
            assert_eq!(b.edit(who, old, Config { hard_ms: 40, ..old }), (Config { hard_ms: 40, ..old }, None));
            assert_eq!(pick(&mut b, who, CUSTOM), Config { hard_ms: 40, ..setup });
            // Another preset changed becomes Custom, and says what it replaces.
            let full = pick(&mut b, who, FULL_SEND);
            let louder = Config { preset: CUSTOM, loud: 7, ..full };
            assert_eq!(b.edit(who, full, Config { loud: 7, ..full }), (louder, Some(Config { hard_ms: 40, ..setup })));
            assert_eq!(b.edit(who, louder, Config { loud: 8, ..louder }), (Config { loud: 8, ..louder }, None), "once");
            pick(&mut b, who, 1);
            assert_eq!(pick(&mut b, who, CUSTOM).loud, 8);
            assert_eq!(b.of("other").gap, 500);
        }
        // Without a setup Custom starts from what was on, and with Off the values can be changed.
        let mut b = Book::default();
        b.set("a", Config::default().choose(FULL_SEND));
        assert_eq!(pick(&mut b, "a", CUSTOM), Config { preset: CUSTOM, ..Config::default().choose(FULL_SEND) });
        let off = pick(&mut b, "a", OFF);
        b.edit("a", off, Config { gap: 700, ..off });
        pick(&mut b, "a", STAGE_2);
        assert_eq!(pick(&mut b, "a", CUSTOM).gap, 700);
        // In the launcher Custom and a value can change together.
        let mild = pick(&mut b, "a", 1);
        let both = b.edit("a", mild, Config { preset: CUSTOM, loud: 9, ..mild }).0;
        assert_eq!((both.gap, both.loud, both.bangs), (700, 9, 35));
        // A car that followed the default keeps what it had, and forgetting a car forgets that too.
        let mut b = Book::default();
        b.set("", setup);
        assert_eq!((pick(&mut b, "a", 1).preset, pick(&mut b, "a", CUSTOM)), (1, setup));
        pick(&mut b, "a", 1);
        assert!(b.forget("a") && !b.text().contains("mine|a"));
        // Files from before.
        let was = Book::parse("car|a|preset=4,from=90,up=4,gap=350,bang_loud=21,launch_ms=190\n");
        assert_eq!(was.mine.get("a"), Some(&was.of("a")));
        assert!(!was.text().contains("mine|"), "only when it isn't on");
    }
    #[test]
    fn every_preset_fits_the_page() {
        for p in 0..=4 {
            let c = Config::default().choose(p);
            assert_eq!(config(values(&c)), c);
            for (v, f) in values(&c).iter().zip(&FIELDS) {
                assert!((v - f.1) % f.3 == 0 && (f.1..=f.2).contains(v), "{} {v}", f.0);
            }
        }
    }
    #[test]
    fn plates() {
        assert_eq!(plate(b"BOB  RU\0").as_deref(), Some("BOB  RU"));
        assert_eq!(plate(b" ab 12 \0").as_deref(), Some("AB 12"));
        assert_eq!((plate(b"\0\0"), plate(b"        "), plate(b"A\x01B")), (None, None, None));
        assert_eq!(key(0xd3a1_9cec_e719_c563, "BOB  RU"), "d3a19cece719c563__BOB  RU");
    }
}
