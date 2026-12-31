//! The menu over the running title: which presses are its own, where it is, and how it is drawn. No title code. It looks
//! like Kerosene's (MIT, ACDevkit), and takes the place, width and built-in colours chosen there.

use pengvin_mod::input::*;
use pengvin_mod::overlay::Overlay;
use std::borrow::Cow;

pub const CHORD: u32 = PAD_RIGHT_SHOULDER | PAD_DPAD_LEFT;
const DPAD: u32 = PAD_DPAD_UP | PAD_DPAD_DOWN | PAD_DPAD_LEFT | PAD_DPAD_RIGHT;
const OWN: u32 = DPAD | PAD_A | PAD_B;
/// Another mod can hand a held-back button on this long after it was let go.
const LATE: u64 = 250;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Up,
    Down,
    Left,
    Right,
    Select,
    Back,
    /// Only while a name is typed.
    Type(char),
    Erase,
}

/// What a key types in a name: nothing that could mean something in the file.
fn letter(vk: u8, shift: bool) -> Option<char> {
    Some(match vk {
        VK_A..=VK_Z if shift => vk as char,
        VK_A..=VK_Z => (vk as char).to_ascii_lowercase(),
        VK_1 if shift => '!',
        VK_7 if shift => '&',
        VK_0..=VK_9 if !shift => vk as char,
        VK_NUMPAD0..=VK_NUMPAD9 => (vk - VK_NUMPAD0 + b'0') as char,
        VK_SPACE => ' ',
        0xbd if shift => '_',
        0xbd | VK_SUBTRACT => '-',
        0xbb if shift => '+',
        VK_ADD => '+',
        0xbe | VK_DECIMAL => '.',
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug, Default)]
struct Slot {
    raw: u32,
    /// Pressed for the menu: the title doesn't get these until they are let go, and a little longer.
    kept: u32,
    kept_until: u64,
    /// The held direction, when it counts again, and how often it has.
    again: Option<(u32, u64, u32)>,
}

/// What the input thread knows. The script thread takes `presses`.
#[derive(Debug, Default)]
pub struct Buttons {
    pub open: bool,
    pub presses: Vec<Press>,
    /// Opens and closes the menu; 0 for none.
    pub chord: u32,
    /// The key that does too, for the hints.
    pub menu_key: u8,
    /// Kerosene's menu, which wins, and every button Kerosene may hold back for a combo.
    pub rival: u32,
    pub rival_key: u8,
    pub guarded: u32,
    /// The last press came from a pad (its slot), not the keyboard.
    pub pad: Option<u32>,
    /// A name is being typed: every key is the menu's.
    pub typing: bool,
    slots: [Slot; 8],
}

impl Buttons {
    /// All of a combo is down since this poll. A d-pad direction comes last: held first it is the title's (the radio).
    /// Other directions or shoulders make it a larger combo, another mod's.
    fn completes(chord: u32, raw: u32, new: u32) -> bool {
        let last = if chord & DPAD != 0 && chord & !DPAD != 0 { chord & DPAD } else { chord };
        let more = raw & !chord & (DPAD | PAD_LEFT_SHOULDER | PAD_RIGHT_SHOULDER);
        chord != 0 && raw & chord == chord && new & last != 0 && more == 0
    }
    pub fn chord_held(&self) -> bool {
        self.chord != 0 && self.slots.iter().any(|s| s.raw & self.chord == self.chord)
    }
    fn press(&mut self, press: Press) {
        if self.presses.len() < 32 {
            self.presses.push(press);
        }
    }
    pub fn toggle(&mut self) {
        self.open = !self.open;
        self.presses.clear();
    }

    /// One pad's buttons (`raw`), and those the mods before this one left (`seen`). Returns the ones the title and later
    /// mods don't get. `ready`: the title runs, so the menu can be used.
    pub fn poll(&mut self, slot: u32, connected: bool, raw: u32, seen: u32, ready: bool, now: u64) -> u32 {
        let Some(mut s) = self.slots.get(slot as usize).copied() else { return 0 };
        let raw = if connected { raw } else { 0 };
        let (new, gone) = (raw & !s.raw, s.raw & !raw);
        s.raw = raw;
        if s.kept & gone != 0 {
            s.kept_until = now + LATE;
        }
        // Pressed anew: no longer the press the menu had. Let go long enough ago: free again.
        s.kept &= !new;
        if now >= s.kept_until {
            s.kept &= raw;
        }
        // Another mod took a direction, A or B: its menu is open.
        let theirs = new & OWN & !self.guarded & !seen != 0;
        if !ready || theirs {
            self.open &= !theirs;
            s.again = None;
        } else if Self::completes(self.chord, raw, new) {
            self.toggle();
            self.pad = Some(slot);
            s.kept |= self.chord;
            s.again = None;
        } else if self.open && Self::completes(self.rival, raw, new) {
            self.open = false;
            s.again = None;
        } else if self.open {
            for (bit, press) in [
                (PAD_DPAD_UP, Press::Up),
                (PAD_DPAD_DOWN, Press::Down),
                (PAD_DPAD_LEFT, Press::Left),
                (PAD_DPAD_RIGHT, Press::Right),
                (PAD_A, Press::Select),
                (PAD_B, Press::Back),
            ] {
                if new & bit != 0 {
                    self.pad = Some(slot);
                    self.press(press);
                    s.again = (bit & DPAD != 0).then_some((bit, now + 350, 0));
                } else if let Some((held, at, times)) = s.again.filter(|a| a.0 == bit) {
                    if raw & held == 0 {
                        s.again = None;
                    } else if now >= at {
                        self.press(press);
                        s.again = Some((held, now + if times < 8 { 110 } else { 45 }, times + 1));
                    }
                }
            }
            s.kept |= new & OWN;
        }
        self.slots[slot as usize] = s;
        s.kept | if self.open && ready { OWN } else { 0 }
    }

    /// A key went down while a name is typed.
    pub fn typed(&mut self, vk: u8, repeats: u16, shift: bool, ready: bool) -> bool {
        // The F keys go on to do what they do.
        if !self.open || !ready || !self.typing || (VK_F1..=VK_F12).contains(&vk) {
            return false;
        }
        let press = match vk {
            VK_RETURN => (repeats == 0).then_some(Press::Select),
            VK_ESCAPE => (repeats == 0).then_some(Press::Back),
            VK_BACK => Some(Press::Erase),
            _ => letter(vk, shift).map(Press::Type),
        };
        if let Some(press) = press {
            self.pad = None;
            self.press(press);
        }
        true
    }
    /// A key went down. `true`: it was the menu's.
    pub fn key(&mut self, vk: u8, repeats: u16, ready: bool) -> bool {
        if !self.open || !ready {
            return false;
        }
        if vk == self.rival_key {
            self.open = false;
            return false;
        }
        let press = match vk {
            VK_UP => Press::Up,
            VK_DOWN => Press::Down,
            VK_LEFT => Press::Left,
            VK_RIGHT => Press::Right,
            VK_RETURN => Press::Select,
            VK_BACK => Press::Back,
            _ => return false,
        };
        self.pad = None;
        if repeats == 0 || !matches!(press, Press::Select | Press::Back) {
            self.press(press);
        }
        true
    }
}

const NAMES: [(u32, &str, &str); 14] = [
    (PAD_LEFT_SHOULDER, "LB", "L1"),
    (PAD_RIGHT_SHOULDER, "RB", "R1"),
    (PAD_LEFT_THUMB, "LS", "L3"),
    (PAD_RIGHT_THUMB, "RS", "R3"),
    (PAD_VIEW, "View", "Create"),
    (PAD_MENU, "Menu", "Options"),
    (PAD_A, "A", "Cross"),
    (PAD_B, "B", "Circle"),
    (PAD_X, "X", "Square"),
    (PAD_Y, "Y", "Triangle"),
    (PAD_DPAD_UP, "Up", "Up"),
    (PAD_DPAD_DOWN, "Down", "Down"),
    (PAD_DPAD_LEFT, "Left", "Left"),
    (PAD_DPAD_RIGHT, "Right", "Right"),
];

pub fn names(buttons: u32, playstation: bool) -> String {
    let found: Vec<_> = NAMES.iter().filter(|n| buttons & n.0 != 0).map(|n| if playstation { n.2 } else { n.1 }).collect();
    found.join("+")
}

/// Where the menu is, in shares of the picture, and its two colours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub accents: [u32; 2],
}

