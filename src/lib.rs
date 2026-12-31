//! Pops & Bangs: exhaust crackles, bangs and flames with the title's own exhaust sounds (`pops` the rules, `title` what
//! is read and played, `book` each car's own settings, `menu` the menu over the running title). It only reads the car, except
//! for `launch` control, which eases the controller's trigger and spools up the `turbo`, `fuel`, the hard cut, and `quick`
//! shifts, which finish the title's own gear changes.
//! Other mods may drive it.

mod book;
mod fuel;
mod launch;
mod menu;
mod pops;
mod punch;
mod quick;
mod rows;
mod street;
mod title;
mod turbo;

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use pengvin_mod::actions::{ActionId, KeyChord, PadChord};
use pengvin_mod::config::ConfigId;
use pengvin_mod::input::{PAD_A, PAD_B, Pad, PadVendor, VK_F1, VK_F7, VK_F12};
use pengvin_mod::overlay::Overlay;
use pengvin_mod::{Host, LogLevel, NativeMod, declare_mod};

use book::{Book, COUNT, FIELDS, config, values};
use fuel::{BOUNCE, Beats, Want};
use launch::{Hold, Limiter, Rival, STEADY};
use menu::{Buttons, Drawer, Look, Place, Press, View};
use pops::{Config, Engine, Input, Kind, NO_FLAMES, OFF, Shot, Test};
use punch::{Around, Ear, Punch};
use quick::{Act, Quick};
use rows::*;
use street::Street;
use title::{Heard, Layer, Outcome, Played, Reading, Script, Start, Title};
use turbo::Turbo;

#[derive(Default)]
struct Page {
    rows: Vec<ConfigId>,
    quiet_others: Option<ConfigId>,
    flame_back: Option<ConfigId>,
    timing: Option<ConfigId>,
    echo: Option<ConfigId>,
    game: Option<ConfigId>,
}

#[derive(Default)]
struct Seat {
    car: [u64; 2],
    model: u64,
    id: u32,
    since: u64,
    looked: u64,
    plate: Option<String>,
    /// Its place in the book, once the plate is known or the car turned out to have none.
    who: Option<String>,
}

#[derive(Default)]
struct Flash {
    exhausts: Vec<[f32; 3]>,
    looked: u64,
    /// Still to come, two a tick.
    left: Vec<[f32; 3]>,
    of: Option<Shot>,
    /// The mod shop's exhaust flames on this car, and their colour.
    part: Option<u32>,
    tint: Option<[u8; 3]>,
}

#[derive(Default)]
struct State {
    book: Book,
    seat: Option<Seat>,
    engine: Engine,
    flash: Flash,
    /// What the page says, and `Err(when)` while it was told something else and hasn't followed.
    shown: Config,
    waiting: Option<u64>,
    started: bool,
    hook: Option<u64>,
    refused: u32,
    /// The hard cut's hook, and how often it was tried.
    fuel: Option<u64>,
    tried: u32,
    /// The turbo's, too, and how far it has spooled up.
    whine: Option<u64>,
    asked: u32,
    turbo: Turbo,
    /// The walls around the car, and how often the log said what they do.
    street: Street,
    echoed: [u32; 2],
    /// How long the hard cut's bounces are while it's at work, 0: it isn't. And how often the log said how it went.
    bouncing: i64,
    told: u32,
    fault: bool,
    clock: u32,
    /// How far the title's clock went in this tick, and when it last moved.
    step: u32,
    moved: u64,
    /// The menu's page, and where each one was left.
    sheet: usize,
    places: [Place; PAGES.len()],
    look: Look,
    was_open: bool,
    /// Ticks in a row the title ran. A test waits for two: the menu it was pressed in can hold the title.
    steady: u32,
    /// Since when the clutch is open, 0: it isn't.
    open: u64,
    /// Said in the log for this car already.
    said: u32,
    /// This car's, 0: not known yet.
    redline: f32,
    /// The book is an older version's: the page knows less than it does.
    old: bool,
    /// The car as last read, and when: the title can't always say while it changes gears.
    read: Option<(u64, Reading)>,
    hold: Hold,
    limiter: Limiter,
    /// How far launch control lets the accelerator open, 1: all of it.
    limit: f32,
    driven: u64,
    quick: Quick,
    /// What Kerosene does to this car itself, and when that was looked up.
    rival: Rival,
    rival_at: u64,
}

struct PopsAndBangs {
    host: Host,
    started: Instant,
    title: Option<Title>,
    /// The hard front of the pops, once the mod runs.
    punch: Option<Punch>,
    page: Mutex<Page>,
    pressed: AtomicU32,
    state: Mutex<State>,
    buttons: Mutex<Buttons>,
    /// When the title last ran, for the input thread.
    alive: AtomicU64,
    action: AtomicU32,
    /// `State::limit` as bits, for the input thread.
    limit: AtomicU32,
    view: Mutex<Option<Arc<View>>>,
    drawer: Mutex<Drawer>,
}

macro_rules! button {
    ($name:ident, $bit:expr) => {
        unsafe extern "C" fn $name(user: usize, _: ConfigId) {
            // SAFETY: the pinned mod; the host stops calling before `shutdown` returns.
            if let Some(m) = unsafe { (user as *const PopsAndBangs).as_ref() } {
                m.pressed.fetch_or($bit, Ordering::Relaxed);
            }
        }
    };
}
button!(press_bang, TEST_BANG);
button!(press_lift, TEST_LIFT);
button!(press_up, TEST_UP);
button!(press_down, TEST_DOWN);
button!(press_all, FOR_ALL);
button!(press_forget, FORGET);

unsafe extern "C" fn press_menu(user: usize, _: ActionId) {
    // SAFETY: as for the buttons.
    if let Some(m) = unsafe { (user as *const PopsAndBangs).as_ref() }
        && m.ready()
        && let Ok(mut b) = m.buttons.lock()
        && !b.chord_held()
    {
        // With the combo down `on_gamepad` had it already.
        b.pad = None;
        b.toggle();
    }
}

