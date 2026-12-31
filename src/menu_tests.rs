use super::*;

const RB: u32 = PAD_RIGHT_SHOULDER;
const LEFT: u32 = PAD_DPAD_LEFT;
const DOWN: u32 = PAD_DPAD_DOWN;

fn pads() -> Buttons {
    Buttons { chord: CHORD, rival: RB | DOWN, rival_key: VK_F4, guarded: RB | DOWN, ..Buttons::default() }
}

#[test]
fn the_combo_opens_and_closes_and_never_reaches_the_title() {
    let mut b = pads();
    // Kerosene hides RB at first: only the raw buttons count.
    assert_eq!((b.poll(0, true, RB, 0, true, 0), b.open), (0, false));
    assert_eq!(b.poll(0, true, RB | LEFT, LEFT, true, 40) & CHORD, CHORD);
    assert!(b.open && b.presses.is_empty() && b.chord_held());
    // Let go: Kerosene hands RB's tap on afterwards.
    assert_eq!(b.poll(0, true, 0, 0, true, 90) & CHORD, CHORD);
    assert_eq!(b.poll(0, true, 0, RB, true, 200) & RB, RB);
    assert_eq!(b.poll(0, true, 0, 0, true, 400) & RB, 0);
    b.poll(0, true, RB, RB, true, 500);
    assert_eq!(b.poll(0, true, RB | LEFT, RB | LEFT, true, 540) & CHORD, CHORD);
    assert!(!b.open && b.presses.is_empty());
    assert_eq!(b.poll(0, true, RB, RB, true, 560) & CHORD, CHORD, "RB is still down");
    b.poll(0, true, 0, 0, true, 580);
    // A new press soon after is the title's.
    assert_eq!(b.poll(0, true, RB, RB, true, 600), LEFT, "only what was let go just now");
    assert_eq!(b.poll(0, true, RB, RB, true, 900), 0);
}

#[test]
fn the_radio_first_is_the_titles() {
    let mut b = pads();
    assert_eq!(b.poll(0, true, LEFT, LEFT, true, 0), 0);
    assert_eq!(b.poll(0, true, LEFT | RB, LEFT | RB, true, 300), 0);
    assert!(!b.open);
}

#[test]
fn a_larger_combo_is_another_mods() {
    let mut b = pads();
    let four = PAD_LEFT_SHOULDER | RB | DOWN | LEFT;
    for (now, raw) in [(0, RB), (20, RB | PAD_LEFT_SHOULDER), (40, four & !DOWN), (60, four), (80, RB | LEFT), (100, 0)] {
        assert_eq!(b.poll(0, true, raw, raw, true, now), 0);
    }
    assert!(!b.open);
    b.poll(0, true, RB | PAD_A, RB | PAD_A, true, 200);
    b.poll(0, true, RB | PAD_A | LEFT, RB | PAD_A | LEFT, true, 220);
    assert!(b.open, "the handbrake may be down");
}

#[test]
fn directions_repeat_and_stay_the_menus() {
    let mut b = pads();
    b.toggle();
    // Kerosene holds Down back too; the menu has it at once.
    assert_eq!(b.poll(0, true, DOWN, 0, true, 0), OWN);
    assert_eq!(b.presses, [Press::Down]);
    for t in 1..=100 {
        b.poll(0, true, DOWN, DOWN, true, t * 10);
    }
    let times = b.presses.len();
    assert!((6..=9).contains(&times), "{times}");
    b.presses.clear();
    b.poll(0, true, 0, 0, true, 1010);
    assert_eq!(b.poll(0, true, PAD_A, PAD_A, true, 1020), OWN);
    b.poll(0, true, PAD_A, PAD_A, true, 3000);
    assert_eq!(b.presses, [Press::Select], "A doesn't repeat");
    b.poll(0, true, PAD_B, PAD_B, true, 3010);
    assert_eq!(b.presses.last(), Some(&Press::Back));
    b.open = false; // what the script thread makes of it
    assert_ne!(b.poll(0, true, PAD_B, PAD_B, true, 3020) & PAD_B, 0, "until it's let go");
    b.poll(0, true, 0, 0, true, 3030);
    assert_eq!(b.poll(0, true, PAD_B, PAD_B, true, 3500), 0);
    // Pedals, sticks and the rest are never touched.
    b.open = true;
    assert_eq!(b.poll(0, true, PAD_X | PAD_Y | RB, PAD_X | PAD_Y | RB, true, 4000) & (PAD_X | PAD_Y | RB), 0);
}

