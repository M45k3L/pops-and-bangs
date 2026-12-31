//! The settings' names, help and order, for the settings page and the menu. No title code.

use crate::book::{COUNT, FIELDS, Values, config};
use crate::menu::Cell;
use crate::pops::{Config, OWN};

pub const PRESETS: [&str; 6] = ["Off", "Full Send", "Custom", "Bomba", "Mid", "Soft"];
pub const FLAMES: [&str; 3] = ["Off", "Bangs only", "All"];

pub const HARD: [&str; 4] = ["Off", "Rev limiter", "Launch control", "Both"];
pub const SHIFTS: [&str; 4] = ["Off", "DSG brap", "Single bang", "Custom"];
pub const MIXES: [&str; 4] = ["Pops", "Bangs", "Bang + pops", "Brap"];

/// The names of a setting's values, if it's a list.
pub fn list(key: &str) -> Option<&'static [&'static str]> {
    match key {
        "setup" => Some(&PRESETS),
        "flames" => Some(&FLAMES),
        "up_sound" | "down_sound" => Some(&SHIFTS),
        "up_mix" | "down_mix" => Some(&MIXES),
        "hard" => Some(&HARD),
        _ => None,
    }
}

/// Label and help for each of `book::FIELDS`. The menu shows all of it, the launcher's page what `brief` says.
pub const ROWS: [(&str, &str); COUNT] = [
    ("Preset", "For the car you're in. Full Send: loud, deep bangs, a DSG brap, launch control, a hard cut and fast shifts. Bomba: longer lift-offs, louder pops, a faster hard cut on the limiter. Mid: a few pops, rare bangs, one pop on each shift. Soft: like Mid, without bangs and launch control. Custom: this car's own setup, kept while you try the others. Changing any setting makes it Custom."),
    ("On lift-off", "Pop while you are off the accelerator and the revs are between the two levels below."),
    ("Throttle to arm (%)", "How far you have to press the accelerator before letting go of it pops. Press less and the lift-off stays silent. 0: any touch. 100: only after full throttle."),
    ("Lift-off pops from (% RPM)", "Upper end, in percent of redline. Let go above it and the pops wait until the revs are down to this; let go below it and they start right away. 100: always right away."),
    ("Lift-off pops until (% RPM)", "Lower end, in percent of redline: below it the pops stop. The two push each other along, so this one is always the lower."),
    ("Pop spacing (ms)", "Average time between pops on lift-offs. On the rev limiter and in launch control the lengths under Limiter & launch set it instead. 50: a rattle. 150: quick. 400 and up: single, separate hits."),
    ("Random spacing (%)", "How uneven that is. 0: like a metronome. 25: natural. 100: anything from right after each other to twice the spacing. Gear changes stay exact."),
    ("Bang chance (%)", "How often one of those pops is a loud bang instead. 100: every pop. Gear changes have their own setting."),
    ("Shift sounds", "Upshift and downshift sounds together. Off: gear changes are silent, and what you picked below is kept."),
    ("Upshift sound", "What you hear when you change up under power. DSG brap: eight pops that melt into one sound. Single bang: one hard hit. Custom: your own, made with the three Custom settings below."),
    ("Upshift from RPM (%)", "How high the engine must rev for an upshift to be heard, in percent of redline."),
    ("Custom upshift mix", "What a Custom upshift is made of: pops, bangs, a bang and then pops, or a brap."),
    ("Custom upshift pops", "How many pops or bangs a Custom upshift fires. A brap needs about 6 to 12."),
    ("Custom upshift spacing (ms)", "Time from one to the next. 10 to 25 melts them together, from 50 you hear each one."),
    ("Downshift sound", "What you hear when you change down, with or without the accelerator. DSG brap: eight pops that melt into one sound. Single bang: one hard hit. Custom: your own, made with the three Custom settings below."),
    ("Downshift from RPM (%)", "How high the engine must rev for a downshift to be heard, in percent of redline."),
    ("Custom downshift mix", "What a Custom downshift is made of: pops, bangs, a bang and then pops, or a brap."),
    ("Custom downshift pops", "How many pops or bangs a Custom downshift fires. A brap needs about 6 to 12."),
    ("Custom downshift spacing (ms)", "Time from one to the next. 10 to 25 melts them together, from 50 you hear each one."),
    ("On the rev limiter", "Pops and bangs whenever the engine is on its limiter: driving, drifting, in a burnout or on the handbrake. With an upshift sound on, a straight pull waits 1.5 seconds first, to keep the shift clean."),
    ("Launch control", "Handbrake + accelerator at a standstill holds the RPM below, with pops. Let go of the handbrake to launch. Hold the brake too to rev to the limiter instead. Kerosene's own goes first."),
    ("Launch RPM (%)", "Where launch control holds the engine, in percent of redline."),
    ("Hard cut", "The fuel is cut again and again, so the revs bounce and every bounce pops, each as fast as set below. Off: the game's own limiter, and launch control keeps the revs still (controller only)."),
    ("Rev limiter length (ms)", "Hard cut on the rev limiter: time from one bounce to the next, for the engine and the pops alike. 40: a fast rattle, 25 a second. 100: 10 a second. 250: slow and deep."),
    ("Launch control length (ms)", "The same for launch control: how fast the revs bounce and pop while the handbrake holds the car."),
    ("Turbo in launch control", "The turbo or supercharger spools up while launch control holds the car. With the hard cut on, it dips on every bounce. Only in cars that have one, from the factory or fitted."),
    ("Fast shifts", "The automatic changes gear at once under power instead of pausing. Works with the preset Off too. If Kerosene drives this car's gearbox, use its Fast Shifts instead."),
    ("Needs heat", "Pop only after hard driving, more the harder you drive. Off: every time."),
    ("Sharp crackles", "Only for the original game pop: its crackles sound thinner and brighter."),
    ("Pop loudness (dB)", "How loud pops and crackles are. Bangs have their own setting, and the DSG brap always stays the same."),
    ("Bang loudness (dB)", "The same for bangs alone. At the same number a bang is clearly louder than a pop. From about 8 on the hit itself is as loud as it gets, and what grows is mostly its echo."),
    ("Pop punch (%)", "How hard pops and crackles hit. 0: soft and muffled. 50: as they were made. 100: a hard, sharp crack. How loud they are is set above."),
    ("Bang punch (%)", "How hard bangs hit. 0: soft and muffled. 50: as they were made. 100: raw and hard."),
    ("Bang bass (%)", "A deep thump under every bang. 0: none. 100: you feel it more than you hear the bang."),
    ("Flames", "Which sounds also shoot a flame out of the exhausts. All: each has its own, a short flash for a crackle, a flame for a pop, a big one for a bang. Bangs only: just the loud bangs. Off: sound without flames. They have the colour of the exhaust flames fitted in the mod shop."),
    ("Flame size (%)", "All flames together. Bangs always get the biggest one, crackles the smallest."),
];