impl PopsAndBangs {
    fn info(&self, text: &str) {
        self.host.log(LogLevel::Info, text);
    }
    /// Never 0, which means "not yet" in here.
    fn now(&self) -> u64 {
        self.started.elapsed().as_millis() as u64 + 1
    }
    fn ready(&self) -> bool {
        let alive = self.alive.load(Ordering::Acquire);
        alive != 0 && self.now() < alive + 250
    }
    fn file(&self) -> PathBuf {
        PathBuf::from(self.host.data_dir()).join("cars.txt")
    }
    fn save(&self, book: &Book) {
        let (path, new) = (self.file(), self.file().with_extension("new"));
        let done = std::fs::create_dir_all(self.host.data_dir())
            .and_then(|()| std::fs::write(&new, book.text()))
            .and_then(|()| std::fs::rename(&new, &path));
        if let Err(why) = done {
            self.host.log(LogLevel::Warn, &format!("{}: {why}", path.display()));
        }
    }

    fn read_page(&self, page: &Page) -> Config {
        let c = self.host.config();
        let mut v = [0; COUNT];
        for ((v, &id), f) in v.iter_mut().zip(&page.rows).zip(&FIELDS) {
            *v = match f.0 {
                key if list(key).is_some() => i64::from(c.get_choice(id)),
                _ if (f.1, f.2) == (0, 1) => i64::from(c.get_bool(id)),
                _ => c.get_int(id),
            };
        }
        config(v)
    }
    fn show(&self, page: &Page, st: &mut State, want: Config, now: u64) {
        let c = self.host.config();
        let old = values(&self.read_page(page));
        for (i, (&id, f)) in page.rows.iter().zip(&FIELDS).enumerate() {
            let v = values(&want)[i];
            if v == old[i] {
                continue;
            }
            match f.0 {
                key if list(key).is_some() => c.set_choice(id, v as u32),
                _ if (f.1, f.2) == (0, 1) => c.set_bool(id, v != 0),
                _ => c.set_int(id, v),
            };
        }
        st.shown = want;
        st.waiting = (self.read_page(page) != want).then_some(now);
        let who = st.seat.as_ref().and_then(|s| s.who.clone()).unwrap_or_default();
        if st.book.page.as_ref() != Some(&(who.clone(), want)) {
            st.book.page = Some((who, want));
            self.save(&st.book);
        }
    }
    /// The page is the player's way in, and shows the settings of the car they are in.
    fn sync(&self, page: &Page, st: &mut State, now: u64) {
        let who = match &st.seat {
            Some(Seat { who: Some(who), .. }) => who.clone(),
            Some(_) => return, // the plate isn't known yet
            None => String::new(),
        };
        let says = self.read_page(page);
        if !std::mem::replace(&mut st.started, true) {
            if std::mem::take(&mut st.old) {
                self.save(&st.book);
                return self.show(page, st, st.book.of(&who), now);
            }
            // Changed in the launcher since: it goes to whoever's settings the page had.
            let (last, said) = st.book.page.clone().unwrap_or_default();
            if says != said {
                self.info("the settings were changed outside the title");
                self.edit(st, &last, said, says);
                self.save(&st.book);
            }
            return self.show(page, st, st.book.of(&who), now);
        }
        if st.book.page.as_ref().is_some_and(|p| p.0 != who) {
            return self.show(page, st, st.book.of(&who), now); // another car
        }
        if says == st.shown {
            st.waiting = None;
            return;
        }
        if st.waiting.is_some_and(|since| now < since + 1000) {
            return;
        }
        self.change(page, st, who, st.shown, says, now);
    }
    fn edit(&self, st: &mut State, who: &str, old: Config, says: Config) -> Config {
        let (new, lost) = st.book.edit(who, old, says);
        if let Some(lost) = lost {
            self.info(&format!("{who}: a new Custom setup, instead of {}", book::write(&lost)));
            self.host.toast("Pops & Bangs: this change starts a new Custom setup, the one you had is replaced", 5000);
        }
        new
    }
    fn change(&self, page: &Page, st: &mut State, who: String, old: Config, says: Config, now: u64) {
        let had = st.book.own(&who);
        let new = self.edit(st, &who, old, says); // what plays goes on with it, so a change is heard while it's made
        if !who.is_empty() && !had && st.book.own(&who) {
            self.info(&format!("{who}: its own settings from now on, {}", PRESETS[new.preset as usize]));
        }
        self.save(&st.book);
        self.show(page, st, new, now);
    }

    fn sit(&self, script: Script, title: &Title, st: &mut State, now: u64) -> bool {
        let (car, driver) = match script.car() {
            Some(found) => found,
            None => {
                (st.seat, st.redline) = (None, 0.0);
                return false;
            }
        };
        if st.seat.as_ref().is_none_or(|s| s.car != car) {
            st.engine = Engine::default();
            st.flash = Flash::default();
            (st.open, st.said, st.redline) = (0, 0, 0.0);
            (st.read, st.hold, st.rival_at) = (None, Hold::default(), 0);
            st.quick = Quick::default();
            let model = script.model(car);
            if model == 0 || !script.on_wheels(model) {
                st.seat = None;
                return false;
            }
            st.seat = Some(Seat { car, model, since: now, ..Seat::default() });
        }
        let Some(seat) = &mut st.seat else { return false };
        seat.id = title.id(car);
        let fresh = seat.who.is_none();
        if seat.id != 0 && (fresh || now >= seat.looked + 1000) {
            seat.looked = now;
            let plate = title.plate(seat.id, false).or_else(|| if seat.plate.is_none() { title.plate(seat.id, true) } else { None });
            if plate.is_some() && plate != seat.plate {
                seat.plate = plate;
                seat.who = None;
            }
            if seat.who.is_none() && (seat.plate.is_some() || now >= seat.since + 2000) {
                let who = book::key(seat.model, seat.plate.as_deref().unwrap_or(""));
                let own = if st.book.own(&who) { "its own settings" } else { "the settings for every other car" };
                self.info(&format!("{who}: {own}, {}", PRESETS[st.book.of(&who).preset as usize]));
                seat.who = Some(who);
            }
        }
        driver && seat.id != 0 && seat.who.is_some()
    }

