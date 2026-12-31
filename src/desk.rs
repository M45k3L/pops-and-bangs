//! The player's own presets in the menu: what is done with each of them, and typing its name. No title code.

use crate::book::Book;
use crate::menu::{Cell, Press};
use crate::pops::{OFF, SAVED, SLOTS};
use std::borrow::Cow;

/// What A does with a preset on its page; left and right choose.
const ACTS: [&str; 5] = ["Use", "Save over", "Rename", "Reset", "Delete"];
const OVER: usize = 1;
const NAME: usize = 2;
const RESET: usize = 3;
/// How often A has to be pressed for each. The player: "that would require pressing 3 times the confirm button".
const PRESSES: [usize; 5] = [1, 2, 1, 3, 3];
/// Letters of a name.
pub const LONGEST: usize = 20;
const HELP: &str = "Left and right choose what to do, A or Enter does it. Use: this car gets it. Save over: it becomes this car's setup, on every car that uses it. Reset: back to the default settings. Reset and Delete need 3 presses.";
const EMPTY: &str = "Free. A or Enter saves this car's setup here, under a name you type.";
const TYPE: &str = "Type a name on your keyboard, or keep the one that is there. Enter or A saves it, Esc or B goes back without saving.";

/// What the menu is to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Deed {
    Use(i64),
    Keep(i64, String),
    Rename(i64, String),
    Reset(i64),
    Delete(i64),
    /// Can't be: all places are taken, or the car's preset is Off.
    Full,
    Silent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Naming {
    slot: i64,
    text: String,
    /// What it is if nothing is typed.
    idea: String,
    /// Nothing typed yet: the first letter takes the place of the suggestion.
    fresh: bool,
    rename: bool,
    /// Told that the name is taken.
    warned: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Desk {
    act: usize,
    /// How often A was pressed for that already: what can't be undone needs it more than once.
    pressed: usize,
    pub naming: Option<Naming>,
}

impl Desk {
    /// Another row or page.
    pub fn leave(&mut self) {
        *self = Self::default();
    }
    /// "Save as preset" in `who`: into the first free place.
    pub fn save(&mut self, book: &Book, who: &str, preset: i64) -> Option<Deed> {
        match (SAVED..SAVED + SLOTS).find(|s| book.name(*s).is_none()) {
            _ if preset == OFF => Some(Deed::Silent),
            None => Some(Deed::Full),
            Some(slot) => {
                self.naming = Some(Naming { slot, text: book.suggestion(who), idea: book.suggestion(who), fresh: true, rename: false, warned: false });
                None
            }
        }
    }
    /// Left, right or A on the row of `slot`, in `who`, a car on `preset`.
    pub fn press(&mut self, book: &Book, who: &str, slot: i64, preset: i64, press: Press) -> Option<Deed> {
        let Some(name) = book.name(slot) else {
            if press == Press::Select {
                if preset == OFF {
                    return Some(Deed::Silent);
                }
                self.naming = Some(Naming { slot, text: book.suggestion(who), idea: book.suggestion(who), fresh: true, rename: false, warned: false });
            }
            return None;
        };
        let pressed = std::mem::take(&mut self.pressed) + 1;
        match (press, self.act) {
            (Press::Left, _) => self.act = (self.act + ACTS.len() - 1) % ACTS.len(),
            (Press::Right, _) => self.act = (self.act + 1) % ACTS.len(),
            (Press::Select, 0) => return Some(Deed::Use(slot)),
            (Press::Select, OVER) if preset == OFF => return Some(Deed::Silent),
            (Press::Select, NAME) => {
                self.naming = Some(Naming { slot, text: name.to_owned(), idea: name.to_owned(), fresh: true, rename: true, warned: false })
            }
            (Press::Select, act) if pressed >= PRESSES[act] => {
                self.act = 0;
                return Some(match act {
                    OVER => Deed::Keep(slot, name.to_owned()),
                    RESET => Deed::Reset(slot),
                    _ => Deed::Delete(slot),
                });
            }
            (Press::Select, _) => self.pressed = pressed,
            _ => {}
        }
        None
    }
    /// While a name is typed every press comes here.
    pub fn typed(&mut self, book: &Book, press: Press) -> Option<Deed> {
        let n = self.naming.as_mut()?;
        match press {
            Press::Type(c) => {
                if std::mem::take(&mut n.fresh) {
                    n.text.clear();
                }
                if n.text.len() < LONGEST && !(c == ' ' && n.text.is_empty()) {
                    n.text.push(c);
                }
                n.warned = false;
            }
            Press::Erase => {
                if std::mem::take(&mut n.fresh) {
                    n.text.clear();
                }
                n.text.pop();
                n.warned = false;
            }
            Press::Back => self.leave(),
            Press::Select => {
                let name = if n.text.trim().is_empty() { n.idea.clone() } else { n.text.trim().to_owned() };
                let (slot, rename) = (n.slot, n.rename);
                let other = book.taken(&name).filter(|o| *o != slot);
                if other.is_some() && (rename || !std::mem::replace(&mut n.warned, true)) {
                    n.warned = true;
                    return None;
                }
                self.leave();
                return Some(if rename { Deed::Rename(slot, name) } else { Deed::Keep(other.unwrap_or(slot), name) });
            }
            _ => {}
        }
        None
    }
    /// The rows of the presets' page, in a car on `preset`; `chosen`: the one the player is on.
    pub fn rows(&self, book: &Book, preset: i64, chosen: usize) -> Vec<(Cow<'static, str>, &'static str, Cell)> {
        (0..SLOTS)
            .map(|i| match book.name(SAVED + i) {
                None => ("Empty".into(), EMPTY, Cell::Button),
                Some(name) => {
                    let act = match self.pressed {
                        _ if i as usize != chosen => String::new(),
                        0 => ACTS[self.act].to_owned(),
                        n => format!("Press {} more", PRESSES[self.act] - n),
                    };
                    let label = if SAVED + i == preset { format!("{name} (this car)") } else { name.to_owned() };
                    (label.into(), HELP, if act.is_empty() { Cell::Link(String::new()) } else { Cell::List(act) })
                }
            })
            .collect()
    }
}

impl Naming {
    pub fn row(&self) -> (Cow<'static, str>, &'static str, Cell) {
        (format!("{}_", self.text).into(), TYPE, Cell::Link(format!("{} / {LONGEST}", self.text.len())))
    }
    pub fn says(&self) -> &'static str {
        match (self.warned, self.rename) {
            (true, true) => "Another preset has that name already",
            (true, false) => "That name is taken. Press again to save over it",
            (false, true) => "A new name for this preset",
            (false, false) => "This car's setup becomes a preset",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pops::{BAZOOKA, CUSTOM, Config, HARD};

    fn text(d: &mut Desk, b: &Book, name: &str) {
        name.chars().for_each(|c| assert_eq!(d.typed(b, Press::Type(c)), None));
    }
    fn setup(gap: i64) -> Config {
        Config { preset: CUSTOM, gap, ..Config::default().choose(HARD) }
    }

    /// The player: "default name would be custom 1, if there is already custom 1 then it will be named custom 2, that you can change".
    #[test]
    fn a_name_is_suggested_and_can_be_typed() {
        let (mut b, mut d) = (Book::default(), Desk::default());
        b.set("a", setup(100));
        for n in 1..=3 {
            assert_eq!(d.save(&b, "a", CUSTOM), None);
            let Some(Deed::Keep(slot, name)) = d.typed(&b, Press::Select) else { panic!() };
            assert_eq!((slot, name.as_str()), (SAVED + n - 1, format!("Custom {n}").as_str()));
            b.keep(slot, &name, "a");
            assert!(d.naming.is_none());
        }
        b.rename(SAVED + 1, "Skyline");
        assert_eq!(b.suggestion("a"), "Custom 2", "the first that is free");
        d.save(&b, "a", CUSTOM);
        text(&mut d, &b, " Drag ");
        assert_eq!(d.typed(&b, Press::Erase), None);
        text(&mut d, &b, "-R");
        assert_eq!(d.typed(&b, Press::Select), Some(Deed::Keep(SAVED + 3, "Drag-R".into())), "what's typed replaces the suggestion");
        // Erased altogether it's the suggestion again; too long is cut; and Esc saves nothing.
        d.save(&b, "a", CUSTOM);
        d.typed(&b, Press::Erase);
        assert_eq!(d.typed(&b, Press::Select), Some(Deed::Keep(SAVED + 3, "Custom 2".into())));
        d.save(&b, "a", CUSTOM);
        text(&mut d, &b, "abcdefghijklmnopqrstuvwxyz");
        assert_eq!(d.naming.as_ref().unwrap().text.len(), LONGEST);
        assert!(d.typed(&b, Press::Back).is_none() && d == Desk::default());
        assert_eq!(d.typed(&b, Press::Select), None);
    }
    #[test]
    fn nothing_is_lost_by_one_press() {
        let (mut b, mut d) = (Book::default(), Desk::default());
        b.set("a", setup(100));
        b.keep(SAVED, "One", "a");
        b.keep(SAVED + 1, "Two", "a");
        // A name that is there already.
        d.save(&b, "a", CUSTOM);
        text(&mut d, &b, "one");
        assert_eq!(d.typed(&b, Press::Select), None);
        assert!(d.naming.as_ref().unwrap().says().contains("again"));
        assert_eq!(d.typed(&b, Press::Select), Some(Deed::Keep(SAVED, "one".into())));
        // Another name after the warning isn't one.
        d.save(&b, "a", CUSTOM);
        text(&mut d, &b, "two");
        d.typed(&b, Press::Select);
        d.typed(&b, Press::Erase);
        assert_eq!(d.typed(&b, Press::Select), Some(Deed::Keep(SAVED + 2, "tw".into())));
        // Saving over it, resetting and deleting ask, the others don't.
        let mut act = |rights: usize, presses: usize| {
            d.leave();
            (0..rights).for_each(|_| assert_eq!(d.press(&b, "a", SAVED, CUSTOM, Press::Right), None));
            (0..presses).filter_map(|_| d.press(&b, "a", SAVED, CUSTOM, Press::Select)).collect::<Vec<_>>()
        };
        assert_eq!((act(0, 1), act(1, 1), act(1, 2)), (vec![Deed::Use(SAVED)], vec![], vec![Deed::Keep(SAVED, "One".into())]));
        assert_eq!((act(3, 2), act(3, 3)), (vec![], vec![Deed::Reset(SAVED)]));
        assert_eq!((act(4, 2), act(4, 3)), (vec![], vec![Deed::Delete(SAVED)]));
        // Choosing something else in between takes it back.
        d.leave();
        d.press(&b, "a", SAVED, CUSTOM, Press::Left);
        d.press(&b, "a", SAVED, CUSTOM, Press::Select);
        assert_eq!(d.rows(&b, CUSTOM, 0)[0].2, Cell::List("Press 2 more".into()));
        d.press(&b, "a", SAVED, CUSTOM, Press::Select);
        assert_eq!(d.rows(&b, CUSTOM, 0)[0].2, Cell::List("Press 1 more".into()));
        d.press(&b, "a", SAVED, CUSTOM, Press::Left);
        d.press(&b, "a", SAVED, CUSTOM, Press::Right);
        assert_eq!(d.press(&b, "a", SAVED, CUSTOM, Press::Select), None);
        // A name of another one can't be given; its own again can.
        d.leave();
        (0..2).for_each(|_| _ = d.press(&b, "a", SAVED, CUSTOM, Press::Right));
        d.press(&b, "a", SAVED, CUSTOM, Press::Select);
        // Erased altogether it keeps the one it had.
        let mut same = d.clone();
        same.typed(&b, Press::Erase);
        assert_eq!(same.typed(&b, Press::Select), Some(Deed::Rename(SAVED, "One".into())));
        text(&mut d, &b, "Two");
        assert!((0..3).all(|_| d.typed(&b, Press::Select).is_none()) && d.naming.is_some());
        text(&mut d, &b, "3");
        assert_eq!(d.typed(&b, Press::Select), Some(Deed::Rename(SAVED, "Two3".into())));
    }
    #[test]
    fn ten_and_no_more() {
        let (mut b, mut d) = (Book::default(), Desk::default());
        b.set("a", setup(100));
        for i in 0..SLOTS {
            assert_eq!(d.save(&b, "a", BAZOOKA), None, "a ready-made one can be saved too");
            let Some(Deed::Keep(slot, name)) = d.typed(&b, Press::Select) else { panic!("{i}") };
            b.keep(slot, &name, "a");
        }
        assert_eq!((d.save(&b, "a", CUSTOM), d.save(&b, "a", OFF)), (Some(Deed::Full), Some(Deed::Silent)));
        b.remove(SAVED + 4);
        assert_eq!(d.rows(&b, SAVED + 2, 0).iter().map(|r| &*r.0).collect::<Vec<_>>()[2..5], ["Custom 3 (this car)", "Custom 4", "Empty"]);
        assert_eq!((d.press(&b, "a", SAVED + 4, CUSTOM, Press::Select), d.typed(&b, Press::Select)), (None, Some(Deed::Keep(SAVED + 4, "Custom 5".into()))));
    }
}