/// The launcher measures these for its whole width but writes them in a narrow column, so a text that needs a second line there
/// pushes the settings into the README. One line is about this many letters.
#[cfg(test)]
const LINE: usize = 86;
/// Help that fits, for those whose own doesn't.
const BRIEF: [(&str, &str); 22] = [
    ("setup", "Ready-made setups, and Custom: this car's own, kept while you try the others."),
    ("arm", "How far to press the accelerator before letting go pops. 0: any touch. 100: full."),
    ("from", "Upper end: above it the pops wait until the revs are down to it."),
    ("until", "Lower end: below it the pops stop. Always lower than the one above."),
    ("gap", "Average time between pops on lift-offs. 50: a rattle. 400 and up: single hits."),
    ("random", "How uneven that is. 0: like a metronome. 25: natural. 100: anything goes."),
    ("bangs", "How many of those pops are loud bangs instead. 100: all of them."),
    ("up_sound", "Changing up under power. Custom: your own, made with the three settings below."),
    ("down_sound", "Changing down. Custom: your own, made with the three settings below."),
    ("limiter", "Pops whenever the engine is on its limiter: driving, drifting, burnouts, handbrake."),
    ("hold", "Handbrake + accelerator holds the RPM below, with pops. Let go of the handbrake to go."),
    ("hard", "Where the revs bounce, with a pop on every bounce, as fast as set below."),
    ("hard_ms", "Time between bounces on the rev limiter. 40: a fast rattle. 250: slow and deep."),
    ("launch_ms", "Time between bounces in launch control. 40: a fast rattle. 250: slow and deep."),
    ("turbo", "Whines as it spools up on the launch. Only in cars with a turbo or supercharger."),
    ("fast", "The automatic changes gear at once under power. Works with the preset Off too."),
    ("loud", "Of pops and crackles. The DSG brap always stays the same."),
    ("bang_loud", "Of bangs alone. From about 8 on mostly the echo grows."),
    ("pop_punch", "How hard they hit. 0: soft and muffled. 50: as made. 100: a hard, sharp crack."),
    ("shifts", "Up and down together. Off: gear changes are silent, your choices below are kept."),
    ("flames", "All: a flash for a crackle, a flame for a pop, a big one for a bang."),
    ("lift", "Pops while you are off the accelerator and the revs are between the levels below."),
];
/// The launcher's help for a row of `FIELDS`.
pub fn brief(i: usize) -> &'static str {
    BRIEF.iter().find(|b| b.0 == FIELDS[i].0).map_or(ROWS[i].1, |b| b.1)
}