    fn carry_out(&self, page: &Page, st: &mut State, pressed: u32, now: u64) {
        let who = st.seat.as_ref().and_then(|s| s.who.clone()).unwrap_or_default();
        if pressed & FOR_ALL != 0 {
            st.book.set("", st.book.of(&who));
            self.save(&st.book);
            self.host.toast("Pops & Bangs: every car without its own settings now uses these", 4000);
        }
        if pressed & FORGET != 0 {
            if who.is_empty() {
                self.host.toast("Pops & Bangs: get in the car first", 3000);
            } else if st.book.forget(&who) {
                st.engine.quiet();
                self.save(&st.book);
                self.show(page, st, st.book.of(&who), now);
                self.host.toast("Pops & Bangs: this car uses the settings for every other car again", 4000);
            } else {
                self.host.toast("Pops & Bangs: this car has no settings of its own", 3000);
            }
        }
    }

    /// The menu's presses, and what it shows.
    fn browse(&self, page: &Page, st: &mut State, frame: u32, now: u64) {
        let Ok(mut b) = self.buttons.lock() else { return };
        if frame.is_multiple_of(30) {
            let id = self.action.load(Ordering::Relaxed);
            let bound = self.host.actions_ext().get_binding(id);
            b.chord = bound.map_or(0, |b| b.1.buttons);
            b.menu_key = bound.map_or(0, |b| if b.0.modifiers == 0 { b.0.vk } else { 0 });
        }
        if now > st.moved + 200 {
            b.open = false; // paused
        }
        let (open, presses, pad, chord, key) = (b.open, std::mem::take(&mut b.presses), b.pad, b.chord, b.menu_key);
        if open && !std::mem::replace(&mut st.was_open, open) {
            let ini = PathBuf::from(self.host.data_dir()).with_file_name("Kerosene").join("settings.ini");
            let (look, rival, key, guarded) = std::fs::read_to_string(ini).map_or((Look::default(), 0, 0, 0), |t| menu::kerosene(&t));
            (st.look, b.rival, b.rival_key, b.guarded) = (look, rival, key, guarded);
        }
        st.was_open = open;
        drop(b);
        let mut close = false;
        if open {
            for press in presses {
                match press {
                    Press::Up | Press::Down => st.places[st.sheet].go(press == Press::Down, PAGES[st.sheet].rows.len()),
                    Press::Back if st.sheet != 0 => st.sheet = 0,
                    Press::Back => close = true,
                    Press::Left => self.turn(page, st, false, false, now),
                    Press::Right => self.turn(page, st, true, false, now),
                    Press::Select => self.turn(page, st, true, true, now),
                }
            }
        }
        if close && let Ok(mut b) = self.buttons.lock() {
            b.open = false;
        }
        let view = (open && !close).then(|| Arc::new(self.view(page, st, pad, chord, key)));
        if let Ok(mut v) = self.view.lock() {
            *v = view;
        }
    }
    /// The chosen row one step on. `select`: A or Enter, which leaves numbers alone.
    fn turn(&self, page: &Page, st: &mut State, up: bool, select: bool, now: u64) {
        let c = self.host.config();
        let row = PAGES[st.sheet].rows.get(st.places[st.sheet].row).copied();
        let who = st.seat.as_ref().and_then(|s| s.who.as_deref()).unwrap_or_default();
        if row.is_some_and(|row| rows::locked(row, &values(&st.book.of(who)), page.game.map_or(0, |id| c.get_int(id)))) {
            return;
        }
        match row {
            // Not with a direction: held, it would go on to change what is there.
            Some(Row::Open(sheet)) if select => (st.sheet, st.places[sheet]) = (sheet, Place::default()),
            Some(Row::Set(key)) => {
                let i = field(key);
                let (f, list) = (&FIELDS[i], list(key).is_some());
                let who = match &st.seat {
                    Some(Seat { who: Some(who), .. }) => who.clone(),
                    Some(_) => return, // the plate isn't known yet
                    None => String::new(),
                };
                if select && !list && (f.1, f.2) != (0, 1) {
                    return;
                }
                let old = st.book.of(&who);
                let mut v = values(&old);
                v[i] = menu::step(v[i], (f.1, f.2, f.3), list, up);
                self.change(page, st, who, old, config(v), now);
            }
            Some(Row::Back) => {
                if let Some(id) = page.flame_back.filter(|_| !select) {
                    c.set_int(id, menu::step(c.get_int(id), BACK_RANGE, false, up));
                }
            }
            Some(Row::Timing) => {
                if let Some(id) = page.timing.filter(|_| !select) {
                    c.set_int(id, menu::step(c.get_int(id), TIMING_RANGE, false, up));
                }
            }
            Some(Row::Echo) => {
                if let Some(id) = page.echo.filter(|_| !select) {
                    c.set_int(id, menu::step(c.get_int(id), ECHO_RANGE, false, up));
                }
            }
            Some(Row::Game) => {
                if let Some(id) = page.game.filter(|_| !select) {
                    c.set_int(id, menu::step(c.get_int(id), GAME_RANGE, false, up));
                }
            }
            Some(Row::Quiet) => {
                if let Some(id) = page.quiet_others {
                    c.set_bool(id, !c.get_bool(id));
                }
            }
            Some(Row::Press(bit)) if select => {
                self.pressed.fetch_or(bit, Ordering::Relaxed);
            }
            _ => {}
        }
    }
    fn view(&self, page: &Page, st: &State, pad: Option<u32>, chord: u32, key: u8) -> View {
        let c = self.host.config();
        let who = st.seat.as_ref().map(|s| s.who.as_deref());
        let v = values(&st.book.of(who.flatten().unwrap_or("")));
        let back = page.flame_back.map_or(0, |id| c.get_int(id));
        let timing = page.timing.map_or(0, |id| c.get_int(id));
        let echo = page.echo.map_or(100, |id| c.get_int(id));
        let game = page.game.map_or(0, |id| c.get_int(id));
        let rows = rows::cells(st.sheet, &v, [back, timing, echo, game], page.quiet_others.is_some_and(|id| c.get_bool(id)), st.redline);
        let crumb = match who {
            None => "On foot · settings for every other car".into(),
            Some(None) => "Reading this car...".into(),
            Some(Some(who)) => {
                let plate = who.split_once("__").map_or("", |w| w.1).split_whitespace().collect::<Vec<_>>().join(" ");
                let own = if st.book.own(who) { "its own settings" } else { "same as every other car" };
                if plate.is_empty() { format!("This model · {own}") } else { format!("Plate {plate} · {own}") }
            }
        };
        let leave = if st.sheet == 0 { "Close" } else { "Back" };
        let hints = if let Some(slot) = pad {
            let playstation = self.host.input().pad_vendor(slot) == PadVendor::PlayStation;
            let name = |b| menu::names(b, playstation);
            [
                "D-Pad: Navigate".into(),
                "D-Pad L/R: Adjust".into(),
                format!("{}: Select", name(PAD_A)),
                format!("{}: {leave}", name(PAD_B)),
                format!("{}: Close", name(chord)),
            ]
        } else {
            let close = if (VK_F1..=VK_F12).contains(&key) { format!("F{}: Close", key - VK_F1 + 1) } else { String::new() };
            ["Up/Down: Navigate", "Left/Right: Adjust", "Enter: Select", &format!("Backspace: {leave}"), &close].map(String::from)
        };
        View { look: st.look, title: PAGES[st.sheet].title, crumb, rows, place: st.places[st.sheet], hints }
    }

