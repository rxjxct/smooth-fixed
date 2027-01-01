//! Getting the keyboard and the pointer from a game while a panel is open over it, and right after.
use crate::win;
use smooth_core::hold::Hold;
use smooth_platform::{keys, util, wins};
use std::time::{Duration, Instant};

/// How often to look, in milliseconds.
pub const EVERY: u64 = 15;
/// How long a game is watched after the panel over it was closed.
const AFTERWARDS: Duration = Duration::from_secs(3);
/// Windows may refuse us the front the first time.
const TRIES: u32 = 20;

pub struct Loose {
    /// The window that was in front. Later it can no longer be told from others: it may be in full screen, without a border or
    /// in a window, and for Windows a game in full screen only is one while it is in front.
    game: isize,
    /// When the panel was open last. The game may hold the pointer once more after that.
    open: Instant,
    /// We have had the keyboard. Once it is gone, the pointer is the game's again.
    front: bool,
    tries: u32,
    right: Option<keys::Right>,
    hold: Hold,
    /// The game had to go.
    sent: bool,
}
impl Loose {
    pub fn from(game: isize) -> Loose {
        Loose { game, open: Instant::now(), front: false, tries: 0, right: None, hold: Hold::default(), sent: false }
    }
    /// One look. `panel`: our window with what is open, and whether the game may be sent away for it. `ours`: one of our bars has
    /// the keyboard. Returns whether to go on.
    pub fn look(&mut self, panel: Option<(isize, bool)>, ours: bool) -> bool {
        let front = wins::foreground();
        if panel.is_some() {
            self.open = Instant::now();
        }
        // The game is in use again, or has not been under anything for a while.
        if front == self.game && (self.front || panel.is_none()) || self.open.elapsed() > AFTERWARDS {
            return false;
        }
        self.front |= ours;
        let confined = win::cursor_confined();
        if let Some((window, may_send)) = panel {
            // Whoever else has come to the front meanwhile stays there.
            if !self.front && self.tries < TRIES && [0, self.game].contains(&front) {
                self.tries += 1;
                self.right.get_or_insert_with(keys::Right::earn);
                win::focus(window);
            }
            if may_send && !self.sent && self.hold.look(confined, util::cursor(), wins::middle(self.game)) {
                self.sent = true;
                wins::minimize(self.game);
            }
        }
        if confined {
            win::free_cursor();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::Relaxed};
    use windows::core::w;
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::WindowsAndMessaging::*;

    static STOP: AtomicBool = AtomicBool::new(false);
    static GAME: AtomicIsize = AtomicIsize::new(0);

    fn pump() {
        let mut m = MSG::default();
        while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() {
            unsafe { DispatchMessageW(&m) };
        }
    }
    /// A game that keeps the pointer whatever happens, until it is minimised.
    fn game() {
        unsafe {
            let style = WS_POPUP | WS_VISIBLE | WS_MINIMIZEBOX;
            let h = CreateWindowExW(WS_EX_APPWINDOW, w!("STATIC"), w!("A game"), style, 0, 0, 800, 600, None, None, None, None).unwrap();
            let _ = SetForegroundWindow(h);
            GAME.store(h.0 as isize, Relaxed);
            while !STOP.load(Relaxed) {
                pump();
                if !IsIconic(h).as_bool() {
                    let _ = ClipCursor(Some(&RECT { left: 0, top: 0, right: 700, bottom: 500 }));
                }
                std::thread::sleep(Duration::from_millis(7));
            }
        }
    }
    #[test]
    fn a_game_that_never_lets_go_has_to_go() {
        let t = std::thread::spawn(game);
        while GAME.load(Relaxed) == 0 {
            std::thread::sleep(Duration::from_millis(5));
        }
        std::thread::sleep(Duration::from_millis(50));
        let game = GAME.load(Relaxed);
        assert!(win::cursor_confined());
        win::register().unwrap();
        let (_show, ours) = win::pair(0, 0, 800, 600).unwrap();
        win::visible(ours, true);
        let mut l = Loose::from(game);
        for _ in 0..60 {
            pump();
            assert!(l.look(Some((ours, true)), wins::foreground() == ours));
            std::thread::sleep(Duration::from_millis(EVERY));
        }
        let (gone, held) = (wins::minimized(game), win::cursor_confined());
        STOP.store(true, Relaxed);
        t.join().unwrap();
        win::free_cursor();
        assert!(gone && !held && wins::foreground() != game);
    }
}
