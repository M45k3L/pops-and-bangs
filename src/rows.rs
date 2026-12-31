//! The settings' names, help and order, for the settings page and the menu. No title code.

use crate::book::{Book, COUNT, FIELDS, Values, config};
use crate::desk::Desk;
use crate::fit::Fit;
use crate::menu::{Cell, Line};
use crate::pops::{Config, OWN, SLOTS};

/// The last ten are places for the player's own; their names are in the book.
pub const PRESETS: [&str; 18] = [
    "Off",
    "Default",
    "Light pops",
    "Mid pops",
    "Hard pops",
    "BAZOOKA",
    "Torch with bang",
    "Custom",
    "Empty 1",
    "Empty 2",
    "Empty 3",
    "Empty 4",
    "Empty 5",
    "Empty 6",
    "Empty 7",
    "Empty 8",
    "Empty 9",
    "Empty 10",
];
pub const FLAMES: [&str; 3] = ["Off", "Bangs only", "All"];
pub const MIXED: [&str; 4] = ["Off", "Until it lights", "In the flame", "Both"];
pub const ENDS: [&str; 3] = ["Never", "On throttle", "Always"];

pub const HARD: [&str; 4] = ["Off", "Rev limiter", "Launch control", "Both"];
pub const SHIFTS: [&str; 4] = ["Off", "DSG brap", "Single bang", "Custom"];
pub const MIXES: [&str; 4] = ["Pops", "Bangs", "Bang + pops", "Brap"];

/// The names of a setting's values, if it's a list.
pub fn list(key: &str) -> Option<&'static [&'static str]> {
    match key {
        "style" => Some(&PRESETS),
        "flames" => Some(&FLAMES),
        "torch_mix" => Some(&MIXED),
        "torch_bang" => Some(&ENDS),
        "up_sound" | "down_sound" => Some(&SHIFTS),
        "up_mix" | "down_mix" => Some(&MIXES),
        "hard" => Some(&HARD),
        _ => None,
    }
}