const ACCENTS: [[u32; 2]; 6] = [
    [0xa66b_ffff, 0xff5f_a8ff],
    [0xff3e_a5ff, 0x2ee6_ffff],
    [0x2ee6_ffff, 0xff3e_a5ff],
    [0xff8a_3dff, 0xff3e_7eff],
    [0x3cf5_beff, 0x2ee6_ffff],
    [0xff3b_4eff, 0x34d6_7aff],
];

impl Default for Look {
    fn default() -> Self {
        Self { x: 0.03, y: 0.07, width: 0.25, accents: ACCENTS[0] }
    }
}

/// Kerosene's `settings.ini`: how its menu looks and what opens it. Returns its combo, its key and all buttons it guards.
pub fn kerosene(ini: &str) -> (Look, u32, u8, u32) {
    let combo = |text: &str| text.split('+').try_fold(0, |all, name| NAMES.iter().find(|n| n.1.eq_ignore_ascii_case(name.trim())).map(|n| all | n.0));
    let (mut look, mut themed) = (Look::default(), false);
    let (mut rival, mut key, mut guarded) = (PAD_RIGHT_SHOULDER | PAD_DPAD_UP, VK_F4, 0);
    for (name, value) in ini.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('=')) {
        let value = value.trim();
        let share = |least: f32, most: f32, old: f32| value.parse().ok().filter(|v| (least..=most).contains(v)).unwrap_or(old);
        match name.trim() {
            "menu_x" => look.x = share(0.0, 0.9, look.x),
            "menu_y" => look.y = share(0.0, 0.5, look.y),
            "menu_width" => look.width = share(0.18, 0.5, look.width),
            "accent" => look.accents = value.parse().ok().and_then(|i: usize| ACCENTS.get(i)).copied().unwrap_or(ACCENTS[0]),
            "theme_file" => themed = !value.is_empty(),
            "menu_pad" => rival = combo(value).unwrap_or(rival),
            "menu_key" => {
                let f = value.strip_prefix(['F', 'f']).and_then(|n| n.parse().ok()).filter(|n| (1..=12u8).contains(n));
                key = f.map_or(if value == "auto" { VK_F4 } else { 0 }, |n| VK_F1 + n - 1);
            }
            other if other.ends_with("_pad") => guarded |= combo(value).unwrap_or(0),
            _ => {}
        }
    }
    if themed {
        look.accents = ACCENTS[0];
    }
    look.x = look.x.min(1.0 - look.width);
    (look, rival, key, guarded | rival)
}