/// What a number is in the menu.
fn unit(label: &str) -> &'static str {
    match label.split_once(" (").map(|l| l.1) {
        Some("ms)") => " ms",
        Some("dB)") => " dB",
        Some(_) => "%",
        None => "",
    }
}

/// The two settings all cars share, and the buttons: label and help.
pub const BACK: (&str, &str) = ("Flame distance (cm, all cars)", "Moves the flames back if a bumper or a long exhaust tip hides them.");
pub const QUIET: (&str, &str) = (
    "Quiet Kerosene's own pops (all cars)",
    "Kerosene's pops stay silent where this mod pops. Does nothing without Kerosene.",
);
pub const BANG: (&str, &str) = ("Test bang", "Play one bang. Stop with the engine running first.");
pub const LIFT: (&str, &str) = ("Test lift-off", "Play a whole lift-off with this car's settings. Pull away to stop it.");
pub const UP: (&str, &str) = ("Test upshift", "Play this car's upshift sound. Stop with the engine running first.");
pub const DOWN: (&str, &str) = ("Test downshift", "Play this car's downshift sound. Stop with the engine running first.");
pub const ALL: (&str, &str) = ("Use these settings for every other car", "Every car without its own settings then sounds like this one.");
pub const DROP: (&str, &str) = ("Forget this car's settings", "This car follows the settings for every other car again.");
pub const TIMING: (&str, &str) = ("Pop timing (ms, all cars)", "If the sound comes before or after the flame, move this until they fit.");
pub const BACK_RANGE: (i64, i64, i64) = (0, 50, 2);
pub const TIMING_RANGE: (i64, i64, i64) = (-60, 60, 5);
pub const ECHO: (&str, &str) = ("Outdoor echo (%, all cars)", "How much a pop echoes outside, in the open and off walls. 0: none. 100: natural.");
pub const ECHO_RANGE: (i64, i64, i64) = (0, 200, 10);
pub const GAME: (&str, &str) = ("Original game pop (%, all cars)", "Also plays the pop the game came with. That one echoes like in a hall. 0: off.");
pub const GAME_RANGE: (i64, i64, i64) = (0, 100, 10);

/// A row of the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    /// One of `book::FIELDS`.
    Set(&'static str),
    Press(u32),
    Back,
    Timing,
    Echo,
    Game,
    Quiet,
    /// Another of `PAGES`.
    Open(usize),
}
use Row::{Open, Press, Set};

pub struct Sheet {
    pub title: &'static str,
    /// As the first page lists it, and its help there.
    label: &'static str,
    help: &'static str,
    pub rows: &'static [Row],
}

