//! Where a car's flames start and where they point to: what the title says of its pipes, and what the player changed about that. No
//! title code.

/// The player's corrections for one car, all 0: as the title has it. Degrees further down and to the outside, and centimetres
/// further back, to the outside and up. They belong to the car and not to its sound: no preset has them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fit {
    pub down: i64,
    pub side: i64,
    pub back: i64,
    pub out: i64,
    pub up: i64,
}

/// The end of one pipe: metres to the right, ahead and up from the car's middle, and radians down and to the right.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pipe {
    pub at: [f32; 3],
    pub down: f32,
    pub aside: f32,
}

/// A long fire rises, so it has to start lower than the pipe points to look right. The player had 18 degrees for a pipe the title has at 12.7.
const RISES: f32 = 5.0;

impl Pipe {
    /// As the title has it: `turned`, in radians, is up to the front of the car and to the right. What can't be a pipe that points
    /// down or to the side is taken for a straight one.
    pub fn new(at: [f32; 3], turned: [f32; 3]) -> Self {
        let sane = |v: f32, most: f32| if v.abs() < most { v } else { 0.0 };
        Self { at, down: sane(-turned[0], 0.7), aside: sane(turned[2], 1.6) }
    }
    /// Which way is outside. One in the middle goes to the right.
    fn outside(&self) -> f32 {
        if self.at[0] < -0.05 { -1.0 } else { 1.0 }
    }
    /// The same for the torch.
    pub fn torch(&self, fit: &Fit, back: f32) -> Self {
        let p = self.fitted(fit, back);
        Self { down: p.down + RISES.to_radians(), ..p }
    }
    /// Where the player wants it, for the short flames: `back` metres behind the end of the pipe, along where it points.
    pub fn fitted(&self, fit: &Fit, back: f32) -> Self {
        let at = [self.at[0] + 0.01 * fit.out as f32 * self.outside(), self.at[1], self.at[2] + 0.01 * fit.up as f32];
        let back = back + 0.01 * fit.back as f32;
        let down = self.down + (fit.down as f32).to_radians();
        let aside = self.aside + (fit.side as f32).to_radians() * self.outside();
        Self { at: [at[0] + back * aside.sin(), at[1] - back * aside.cos(), at[2]], down, aside }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The player's car, as the title has it.
    const LEFT: Pipe = Pipe { at: [-0.45, -2.14, 0.04], down: 0.22, aside: 0.0 };
    const RIGHT: Pipe = Pipe { at: [0.44, -2.14, 0.04], ..LEFT };

    #[test]
    fn untouched_it_is_as_the_car_says() {
        let p = Pipe::new(LEFT.at, [-0.22, 0.0, 0.0]);
        assert_eq!(p, LEFT);
        assert_eq!(p.fitted(&Fit::default(), 0.0), p, "a pop goes where the pipe points");
        let f = p.torch(&Fit::default(), 0.0);
        assert!(f.at == p.at && f.aside == 0.0 && (f.down.to_degrees() - 18.0).abs() < 0.6, "what the player had set by eye: {f:?}");
        // The player: "a car with a tailpipe at an angle and the pops are shooting straight": two on its left side, turned 31 degrees.
        for at in [[-0.65, -1.96, -0.07], [-0.57, -2.01, -0.07]] {
            let p = Pipe::new(at, [0.0, 0.0, -0.54]).fitted(&Fit::default(), 0.1);
            assert!((p.aside.to_degrees() + 31.0).abs() < 0.1 && p.at[0] < at[0] - 0.05 && p.at[1] < at[1] - 0.08, "to the left and back: {p:?}");
        }
        // A pipe out of the side of the car keeps its own turn; nonsense counts as straight.
        assert_eq!(Pipe::new(RIGHT.at, [0.1, 0.0, 1.2]), Pipe { at: RIGHT.at, down: -0.1, aside: 1.2 });
        assert_eq!(Pipe::new(RIGHT.at, [1.5, 0.0, 3.1]), Pipe { at: RIGHT.at, down: 0.0, aside: 0.0 });
    }
    #[test]
    fn both_sides_are_changed_alike() {
        let fit = Fit { down: 10, side: 30, back: 20, out: 8, up: -6 };
        let (l, r) = (LEFT.fitted(&fit, 0.04), RIGHT.fitted(&fit, 0.04));
        assert!(l.aside == -r.aside && (r.aside.sin() - 0.5).abs() < 1e-6 && l.down == r.down, "outwards");
        assert!((r.down - RIGHT.fitted(&Fit::default(), 0.0).down - 10_f32.to_radians()).abs() < 1e-6);
        // 8 cm out, then 24 cm along where it points now: half of that further out.
        assert!((r.at[0] - 0.44 - 0.08 - 0.12).abs() < 1e-5 && (l.at[0] + 0.45 + 0.08 + 0.12).abs() < 1e-5, "{l:?} {r:?}");
        assert!((r.at[1] + 2.14 + 0.24 * 0.866).abs() < 1e-3 && (r.at[2] + 0.02).abs() < 1e-6);
        assert!(LEFT.fitted(&Fit { side: -30, ..fit }, 0.0).aside > 0.0, "inwards");
        let middle = Pipe { at: [-0.01, -2.0, 0.0], ..LEFT };
        assert!(middle.fitted(&fit, 0.0).aside > 0.0, "one in the middle doesn't flip");
    }
}