/// Label and help for each of `book::FIELDS`. The menu shows all of it, the launcher's page what `brief` says.
pub const ROWS: [(&str, &str); COUNT] = [
    (
        "Preset",
        "For the car you're in. Default: everything off, for cars you haven't set up. Light pops: a few soft ones off the accelerator. Mid pops: rare bangs, a pop on each shift. Hard pops: a DSG brap, launch control, a hard cut and fast shifts. BAZOOKA: louder, more bangs. Torch with bang: a flame, then a bang. Custom: this car's own setup, kept while you try the others. Changing any setting makes it Custom. Then the ones you saved.",
    ),
    ("On lift-off", "Pop while you are off the accelerator and the revs are between the two levels below."),
    (
        "Throttle to arm (%)",
        "How far you have to press the accelerator before letting go of it pops. Press less and the lift-off stays silent. 0: any touch. 100: only after full throttle.",
    ),
    (
        "Lift-off pops from (% RPM)",
        "Upper end, in percent of redline. Let go above it and the pops wait until the revs are down to this; let go below it and they start right away. 100: always right away.",
    ),
    (
        "Lift-off pops until (% RPM)",
        "Lower end, in percent of redline: below it the pops stop. The two push each other along, so this one is always the lower.",
    ),
    (
        "Pop spacing (ms)",
        "Average time between pops on lift-offs. On the rev limiter and in launch control the lengths under Limiter & launch set it instead. 50: a rattle. 150: quick. 400 and up: single, separate hits.",
    ),
    (
        "Random spacing (%)",
        "How uneven that is. 0: like a metronome. 25: natural. 100: anything from right after each other to twice the spacing. Gear changes stay exact.",
    ),
    ("Bang chance (%)", "How often one of those pops is a loud bang instead. 100: every pop. Gear changes have their own setting."),
    ("Shift sounds", "Upshift and downshift sounds together. Off: gear changes are silent, and what you picked below is kept."),
    (
        "Upshift sound",
        "What you hear when you change up under power. DSG brap: eight pops that melt into one sound. Single bang: one hard hit. Custom: your own, made with the three Custom settings below.",
    ),
    ("Upshift from RPM (%)", "How high the engine must rev for an upshift to be heard, in percent of redline."),
    ("Custom upshift mix", "What a Custom upshift is made of: pops, bangs, a bang and then pops, or a brap."),
    ("Custom upshift pops", "How many pops or bangs a Custom upshift fires. A brap needs about 6 to 12."),
    ("Custom upshift spacing (ms)", "Time from one to the next. 10 to 25 melts them together, from 50 you hear each one."),
    (
        "Downshift sound",
        "What you hear when you change down, with or without the accelerator. DSG brap: eight pops that melt into one sound. Single bang: one hard hit. Custom: your own, made with the three Custom settings below.",
    ),
    ("Downshift from RPM (%)", "How high the engine must rev for a downshift to be heard, in percent of redline."),
    ("Custom downshift mix", "What a Custom downshift is made of: pops, bangs, a bang and then pops, or a brap."),
    ("Custom downshift pops", "How many pops or bangs a Custom downshift fires. A brap needs about 6 to 12."),
    ("Custom downshift spacing (ms)", "Time from one to the next. 10 to 25 melts them together, from 50 you hear each one."),
    (
        "On the rev limiter",
        "Pops and bangs whenever the engine is on its limiter with the accelerator at 90 % or more: driving, drifting, in a burnout or on the handbrake. At once with the wheels spinning. With grip and an upshift sound on it waits 0.4 seconds, as the next gear is coming.",
    ),
    (
        "Launch control",
        "Handbrake + accelerator at a standstill holds the RPM below, with pops. Let go of the handbrake to launch. Hold the brake too to rev to the limiter instead. Kerosene's own goes first.",
    ),
    ("Launch RPM (%)", "Where launch control holds the engine, in percent of redline."),
    (
        "Hard cut",
        "The fuel is cut again and again, so the revs bounce and every bounce pops, each as fast as set below. Off: the game's own limiter, and launch control keeps the revs still (controller only).",
    ),
    (
        "Rev limiter length (ms)",
        "Hard cut on the rev limiter: time from one bounce to the next, for the engine and the pops alike. 40: a fast rattle, 25 a second. 100: 10 a second. 250: slow and deep.",
    ),
    ("Launch control length (ms)", "The same for launch control: how fast the revs bounce and pop while the handbrake holds the car."),
    (
        "Turbo in launch control",
        "The turbo or supercharger spools up while launch control holds the car. With the hard cut on, it dips on every bounce. Only in cars that have one, from the factory or fitted.",
    ),
    (
        "Fast shifts",
        "The automatic changes gear at once under power instead of pausing. Works with the preset Off too. If Kerosene drives this car's gearbox, use its Fast Shifts instead.",
    ),
    ("Needs heat", "Pop only after hard driving, more the harder you drive. Off: every time."),
    ("Sharp crackles", "Only for the original game pop: its crackles sound thinner and brighter."),
    ("Pop loudness (dB)", "How loud pops and crackles are. Bangs and the brap have their own settings."),
    (
        "Bang loudness (dB)",
        "The same for bangs alone. At the same number a bang is clearly louder than a pop. From about 8 on the hit itself is as loud as it gets, and what grows is mostly its echo.",
    ),
    (
        "Brap loudness (dB)",
        "How loud the DSG brap is, and a Custom gear change made of a brap. 0: as it was made. Turn it up if your pops drown it out: louder it's also sharper and has an echo, full from 12 on.",
    ),
    ("Pop punch (%)", "How hard pops and crackles hit. 0: soft and muffled. 50: as they were made. 100: a hard, sharp crack. How loud they are is set above."),
    ("Bang punch (%)", "How hard bangs hit. 0: soft and muffled. 50: as they were made. 100: raw and hard."),
    ("Bang bass (%)", "A deep thump under every bang. 0: none. 100: you feel it more than you hear the bang."),
    (
        "Flames",
        "Which sounds also shoot a flame out of the exhausts. All: each has its own, a short flash for a crackle, a flame for a pop, a big one for a bang. Bangs only: just the loud bangs. Off: sound without flames. They have the colour of the exhaust flames fitted in the mod shop.",
    ),
    ("Flame size (%)", "All flames together. Bangs always get the biggest one, crackles the smallest."),
    (
        "Torch on lift-off",
        "Let go of the accelerator and the exhausts burn as one long flame. What lights it, what puts it out and how it looks is set below. It comes instead of the pops on lift-off: switching one on switches the other off.",
    ),
    (
        "Torch throttle to light (%)",
        "How far you have to press the accelerator before letting go of it lights the torch. Press less and there is no flame. 90: nearly full throttle. 10: any tap.",
    ),
    ("Torch lights from RPM (%)", "Let go below this RPM and there is no flame. Any: it lights at every RPM."),
    (
        "Torch ignition (ms)",
        "How long it takes to light after you let go, a little different each time. Touch the accelerator before that and it stays out. If a gear change blows it out, it takes as long to come back. 0: at once.",
    ),
    (
        "Torch burn time (ms)",
        "How long it burns. Then it goes out with a bang, and lights again only after you press the accelerator and let go. 1000 is a second. No limit: it burns until something else puts it out.",
    ),
    ("Torch out below RPM (%)", "It goes out when the revs fall below this. Idle: it burns all the way down."),
    (
        "Torch throttle to put out (%)",
        "How far you have to press the accelerator to put it out. 20: a light touch. 100: only full throttle, so it goes on burning while you drive gently.",
    ),
    (
        "Torch end bang",
        "The loud bang when it goes out. On throttle: when you press the accelerator, or the burn time is over. Always: also when the revs got too low. Never: it just goes out.",
    ),
    (
        "Torch pops",
        "The torch's own pops, as those on lift-off are off. Until it lights: after you let go. In the flame: while it burns. Both: all the time. Off: none.",
    ),
    ("Torch pop spacing (ms)", "Average time between those pops. 50: a rattle. 150: quick. 400 and up: single hits."),
    ("Torch pop randomness (%)", "How uneven that is. 0: like a metronome. 100: anything goes."),
    ("Torch bang chance (%)", "How often a pop before it lights is a loud bang instead. In the flame there are none: a bang would blow it out."),
    (
        "Torch brightness (%)",
        "How strongly the flame glows. Less shows more orange, 100 is almost white. It has the colour of the exhaust flames fitted in the mod shop.",
    ),
    (
        "Torch flames per pipe",
        "How many flames come out of each exhaust. 1: a single thin one. More fill the width better, and each is a little weaker so that together they aren't too bright. Many of them on a car with four pipes can cost some FPS.",
    ),
    (
        "Torch width (%)",
        "How far the flames of one exhaust spread to both sides. At the exhaust they stay together. With a single flame there's nothing to spread.",
    ),
    ("Torch length (cm)", "How far the flame reaches behind the exhausts at redline."),
    ("Torch length at low RPM (%)", "How much of that length is left when the revs are down. 50: half. 100: always as long. 20: it shrinks to a small flame."),
    (
        "Torch flame speed (%)",
        "How fast the fire shoots out of the exhaust. 100: as the game made it. Less is a lazier, rolling flame that also takes longer to fade, more is a hard jet. The length stays as set.",
    ),
    (
        "Torch follows the car (%)",
        "How much the flame moves along with the car. 100: it keeps its shape at any speed. Less: the faster you drive, the further it stretches out behind. 0: as the game made it, for a tank that stands still.",
    ),
    ("Torch sound (%)", "The soft roar of the flame. 0: silent. 100: as it was made."),
    (
        "Flame angle down (degrees)",
        "Auto: as the car's own pipes point. Above 0 all its flames point further down than that, below 0 further up. Saved for this car, whatever preset it's on.",
    ),
    (
        "Flame angle sideways (degrees)",
        "Auto: as the car's own pipes point. Above 0 all its flames turn outwards on both sides, away from the middle of the car, below 0 inwards. A single pipe in the middle turns to the right.",
    ),
    (
        "Flames further back (cm)",
        "Auto: at the end of the car's own pipes. Above 0 all its flames start further back, below 0 further inside. On top of the flame distance for all cars.",
    ),
    ("Flames further out (cm)", "Auto: at the car's own pipes. Above 0 all its flames move outwards on both sides, below 0 towards the middle."),
    ("Flames higher (cm)", "Auto: at the car's own pipes. Above 0 all its flames move up, below 0 down."),
];