pub const VISIBLE: usize = 14;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Place {
    pub row: usize,
    pub top: usize,
}

impl Place {
    /// Past an end is the other one.
    pub fn go(&mut self, down: bool, rows: usize) {
        self.row = (self.row + if down { 1 } else { rows - 1 }) % rows;
        self.top = self.top.clamp((self.row + 1).saturating_sub(VISIBLE), self.row);
    }
}

/// The value one step on: a switch turns over, a list goes round, a number stops at its ends.
pub fn step(value: i64, field: (i64, i64, i64), list: bool, up: bool) -> i64 {
    let (least, most, by) = field;
    if (least, most) == (0, 1) {
        return 1 - value;
    }
    let next = value + if up { by } else { -by };
    match list {
        true if next > most => least,
        true if next < least => most,
        _ => next.clamp(least, most),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Switch(bool),
    List(String),
    /// The value in words, and how far along it is.
    Slider(String, f32),
    /// Can't be changed now.
    Locked(String),
    Button,
    /// Leads to another page; what is set there in a word.
    Link(String),
}

/// A row: its name, its help and its value.
pub type Line = (Cow<'static, str>, &'static str, Cell);

#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub look: Look,
    pub title: &'static str,
    pub crumb: String,
    pub rows: Vec<Line>,
    pub place: Place,
    /// Two on the first line, three on the second.
    pub hints: [String; 5],
}

