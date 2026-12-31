# Pops & Bangs

Exhaust crackles, bangs, a DSG brap and flames, with hard pops of its own or the game's exhaust sounds.

- **Disclaimer: vibecoded** Written with AI (Claude), tested by driving around.
- **Works on its own.** Kerosene is not needed, and both can be on together.
- Made for game build 1.0.2.1. On any other build it stays off.

## Preview

Turn the sound on in the player, it may start muted.

**On the rev limiter, then driving off (the flame colour comes from the mod shop)**

https://github.com/user-attachments/assets/897a52da-e853-467c-9d5f-e0db07cd3594

**Launch control with a slow hard cut, then the rev limiter**

https://github.com/user-attachments/assets/3bf32b7b-d18b-4462-8c2c-f9d7ddcaf721

**A drive through the city**

https://github.com/user-attachments/assets/9ffce73b-5dcf-4b83-8bac-45473d51f503

**Another car on the highway, with the normal flames**

https://github.com/user-attachments/assets/fe1a6063-18f3-4caf-a40c-67e71988c58a

## Install

- For PengVIn on Linux. Close the game first.
- **Download:** unpack the zip from Releases into `~/.local/share/PengVIn/mods/`.
- **Or build it:** run `cargo build --release --locked`, then make a folder `pops-and-bangs` there.
- Put `target/release/libpops_and_bangs.so`, `mod.toml` and `README.md` into it.
- Then turn on **Pops & Bangs** on the launcher's Mods page.

## Start

- Turn the mod on, start the game and get in a car.
- Open the menu with **RB + D-Pad Left** or **F7** and pick a **Preset**.
- Change any setting and the preset becomes **Custom**, your own setup for that car only.
- The menu explains every setting at the bottom.

## The menu

| In the menu | Keyboard | Controller |
|---|---|---|
| Move | Up / Down | D-Pad |
| Change a value | Left / Right | D-Pad Left / Right |
| Select | Enter | A |
| Back | Backspace | B |
| Close | F7 | RB + D-Pad Left |

- You can keep driving while it's open. Close it to try launch control.
- Both shortcuts can be changed in the game: Settings > PengVIn > Mods.

## Cars and presets

- **Custom is unique to each car.** Set up one car, then another, and each keeps its own setup.
- Get back in the first one and its setup is there again, also after a restart.
- A car is known by its model and plate. With a new plate it starts over.
- **Full Send** is a whole setup: deep bangs, a DSG brap, launch control, a hard cut and fast shifts.
- **Bomba** is another one: longer lift-offs, louder pops and a faster hard cut on the rev limiter.
- **Mid** is the calm one: a few pops, rarely a bang, one pop on each shift and no fast shifts.
- **Soft** is Mid without bangs and launch control, for an everyday car.
- A car keeps its Custom while you try these. Pick Custom to get it back.
- Change a setting on one of them and a new Custom replaces the old one.
- A car's first Custom starts as a copy of the preset that was on, or of Full Send if it was Off.
- The settings above are those of the car you were in last, or of all other cars if you were on foot.

## Shift sounds

- **Shift sounds** turns upshifts and downshifts off and on together, and keeps what you picked.
- **DSG brap** and **Single bang** are ready-made. The brap always sounds the same, however loud pops are.
- **Custom** is your own: pops, bangs, both or a brap, how many and how close together.
- The three Custom settings can only be changed in the menu while the sound is on Custom.

## Sound

- Pops, bangs and crackles are the mod's own. The game's sound isn't used unless you ask for it.
- **Pop punch** and **Bang punch** set how hard they hit: 0 is soft and muffled, 100 a hard, sharp crack.
- **Bang bass** adds a deep thump under every bang.
- **Outdoor echo** is what comes back after a pop: from the open air, and off the real walls around the car.
- **Original game pop** also plays the game's own pop. The game puts an echo on that one, as in a big hall.

## Flames

- **All:** each sound has its own, a short flash for a crackle, a flame for a pop, a big one for a bang.
- **Bangs only** and **Off** are there too, and **Flame size** scales them all.
- Fit coloured **Exhaust Flames** in the game's mod shop and all of the mod's flames have that colour.

## Limiter and launch control

- **Launch control:** hold handbrake + accelerator, let go of the handbrake to launch.
- A turbo or supercharger spools up while you hold it. **Turbo in launch control** turns this off.
- Hold the brake as well and the engine revs to its limiter instead.
- **Hard cut** makes the revs bounce, with a pop on every bounce, as fast as you set it.
- With an upshift sound on, a straight pull waits 1.5 seconds on the limiter before it pops.

## Together with Kerosene

- Kerosene's own pops stay quiet where this mod pops. The last setting above turns that off.
- If Kerosene's launch control or gearbox is on for a car, Kerosene's is used there.

## Credits

- **[Kerosene](https://github.com/ACDevkit/Kerosene)** by ACDevkit: the way to the exhaust sound, fast shifts.
- **Daniel210191:** made Kerosene's Drivetrain & Sound (#211), which the exhaust sound follows.
- **viper-community:** research into the game's gearbox, engine and exhaust, which Kerosene built on.
- **PengVIn contributors:** the mod SDK, taken from pengvin-community-mods.
- Details and their licences are in THIRD-PARTY.md.

## Licence

- Copyright (C) 2026 M45k3L, GPL-3.0-or-later. The full text is in LICENSE.

portwatch-verify-uevcmu5w1yrn