/// The launcher measures these for its whole width but writes them in a narrow column, so a text that needs a second line there
/// pushes the settings into the README. One line is about this many letters.
#[cfg(test)]
const LINE: usize = 86;
/// Help that fits, for those whose own doesn't.
const BRIEF: [(&str, &str); 43] = [
    ("style", "Ready-made setups, and Custom: this car's own, kept while you try the others."),
    ("arm", "How far to press the accelerator before letting go pops. 0: any touch. 100: full."),
    ("from", "Upper end: above it the pops wait until the revs are down to it."),
    ("until", "Lower end: below it the pops stop. Always lower than the one above."),
    ("gap", "Average time between pops on lift-offs. 50: a rattle. 400 and up: single hits."),
    ("random", "How uneven that is. 0: like a metronome. 25: natural. 100: anything goes."),
    ("bangs", "How many of those pops are loud bangs instead. 100: all of them."),
    ("up_sound", "Changing up under power. Custom: your own, made with the three settings below."),
    ("down_sound", "Changing down. Custom: your own, made with the three settings below."),
    ("limiter", "Pops whenever the engine is on its limiter with the accelerator at 90 % or more."),
    ("hold", "Handbrake + accelerator holds the RPM below, with pops. Let go of the handbrake to go."),
    ("hard", "Where the revs bounce, with a pop on every bounce, as fast as set below."),
    ("hard_ms", "Time between bounces on the rev limiter. 40: a fast rattle. 250: slow and deep."),
    ("launch_ms", "Time between bounces in launch control. 40: a fast rattle. 250: slow and deep."),
    ("turbo", "Whines as it spools up on the launch. Only in cars with a turbo or supercharger."),
    ("fast", "The automatic changes gear at once under power. Works with the preset Off too."),
    ("loud", "Of pops and crackles."),
    ("bang_loud", "Of bangs alone. From about 8 on mostly the echo grows."),
    ("brap_loud", "Of the brap on gear changes. 0: as it was made. Louder it's sharper, with an echo."),
    ("pop_punch", "How hard they hit. 0: soft and muffled. 50: as made. 100: a hard, sharp crack."),
    ("shifts", "Up and down together. Off: gear changes are silent, your choices below are kept."),
    ("flames", "All: a flash for a crackle, a flame for a pop, a big one for a bang."),
    ("lift", "Pops off the accelerator, between the RPM levels below. Switches the torch off."),
    ("torch", "A long flame when you let go of the accelerator. Switches the pops on lift-off off."),
    ("torch_arm", "How far to press the accelerator before letting go lights it. 10: any tap."),
    ("torch_from", "Let go below this and there is no flame. 0: at any RPM."),
    ("torch_rest", "From letting go until it lights. Touch the accelerator before that and it stays out."),
    ("torch_time", "Then it ends with a bang, until you press the accelerator again. 0: no limit."),
    ("torch_rpm", "It goes out when the revs fall below this. 0: it burns down to idle."),
    ("torch_off", "How far to press the accelerator to put it out. 100: only full throttle."),
    ("torch_bang", "A bang as it goes out. Always: also when the revs got too low."),
    ("torch_mix", "The torch's own pops: until it lights, while it burns, or both."),
    ("fit_down", "Auto: as the car's pipes point. Above 0: further down. Saved for this car only."),
    ("fit_side", "Auto: as the car's pipes point. Above 0: outwards. Below 0: inwards."),
    ("fit_back", "Auto: at the end of the car's pipes. Above 0: further back. Below 0: further inside."),
    ("fit_out", "Auto: at the car's pipes. Above 0: outwards on both sides. Below 0: inwards."),
    ("torch_bangs", "How often a pop before it lights is a loud bang instead."),
    ("torch_bright", "How strongly the flame glows. Less shows more orange, 100 is almost white."),
    ("torch_flames", "How many come out of each exhaust. More fill the width better, each a bit weaker."),
    ("torch_size", "How far the flames of one exhaust spread to both sides. Needs at least two."),
    ("torch_low", "How much of that is left at low revs. 100: always as long."),
    ("torch_speed", "How fast the fire shoots out. 100: as the game made it. The length stays as set."),
    ("torch_follow", "How much it moves with the car. Less: the faster you drive, the more it stretches."),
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
        Some("cm)") => " cm",
        Some("degrees)") => " deg",
        Some(_) => "%",
        None => "",
    }
}