/// The menu's pages; the first one leads to the others.
pub const PAGES: [Sheet; 7] = [
    Sheet {
        title: "POPS & BANGS",
        label: "",
        help: "",
        rows: &[Set("setup"), Open(1), Open(2), Open(3), Open(4), Open(5), Open(6)],
    },
    Sheet {
        title: "POPS",
        label: "Pops",
        help: "Lift-offs: between which RPM they pop, how close together, how random, and how many are bangs.",
        rows: &[
            Set("lift"),
            Set("arm"),
            Set("from"),
            Set("until"),
            Set("gap"),
            Set("random"),
            Set("bangs"),
            Set("warm"),
            Press(TEST_LIFT),
            Press(TEST_BANG),
        ],
    },
    Sheet {
        title: "SHIFTS",
        label: "Shifts",
        help: "What upshifts and downshifts sound like, and fast shifts.",
        rows: &[
            Set("shifts"),
            Set("fast"),
            Set("up_sound"),
            Set("up_rpm"),
            Set("up_mix"),
            Set("up_count"),
            Set("up_gap"),
            Press(TEST_UP),
            Set("down_sound"),
            Set("down_rpm"),
            Set("down_mix"),
            Set("down_count"),
            Set("down_gap"),
            Press(TEST_DOWN),
        ],
    },
    Sheet {
        title: "LIMITER & LAUNCH",
        label: "Limiter & launch",
        help: "Pops on the rev limiter, launch control with its turbo, and how fast the revs bounce.",
        rows: &[Set("limiter"), Set("hold"), Set("hold_rpm"), Set("hard"), Set("hard_ms"), Set("launch_ms"), Set("turbo")],
    },
    Sheet {
        title: "SOUND",
        label: "Sound",
        help: "How loud pops and bangs are, each on its own, and how hard, deep and sharp.",
        rows: &[Set("loud"), Set("bang_loud"), Set("pop_punch"), Set("bang_punch"), Set("bang_bass"), Row::Echo, Row::Timing, Row::Game, Set("sharp"), Press(TEST_LIFT), Press(TEST_BANG)],
    },
    Sheet {
        title: "FLAMES",
        label: "Flames",
        help: "Flashes from the exhausts: when, how big and where.",
        rows: &[Set("flames"), Set("flame_size"), Row::Back, Press(TEST_LIFT), Press(TEST_BANG)],
    },
    Sheet {
        title: "CARS",
        label: "Cars",
        help: "Use this car's settings everywhere, forget them, or quiet Kerosene's own pops.",
        rows: &[Press(FOR_ALL), Press(FORGET), Row::Quiet],
    },
];

/// Where `key` is in `FIELDS`.
pub fn field(key: &str) -> usize {
    FIELDS.iter().position(|f| f.0 == key).unwrap_or(0)
}

pub const TEST_BANG: u32 = 1;
pub const TEST_LIFT: u32 = 2;
pub const FOR_ALL: u32 = 4;
pub const FORGET: u32 = 8;
pub const TEST_UP: u32 = 16;
pub const TEST_DOWN: u32 = 32;
pub const TESTS: u32 = TEST_BANG | TEST_LIFT | TEST_UP | TEST_DOWN;

/// What can't be changed now, as it would do nothing: all about gear changes while they are off, a ready-made one's parts, and
/// what is about the title's own pop while that is off.
pub fn locked(row: Row, values: &Values, game: i64) -> bool {
    let value = |key: &str| values[field(key)];
    match row {
        Set("up_sound" | "up_rpm" | "down_sound" | "down_rpm") => value("shifts") == 0,
        Set("up_mix" | "up_count" | "up_gap") => value("shifts") == 0 || value("up_sound") != OWN,
        Set("down_mix" | "down_count" | "down_gap") => value("shifts") == 0 || value("down_sound") != OWN,
        Set("sharp") => game == 0,
        _ => false,
    }
}

