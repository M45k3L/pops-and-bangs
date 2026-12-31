# Third-party credits

Pops & Bangs is GPL-3.0-or-later (see `LICENSE`). It contains no game files and no recordings: it plays the exhaust
sounds the game already has, and works out its own pops (Punch) itself.

## Kerosene (MIT)

<https://github.com/ACDevkit/Kerosene>, by ACDevkit and the Kerosene contributors.

- The way to the exhaust's sounds, with the places in the game's code it needs, follows Kerosene's Drivetrain & Sound,
  from Daniel210191's pull request #211.
- Fast shifts follow Kerosene's Fast Shifts.
- The in-game menu is drawn to look like Kerosene's.

Kerosene's licence:

    MIT License

    Copyright (c) 2026 ACDevkit and the Kerosene contributors (https://github.com/ACDevkit/Kerosene, https://kerosene.gg)

    Permission is hereby granted, free of charge, to any person obtaining a copy
    of this software and associated documentation files (the "Software"), to deal
    in the Software without restriction, including without limitation the rights
    to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
    copies of the Software, and to permit persons to whom the Software is
    furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice shall be included in all
    copies or substantial portions of the Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
    AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
    OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
    SOFTWARE.

## VIper Manual Transmission (GPL-3.0-or-later, research only)

<https://github.com/viper-mods/mod-manual-transmission>, by viper-community.

Kerosene's Drivetrain & Sound credits VIper for its research into the game's gearbox, engine, pedal and exhaust data.
This mod builds on what Kerosene took from it. No VIper code is included.

## PengVIn's mod SDK (MIT)

`sdk/pengvin-mod` is PengVIn's `pengvin-mod` crate, Copyright (c) 2026 PengVIn contributors, taken from
pengvin-community-mods (<https://git.gtahub.st/pengvin-community/pengvin-community-mods>). Only its `Cargo.toml` was
changed, so that it builds on its own. Its licence is in `sdk/pengvin-mod/LICENSE`.