/// On the torch's own pages there's no need to say so in every row. The launcher has all settings below one another.
fn short(key: &str) -> Option<&'static str> {
    Some(match key {
        "torch_arm" => "Throttle to light",
        "torch_from" => "Lights from RPM",
        "torch_rest" => "Ignition",
        "torch_time" => "Burn time",
        "torch_rpm" => "Out below RPM",
        "torch_off" => "Throttle to put out",
        "torch_bang" => "End bang",
        "torch_mix" => "Pops",
        "torch_gap" => "Pop spacing",
        "torch_random" => "Pop randomness",
        "torch_bangs" => "Bang chance",
        "torch_bright" => "Brightness",
        "torch_flames" => "Flames per pipe",
        "torch_size" => "Width",
        "torch_reach" => "Length",
        "torch_low" => "Length at low RPM",
        "torch_speed" => "Speed",
        "torch_follow" => "Follows the car",
        "torch_loud" => "Sound",
        "fit_down" => "Angle down",
        "fit_side" => "Angle sideways",
        "fit_back" => "Further back",
        "fit_out" => "Further out",
        "fit_up" => "Higher",
        _ => return None,
    })
}

/// The two settings all cars share, and the buttons: label and help.
pub const BACK: (&str, &str) = ("Flame distance (cm, all cars)", "Moves the flames back if a bumper or a long exhaust tip hides them.");
pub const QUIET: (&str, &str) = ("Quiet Kerosene's own pops (all cars)", "Kerosene's pops stay silent where this mod pops. Does nothing without Kerosene.");
pub const BANG: (&str, &str) = ("Test bang", "Play one bang. Stop with the engine running first.");
pub const LIFT: (&str, &str) = ("Test lift-off", "Play a whole lift-off with this car's settings. Pull away to stop it.");
pub const TORCH: (&str, &str) =
    ("Test torch", "Lights the torch as set here and lets it burn until its bang. Stop with the engine running first, pull away to end it.");