    /// A pop: the punch, which is `heard` from there, and `game` percent of the title's own sound behind it.
    #[allow(clippy::too_many_arguments)]
    fn shoot(&self, title: &Title, st: &mut State, id: u32, c: &Config, shot: &Shot, heard: Option<Heard>, (shift, echo, game): (i64, i64, i64)) -> bool {
        let level = punch::level(c, shot);
        // A brap is always the mod's own alone.
        let game = if shot.kind == Kind::Brap { 0 } else { game };
        let punch = self.punch.as_ref().filter(|p| level > 0.0 && p.works());
        if let (Some(punch), 0) = (punch, game) {
            self.punch(punch, st, c, shot, level, heard, (shift, echo));
            return true;
        }
        // Its own sound is soft and trails after: it stays behind.
        let full = *shot;
        let behind = if shot.kind == Kind::Bang { 6.0 } else { 3.0 };
        let less = if punch.is_none() { 0.0 } else { behind - 20.0 * (0.01 * game as f64).log10() as f32 };
        let shot = &Shot { db: shot.db - less, ..full };
        let mut layer = title::layer(shot.kind, c.sharp);
        let start = |room: f32, most: u32| {
            let (copies, db) = pops::copies(shot.db, room, most);
            Start { copies, usual: shot.kind.usual(), db, cents: shot.cents, wait: shot.wait }
        };
        let most = shot.kind.most(c.loudness(shot.kind));
        let how = start(0.0, most);
        let mut played = title.play(id, layer, how);
        if played.is_ok_and(|o| o.played == Played::No && o.free > 100) && layer != Layer::Both {
            layer = Layer::Both;
            played = title.play(id, layer, how);
        }
        if played.is_ok_and(|o| o.played == Played::Pop) && shot.kind == Kind::Bang && c.bang_bass > 0 {
            // The bass half is mixed about 8 dB lower: that much more fits in each copy.
            let bass = title.play(id, Layer::Bass, start(6.0, most));
            played = played.and_then(|o| bass.map(|_| o));
        }
        let Ok(Outcome { played, copies, free, waits }) = played else {
            st.fault = true;
            title.hush(false);
            self.host.log(LogLevel::Error, "the title refused a pop with a fault: nothing more is played in this session");
            self.host.toast("Pops & Bangs stopped: the game's sound call failed", 6000);
            return false;
        };
        // Once for each kind of sound and what became of it.
        let bit = 1 << (played as u32 * 4 + shot.kind as u32);
        let late = 1 << 16;
        if st.said & bit == 0 || (shot.wait != 0 && st.said & late == 0) {
            st.said |= bit | if shot.wait != 0 { late } else { 0 };
            self.info(&format!(
                "{:?} with {layer:?}: {played:?} (first at {:+.1} dB: {copies} of {} copies at {:+.1}, {:+} cents, {} ms later{}, {free} free)",
                shot.kind,
                shot.db,
                how.copies,
                how.db,
                shot.cents,
                shot.wait,
                if waits { "" } else { " refused" },
            ));
        }
        // Where the title only has no room for it the punch still comes.
        if let Some(punch) = punch.filter(|_| played != Played::No || free <= 100) {
            self.punch(punch, st, c, &full, level, heard, (shift, echo));
            return true;
        }
        played != Played::No
    }
    #[allow(clippy::too_many_arguments)]
    fn punch(&self, punch: &Punch, st: &mut State, c: &Config, shot: &Shot, level: f32, heard: Option<Heard>, (shift, echo): (i64, i64)) {
        let ear = heard.map_or(Ear { left: 0.7, right: 0.7, treble: 20_000.0 }, |(from, heading, at, inside)| punch::ear(from, heading, at, inside));
        // "id say 120 sounds the best": the player's 120 is 100 now.
        let echo = 0.012 * echo as f32;
        let echoes = heard.map_or_else(Vec::new, |h| st.street.echoes(shot.kind, echo, h, self.now()));
        let around = Around { ear, echoes: &echoes, open: echo, long: st.street.built_up(self.now()) };
        punch.play(shot, level, 0.01 * c.bang_bass as f32, &around, shift);
        let bit = 1 << (24 + shot.kind as u32);
        if st.said & bit == 0 {
            st.said |= bit;
            self.info(&format!("punch: {:?} at {:+.1} dB, {:+} cents", shot.kind, 20.0 * f64::from(level).log10(), shot.cents));
        }
        // Those with walls and those without are counted apart: on the open road the log would be full before the first street.
        let walls = st.street.distances().iter().any(|&far| far >= 0);
        if shot.kind == Kind::Bang && st.echoed[usize::from(walls)] < if walls { 80 } else { 10 } {
            st.echoed[usize::from(walls)] += 1;
            let list: Vec<String> = echoes.iter().map(|e| format!("{:.0} ms {:.2}/{:.2}", e.wait, e.ear.left, e.ear.right)).collect();
            self.info(&format!("street: walls at {:?} m{}, echoes {}", st.street.distances(), if around.long { ", built up" } else { "" }, if list.is_empty() { "none".into() } else { list.join(", ") }));
        }
    }