/// What `sheet` of the menu shows for `values`, the flame distance, the pops' timing, echo and the title's part, and the quiet switch. With the car's `redline`, percents of
/// it are shown as RPM; 0: not known.
pub fn cells(sheet: usize, values: &Values, [back, timing, echo, game]: [i64; 4], quiet: bool, redline: f32) -> Vec<(&'static str, &'static str, Cell)> {
    let set = config(*values);
    // A ready-made gear change shows what it's made of.
    let values = &crate::book::values(&Config { up: set.up.played(), down: set.down.played(), ..set });
    let along = |v: i64, r: (i64, i64, i64)| (v - r.0) as f32 / (r.1 - r.0) as f32;
    let value = |key: &str| values[field(key)];
    let named = |key: &str| list(key).unwrap_or_default()[value(key) as usize];
    let revs = |v: i64| (v as f32 * redline / 5000.0).round() as i64 * 50;
    let signed = |v: i64| if v > 0 { format!("+{v}") } else { v.to_string() };
    let one = |row: &Row| match *row {
        Set(key) => {
            let i = field(key);
            let (f, v) = (&FIELDS[i], values[i]);
            let unit = unit(ROWS[i].0);
            let cell = match key {
                _ if list(key).is_some() => Cell::List(named(key).into()),
                _ if (f.1, f.2) == (0, 1) => Cell::Switch(v != 0),
                "from" | "until" | "up_rpm" | "down_rpm" | "hold_rpm" if redline > 0.0 => {
                    Cell::Slider(format!("{} rpm", revs(v)), along(v, (f.1, f.2, f.3)))
                }
                "loud" | "bang_loud" if v > 0 => Cell::Slider(format!("{v:+}{unit}"), along(v, (f.1, f.2, f.3))),
                _ => Cell::Slider(format!("{v}{unit}"), along(v, (f.1, f.2, f.3))),
            };
            // The value says its unit here.
            (ROWS[i].0.split(" (").next().unwrap_or(ROWS[i].0), ROWS[i].1, cell)
        }
        Open(to) => {
            let now = match PAGES[to].title {
                "POPS" if value("lift") == 0 => "Off".into(),
                "POPS" if redline > 0.0 => format!("{} - {} rpm", revs(value("from")), revs(value("until"))),
                "POPS" => format!("{} - {}%", value("from"), value("until")),
                "SHIFTS" if value("shifts") == 0 || (value("up_sound"), value("down_sound")) == (0, 0) => "Off".into(),
                "SHIFTS" => format!("{} / {}", named("up_sound"), named("down_sound")),
                "LIMITER & LAUNCH" if value("hold") != 0 && redline > 0.0 => format!("{} rpm", revs(value("hold_rpm"))),
                "LIMITER & LAUNCH" if value("hold") != 0 => format!("{}%", value("hold_rpm")),
                "LIMITER & LAUNCH" if value("limiter") != 0 => "Pops".into(),
                "LIMITER & LAUNCH" => "Off".into(),
                "SOUND" => format!("{} / {} dB", signed(value("loud")), signed(value("bang_loud"))),
                "FLAMES" => named("flames").into(),
                _ => String::new(),
            };
            (PAGES[to].label, PAGES[to].help, Cell::Link(now))
        }
        Row::Back => ("Flame distance (all cars)", BACK.1, Cell::Slider(format!("{back} cm"), along(back, BACK_RANGE))),
        Row::Timing => ("Pop timing (all cars)", TIMING.1, Cell::Slider(format!("{timing:+} ms"), along(timing, TIMING_RANGE))),
        Row::Echo => ("Outdoor echo (all cars)", ECHO.1, Cell::Slider(format!("{echo}%"), along(echo, ECHO_RANGE))),
        Row::Game => ("Original game pop (all cars)", GAME.1, Cell::Slider(format!("{game}%"), along(game, GAME_RANGE))),
        Row::Quiet => ("Quiet Kerosene (all cars)", QUIET.1, Cell::Switch(quiet)),
        Press(TEST_BANG) => (BANG.0, BANG.1, Cell::Button),
        Press(TEST_LIFT) => (LIFT.0, LIFT.1, Cell::Button),
        Press(TEST_UP) => (UP.0, UP.1, Cell::Button),
        Press(TEST_DOWN) => (DOWN.0, DOWN.1, Cell::Button),
        Press(FOR_ALL) => ("Use for every other car", ALL.1, Cell::Button),
        Press(_) => (DROP.0, DROP.1, Cell::Button),
    };
    let lock = |row: &Row| {
        let (label, help, cell) = one(row);
        let cell = match cell {
            Cell::List(now) | Cell::Slider(now, _) if locked(*row, values, game) => Cell::Locked(now),
            Cell::Switch(on) if locked(*row, values, game) => Cell::Locked(if on { "ON" } else { "OFF" }.into()),
            _ => cell,
        };
        (label, help, cell)
    };
    PAGES[sheet].rows.iter().map(lock).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pops::{DSG, FULL_SEND, Shift};

    #[test]
    fn everything_is_on_one_page() {
        let all = || PAGES.iter().flat_map(|p| p.rows);
        for f in &FIELDS {
            assert_eq!(all().filter(|r| **r == Set(f.0)).count(), 1, "{}", f.0);
        }
        assert!(all().all(|r| !matches!(r, Set(key) if !FIELDS.iter().any(|f| f.0 == *key))), "no misspelt one");
        for r in [Row::Back, Row::Timing, Row::Echo, Row::Game, Row::Quiet, Press(TEST_UP), Press(TEST_DOWN), Press(FOR_ALL), Press(FORGET)] {
            assert_eq!(all().filter(|x| **x == r).count(), 1, "{r:?}");
        }
        for (i, p) in PAGES.iter().enumerate().skip(1) {
            assert!(PAGES[0].rows.contains(&Open(i)) && p.rows.len() <= crate::menu::VISIBLE, "{}", p.title);
            assert!(!p.rows.iter().any(|r| matches!(r, Open(_))), "one level deep");
        }
    }
    #[test]
    fn the_launchers_help_is_one_line_each() {
        for (i, f) in FIELDS.iter().enumerate() {
            assert!(brief(i).len() <= LINE, "{}: {}", f.0, brief(i).len());
        }
        assert!(BACK.1.len() <= LINE && TIMING.1.len() <= LINE && ECHO.1.len() <= LINE && GAME.1.len() <= LINE && QUIET.1.len() <= LINE);
        assert!(BRIEF.iter().all(|b| ROWS[field(b.0)].1 != b.1 && FIELDS[field(b.0)].0 == b.0), "no misspelt one");
        // The README's column is wider, its letters bigger.
        for line in include_str!("../README.md").lines() {
            assert!(line.replace("**", "").len() <= 112, "{line}");
        }
    }
    #[test]
    fn what_the_first_page_says() {
        let c = Config::default().choose(FULL_SEND);
        let says = |c: &Config, redline| {
            let cells = cells(0, &crate::book::values(c), [8, 0, 100, 0], true, redline);
            cells.into_iter().map(|c| if let Cell::Link(now) = c.2 { now } else { String::new() }).collect::<Vec<_>>()
        };
        assert_eq!(says(&c, 7000.0), ["", "6300 - 4200 rpm", "DSG brap / Single bang", "4200 rpm", "0 / 0 dB", "All", ""]);
        let quiet = Config { hold: false, limiter: false, lift: false, loud: -3, bang_loud: 0, ..c };
        assert_eq!(says(&quiet, 0.0)[1..5], ["Off", "DSG brap / Single bang", "Off", "-3 / 0 dB"]);
    }
    /// The player: the numbers of a ready-made shift sound can't be changed, those of Custom can.
    #[test]
    fn only_custom_shifts_can_be_changed() {
        let c = Config::default().choose(FULL_SEND);
        let own = Config { up: Shift { sound: OWN, count: 5, ..c.up }, down: Shift { sound: 0, ..c.down }, ..c };
        let page = |c: &Config, sheet, game| cells(sheet, &crate::book::values(c), [8, 0, 100, game], true, 0.0).into_iter().map(|c| c.2).collect::<Vec<_>>();
        let text = |s: &str| Cell::Locked(s.into());
        let shifts = page(&Config { up: Shift { sound: DSG, count: 5, gap: 90, ..c.up }, ..c }, 2, 0);
        assert_eq!((&shifts[4..7], &shifts[10..13]), (&[text("Brap"), text("8"), text("15 ms")][..], &[text("Bangs"), text("1"), text("60 ms")][..]));
        let mine = page(&own, 2, 0);
        assert!(!mine[1..8].iter().any(|c| matches!(c, Cell::Locked(_))) && matches!(&mine[5], Cell::Slider(n, _) if n == "5"));
        assert!(mine[10..13].iter().all(|c| matches!(c, Cell::Locked(_))) && !matches!(mine[9], Cell::Locked(_)));
        let locks = |c: &Config, game| page(c, 4, game).iter().enumerate().filter(|c| matches!(c.1, Cell::Locked(_))).map(|c| c.0).collect::<Vec<_>>();
        assert_eq!((locks(&c, 0), locks(&c, 40)), (vec![8], vec![]));
        // With the switch for all of them off nothing but it and fast shifts.
        let off = page(&Config { shifts: false, ..own }, 2, 0);
        assert!(off.iter().enumerate().all(|(i, c)| matches!(c, Cell::Locked(_)) == !matches!(i, 0 | 1 | 7 | 13)));
        assert_eq!(page(&Config { shifts: false, ..own }, 0, 0)[2], Cell::Link("Off".into()));
    }
}