pub const UP: (&str, &str) = ("Test upshift", "Play this car's upshift sound. Stop with the engine running first.");
pub const DOWN: (&str, &str) = ("Test downshift", "Play this car's downshift sound. Stop with the engine running first.");
pub const ALL: (&str, &str) = ("Use these settings for every other car", "Every car without its own settings then sounds like this one.");
pub const DROP: (&str, &str) = ("Forget this car's settings", "This car follows the settings for every other car again. Its flame position stays.");
pub const KEEP: (&str, &str) = (
    "Save as preset",
    "Keeps everything set for this car as a preset with a name of your own, to use it on other cars too. Only where its flames are isn't part of it.",
);
pub const AUTO: (&str, &str) = ("Back to Auto", "Puts all of this page back to what the car itself says.");
pub const TIMING: (&str, &str) = ("Pop timing (ms, all cars)", "If the sound comes before or after the flame, move this until they fit.");
pub const BACK_RANGE: (i64, i64, i64) = (0, 50, 2);
pub const TIMING_RANGE: (i64, i64, i64) = (-60, 60, 5);
pub const ECHO: (&str, &str) = ("Outdoor echo (%, all cars)", "How much a pop echoes outside, in the open and off walls. 0: none. 100: natural.");
pub const ECHO_RANGE: (i64, i64, i64) = (0, 200, 10);
pub const TUNNEL: (&str, &str) = ("Tunnel echo (%, all cars)", "How much a tunnel, a garage or a bridge above echoes. 0: none. 100: natural.");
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
    Tunnel,
    Game,
    Quiet,
    /// One of the player's own presets, from 0.
    Slot(i64),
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
pub const PAGES: [Sheet; 11] = [
    Sheet {
        title: "POPS & BANGS",
        label: "",
        help: "",
        rows: &[Set("style"), Press(SAVE), Open(10), Open(1), Open(2), Open(3), Open(4), Open(5), Open(6), Open(7), Open(8), Open(9)],
    },
    Sheet {
        title: "POPS",
        label: "Pops",
        help: "Lift-offs: between which RPM they pop, how close together, how random, and how many are bangs.",
        rows: &[Set("lift"), Set("arm"), Set("from"), Set("until"), Set("gap"), Set("random"), Set("bangs"), Set("warm"), Press(TEST_LIFT), Press(TEST_BANG)],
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
        help: "How loud pops, bangs and the brap are, each on its own, and how hard, deep and sharp.",
        rows: &[
            Set("loud"),
            Set("bang_loud"),
            Set("brap_loud"),
            Set("pop_punch"),
            Set("bang_punch"),
            Set("bang_bass"),
            Row::Echo,
            Row::Tunnel,
            Row::Timing,
            Row::Game,
            Set("sharp"),
            Press(TEST_LIFT),
            Press(TEST_BANG),
            Press(TEST_UP),
        ],
    },
    Sheet {
        title: "FLAMES",
        label: "Flames",
        help: "Flashes from the exhausts: when, how big and where.",
        rows: &[Set("flames"), Set("flame_size"), Row::Back, Press(TEST_LIFT), Press(TEST_BANG)],
    },
    Sheet {
        title: "TORCH",
        label: "Torch",
        help: "A long flame while you are off the accelerator: what lights it, what puts it out, and its pops.",
        rows: &[
            Set("torch"),
            Set("torch_arm"),
            Set("torch_from"),
            Set("torch_rest"),
            Set("torch_time"),
            Set("torch_rpm"),
            Set("torch_off"),
            Set("torch_bang"),
            Set("torch_mix"),
            Set("torch_gap"),
            Set("torch_random"),
            Set("torch_bangs"),
            Press(TEST_TORCH),
        ],
    },
    Sheet {
        title: "TORCH LOOK",
        label: "Torch look",
        help: "How long, wide, bright and fast the torch is, and how loud it burns.",
        rows: &[
            Set("torch_bright"),
            Set("torch_flames"),
            Set("torch_size"),
            Set("torch_reach"),
            Set("torch_low"),
            Set("torch_speed"),
            Set("torch_follow"),
            Set("torch_loud"),
            Press(TEST_TORCH),
        ],
    },
    Sheet {
        title: "FLAME POSITION",
        label: "Flame position",
        help: "Where this car's flames start and point to. The car itself says it, here you can correct it.",
        rows: &[Set("fit_down"), Set("fit_side"), Set("fit_back"), Set("fit_out"), Set("fit_up"), Press(TEST_TORCH), Press(TEST_BANG), Press(RESET)],
    },
    Sheet {
        title: "CARS",
        label: "Cars",
        help: "Use this car's settings everywhere, forget them, or quiet Kerosene's own pops.",
        rows: &[Press(FOR_ALL), Press(FORGET), Row::Quiet],
    },
    Sheet {
        title: "MY PRESETS",
        label: "My presets",
        help: "The presets you saved: use one on this car, save over it, rename, reset or delete it.",
        rows: &[Row::Slot(0), Row::Slot(1), Row::Slot(2), Row::Slot(3), Row::Slot(4), Row::Slot(5), Row::Slot(6), Row::Slot(7), Row::Slot(8), Row::Slot(9)],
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
pub const TEST_TORCH: u32 = 64;
pub const RESET: u32 = 128;
pub const SAVE: u32 = 256;
pub const TESTS: u32 = TEST_BANG | TEST_LIFT | TEST_UP | TEST_DOWN | TEST_TORCH;

/// What can't be changed now, as it would do nothing: all about gear changes while they are off, a ready-made one's parts, and
/// what is about the title's own pop while that is off, or about the torch while there is none.
pub fn locked(row: Row, values: &Values, game: i64) -> bool {
    let value = |key: &str| values[field(key)];
    match row {
        Set("up_sound" | "up_rpm" | "down_sound" | "down_rpm") => value("shifts") == 0,
        Set("up_mix" | "up_count" | "up_gap") => value("shifts") == 0 || value("up_sound") != OWN,
        Set("down_mix" | "down_count" | "down_gap") => value("shifts") == 0 || value("down_sound") != OWN,
        Set("sharp") => game == 0,
        Set("arm" | "from" | "until") => value("lift") == 0,
        Set("torch") => value("flames") == 0,
        Press(TEST_TORCH) => value("torch") == 0 || value("flames") == 0,
        Set(key) if key.starts_with("torch_") && (value("torch") == 0 || value("flames") == 0) => true,
        Set("torch_size") => value("torch_flames") == 1,
        Set("torch_gap" | "torch_random") => value("torch_mix") == 0,
        Set("torch_bangs") => value("torch_mix") & 1 == 0,
        _ => false,
    }
}

/// What `sheet` of the menu shows for `values`, the flame distance, the pops' timing, echo and the title's part, and the quiet switch. With the car's `redline`, percents of
/// it are shown as RPM; 0: not known.
pub fn cells(sheet: usize, values: &Values, [back, timing, echo, tunnel, game]: [i64; 5], quiet: bool, redline: f32) -> Vec<Line> {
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
                _ if key.starts_with("fit_") => Cell::Slider(if v == 0 { "Auto".into() } else { format!("{v:+}{unit}") }, along(v, (f.1, f.2, f.3))),
                "torch_from" if v == 0 => Cell::Slider("Any".into(), 0.0),
                "torch_rpm" if v == 0 => Cell::Slider("Idle".into(), 0.0),
                "torch_time" if v == 0 => Cell::Slider("No limit".into(), 0.0),
                "from" | "until" | "torch_from" | "torch_rpm" | "up_rpm" | "down_rpm" | "hold_rpm" if redline > 0.0 => {
                    // The player: "show also the % of max rpm".
                    Cell::Slider(format!("{} rpm ({v}%)", revs(v)), along(v, (f.1, f.2, f.3)))
                }
                "loud" | "bang_loud" | "brap_loud" if v > 0 => Cell::Slider(format!("{v:+}{unit}"), along(v, (f.1, f.2, f.3))),
                _ => Cell::Slider(format!("{v}{unit}"), along(v, (f.1, f.2, f.3))),
            };
            // The value says its unit here.
            (short(key).unwrap_or(ROWS[i].0.split(" (").next().unwrap_or(ROWS[i].0)), ROWS[i].1, cell)
        }
        Open(to) => {
            let now = match PAGES[to].title {
                "POPS" if value("lift") == 0 => "Off".into(),
                "POPS" if redline > 0.0 => format!("{} - {} rpm ({} - {}%)", revs(value("from")), revs(value("until")), value("from"), value("until")),
                "POPS" => format!("{} - {}%", value("from"), value("until")),
                "SHIFTS" if value("shifts") == 0 || (value("up_sound"), value("down_sound")) == (0, 0) => "Off".into(),
                "SHIFTS" => format!("{} / {}", named("up_sound"), named("down_sound")),
                "LIMITER & LAUNCH" if value("hold") != 0 && redline > 0.0 => format!("{} rpm ({}%)", revs(value("hold_rpm")), value("hold_rpm")),
                "LIMITER & LAUNCH" if value("hold") != 0 => format!("{}%", value("hold_rpm")),
                "LIMITER & LAUNCH" if value("limiter") != 0 => "Pops".into(),
                "LIMITER & LAUNCH" => "Off".into(),
                "SOUND" => format!("{} / {} dB", signed(value("loud")), signed(value("bang_loud"))),
                "FLAMES" => named("flames").into(),
                "TORCH" | "TORCH LOOK" if value("torch") == 0 || locked(Set("torch"), values, game) => "Off".into(),
                "TORCH" if value("torch_time") == 0 => "On".into(),
                "TORCH" => format!("{} ms", value("torch_time")),
                "TORCH LOOK" => format!("{} cm", value("torch_reach")),
                "FLAME POSITION" => if set.fit == Fit::default() { "Auto" } else { "Your own" }.into(),
                _ => String::new(),
            };
            (PAGES[to].label, PAGES[to].help, Cell::Link(now))
        }
        Row::Back => ("Flame distance (all cars)", BACK.1, Cell::Slider(format!("{back} cm"), along(back, BACK_RANGE))),
        Row::Timing => ("Pop timing (all cars)", TIMING.1, Cell::Slider(format!("{timing:+} ms"), along(timing, TIMING_RANGE))),
        Row::Echo => ("Outdoor echo (all cars)", ECHO.1, Cell::Slider(format!("{echo}%"), along(echo, ECHO_RANGE))),
        Row::Tunnel => ("Tunnel echo (all cars)", TUNNEL.1, Cell::Slider(format!("{tunnel}%"), along(tunnel, ECHO_RANGE))),
        Row::Game => ("Original game pop (all cars)", GAME.1, Cell::Slider(format!("{game}%"), along(game, GAME_RANGE))),
        Row::Quiet => ("Quiet Kerosene (all cars)", QUIET.1, Cell::Switch(quiet)),
        Press(TEST_BANG) => (BANG.0, BANG.1, Cell::Button),
        Press(TEST_LIFT) => (LIFT.0, LIFT.1, Cell::Button),
        Press(TEST_TORCH) => (TORCH.0, TORCH.1, Cell::Button),
        Press(TEST_UP) => (UP.0, UP.1, Cell::Button),
        Press(TEST_DOWN) => (DOWN.0, DOWN.1, Cell::Button),
        Press(SAVE) => (KEEP.0, KEEP.1, Cell::Button),
        // `own_presets` fills them in.
        Row::Slot(_) => ("Empty", "", Cell::Button),
        Press(RESET) => (AUTO.0, AUTO.1, Cell::Button),
        Press(FOR_ALL) => ("Use for every other car", ALL.1, Cell::Button),
        Press(_) => (DROP.0, DROP.1, Cell::Button),
    };
    let lock = |row: &Row| {
        let (label, help, cell) = one(row);
        let cell = match cell {
            Cell::List(now) | Cell::Slider(now, _) if locked(*row, values, game) => Cell::Locked(now),
            Cell::Button if locked(*row, values, game) => Cell::Locked(String::new()),
            Cell::Switch(on) if locked(*row, values, game) => Cell::Locked(if on { "ON" } else { "OFF" }.into()),
            _ => cell,
        };
        (label.into(), help, cell)
    };
    PAGES[sheet].rows.iter().map(lock).collect()
}

