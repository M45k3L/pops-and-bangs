# Pops & Bangs

Exhaust crackles, bangs, a DSG brap and flames, made with the game's own exhaust sounds.

- **Disclaimer: vibecoded** Written with AI (Claude), tested by driving around.
- **Works on its own.** Kerosene is not needed, and both can be on together.
- Made for game build 1.0.2.1. On any other build it stays off.

## Preview

Turn the sound on in the player, it may start muted.

**Lift-off at night**

https://github.com/user-attachments/assets/ed48a126-2ed6-4bee-a725-6ec4ab3c9909

**Launch control, then driving off**

https://github.com/user-attachments/assets/162619e6-e235-4ec8-978a-ab90c21d8ac4

**On the rev limiter**

https://github.com/user-attachments/assets/c02a8adb-2eb2-48c0-b227-b81fa3226f94

**Changing the hard cut length in the menu (the menu has changed a little since)**

https://github.com/user-attachments/assets/9fd5be2b-89fe-46a7-9ce8-5e985b32ab31

## Install

- For PengVIn on Linux. Close the game first.
- **Download:** unpack the zip from Releases into `~/.local/share/PengVIn/mods/`.
- **Or build it:** run `cargo build --release --locked`, then make a folder `pops-and-bangs` there.
- Put `target/release/libpops_and_bangs.so`, `mod.toml` and `README.md` into it.
- Then turn on **Pops & Bangs** on the launcher's Mods page.

## Start

- Turn the mod on, start the game and get in a car.
- Open the menu with **RB + D-Pad Left** or **F7** and pick a **Preset**.
- Change any sound setting and the preset becomes **Custom**, your own setup.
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

- Every car (model and plate) has its own settings from the first change you make in it.
- Each car keeps its Custom setup while you try other presets. Pick Custom to get it back.
- Change a sound setting on another preset and a new Custom replaces the old one.
- Launch control, the hard cut and fast shifts stay as they are with every preset.
- The settings above are those of the car you were in last, or of all other cars if you were on foot.

## Limiter and launch control

- **Launch control:** hold handbrake + accelerator, let go of the handbrake to launch.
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
