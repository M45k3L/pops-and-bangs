# Pops & Bangs

Exhaust pops, bangs, a DSG brap, flames and a burning torch for every car, tuned from a menu in the game.

- **Disclaimer: vibecoded** Written with AI (Claude), tested by driving around.
- **Works on its own.** Kerosene is not needed, and both can be on together.
- Made for game build 1.0.2.1. On any other build it stays off.

## What it does

- **Lift-off pops:** let go of the accelerator and the exhaust crackles, pops and bangs as the revs fall.
- **Shift sounds:** a DSG brap, a single bang or your own mix, set separately for upshifts and downshifts.
- **Rev limiter:** pops on every bounce, with a hard cut as fast or slow as you like.
- **Launch control:** holds the revs on the handbrake, with pops and a turbo that spools up.
- **Torch:** one long flame from the exhausts when you let go, and a loud bang when it goes out.
- **Flames** for every sound. They follow the car's own pipes and take the colour from the mod shop.
- **Real surroundings:** pops echo off walls, ring in tunnels and garages, and come back from bridges.
- **Presets:** five ready-made ones, ten places for your own, and every car keeps its own setup.
- **Fast shifts:** the automatic changes gear at once under power.

## Preview

**[Watch the full video on YouTube (7 minutes)](https://www.youtube.com/watch?v=aUdwufjPNZQ)**, or three short clips:

Turn the sound on in the player, it may start muted.

**Setting the rev limiter in the menu, then driving off (the flame colour comes from the mod shop)**

https://github.com/user-attachments/assets/3eb713f5-f856-42cd-9537-14a64486eef0

**From the city onto the highway**

https://github.com/user-attachments/assets/0bc68e8e-7765-4b8c-af91-f47b771135e5

**Saving a preset while driving, then the rev limiter under a bridge**

https://github.com/user-attachments/assets/fd4bb73b-d017-4991-af3e-c1e1bd9798e2

## Install

- For PengVIn on Linux. Close the game first.
- **Download:** unpack the zip from Releases into `~/.local/share/PengVIn/mods/`.
- **Or build it:** run `cargo build --release --locked`, then make a folder `pops-and-bangs` there.
- Put `target/release/libpops_and_bangs.so`, `mod.toml` and `README.md` into it.
- Then turn on **Pops & Bangs** on the launcher's Mods page.

## Start

- Turn the mod on, start the game and get in a car. Nothing pops yet: every new car starts with it all off.
- Open the menu with **RB + D-Pad Left** or **F7** and pick a **Preset**.
- Change anything you like. The preset then becomes **Custom**, your own setup for that car only.
- Stop with the engine running to use the **Test** buttons: bang, lift-off, upshift, downshift and torch.

## The menu

| In the menu | Keyboard | Controller |
|---|---|---|
| Move | Up / Down | D-Pad |
| Change a value | Left / Right | D-Pad Left / Right |
| Select | Enter | A |
| Back | Backspace | B |
| Close | F7 | RB + D-Pad Left |

- The bottom of the menu explains the setting you are on.
- In a car, RPM settings show both numbers, like 6300 rpm (90%). The percentage is of that car's redline.
- You can keep driving while it's open. Close it to try launch control.
- Both shortcuts can be changed in the game: Settings > PengVIn > Mods.
- The same settings are in the launcher too, for the car you were in last.

## Presets

| Preset | Off the accelerator | Gear changes | Limiter and launch |
|---|---|---|---|
| **Default** | nothing | nothing | nothing |
| **Light pops** | a few soft pops, no bangs | nothing | nothing |
| **Mid pops** | pops, now and then a bang | one pop each | nothing |
| **Hard pops** | pops and bangs | DSG brap up, a bang down, fast shifts | pops, launch control, hard cut |
| **BAZOOKA** | louder, with more bangs | the same, louder | the same, louder |
| **Torch with bang** | a long flame, then a loud bang | nothing | nothing |

- **Off** silences the mod for that car. Fast shifts and launch control still work if you switch them on.
- **Custom** is unique to each car. It waits while you try the presets: pick Custom to get it back.
- Change a setting on a preset and a new Custom replaces the old one.
- A car is known by its model and plate, also after a restart. With a new plate it starts over.

### Your own presets

- **Save as preset** keeps everything set for this car, except where its flames are.
- The menu suggests the car's model as the name. Keep it, or type your own on the keyboard.
- Then pick it in any other car, like the ready-made ones. There is room for ten.
- **My presets** lists them. Left and right choose what to do, A or Enter does it:

| Action | Presses | What it does |
|---|---|---|
| Use | 1 | This car gets it |
| Save over | 2 | It becomes this car's setup, on every car that uses it |
| Rename | 1 | Asks for a new name |
| Reset | 3 | Everything off again, the name stays |
| Delete | 3 | Gone. Cars that used it go back to their own Custom |

- The launcher shows new names after the next start of the game.

## All settings

| Page | What you can set |
|---|---|
| **Pops** | how far to press first, from and until which RPM, spacing, randomness, bang chance, heat |
| **Shifts** | the sound of upshifts and downshifts, from which RPM, your own mix, fast shifts |
| **Limiter & launch** | limiter pops, launch control and its RPM, hard cut and its two speeds, turbo |
| **Sound** | loudness of pops, bangs and brap, punch, bass, echoes, timing, the game's own pop |
| **Flames** | which sounds have one, size, distance |
| **Torch** | what lights it, how long it burns, what puts it out, the end bang, pops of its own |
| **Torch look** | brightness, flames per pipe, width, length, speed, how it follows the car, sound |
| **Flame position** | angle down and sideways, further back, further out, higher |
| **Cars** | use this car's settings everywhere, forget them, quiet Kerosene |

### Pops

- They play between the two RPM levels. **Pop spacing** and **Random spacing** set the rhythm.
- **Needs heat:** they only start after a few seconds of hard driving, and stop when the exhaust cools down.

### Shifts

- **DSG brap** and **Single bang** are ready-made.
- **Custom** is your own: pops, bangs, both or a brap, how many and how close together.
- The three Custom settings can only be changed in the menu while the sound is on Custom.

### Limiter and launch control

- **Launch control:** hold handbrake + accelerator, let go of the handbrake to launch.
- Hold the brake as well and the engine revs to its limiter instead.
- **Hard cut** makes the revs bounce, with a pop on every bounce. The limiter and the launch each have a speed.
- The limiter only pops and bounces with the accelerator at 90 % or more.
- It pops at once when the wheels spin or slide. With grip it waits 0.4 seconds for the next gear.

### Sound

- Pops, bangs and crackles are the mod's own. The game's sound isn't used unless you ask for it.
- **Pop punch** and **Bang punch** set how hard they hit: 0 is soft and muffled, 100 a hard, sharp crack.
- **Bang bass** adds a deep thump under every bang. A louder brap is also sharper, and it echoes.
- **Outdoor echo** comes from the open air and off the real walls around the car.
- **Tunnel echo** is how loud a tunnel, a garage or a bridge above rings on. The mod sees the roof itself.
- **Original game pop** also plays the game's own pop. The game puts an echo on that one, as in a big hall.

### Flames

- **All:** a short flash for a crackle, a flame for a pop, a big one for a bang. Or **Bangs only**, or **Off**.
- Fit coloured **Exhaust Flames** in the game's mod shop and all of the mod's flames have that colour.
- **Flame position:** the mod reads from the car where its pipes are and point to. Correct it here if needed.
- It is saved for each car, whatever preset it's on. **Back to Auto** undoes it.

### Torch

- Press the accelerator almost all the way, then let go. A moment later the torch lights.
- Pressing the accelerator again blows it out with a bang. It can also end by itself, after a time you set.
- It comes instead of the lift-off pops: switching one on switches the other off.
- Everything about it can be changed, from how far to press to how many flames come out of each pipe.

## Together with Kerosene

- Kerosene's own pops stay quiet where this mod pops. **Quiet Kerosene** on the Cars page turns that off.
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