/// What only the book knows on `sheet`: the names of the player's own presets, for a car on `preset`. `row`: the chosen one.
pub fn own_presets(lines: &mut Vec<Line>, sheet: usize, row: usize, preset: i64, book: &Book, desk: &Desk) {
    for (line, of) in lines.iter_mut().zip(PAGES[sheet].rows) {
        match of {
            Set("style") => line.2 = Cell::List(called(book, preset).into()),
            Open(to) if matches!(PAGES[*to].rows[0], Row::Slot(_)) => line.2 = Cell::Link(format!("{} / {SLOTS}", book.saved())),
            _ => {}
        }
    }
    if matches!(PAGES[sheet].rows[0], Row::Slot(_)) {
        *lines = desk.rows(book, preset, row);
    }
}
/// A preset's name.
pub fn called(book: &Book, preset: i64) -> &str {
    book.name(preset).unwrap_or(PRESETS[preset.clamp(0, PRESETS.len() as i64 - 1) as usize])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pops::{CUSTOM, DSG, HARD, SAVED, Shift};
    use crate::torch::Torch;

    #[test]
    fn everything_is_on_one_page() {
        let all = || PAGES.iter().flat_map(|p| p.rows);
        for f in &FIELDS {
            assert_eq!(all().filter(|r| **r == Set(f.0)).count(), 1, "{}", f.0);
        }
        assert!(all().all(|r| !matches!(r, Set(key) if !FIELDS.iter().any(|f| f.0 == *key))), "no misspelt one");
        for r in [Row::Back, Row::Timing, Row::Echo, Row::Tunnel, Row::Game, Row::Quiet, Press(TEST_DOWN), Press(FOR_ALL), Press(FORGET)] {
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
        assert!(
            BACK.1.len() <= LINE && TIMING.1.len() <= LINE && ECHO.1.len() <= LINE && TUNNEL.1.len() <= LINE && GAME.1.len() <= LINE && QUIET.1.len() <= LINE
        );
        assert!(BRIEF.iter().all(|b| ROWS[field(b.0)].1 != b.1 && FIELDS[field(b.0)].0 == b.0), "no misspelt one");
        // The README's column is wider, its letters bigger.
        for line in include_str!("../README.md").lines() {
            assert!(line.replace("**", "").len() <= 112, "{line}");
        }
    }
    #[test]
    fn what_the_first_page_says() {
        let c = Config::default().choose(HARD);
        let says = |c: &Config, redline| {
            let cells = cells(0, &crate::book::values(c), [8, 0, 100, 100, 0], true, redline);
            cells.into_iter().map(|c| if let Cell::Link(now) = c.2 { now } else { String::new() }).collect::<Vec<_>>()
        };
        assert_eq!(
            says(&c, 7000.0),
            ["", "", "", "6300 - 4200 rpm (90 - 60%)", "DSG brap / Single bang", "4200 rpm (60%)", "0 / -6 dB", "All", "Off", "Off", "Auto", ""]
        );
        let quiet = Config { hold: false, limiter: false, lift: false, loud: -3, bang_loud: 0, ..c };
        assert_eq!(says(&quiet, 0.0)[3..7], ["Off", "DSG brap / Single bang", "Off", "-3 / 0 dB"]);
    }
    #[test]
    fn the_players_own_presets_have_their_names() {
        let (mut b, d) = (Book::default(), Desk::default());
        b.set("a", Config { preset: CUSTOM, gap: 200, ..Config::default().choose(HARD) });
        let c = b.keep(SAVED + 1, "Skyline", "a");
        let page = |sheet| {
            let mut lines = cells(sheet, &crate::book::values(&c), [8, 0, 100, 100, 0], true, 7000.0);
            own_presets(&mut lines, sheet, 1, c.preset, &b, &d);
            lines
        };
        let first = page(0);
        assert_eq!((&first[0].2, &*first[1].0, &first[2].2), (&Cell::List("Skyline".into()), "Save as preset", &Cell::Link("1 / 10".into())));
        let mine = page(10);
        assert_eq!((mine.len(), &*mine[0].0, &*mine[1].0, &mine[1].2), (10, "Empty", "Skyline (this car)", &Cell::List("Use".into())));
        assert!(PRESETS.len() as i64 == SAVED + SLOTS && called(&b, 5) == "BAZOOKA" && called(&b, CUSTOM) == "Custom" && called(&b, SAVED) == "Empty 1");
    }
    #[test]
    fn revs_say_how_much_of_the_redline_they_are() {
        let c = Config { up: Shift { rpm: 85, ..Config::default().up }, ..Config::default().choose(HARD) };
        let on = |redline: f32| -> Vec<String> {
            let all = (1..PAGES.len()).flat_map(|p| PAGES[p].rows.iter().copied().zip(cells(p, &crate::book::values(&c), [8, 0, 100, 100, 0], true, redline)));
            let revs = ["from", "until", "up_rpm", "down_rpm", "hold_rpm"];
            all.filter(|(r, _)| revs.iter().any(|k| *r == Set(k)))
                .map(|(_, l)| if let Cell::Slider(v, _) | Cell::Locked(v) = l.2 { v } else { panic!() })
                .collect()
        };
        assert_eq!(on(7000.0), ["6300 rpm (90%)", "4200 rpm (60%)", "5950 rpm (85%)", "5600 rpm (80%)", "4200 rpm (60%)"]);
        assert_eq!(on(0.0), ["90%", "60%", "85%", "80%", "60%"], "without a car only that is known");
    }
    #[test]
    fn the_torchs_pages() {
        let torch = Torch { on: true, long: 190, ..Torch::default() };
        let page = |torch, sheet| cells(sheet, &crate::book::values(&Config { torch, ..Config::default() }), [8, 0, 100, 100, 0], true, 7000.0);
        assert_eq!(page(torch, 0)[8..10].iter().map(|c| c.2.clone()).collect::<Vec<_>>(), [Cell::Link("On".into()), Cell::Link("190 cm".into())]);
        let says = |torch| {
            page(torch, 6)
                .into_iter()
                .map(|c| match c.2 {
                    Cell::Slider(s, _) | Cell::List(s) => s,
                    Cell::Locked(_) => "-".into(),
                    _ => "".into(),
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(says(torch), ["", "90%", "Any", "800 ms", "No limit", "Idle", "20%", "On throttle", "Off", "-", "-", "-", ""]);
        let set = Torch { from: 50, rpm: 30, pops: 1, ..torch };
        assert_eq!((&says(set)[2], &says(set)[5], &says(set)[9]), (&"3500 rpm (50%)".to_string(), &"2100 rpm (30%)".to_string(), &"150 ms".to_string()));
        let off = Torch { on: false, ..torch };
        assert!(says(off)[1..12].iter().all(|c| c == "-") && page(off, 7)[..9].iter().all(|c| matches!(c.2, Cell::Locked(_))), "its test too");
        let look = page(torch, 7);
        assert_eq!((&*look[7].0, &*look[8].0), ("Sound", "Test torch"));
        let place = |fit| {
            cells(8, &crate::book::values(&Config { torch, fit, ..Config::default() }), [8, 0, 100, 100, 0], true, 7000.0)
                .into_iter()
                .map(|c| c.2)
                .collect::<Vec<_>>()
        };
        assert!(
            place(Fit::default())[..5]
                .iter()
                .all(|c| *c == Cell::Slider("Auto".into(), if matches!(c, Cell::Slider(_, a) if *a < 0.4) { 30.0 / 90.0 } else { 0.5 }))
        );
        let own = place(Fit { down: 6, back: -4, ..Fit::default() });
        assert!(matches!((&own[0], &own[2]), (Cell::Slider(a, _), Cell::Slider(b, _)) if a == "+6 deg" && b == "-4 cm"), "{own:?}");
        assert_eq!((&*look[1].0, &look[1].2, &look[2].2), ("Flames per pipe", &Cell::Slider("2".into(), 0.25), &Cell::Slider("100%".into(), 75.0 / 225.0)));
        assert!(matches!(page(Torch { flames: 1, ..torch }, 7)[2].2, Cell::Locked(_)), "one can't spread");
        assert!(page(torch, 6)[1..].iter().all(|c| !c.0.starts_with("Torch")) && look.iter().all(|c| !c.0.starts_with("Torch")));
    }
    /// The player: the numbers of a ready-made shift sound can't be changed, those of Custom can.
    #[test]
    fn only_custom_shifts_can_be_changed() {
        let c = Config::default().choose(HARD);
        let own = Config { up: Shift { sound: OWN, count: 5, ..c.up }, down: Shift { sound: 0, ..c.down }, ..c };
        let page =
            |c: &Config, sheet, game| cells(sheet, &crate::book::values(c), [8, 0, 100, 100, game], true, 0.0).into_iter().map(|c| c.2).collect::<Vec<_>>();
        let text = |s: &str| Cell::Locked(s.into());
        let shifts = page(&Config { up: Shift { sound: DSG, count: 5, gap: 90, ..c.up }, ..c }, 2, 0);
        assert_eq!((&shifts[4..7], &shifts[10..13]), (&[text("Brap"), text("8"), text("15 ms")][..], &[text("Bangs"), text("1"), text("60 ms")][..]));
        let mine = page(&own, 2, 0);
        assert!(!mine[1..8].iter().any(|c| matches!(c, Cell::Locked(_))) && matches!(&mine[5], Cell::Slider(n, _) if n == "5"));
        assert!(mine[10..13].iter().all(|c| matches!(c, Cell::Locked(_))) && !matches!(mine[9], Cell::Locked(_)));
        let locks = |c: &Config, game| page(c, 4, game).iter().enumerate().filter(|c| matches!(c.1, Cell::Locked(_))).map(|c| c.0).collect::<Vec<_>>();
        assert_eq!((locks(&c, 0), locks(&c, 40)), (vec![10], vec![]));
        // With the switch for all of them off nothing but it and fast shifts.
        let off = page(&Config { shifts: false, ..own }, 2, 0);
        assert!(off.iter().enumerate().all(|(i, c)| matches!(c, Cell::Locked(_)) == !matches!(i, 0 | 1 | 7 | 13)));
        assert_eq!(page(&Config { shifts: false, ..own }, 0, 0)[4], Cell::Link("Off".into()));
    }
}
