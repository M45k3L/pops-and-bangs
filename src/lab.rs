//! Only in builds with `--features lab`, never in a release: shows the title's flames one after another as `lab.txt` in the mod's
//! folder says, and is changed while the title runs.
//!
//! `try <hash> <name>`: does the title have it? `secs <n>`: how long each is shown. And in turn, with its number on the screen:
//! `show <words>`, and under it what it's made of, each a line, all at once:
//! `loop|once <hash> every=<ms> scale=<x> turn=<radians> back=<cm> up=<cm> tint=<rrggbb> alpha=<0-1> evo=<hash>:<0-1>`.
//! Or `flow <hash> n=<how many> ms=<time out> back=<cm> to=<cm> scale=<x> grow=<x> up=<cm> rise=<cm> fade=<part> ease=<power>`: they
//! move from the exhaust to there and grow, one behind the other.
//! `turn` is in radians: 1.5708 makes what would rise point backwards.
//! `torch piece= lap= fan= reach= cone= demo=1`: how the mod's own torch looks; `demo`: it burns again and again, from the redline down.
//! `once` takes `wait=<ms>`, how long after the others it starts, and `alpha`.
//! Or `series <hash> n= every= step=<ms> back= to= scale= grow= curve=<power> vary=<part> alpha= tint=`: places from the exhaust to
//! there, each lit so many ms after the one before it, and again every so many.

use crate::title::Script;
use crate::torch::{Fire, Look};
use pengvin_mod::{Host, LogLevel};

#[derive(Clone, Debug)]
struct Layer {
    effect: u32,
    once: bool,
    every: u64,
    scale: f32,
    turn: f32,
    back: f32,
    up: f32,
    tint: Option<[u8; 3]>,
    alpha: Option<f32>,
    evo: Vec<(u32, f32)>,
    /// How long after the start of the flame it's lit first.
    wait: u64,
    /// Of a flow: how many, how long each is on its way in ms, where to, how big and how high there, and how it fades.
    n: usize,
    ms: f32,
    to: f32,
    grow: f32,
    rise: f32,
    fade: f32,
    ease: f32,
    /// Of a series: how long after the one before, how much slower it grows at first, how uneven, and when each is due.
    series: bool,
    step: u64,
    curve: f32,
    vary: f32,
    due: Vec<u64>,
    /// When it's due again, and what burns of it now, since when.
    next: u64,
    lit: Vec<(u32, u64)>,
}

#[derive(Clone, Debug)]
struct Show {
    words: String,
    layers: Vec<Layer>,
}

#[derive(Default)]
pub struct Lab {
    looked: u64,
    text: String,
    tries: Vec<(u32, String)>,
    shows: Vec<Show>,
    secs: u64,
    now: Option<(usize, u64)>,
    next: u64,
    /// How often each one shown had to be lit again, and how long one lasted.
    again: u32,
    lasted: u64,
    exhausts: Vec<[f32; 3]>,
    pub look: Look,
    demo: bool,
    noise: u32,
}