    /// What Kerosene does to this car. Looked up again now and then, as its menu changes it.
    fn rival(&self, st: &mut State, c: &Config, who: &str, now: u64) -> Rival {
        if st.rival_at == 0 || now >= st.rival_at + 3000 {
            let data = PathBuf::from(self.host.data_dir());
            let read = |path: PathBuf| std::fs::read_to_string(path).unwrap_or_default();
            let kerosene = |name: &str| read(data.with_file_name("Kerosene").join(name));
            let there = data.ancestors().nth(2).is_some_and(|d| title::has_kerosene(&read(d.join("state.toml"))));
            let rival = if there {
                launch::kerosenes(&kerosene("drivetrain.ini"), &kerosene("drivetrain_setups.ini"), who)
            } else {
                Rival::default()
            };
            // Said once for each car.
            let mut tell = |bit: u32, on: bool, text: &str| {
                if on && st.said & bit == 0 {
                    st.said |= bit;
                    self.info(&format!("{who}: {text}"));
                    self.host.toast(&format!("Pops & Bangs: {text}"), 5000);
                }
            };
            tell(1 << 18, c.hold && rival.launch, "Kerosene's launch control is on for this car, so it sets the RPM");
            tell(
                1 << 19,
                c.fast && rival.drives && !rival.fast,
                "Kerosene drives this car's gearbox: turn on Fast Shifts in its Drivetrain & Sound menu",
            );
            (st.rival, st.rival_at) = (rival, now);
        }
        st.rival
    }

    fn burn(&self, script: Script, st: &mut State, car: [u64; 2], shot: Option<&Shot>, back: f32, now: u64) {
        let f = &mut st.flash;
        if let Some(shot) = shot.filter(|s| s.flame > 0.0 && (f.left.is_empty() || f.of.is_none_or(|o| s.outshines(&o)))) {
            if !script.flames_ready() {
                return;
            }
            if f.looked == 0 || now >= f.looked + 2000 {
                f.exhausts = script.exhausts(car);
                f.looked = now;
                let part = script.flame_part(car);
                if f.part != Some(part) {
                    f.part = Some(part);
                    let tint = title::tint(part);
                    f.tint = tint.map(|t| t.1);
                    self.info(&format!("flames: part {part:08x} from the mod shop, {}", tint.map_or("the plain colour", |t| t.0)));
                }
            }
            f.of = Some(*shot);
            f.left = f.exhausts.clone();
        }
        let Some(of) = f.of else { return };
        for at in f.left.drain(..f.left.len().min(2)) {
            script.flame(car, at, back, of.flame.clamp(0.2, 3.0), of.small(), f.tint);
        }
    }

    /// The hard cut, or none; the log hears how it went.
    fn bounce(&self, st: &mut State, engine: usize, want: Option<Want>) -> Beats {
        let long = want.map_or(0, |w| w.span as i64);
        let new = long != st.bouncing;
        if st.bouncing != 0 && new && st.told < 60 && let Ok(b) = BOUNCE.lock() {
            let s = b.sum();
            if s.cuts >= 5 {
                st.told += 1;
                self.info(&format!(
                    "hard cut: {} ms wanted, {:.1} got ({} in {:.1} s, a physics step is {:.1} ms)",
                    st.bouncing,
                    s.apart,
                    s.cuts,
                    0.001 * s.time,
                    s.step
                ));
            }
        }
        if new && st.bouncing != 0 {
            title::bounce(engine, None); // counted from here on
        }
        st.bouncing = long;
        title::bounce(engine, want)
    }

    /// The turbo of the car on the launch spools up, `launch`: how long this tick is, and dips with each of the engine's beats.
    fn spool(&self, title: &Title, st: &mut State, c: &Config, x: &Input, launch: Option<f32>) {
        let Some(ms) = launch.filter(|_| c.turbo && st.whine.is_some()) else {
            st.turbo = Turbo::default();
            return title.spool(None);
        };
        let found = st.seat.as_ref().and_then(|s| title.blower(s.id));
        if st.said & 1 << 21 == 0 {
            st.said |= 1 << 21;
            self.info(&match found {
                Some(b) => format!("launch control spools up its {}: whine up to {:.2}", if b.turbo { "turbo" } else { "supercharger" }, b.top),
                None => "launch control: this car has no turbo or supercharger".into(),
            });
        }
        let Some(b) = found else { return title.spool(None) };
        for _ in x.beats.into_iter().flatten() {
            st.turbo.bounce(x.span);
        }
        title.spool(Some((&b, st.turbo.tick(ms))));
    }