const TITLE: usize = 0;
const ROW: usize = 1;
const HELP: usize = 2;
const SMALL: usize = 3;
const HINT: usize = 4;
/// Text sizes, in shares of the picture's height.
const SIZES: [f32; 5] = [0.022, 0.018, 0.015, 0.0135, 0.0125];

/// Measured once for a picture size and menu width.
#[derive(Debug, Default)]
pub struct Drawer {
    size: [f32; 3],
    /// The page `help` is of.
    title: &'static str,
    /// The host's scale and line height for each of `SIZES`.
    fonts: [(f32, f32); 5],
    help: Vec<Vec<String>>,
}

fn colour(c: u32) -> [f32; 4] {
    [24, 16, 8, 0].map(|by| (c >> by & 0xff) as f32 / 255.0)
}
fn faded(c: u32, alpha: u32) -> u32 {
    c & 0xffff_ff00 | alpha
}

struct Pen<'a> {
    on: &'a Overlay,
    fonts: &'a [(f32, f32); 5],
}

impl Pen<'_> {
    fn px(&self, n: f32) -> f32 {
        (n * self.on.height / 1080.0).max(1.0)
    }
    fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: u32) {
        self.on.rect(x, y, w, h, colour(c), 0.0);
    }
    fn across(&self, x: f32, y: f32, w: f32, h: f32, left: u32, right: u32) {
        let (l, r) = (colour(left), colour(right));
        self.on.rect_gradient(x, y, w, h, &[l, r, r, l]);
    }
    fn width(&self, text: &str, font: usize) -> f32 {
        self.on.measure(text, self.fonts[font].0).0
    }
    /// Capitals centred on `middle`. `align`: 0 left, 1 centre, 2 right.
    fn text(&self, text: &str, x: f32, middle: f32, font: usize, c: u32, align: i32) {
        let (scale, line) = self.fonts[font];
        let y = middle + 0.339 * SIZES[font] * self.on.height - 0.78 * line;
        self.on.text(x, y, text, scale, colour(c), align);
    }
    /// How wide a value's box is: `usual`, or for revs what the longest of them needs, so that it stays while they change.
    fn room(&self, value: &str, usual: f32) -> f32 {
        if value.contains(" rpm (") { usual.max(self.width("88888 rpm (100%)", ROW) + self.px(24.0)) } else { usual }
    }
    fn arrow(&self, x: f32, middle: f32, right: bool, c: u32) {
        let (w, h) = (self.px(5.0), self.px(5.0));
        let (tip, back) = if right { (x + w, x) } else { (x, x + w) };
        self.on.triangle(tip, middle, back, middle - h, back, middle + h, colour(c));
    }
    fn fit(&self, text: &str, font: usize, room: f32) -> String {
        if self.width(text, font) <= room {
            return text.to_owned();
        }
        let mut short = text.to_owned();
        while short.pop().is_some() {
            let cut = format!("{}...", short.trim_end());
            if self.width(&cut, font) <= room {
                return cut;
            }
        }
        String::new()
    }
    fn wrap(&self, text: &str, font: usize, room: f32) -> Vec<String> {
        let mut lines = vec![String::new()];
        for word in text.split(' ') {
            let last = lines.last_mut().expect("never empty");
            let longer = if last.is_empty() { word.to_owned() } else { format!("{last} {word}") };
            if last.is_empty() || self.width(&longer, font) <= room {
                *last = longer;
            } else {
                lines.push(word.to_owned());
            }
        }
        lines
    }
}

