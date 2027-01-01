//! Does the game behind a panel go on holding the pointer?

/// How many looks find it held before nothing but sending the game away helps. Most let go within one or two pictures.
const CONFINED: u32 = 30;
/// How often it jumps back into the middle of the game.
const RETURNS: u32 = 6;

/// Looks at the pointer, again and again. Some games keep it on their screen, others put it back into their middle.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hold {
    confined: u32,
    returns: u32,
    /// It was somewhere else the last time.
    off: bool,
}
impl Hold {
    /// `confined`: it may not leave the screen, although it was freed the last time. Returns whether the game does not let go.
    pub fn look(&mut self, confined: bool, at: (i32, i32), middle: (i32, i32)) -> bool {
        self.confined = if confined { self.confined + 1 } else { self.confined.saturating_sub(1) };
        let off = (at.0 - middle.0).abs() > 2 || (at.1 - middle.1).abs() > 2;
        self.returns += (self.off && !off) as u32;
        self.off = off;
        self.confined >= CONFINED || self.returns >= RETURNS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const MIDDLE: (i32, i32) = (960, 540);
    #[test]
    fn a_game_that_lets_go_is_left_alone() {
        let mut h = Hold::default();
        // It notices a little late, and then the pointer rests, goes through the middle and to another screen.
        assert!((0..10).all(|_| !h.look(true, MIDDLE, MIDDLE)));
        assert!((0..500).all(|_| !h.look(false, MIDDLE, MIDDLE)));
        assert!((0..2500).all(|x| !h.look(false, (x, 540), MIDDLE)));
        // Against the corner, over and over.
        assert!((0..500).all(|n| !h.look(false, (n % 2, 0), MIDDLE)));
    }
    #[test]
    fn a_game_that_holds_on_is_noticed() {
        let mut h = Hold::default();
        assert_eq!((1..).find(|_| h.look(true, (5, 5), MIDDLE)), Some(CONFINED));
        let mut h = Hold::default();
        assert!((0..40).any(|n| h.look(false, if n % 3 == 0 { (975, 536) } else { MIDDLE }, MIDDLE)));
    }
}