    fn drive(&self, page: &Page, st: &mut State, pressed: u32, driving: bool, now: u64) {
        let (Some(title), script) = (&self.title, Script(self.host)) else { return };
        let test = match pressed & TESTS {
            0 => None,
            TEST_BANG => Some(Test::Bang),
            TEST_UP => Some(Test::Up),
            TEST_DOWN => Some(Test::Down),
            _ => Some(Test::Lift),
        };
        let ms = now.saturating_sub(std::mem::replace(&mut st.driven, now)) as f32;
        let tell = |why: &str| self.host.toast(&format!("Pops & Bangs: {why}"), 4000);
        let sorry = |why: &str| {
            if test.is_some() {
                tell(why);
            }
        };
        // One tick without the clock moving is no pause, and a stutter isn't either.
        let blocked = now > st.moved + 100 || st.step > 1000 || script.dark();
        st.steady = if blocked { 0 } else { st.steady.saturating_add(1) };
        let quiet = |st: &mut State| {
            st.engine.quiet();
            st.hold = Hold::default();
            st.limiter = Limiter::default();
            st.quick = Quick::default();
            st.flash.left.clear();
            title.hush(false);
            title.spool(None);
            st.turbo = Turbo::default();
            self.bounce(st, 0, None);
        };
        if st.fault || st.hook.is_none() {
            self.bounce(st, 0, None);
            if test.is_some() {
                tell("the game's sound can't be used, see the log");
            }
            return;
        }
        let Some((seat, who)) = st.seat.as_ref().filter(|_| driving).and_then(|s| Some((s, s.who.clone()?))) else {
            quiet(st);
            if test.is_some() {
                tell("get in a car and take the wheel first");
            }
            return;
        };
        let (car, id, c) = (seat.car, seat.id, st.book.of(&who));
        let shift = page.timing.map_or(0, |id| self.host.config().get_int(id)).clamp(TIMING_RANGE.0, TIMING_RANGE.1);
        let wait = st.steady < 3;
        // How the car drives doesn't need a preset.
        let any = c.on() || c.hold || c.fast || c.hard != 0;
        if test.is_some() && !c.on() {
            sorry("pick a preset for this car first");
        }
        if wait && c.on() {
            self.pressed.fetch_or(pressed & TESTS, Ordering::Relaxed);
        }
        if !any {
            quiet(st);
            return;
        }
        if let Some(r) = title.read(id).filter(|r| r.combustion) {
            st.read = Some((now, r));
        }
        let Some((_, r)) = st.read.filter(|r| now < r.0 + 250) else {
            quiet(st);
            return sorry("this car has no exhaust");
        };
        if (test == Some(Test::Up) && c.gear(true).sound == OFF) || (test == Some(Test::Down) && c.gear(false).sound == OFF) {
            if !c.shifts {
                return sorry("turn Shift sounds on first");
            }
            return sorry("pick a sound for that gear change first");
        }
        let higher = r.gear > 0 && r.gear < r.top;
        let mut x = Input { time: now, rpm: r.rpm, idle: r.idle, redline: r.redline, gear: r.gear, higher, ..Input::default() };
        st.redline = r.redline;
        script.driving(car, &mut x);
        // Standing on the handbrake the clutch is open and the engine revs freely.
        x.cut = r.throttle < 0.25 && r.target == r.gear && (!r.open || x.speed < 2.0);
        if c.on() && c.flames != NO_FLAMES && now % 1000 < 20 {
            script.flames_ready();
        }
        st.open = if !r.open {
            0
        } else if st.open == 0 {
            now
        } else {
            st.open
        };
        let rival = if c.hold || c.fast { self.rival(st, &c, &who, now) } else { Rival::default() };
        let target = (c.hold && !blocked && !rival.launch).then_some(0.01 * c.hold_rpm as f32);
        let hard = if blocked || st.fuel.is_none() { 0 } else { c.hard };
        st.limit = st.hold.tick(target, &x, ms, hard & 2 != 0);
        // Standing on the handbrake the clutch is open all the time, and that's no gear change.
        let shifting = r.target != r.gear || (r.open && x.speed >= 2.0);
        x.limit = st.limiter.tick(&x, shifting, c.on() && c.gear(true).sound != OFF) && !st.hold.on() && !blocked;
        let own = st.limiter.native(&x);
        let long = if st.hold.on() { c.launch_ms } else { c.hard_ms };
        let want = if st.hold.on() && hard & 2 != 0 {
            Some(Reading::want(0.01 * c.hold_rpm as f32 * r.redline, long))
        } else if x.limit && hard & 1 != 0 {
            // A little below the title's own, which then never cuts on its own.
            Some(Reading::want(0.999 * r.limit, long))
        } else {
            None
        };
        x.beats = self.bounce(st, r.engine, want);
        x.span = if want.is_some() { long as u32 } else { STEADY as u32 };
        x.bounce = want.is_some() || x.limit;
        if want.is_none() && own {
            x.beats = [Some(0), None];
        }
        // Held still it pops once it's there. Where Kerosene holds the engine it's enough that the driver wants it.
        x.launch = if rival.launch { c.hold && x.held() && !x.braked() && !x.limit } else { st.hold.on() && (want.is_some() || x.revs() > 0.01 * c.hold_rpm as f32 - 0.05) };
        if st.hold.on() && st.said & 1 << 17 == 0 {
            st.said |= 1 << 17;
            self.info(&format!("launch control holds {:.0} rpm", 0.01 * c.hold_rpm as f32 * x.redline));
        }
        let launching = !blocked && (st.hold.on() || (rival.launch && x.launch));
        self.spool(title, st, &c, &x, launching.then_some(ms));
        // Only on what was read in this tick.
        let act = if c.fast && !blocked && !rival.drives && st.read.is_some_and(|r| r.0 == now) {
            st.quick.tick(&x, r.target, r.top)
        } else {
            None
        };
        if let Some(act) = act
            && title.gearbox_free()
            && title.shift(id, act)
            && let Act::Into(gear) = act
            && gear != x.gear
        {
            if st.said & 1 << 20 == 0 {
                st.said |= 1 << 20;
                self.info(&format!("fast shift from {} to {gear} at {:.0} rpm", x.gear, x.rpm));
            }
            x.gear = gear; // heard right away
        }
        let shots = st.engine.tick(&c, &x, blocked, test.filter(|_| !wait));
        if c.on() && shots.is_empty() && !st.engine.previewing() && !wait {
            sorry("stop first, with the engine running");
        }
        // Kerosene's neutral, where only Kerosene knows the revs: its own free-rev pops stay.
        let neutral = st.open != 0 && now >= st.open + 400 && !x.hand;
        let others = page.quiet_others.is_none_or(|id| self.host.config().get_bool(id));
        let covers = !neutral && st.engine.covers(&c, &x);
        title.hush(others && covers);
        let game = page.game.map_or(0, |id| self.host.config().get_int(id)).clamp(GAME_RANGE.0, GAME_RANGE.1);
        if covers && game == 0 && self.punch.as_ref().is_some_and(Punch::works) {
            title.calm(id);
        }
        let mut place = None;
        if c.on() && !blocked && let Some(punch) = &self.punch {
            punch.ready(c.pop_punch, c.bang_punch);
            place = script.hears(car);
            if let Some((_, _, at, _)) = place {
                // One direction a tick, from a little above the exhausts.
                let from = [at[0], at[1], at[2] + 0.6];
                let hit = script.wall(car, from, st.street.way(), street::FAR);
                st.street.saw(from, hit, now);
            }
        }
        let echo = page.echo.map_or(100, |id| self.host.config().get_int(id)).clamp(ECHO_RANGE.0, ECHO_RANGE.1);
        let mut heard: Option<Shot> = None;
        for shot in &shots {
            if !st.fault && self.shoot(title, st, id, &c, shot, place, (shift, echo, game)) && heard.is_none_or(|h| shot.outshines(&h)) {
                heard = Some(*shot);
            }
        }
        if !shots.is_empty() && heard.is_none() {
            st.engine.refused();
            sorry("the game didn't take the sound for this car");
        }
        let back = page.flame_back.map_or(8, |id| self.host.config().get_int(id)).clamp(0, 50) as f32 * 0.01;
        self.burn(script, st, car, heard.as_ref(), back, now);
    }
}

