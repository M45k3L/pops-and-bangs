//! Fast shifts: the automatic's own gear changes, done at once instead of over a third of a second. After Kerosene's Fast
//! Shifts (MIT, ACDevkit). No title code.

use crate::pops::Input;

/// What to do to the gearbox now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// Into this gear, clutch closed.
    Into(i32),
    /// Stay in this gear: what it asks for comes from revs of before the last change.
    Stay(i32),
}

#[derive(Default)]
pub struct Quick {
    last: u64,
    /// The gear of the last fast upshift, and until when it isn't followed by another.
    gear: i32,
    until: u64,
}

impl Quick {
    /// `target`: the gear the automatic wants, `top` its highest.
    pub fn tick(&mut self, x: &Input, target: i32, top: i32) -> Option<Act> {
        let now = x.time;
        if self.last == 0 || now < self.last || now > self.last + 200 {
            self.until = 0;
        }
        self.last = now;
        // Under power in a forward gear, as anything else is the driver slowing down or playing with the clutch.
        if x.gas <= 0.08 || x.brake > 0.05 || x.hand || x.speed <= 1.0 || !(1..=top).contains(&x.gear) || !(1..=top).contains(&target) {
            self.until = 0;
            return None;
        }
        if now < self.until {
            if x.gas >= 0.7 {
                // Flat out it stays in the new gear whatever was asked for meanwhile.
                return (x.gear != self.gear || target != self.gear).then_some(Act::Into(self.gear));
            }
            return (x.gear == self.gear && target > self.gear).then_some(Act::Stay(self.gear));
        }
        if target == x.gear {
            return None;
        }
        // Up one at a time, down as far as it wants to.
        let next = target.min(x.gear + 1);
        if next > x.gear {
            // With less accelerator the revs take longer to settle.
            let soft = ((0.8 - x.gas) / 0.55).clamp(0.0, 1.0);
            (self.gear, self.until) = (next, now + 140 + (180.0 * soft) as u64);
        }
        Some(Act::Into(next))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An automatic like the title's: asks for a gear by revs, and takes `SLOW` ms to get there by itself.
    struct Car {
        x: Input,
        q: Quick,
        target: i32,
        asked: u64,
        kmh: f32,
        changes: Vec<(u64, i32)>,
        fast: bool,
    }
    const SLOW: u64 = 350;
    const RPM: [f32; 7] = [0.0, 130.0, 80.0, 57.0, 44.0, 36.0, 30.0];

    impl Car {
        fn new(gas: f32, fast: bool) -> Self {
            let x = Input { time: 1000, gas, gear: 1, idle: 900.0, redline: 7000.0, ..Input::default() };
            Self { x, q: Quick::default(), target: 1, asked: 0, kmh: 10.0, changes: vec![], fast }
        }
        fn step(&mut self, faster: f32) {
            self.x.time += 16;
            self.kmh += faster;
            self.x.speed = self.kmh / 3.6;
            // The revs follow the gear a little late, which is what makes an automatic ask twice.
            let want = self.kmh * RPM[self.x.gear as usize];
            self.x.rpm += (want - self.x.rpm) * 0.2;
            if self.target == self.x.gear {
                let up = if self.x.gas > 0.8 { 6500.0 } else { 3500.0 };
                if self.x.rpm > up && self.x.gear < 6 {
                    (self.target, self.asked) = (self.x.gear + 1, self.x.time);
                } else if self.x.rpm < 1500.0 && self.x.gear > 1 {
                    (self.target, self.asked) = (self.x.gear - 1, self.x.time);
                }
            } else if self.x.time >= self.asked + SLOW {
                self.go(self.target);
            }
            if self.fast {
                match self.q.tick(&self.x, self.target, 6) {
                    Some(Act::Into(g)) => self.go(g),
                    Some(Act::Stay(g)) => self.target = g,
                    None => {}
                }
            }
        }
        fn go(&mut self, gear: i32) {
            if gear != self.x.gear {
                self.changes.push((self.x.time - self.asked, gear));
            }
            (self.x.gear, self.target) = (gear, gear);
        }
    }

    #[test]
    fn it_shifts_at_once_and_one_at_a_time() {
        for gas in [1.0, 0.75, 0.5, 0.2] {
            let gears = |fast| {
                let mut c = Car::new(gas, fast);
                (0..1500).for_each(|_| c.step(0.12));
                c.changes
            };
            let (slow, fast) = (gears(false), gears(true));
            let order = |c: &[(u64, i32)]| c.iter().map(|c| c.1).collect::<Vec<_>>();
            assert_eq!(order(&fast), order(&slow), "the same gears, {gas}");
            assert_eq!(order(&fast), [2, 3, 4, 5, 6]);
            assert!(slow.iter().all(|c| c.0 >= SLOW) && fast.iter().all(|c| c.0 == 0), "{fast:?}");
        }
    }
    #[test]
    fn two_ticks_in_a_millisecond() {
        let x = Input { time: 1000, gas: 1.0, gear: 2, speed: 20.0, idle: 900.0, redline: 7000.0, rpm: 6800.0, ..Input::default() };
        let mut q = Quick::default();
        assert_eq!(q.tick(&x, 3, 6), Some(Act::Into(3)));
        assert_eq!(q.tick(&Input { gear: 3, ..x }, 4, 6), Some(Act::Into(3)), "still not two at once");
    }
    #[test]
    fn a_second_request_waits_and_a_kickdown_doesnt() {
        let x = Input { time: 1000, gas: 1.0, gear: 2, speed: 20.0, idle: 900.0, redline: 7000.0, rpm: 6800.0, ..Input::default() };
        let mut q = Quick::default();
        assert_eq!(q.tick(&x, 4, 6), Some(Act::Into(3)), "never two");
        assert_eq!(q.tick(&Input { time: 1016, gear: 3, ..x }, 4, 6), Some(Act::Into(3)));
        assert_eq!(q.tick(&Input { time: 1032, gear: 4, ..x }, 4, 6), Some(Act::Into(3)), "already gone on by itself");
        assert_eq!(q.tick(&Input { time: 1048, gear: 3, ..x }, 3, 6), None);
        assert_eq!(q.tick(&Input { time: 1150, gear: 3, ..x }, 4, 6), Some(Act::Into(4)));
        let mut q = Quick::default();
        let light = Input { gas: 0.3, ..x };
        assert_eq!(q.tick(&light, 3, 6), Some(Act::Into(3)));
        assert_eq!(q.tick(&Input { time: 1200, gear: 3, ..light }, 4, 6), Some(Act::Stay(3)));
        assert_eq!(q.tick(&Input { time: 1210, gear: 3, ..light }, 2, 6), None, "down it may");
        assert_eq!(Quick::default().tick(&Input { gear: 5, ..x }, 2, 6), Some(Act::Into(2)));
    }
    #[test]
    fn otherwise_the_gearbox_is_left_alone() {
        let x = Input { time: 1000, gas: 1.0, gear: 2, speed: 20.0, idle: 900.0, redline: 7000.0, rpm: 6000.0, ..Input::default() };
        let one = |x: Input, target| Quick::default().tick(&x, target, 6);
        assert!(one(x, 3).is_some() && one(x, 2).is_none());
        for x in [Input { gas: 0.0, ..x }, Input { brake: 0.5, ..x }, Input { hand: true, ..x }, Input { speed: 0.5, ..x }, Input { gear: -1, ..x }] {
            assert_eq!(one(x, 3), None);
        }
        assert!(one(x, -1).is_none() && one(x, 7).is_none() && Quick::default().tick(&Input { gear: 1, ..x }, 1, 1).is_none());
    }
}