impl Drawer {
    pub fn draw(&mut self, on: &Overlay, view: &View) {
        const TEXT: u32 = 0xe9e4_f5ff;
        const CHOSEN: u32 = 0xffff_ffff;
        const DIM: u32 = 0xa59c_bdff;
        const ON: u32 = 0x3cf5_beff;
        const OFF: u32 = 0x857c_99ff;
        let (wide, high) = (on.width, on.height);
        if !(wide >= 320.0 && high >= 200.0) || view.rows.is_empty() {
            return;
        }
        let share = |s: f32| (s * high).round();
        let (x, w) = ((view.look.x * wide).round(), (view.look.width * wide).round());
        let pad = 0.012 * wide;
        if self.size != [wide, high, w] {
            self.fonts = SIZES.map(|size| {
                let scale = on.text_scale(size);
                (scale, on.measure("Ag", scale).1)
            });
            (self.size, self.title) = ([wide, high, w], "");
        }
        if self.title != view.title {
            let pen = Pen { on, fonts: &self.fonts };
            self.help = view.rows.iter().map(|r| pen.wrap(r.1, HELP, w - pad * 2.0)).collect();
            self.title = view.title;
        }
        let pen = Pen { on, fonts: &self.fonts };
        let [accent, second] = view.look.accents;
        let mut y = share(view.look.y);

        let h = share(0.036);
        pen.across(x, y, w, h, 0x2a14_50fa, 0x0f0a_1cfa);
        pen.text(view.title, x + pad, y + h * 0.5, TITLE, CHOSEN, 0);
        let count = format!("{} / {}", view.place.row + 1, view.rows.len());
        pen.text(&count, x + w - pad, y + h * 0.5, SMALL, DIM, 2);
        pen.across(x, y + h - pen.px(2.0), w, pen.px(2.0), accent, second);
        y += h;

        let h = share(0.024);
        pen.rect(x, y, w, h, 0x140e_22f0);
        pen.text(&pen.fit(&view.crumb, SMALL, w - pad * 2.0), x + pad, y + h * 0.5, SMALL, DIM, 0);
        y += h;

        let h = share(0.0335);
        let shown = view.rows.len().min(VISIBLE);
        let top = view.place.top.min(view.rows.len() - shown);
        let list = h * shown as f32;
        pen.rect(x, y, w, list, 0x0e0a_17e0);
        let right = x + w - pad - pen.px(8.0);
        for (i, (label, _, cell)) in view.rows.iter().enumerate().skip(top).take(shown) {
            let (at, chosen) = (y + h * (i - top) as f32, i == view.place.row);
            let middle = at + h * 0.5;
            if chosen {
                pen.across(x, at, w, h, faded(accent, 0x66), faded(second, 0x1c));
                pen.rect(x, at, pen.px(4.0), h, accent);
                pen.rect(x + pen.px(4.0), at, pen.px(2.0), h, faded(second, 0x90));
            } else if i % 2 == 1 {
                pen.rect(x, at, w, h, 0xffff_ff07);
            }
            let ink = if matches!(cell, Cell::Locked(_)) {
                faded(DIM, 0x90)
            } else if chosen {
                CHOSEN
            } else {
                TEXT
            };
            let arrows = if chosen { accent } else { DIM };
            let end = match cell {
                Cell::Switch(state) => {
                    let (tw, th) = (pen.px(30.0), pen.px(14.0));
                    let (tx, ty) = (right - tw, middle - th * 0.5);
                    let c = if *state { ON } else { OFF };
                    pen.rect(tx, ty, tw, th, if *state { faded(ON, 0x48) } else { 0x2c26_39ff });
                    let knob = pen.px(12.0);
                    let kx = if *state { tx + tw - knob - pen.px(2.0) } else { tx + pen.px(2.0) };
                    pen.rect(kx, ty + pen.px(2.0), knob, th - pen.px(2.0) * 2.0, c);
                    let word = if *state { "ON" } else { "OFF" };
                    pen.text(word, tx - pen.px(8.0), middle, SMALL, c, 2);
                    tx - pen.px(48.0)
                }
                Cell::List(value) => {
                    // A name can be long: the arrows make room for it.
                    let bw = (0.104 * wide).max(pen.width(value, ROW) + pen.px(34.0)).min(w * 0.6);
                    pen.arrow(right - bw, middle, false, arrows);
                    pen.arrow(right - pen.px(5.0), middle, true, arrows);
                    pen.text(value, right - bw * 0.5, middle, ROW, ink, 1);
                    right - bw - pen.px(8.0)
                }
                Cell::Slider(value, along) => {
                    let bw = pen.room(value, 0.076 * wide).min(w * 0.5);
                    let along = along.clamp(0.0, 1.0);
                    let end = |stop: bool| if stop { faded(arrows, 0x40) } else { arrows };
                    pen.arrow(right - bw, middle, false, end(along <= 0.0));
                    pen.arrow(right - pen.px(5.0), middle, true, end(along >= 1.0));
                    pen.text(value, right - bw * 0.5, middle, ROW, ink, 1);
                    let (bx, by, long) = (right - bw + pen.px(14.0), at + h - pen.px(5.0), bw - pen.px(28.0));
                    pen.rect(bx, by, long, pen.px(2.0), 0xffff_ff16);
                    pen.rect(bx, by, (long * along).max(pen.px(2.0)), pen.px(2.0), if chosen { accent } else { faded(accent, 0x70) });
                    right - bw - pen.px(8.0)
                }
                Cell::Locked(value) => {
                    let bw = pen.room(value, 0.076 * wide).min(w * 0.5);
                    pen.text(value, right - bw * 0.5, middle, ROW, ink, 1);
                    right - bw - pen.px(8.0)
                }
                Cell::Button => {
                    pen.arrow(right - pen.px(5.0), middle, true, arrows);
                    right - pen.px(16.0)
                }
                Cell::Link(now) => {
                    pen.arrow(right - pen.px(5.0), middle, true, arrows);
                    let end = right - pen.px(16.0);
                    let room = end - (x + pad) - pen.width(label, ROW) - pen.px(20.0);
                    let now = pen.fit(now, SMALL, room.max(0.0));
                    pen.text(&now, end, middle, SMALL, DIM, 2);
                    end - pen.width(&now, SMALL) - pen.px(8.0)
                }
            };
            let left = x + pad + if chosen { pen.px(4.0) } else { 0.0 };
            pen.text(&pen.fit(label, ROW, end - left), left, middle, ROW, ink, 0);
        }
        if view.rows.len() > shown {
            let (tall, n) = (list - pen.px(8.0), view.rows.len() as f32);
            let bar = tall * shown as f32 / n;
            let bx = x + w - pen.px(7.0);
            pen.rect(bx, y + pen.px(4.0), pen.px(3.0), tall, 0xffff_ff16);
            pen.rect(bx, y + pen.px(4.0) + tall * top as f32 / n, pen.px(3.0), bar, accent);
        }
        y += list;

        // As tall as the longest text needs, so the menu keeps its size.
        let line = share(0.0195);
        let gap = share(0.008);
        let most = self.help.iter().map(Vec::len).max().unwrap_or(1);
        let h = line * most as f32 + gap * 2.0;
        pen.rect(x, y, w, h, 0x0a07_12f0);
        pen.across(x, y, w, pen.px(1.0), faded(accent, 0xa0), faded(second, 0x40));
        pen.rect(x, y + pen.px(6.0), pen.px(2.0), h - pen.px(12.0), second);
        for (i, text) in self.help.get(view.place.row).into_iter().flatten().enumerate() {
            pen.text(text, x + pad, y + gap + line * (i as f32 + 0.5), HELP, TEXT, 0);
        }
        y += h;

        let h = share(0.021);
        pen.rect(x, y, w, h * 2.0 + pen.px(4.0), 0x0705_0df5);
        pen.across(x, y + h * 2.0 + pen.px(2.0), w, pen.px(2.0), accent, second);
        for (i, hint) in view.hints.iter().enumerate() {
            let (column, columns, row) = if i < 2 { (i, 2.0, 0.0) } else { (i - 2, 3.0, 1.0) };
            let middle = y + pen.px(2.0) + h * (row + 0.5);
            pen.text(hint, x + w * (column as f32 + 0.5) / columns, middle, HINT, DIM, 1);
        }
    }
}

#[cfg(test)]
#[path = "menu_tests.rs"]
mod tests;