impl NativeMod for PopsAndBangs {
    const HAS_OVERLAY: bool = true;
    const HAS_KEY_LISTENER: bool = true;
    const HAS_GAMEPAD_LISTENER: bool = true;

    fn init(host: Host) -> Result<Self, String> {
        let title = match Title::check(host) {
            Ok(title) => Some(title),
            Err(why) => {
                host.log(LogLevel::Warn, &format!("off: {why}"));
                None
            }
        };
        let punch = title.is_some().then(|| Punch::new(host));
        Ok(Self {
            host,
            started: Instant::now(),
            title,
            punch,
            page: Mutex::default(),
            pressed: AtomicU32::new(0),
            state: Mutex::default(),
            buttons: Mutex::default(),
            alive: AtomicU64::new(0),
            action: AtomicU32::new(0),
            limit: AtomicU32::new(1f32.to_bits()),
            view: Mutex::default(),
            drawer: Mutex::default(),
        })
    }

    fn register(&self, host: Host) -> Result<(), String> {
        if self.title.is_none() {
            return Ok(());
        }
        let c = host.config();
        let user = std::ptr::from_ref(self) as usize;
        let mut page = self.page.lock().map_err(|e| e.to_string())?;
        for (i, (f, v)) in FIELDS.iter().zip(values(&Config::default())).enumerate() {
            let row = (ROWS[i].0, brief(i));
            let id = match f.0 {
                key if list(key).is_some() => c.register_choice(f.0, row.0, row.1, list(key).unwrap_or_default(), v as u32, None, 0),
                _ if (f.1, f.2) == (0, 1) => c.register_bool(f.0, row.0, row.1, v != 0, None, 0),
                _ => c.register_int(f.0, row.0, row.1, v, f.1, f.2, f.3, None, 0),
            };
            page.rows.push(id.ok_or_else(|| format!("the setting {} could not be registered", f.0))?);
            if f.0 == "setup" {
                c.register_button("test_bang", BANG.0, BANG.1, press_bang, user);
                c.register_button("test_lift", LIFT.0, LIFT.1, press_lift, user);
                c.register_button("test_up", UP.0, UP.1, press_up, user);
                c.register_button("test_down", DOWN.0, DOWN.1, press_down, user);
            }
        }
        page.flame_back = c.register_int(
            "flame_back",
            BACK.0,
            BACK.1,
            8,
            BACK_RANGE.0,
            BACK_RANGE.1,
            BACK_RANGE.2,
            None,
            0,
        );
        page.timing = c.register_int(
            "punch_timing",
            TIMING.0,
            TIMING.1,
            0,
            TIMING_RANGE.0,
            TIMING_RANGE.1,
            TIMING_RANGE.2,
            None,
            0,
        );
        page.echo = c.register_int(
            "outdoor_echo",
            ECHO.0,
            ECHO.1,
            100,
            ECHO_RANGE.0,
            ECHO_RANGE.1,
            ECHO_RANGE.2,
            None,
            0,
        );
        page.game = c.register_int(
            "game_pop",
            GAME.0,
            GAME.1,
            0,
            GAME_RANGE.0,
            GAME_RANGE.1,
            GAME_RANGE.2,
            None,
            0,
        );
        page.quiet_others = c.register_bool(
            "quiet_others",
            QUIET.0,
            QUIET.1,
            true,
            None,
            0,
        );
        c.register_button("for_all", ALL.0, ALL.1, press_all, user);
        c.register_button("forget", DROP.0, DROP.1, press_forget, user);
        let action = host
            .actions()
            .action("menu", "Open the menu")
            .description("Change this car's pops while you drive.")
            .default_key(KeyChord::key(VK_F7))
            .default_pad(PadChord::new(menu::CHORD))
            .consume(true)
            .on_trigger(press_menu, user);
        match action {
            Some(id) => self.action.store(id, Ordering::Relaxed),
            None => host.log(LogLevel::Warn, "the menu's hotkey could not be registered"),
        }
        let mut st = self.state.lock().map_err(|e| e.to_string())?;
        match std::fs::read_to_string(self.file()) {
            Ok(text) => (st.book, st.old) = (Book::parse(&text), Book::old(&text)),
            Err(why) if why.kind() == std::io::ErrorKind::NotFound => {}
            Err(why) => host.log(LogLevel::Warn, &format!("{}: {why}", self.file().display())),
        }
        Ok(())
    }