#[test]
fn another_menu_wins() {
    let mut b = pads();
    b.toggle();
    b.poll(0, true, RB, 0, true, 0);
    b.poll(0, true, RB | DOWN, 0, true, 30);
    assert!(!b.open && b.presses.is_empty(), "Kerosene's combo");
    b.toggle();
    b.poll(1, true, PAD_DPAD_UP, 0, true, 100);
    assert!(!b.open && b.presses.is_empty(), "Kerosene's menu took Up");
    // Kerosene's menu is open: Left is its own, so RB + Left does nothing here.
    b.poll(0, true, 0, 0, true, 500);
    b.poll(0, true, RB, 0, true, 510);
    b.poll(0, true, RB | LEFT, RB, true, 540);
    assert!(!b.open);
    b.toggle();
    assert!(!b.key(VK_F4, 0, true) && !b.open);
}

#[test]
fn nothing_while_the_title_is_paused() {
    let mut b = pads();
    b.poll(0, true, RB, RB, false, 0);
    assert_eq!(b.poll(0, true, RB | LEFT, RB | LEFT, false, 30), 0);
    assert!(!b.open);
    b.toggle();
    assert_eq!(b.poll(1, true, PAD_A, PAD_A, false, 60), 0);
    assert!(!b.key(VK_UP, 0, false) && b.presses.is_empty());
    assert_eq!(b.poll(9, true, PAD_A, PAD_A, true, 60), 0, "no such pad");
}

#[test]
fn keys() {
    let mut b = pads();
    assert!(!b.key(VK_UP, 0, true), "closed");
    b.toggle();
    assert!(b.key(VK_UP, 0, true) && b.key(VK_UP, 1, true) && b.key(VK_RETURN, 0, true) && b.key(VK_RETURN, 1, true));
    assert!(!b.key(VK_W, 0, true));
    assert_eq!(b.presses, [Press::Up, Press::Up, Press::Select]);
}

#[test]
fn kerosenes_settings() {
    let (look, combo, key, guarded) =
        kerosene("# menu_pad=A+B\nmenu_pad=RB+Down\nmenu_x=0.6\nmenu_width=0.5\naccent=1\ntheme_file=\nmenu_key=auto\nclean_pad=none\nsearch_pad=LB+Y\n");
    assert_eq!((look.x, look.width, look.accents), (0.5, 0.5, ACCENTS[1]));
    assert_eq!((combo, key, guarded), (RB | DOWN, VK_F4, RB | DOWN | PAD_LEFT_SHOULDER | PAD_Y));
    let (look, combo, key, _) = kerosene("menu_pad=auto\nmenu_key=F6\naccent=2\ntheme_file=dark.ini\nmenu_x=nan\n");
    assert_eq!((look, combo, key), (Look::default(), RB | PAD_DPAD_UP, VK_F6));
    assert_eq!((names(CHORD, false), names(CHORD, true)), ("RB+Left".into(), "R1+Left".into()));
}

#[test]
fn moving_and_stepping() {
    let mut p = Place::default();
    p.go(false, 20);
    assert_eq!(p, Place { row: 19, top: 20 - VISIBLE });
    p.go(true, 20);
    assert_eq!(p, Place { row: 0, top: 0 });
    for _ in 0..VISIBLE {
        p.go(true, 20);
    }
    assert_eq!(p, Place { row: VISIBLE, top: 1 });
    assert_eq!((step(1, (0, 1, 1), false, true), step(0, (0, 1, 1), false, false)), (0, 1));
    assert_eq!((step(4, (0, 4, 1), true, true), step(0, (0, 4, 1), true, false)), (0, 4));
    assert_eq!((step(5000, (300, 5000, 100), false, true), step(80, (45, 300, 5), false, false)), (5000, 75));
}
#[test]
fn a_name_can_be_typed() {
    let mut b = Buttons { open: true, typing: true, ..Buttons::default() };
    for (vk, shift) in [(VK_S, true), (VK_K, false), (VK_Y, false), (VK_SPACE, false), (VK_3, false), (VK_NUMPAD0 + 7, false), (0xbd, false), (0xbd, true)] {
        assert!(b.typed(vk, 0, shift, true));
    }
    let text: String = b.presses.drain(..).map(|p| if let Press::Type(c) = p { c } else { panic!("{p:?}") }).collect();
    assert_eq!(text, "Sky 37-_");
    // What means something in the file can't be typed, and still doesn't reach the title. The F keys do.
    assert!(b.typed(0xdc, 0, true, true) && b.typed(VK_W, 0, false, true) && !b.typed(VK_F7, 0, false, true) && b.presses.len() == 1);
    b.presses.clear();
    // Held down: only erasing and letters go on.
    for vk in [VK_BACK, VK_RETURN, VK_ESCAPE] {
        b.typed(vk, 0, false, true);
        b.typed(vk, 3, false, true);
    }
    assert_eq!(b.presses, [Press::Erase, Press::Erase, Press::Select, Press::Back]);
    // Closed, or paused: all of them are the title's.
    assert!(!b.typed(VK_W, 0, false, false));
    b.open = false;
    assert!(!b.typed(VK_W, 0, false, true));
}