impl Lab {
    fn read(&mut self, host: Host, script: Script) {
        let text = std::fs::read_to_string(std::path::PathBuf::from(host.data_dir()).join("lab.txt")).unwrap_or_default();
        if text == self.text {
            return;
        }
        self.dark(script);
        self.now = None;
        (self.tries, self.shows, self.secs) = (vec![], vec![], 5);
        (self.look, self.demo) = (Look::default(), false);
        for line in text.lines() {
            let w: Vec<&str> = line.split_whitespace().collect();
            let hex = |s: &str| u32::from_str_radix(s, 16).unwrap_or(0);
            match w[..] {
                ["try", hash, name] => self.tries.push((hex(hash), name.into())),
                ["torch", ..] => {
                    for (key, value) in w[1..].iter().filter_map(|w| w.split_once('=')) {
                        let number = value.parse::<f32>().unwrap_or(0.0);
                        match key {
                            "piece" => self.look.piece = number,
                            "lap" => self.look.lap = number,
                            "fan" => self.look.fan = number,
                            "reach" => self.look.reach = number.max(0.1),
                            "cone" => self.look.cone = number > 0.0,
                            "demo" => self.demo = number > 0.0,
                            _ => {}
                        }
                    }
                }
                ["secs", n] => self.secs = n.parse().unwrap_or(5),
                ["show", ..] => self.shows.push(Show { words: w[1..].join(" "), layers: vec![] }),
                [how @ ("loop" | "once" | "flow" | "series"), effect, ..] => {
                    let mut l = Layer {
                        effect: hex(effect),
                        once: how == "once",
                        every: 50,
                        scale: 1.0,
                        turn: 0.0,
                        back: 0.0,
                        up: 0.0,
                        tint: None,
                        alpha: None,
                        evo: vec![],
                        wait: 0,
                        n: 0,
                        ms: 400.0,
                        to: 1.0,
                        grow: 1.0,
                        rise: 0.0,
                        fade: 0.3,
                        ease: 1.0,
                        series: how == "series",
                        step: 30,
                        curve: 1.5,
                        vary: 0.12,
                        due: vec![],
                        next: 0,
                        lit: vec![],
                    };
                    l.n = if matches!(how, "flow" | "series") { 5 } else { 0 };
                    for (key, value) in w[2..].iter().filter_map(|w| w.split_once('=')) {
                        let number = value.parse::<f32>().unwrap_or(0.0);
                        match key {
                            "every" => l.every = number as u64,
                            "scale" => l.scale = number,
                            "turn" => l.turn = number,
                            "back" => l.back = 0.01 * number,
                            "up" => l.up = 0.01 * number,
                            "alpha" => l.alpha = Some(number),
                            "n" => l.n = (number as usize).min(10),
                            "wait" => l.wait = number as u64,
                            "step" => l.step = number as u64,
                            "curve" => l.curve = number.max(0.1),
                            "vary" => l.vary = number,
                            "ms" => l.ms = number.max(50.0),
                            "to" => l.to = 0.01 * number,
                            "grow" => l.grow = number,
                            "rise" => l.rise = 0.01 * number,
                            "fade" => l.fade = number.max(0.01),
                            "ease" => l.ease = number.max(0.1),
                            "tint" => l.tint = Some(hex(value).to_be_bytes()).map(|b| [b[1], b[2], b[3]]),
                            "evo" => l.evo.extend(value.split_once(':').map(|(h, v)| (hex(h), v.parse().unwrap_or(1.0)))),
                            _ => {}
                        }
                    }
                    if let Some(show) = self.shows.last_mut() {
                        show.layers.push(l);
                    }
                }
                _ => {}
            }
        }
        self.tries.reverse();
        host.log(LogLevel::Info, &format!("lab: {} to try, {} to show", self.tries.len(), self.shows.len()));
        self.text = text;
    }
    fn dark(&mut self, script: Script) {
        for l in self.shows.iter_mut().flat_map(|s| &mut s.layers) {
            l.lit.drain(..).for_each(|l| script.douse(l.0));
            // Each starts in its turn again the next time.
            l.next = 0;
            l.due.clear();
        }
    }
    /// Five seconds from the redline down, and two without.
    pub fn demo(&self, now: u64) -> Option<Fire> {
        let age = now % 7000;
        (self.demo && age < 5000).then(|| Fire { age, left: 5000 - age, part: 0.5, revs: 1.0 - age as f32 / 5000.0, low: 0.5 })
    }
    /// Whether there's something to show, so that the mod's own torch waits.
    pub fn tick(&mut self, host: Host, script: Script, car: [u64; 2], now: u64) -> bool {
        if now >= self.looked + 500 {
            self.looked = now;
            self.read(host, script);
            self.exhausts = script.exhausts(car);
        }
        if !script.flames_ready() {
            return false;
        }
        let there = self.exhausts.first().copied().unwrap_or([0.0, -2.0, 0.0]);
        for _ in 0..12 {
            let Some((effect, name)) = self.tries.pop() else { break };
            if let Some(id) = script.start(effect, car, there, 0.0, 0.1, 0.0, None) {
                let lives = script.burns(id);
                script.remove(id);
                host.log(LogLevel::Info, &format!("lab: found {effect:08x} {name}{}", if lives { "" } else { " (over at once)" }));
            }
            if self.tries.is_empty() {
                host.log(LogLevel::Info, "lab: all tried");
            }
        }
        if self.shows.is_empty() {
            return false;
        }
        let (i, since) = self.now.unwrap_or((usize::MAX, 0));
        if i == usize::MAX || (self.shows.len() > 1 && now >= since + 1000 * self.secs) {
            let burning = self.shows.get(i).map_or(0, |s| s.layers.iter().flat_map(|l| &l.lit).filter(|l| script.burns(l.0)).count());
            self.dark(script);
            if let Some(s) = self.shows.get(i) {
                host.log(
                    LogLevel::Info,
                    &format!(
                        "lab: flame {} ({}) was lit again {} times, the last one burned {} ms, {burning} burning at the end",
                        i + 1,
                        s.words,
                        self.again,
                        self.lasted
                    ),
                );
            }
            let next = if i == usize::MAX { 0 } else { (i + 1) % self.shows.len() };
            (self.now, self.next, self.again, self.lasted) = (Some((next, now)), now + 700, 0, 0);
            host.toast(&format!("FLAME {}   {}", next + 1, self.shows[next].words), (1000 * self.secs - 200) as u32);
            return true;
        }
        // A moment without any in between, unless there's only one.
        if now < self.next || (self.shows.len() > 1 && now + 300 > since + 1000 * self.secs) {
            self.dark(script);
            return true;
        }
        for l in &mut self.shows[i].layers {
            let place = |at: &[f32; 3]| [at[0], at[1], at[2] + l.up];
            if l.once {
                if l.next == 0 {
                    l.next = now + l.wait;
                }
                if now >= l.next {
                    // Kept in step, so that those with the same pause stay one behind the other.
                    l.next = if now > l.next + l.every { now } else { l.next } + l.every;
                    for at in self.exhausts.iter().take(2) {
                        if let Some(alpha) = l.alpha {
                            script.faint(alpha);
                        }
                        script.once(l.effect, car, place(at), l.back, l.scale, l.turn, l.tint);
                    }
                }
                continue;
            }
            if l.series {
                let pipes = self.exhausts.len().min(2);
                if l.due.len() != pipes * l.n {
                    // The two exhausts take turns.
                    l.due = (0..pipes * l.n).map(|i| now + (i % l.n) as u64 * l.step + (i / l.n) as u64 * l.every / 2).collect();
                }
                for i in 0..l.due.len() {
                    if now < l.due[i] {
                        continue;
                    }
                    l.due[i] = if now > l.due[i] + l.every { now } else { l.due[i] } + l.every;
                    let way = ((i % l.n) as f32 / (l.n - 1).max(1) as f32).powf(l.curve);
                    self.noise = self.noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let vary = 1.0 + l.vary * ((self.noise >> 8) as f32 / 8_388_608.0 - 1.0);
                    let at = self.exhausts[i / l.n];
                    let at = [at[0], at[1], at[2] + l.up + (l.rise - l.up) * way * way];
                    if let Some(alpha) = l.alpha {
                        script.faint(alpha);
                    }
                    script.once(l.effect, car, at, l.back + (l.to - l.back) * way, (l.scale + (l.grow - l.scale) * way) * vary, l.turn, l.tint);
                }
                continue;
            }
            if l.n > 0 {
                let pipes: Vec<[f32; 3]> = self.exhausts.iter().take(2).copied().collect();
                let all = pipes.len() * l.n;
                // Those that are out are lit again, each on its own.
                l.lit.resize(all, (0, 0));
                for i in 0..all {
                    let (at, k) = (pipes[i / l.n], i % l.n);
                    let part = ((now as f64 / f64::from(l.ms)).fract() as f32 + k as f32 / l.n as f32 + 0.37 * (i / l.n) as f32).fract();
                    let way = 1.0 - (1.0 - part).powf(l.ease);
                    let back = l.back + (l.to - l.back) * way;
                    let scale = l.scale + (l.grow - l.scale) * way;
                    let at = [at[0], at[1], at[2] + l.up + (l.rise - l.up) * way * way];
                    let alpha = l.alpha.unwrap_or(1.0) * (part / 0.08).min(1.0) * ((1.0 - part) / l.fade).min(1.0);
                    if l.lit[i].0 == 0 || !script.burns(l.lit[i].0) {
                        l.lit[i] = (script.start(l.effect, car, at, back, scale, l.turn, l.tint).unwrap_or(0), now);
                    }
                    if l.lit[i].0 != 0 {
                        script.carry(l.lit[i].0, at, back, l.turn, scale, alpha);
                    }
                }
                continue;
            }
            let gone = l.lit.iter().find(|l| !script.burns(l.0)).map(|l| now - l.1);
            if (l.lit.is_empty() || gone.is_some()) && now >= l.next {
                if let Some(ms) = gone {
                    (self.again, self.lasted) = (self.again + 1, ms);
                }
                l.lit.drain(..).for_each(|l| script.douse(l.0));
                let new = self.exhausts.iter().take(2).filter_map(|at| script.start(l.effect, car, place(at), l.back, l.scale, l.turn, l.tint));
                l.lit = new.map(|id| (id, now)).collect();
                for &(id, _) in &l.lit {
                    script.evolve(id, l.alpha, &l.evo);
                }
                if l.lit.is_empty() {
                    l.next = now + 1000;
                }
            }
        }
        true
    }
}