    fn tick(&self, frame: u32, _: f64, player_ready: bool) {
        let (Some(title), Ok(page), Ok(mut st)) = (&self.title, self.page.lock(), self.state.lock()) else { return };
        let st = &mut *st;
        let now = self.now();
        st.limit = 1.0;
        if page.rows.len() != FIELDS.len() || !player_ready {
            st.engine.quiet();
            title.hush(false);
            title.spool(None);
            self.bounce(st, 0, None);
            self.alive.store(0, Ordering::Release);
            st.moved = 0;
            self.limit.store(1f32.to_bits(), Ordering::Release);
            self.browse(&page, st, frame, now);
            return;
        }
        let clock = Script(self.host).clock();
        st.step = clock.wrapping_sub(std::mem::replace(&mut st.clock, clock));
        if st.step != 0 {
            st.moved = now;
            self.alive.store(now, Ordering::Release);
        }
        if st.hook.is_none() && st.refused < 20 && (st.refused == 0 || frame.is_multiple_of(60)) {
            match title.hook() {
                Ok(handle) => {
                    st.hook = Some(handle);
                    self.info("ready: the exhaust sound hook is in place");
                }
                Err(why) => {
                    st.refused += 1;
                    if st.refused == 1 || st.refused == 20 {
                        self.host.log(LogLevel::Warn, &format!("the exhaust sound hook was refused ({why}), try {}", st.refused));
                    }
                }
            }
        }
        if st.hook.is_some() && st.fuel.is_none() && st.tried < 20 && (st.tried == 0 || frame.is_multiple_of(60)) {
            st.tried += 1;
            match title.hook_fuel() {
                Ok(handle) => {
                    st.fuel = Some(handle);
                    self.info("ready: the hard cut's hook is in place");
                }
                Err(why) if st.tried == 1 || st.tried == 20 => {
                    self.host.log(LogLevel::Warn, &format!("the hard cut's hook was refused ({why}), try {}", st.tried));
                }
                Err(_) => {}
            }
        }
        if st.hook.is_some() && st.whine.is_none() && st.asked < 20 && (st.asked == 0 || frame.is_multiple_of(60)) {
            st.asked += 1;
            match title.hook_whine() {
                Ok(handle) => {
                    st.whine = Some(handle);
                    self.info("ready: the turbo's hook is in place");
                }
                Err(why) if st.asked == 1 || st.asked == 20 => {
                    self.host.log(LogLevel::Warn, &format!("the turbo's hook was refused ({why}), try {}", st.asked));
                }
                Err(_) => {}
            }
        }
        let driving = self.sit(Script(self.host), title, st, now);
        self.browse(&page, st, frame, now);
        let pressed = self.pressed.swap(0, Ordering::Relaxed);
        if frame.is_multiple_of(6) || !st.started {
            self.sync(&page, st, now);
        }
        if pressed & (FOR_ALL | FORGET) != 0 {
            self.carry_out(&page, st, pressed, now);
        }
        self.drive(&page, st, pressed, driving, now);
        self.limit.store(st.limit.to_bits(), Ordering::Release);
    }

    fn overlay(&self, surface: &Overlay) {
        let view = self.view.lock().ok().and_then(|v| v.clone());
        // Kept through a stutter, not through a loading screen.
        if let Some(view) = view
            && self.now() < self.alive.load(Ordering::Acquire) + 1000
            && let Ok(mut drawer) = self.drawer.lock()
        {
            drawer.draw(surface, &view);
        }
    }

    fn on_key(&self, vk: u8, down: bool, repeats: u16, modifiers: u8) -> bool {
        let ready = self.ready();
        down && modifiers == 0 && self.buttons.lock().is_ok_and(|mut b| b.key(vk, repeats, ready))
    }

    fn on_gamepad(&self, slot: u32, connected: bool, pad: &mut Pad) -> u32 {
        let (ready, now) = (self.ready(), self.now());
        // As the pad sent them: Kerosene holds its combos' buttons back from the mods after it.
        let raw = self.host.input().pad_state(slot).map_or(pad.buttons, |p| p.buttons);
        let taken = self.buttons.lock().map_or(0, |mut b| b.poll(slot, connected, raw, pad.buttons, ready, now));
        pad.buttons &= !taken;
        if ready {
            pad.right_trigger = launch::pedal(f32::from_bits(self.limit.load(Ordering::Acquire)), pad.left_trigger, pad.right_trigger);
        }
        taken
    }

    fn shutdown(&self) {
        if let Some(punch) = &self.punch {
            punch.stop();
        }
        let (handle, others) = self.state.lock().map_or((None, [None; 2]), |mut st| (st.hook.take(), [st.fuel.take(), st.whine.take()]));
        for (title, other) in self.title.iter().flat_map(|t| others.iter().flatten().map(move |o| (t, *o))) {
            title.unhook(other);
        }
        if let (Some(title), Some(handle)) = (&self.title, handle) {
            title.unhook(handle);
            let hushed = title::HUSHED.load(Ordering::Relaxed);
            if hushed != 0 {
                self.info(&format!("{hushed} pops of other mods stayed quiet"));
            }
        }
    }
}

declare_mod!(PopsAndBangs);
