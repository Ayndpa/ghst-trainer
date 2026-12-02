//! How far the game actions got in this run, and what the menu says while they are not ready: a small state
//! machine, platform-free so it is tested anywhere. `game_actions` keeps one behind a lock and moves it on from
//! the DLL-load notification, its watchdog thread and its scan thread.
//!
//! ```text
//! Waiting --image--> Hooked --scan ok--> Ready
//!    ^  \                \--scan failed--> Failed (retried every RETRY_SCAN_MS, MAX_SCANS times)
//!    |   \--no cheat input in it: stays Waiting, noted; the watchdog looks at the loaded images again
//!    Off (switched off, or nothing can work): final
//! ```

/// The watchdog looks for VIctory's images itself this long after the DLL attached (at once on its first pass, in
/// case the game was mapped before the trainer was loaded), then this often while nothing is hooked.
pub const LOOK_EVERY_MS: u64 = 2_000;
/// A failed scan is tried again this often, this many times in all.
pub const RETRY_SCAN_MS: u64 = 5_000;
pub const MAX_SCANS: u32 = 12;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stage {
    /// No image of VIctory's holds the game's cheat input function yet.
    Waiting,
    /// The hook is in; the full scan runs (or is due again).
    Hooked,
    /// The scan found what the game actions need.
    Ready,
    /// The hook is in, but the scan failed: why.
    Failed(String),
    /// Nothing will be tried: why.
    Off(String),
}

/// What the watchdog should do now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    Nothing,
    /// Look at the images loaded in the process for the game's.
    LookForImage,
    /// Run the full scan again.
    Scan,
    /// Done (ready or off): the watchdog may stop.
    Stop,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Init {
    pub stage: Stage,
    /// Milliseconds since the DLL attached, of the last look for the image and the last scan started.
    looked_at: Option<u64>,
    scanned_at: Option<u64>,
    pub scans: u32,
    /// VIctory images looked at that were not the game's executable (title DLLs), for the reason shown.
    pub not_the_game: Vec<String>,
}

impl Default for Init {
    fn default() -> Init {
        Init {
            stage: Stage::Waiting,
            looked_at: None,
            scanned_at: None,
            scans: 0,
            not_the_game: Vec::new(),
        }
    }
}

impl Init {
    /// The watchdog's next step at `now` (ms since the DLL attached).
    pub fn next(&self, now: u64) -> Next {
        match &self.stage {
            Stage::Ready | Stage::Off(_) => Next::Stop,
            Stage::Waiting if self.looked_at.is_none_or(|t| now >= t + LOOK_EVERY_MS) => {
                Next::LookForImage
            }
            Stage::Failed(_)
                if self.scans < MAX_SCANS
                    && self.scanned_at.is_none_or(|t| now >= t + RETRY_SCAN_MS) =>
            {
                Next::Scan
            }
            _ => Next::Nothing,
        }
    }

    pub fn looked(&mut self, now: u64) {
        self.looked_at = Some(now);
    }

    /// An image of VIctory's that has no cheat input function: a title DLL (or another build); still waiting.
    pub fn not_the_game(&mut self, name: &str) {
        if self.stage == Stage::Waiting && !self.not_the_game.iter().any(|n| n == name) {
            self.not_the_game.push(name.to_owned());
        }
    }

    /// The hook is in. Whether this was news (a second image or a second path changes nothing).
    pub fn hooked(&mut self) -> bool {
        if self.stage != Stage::Waiting {
            return false;
        }
        self.stage = Stage::Hooked;
        true
    }

    /// A scan starts (from `Hooked`, or a retry from `Failed`); whether it may.
    pub fn scan_starts(&mut self, now: u64) -> bool {
        let may = match self.stage {
            Stage::Hooked => true,
            Stage::Failed(_) => self.scans < MAX_SCANS,
            _ => false,
        };
        if may {
            self.scans += 1;
            self.scanned_at = Some(now);
            self.stage = Stage::Hooked;
        }
        may
    }

    pub fn scan_failed(&mut self, why: &str) {
        if self.stage == Stage::Hooked {
            self.stage = Stage::Failed(why.to_owned());
        }
    }

    pub fn ready(&mut self) {
        if self.stage == Stage::Hooked {
            self.stage = Stage::Ready;
        }
    }

    /// Final: nothing more is tried. A run that is ready stays ready.
    pub fn off(&mut self, why: &str) {
        if self.stage != Stage::Ready && !matches!(self.stage, Stage::Off(_)) {
            self.stage = Stage::Off(why.to_owned());
        }
    }

    /// What every game row says while the game actions are not ready (`None` once ready).
    pub fn reason(&self, now: u64) -> Option<String> {
        let secs = now / 1000;
        Some(match &self.stage {
            Stage::Ready => return None,
            Stage::Waiting if self.not_the_game.is_empty() => format!(
                "Not yet: VIctory has not mapped the game yet ({secs} s since the trainer loaded; looked again every {} s). Already playing? See ghst-trainer.log.",
                LOOK_EVERY_MS / 1000
            ),
            Stage::Waiting => format!(
                "Not yet: none of VIctory's {} mapped images has the game's cheat input function (another build?). Still looking; see ghst-trainer.log.",
                self.not_the_game.len()
            ),
            Stage::Hooked => format!(
                "Not yet: looking for the game's code (scan {} of at most {MAX_SCANS}).",
                self.scans.max(1)
            ),
            Stage::Failed(why) if self.scans < MAX_SCANS => {
                format!(
                    "Not available yet: scan failed: {why} (scan {} of {MAX_SCANS}; tried again every {} s).",
                    self.scans,
                    RETRY_SCAN_MS / 1000
                )
            }
            Stage::Failed(why) => format!(
                "Not available: scan failed: {why} (gave up after {MAX_SCANS} scans; see ghst-trainer.log)."
            ),
            Stage::Off(why) => format!("Not available: {why} (see ghst-trainer.log)."),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_watchdog_looks_at_once_then_every_two_seconds_while_waiting() {
        let mut i = Init::default();
        assert_eq!(
            i.next(0),
            Next::LookForImage,
            "at once: the game may be mapped already"
        );
        i.looked(0);
        assert_eq!(i.next(1_999), Next::Nothing);
        assert_eq!(i.next(2_000), Next::LookForImage);
        let why = i.reason(65_000).unwrap();
        assert!(
            why.starts_with("Not yet: VIctory has not mapped the game yet (65 s"),
            "{why}"
        );
    }

    #[test]
    fn title_dlls_are_noted_and_the_wait_goes_on() {
        let mut i = Init::default();
        i.not_the_game("victory-image-aaaa.dll");
        i.not_the_game("victory-image-aaaa.dll");
        assert_eq!(i.stage, Stage::Waiting);
        assert_eq!(i.not_the_game.len(), 1);
        assert!(
            i.reason(0)
                .unwrap()
                .contains("none of VIctory's 1 mapped images")
        );
        assert_eq!(i.next(0), Next::LookForImage);
    }

    #[test]
    fn hooked_then_scanned_is_ready_and_the_rows_say_nothing() {
        let mut i = Init::default();
        assert!(i.hooked());
        assert!(!i.hooked(), "a second path changes nothing");
        assert!(i.reason(0).unwrap().contains("looking for the game's code"));
        assert_eq!(i.next(0), Next::Nothing, "the scan thread has it");
        assert!(i.scan_starts(10));
        i.ready();
        assert_eq!(i.stage, Stage::Ready);
        assert_eq!(i.reason(10), None);
        assert_eq!(i.next(10), Next::Stop);
        i.off("late");
        assert_eq!(i.stage, Stage::Ready, "ready stays ready");
    }

    #[test]
    fn a_failed_scan_says_why_and_is_retried_then_given_up() {
        let mut i = Init::default();
        i.hooked();
        let mut now = 0;
        assert!(i.scan_starts(now));
        i.scan_failed("pattern Defer not found");
        let why = i.reason(now).unwrap();
        assert!(
            why.contains("scan failed: pattern Defer not found") && why.contains("scan 1 of 12"),
            "{why}"
        );
        assert_eq!(i.next(now + 4_999), Next::Nothing);
        for n in 2..=MAX_SCANS {
            now += RETRY_SCAN_MS;
            assert_eq!(i.next(now), Next::Scan, "retry {n}");
            assert!(i.scan_starts(now));
            i.scan_failed("pattern Defer not found");
        }
        assert_eq!(i.scans, MAX_SCANS);
        assert_eq!(i.next(now + 60_000), Next::Nothing, "given up");
        assert!(!i.scan_starts(now + 60_000));
        assert!(i.reason(now).unwrap().contains("gave up after 12 scans"));
    }

    #[test]
    fn a_retry_that_works_is_ready() {
        let mut i = Init::default();
        i.hooked();
        i.scan_starts(0);
        i.scan_failed("x");
        assert!(i.scan_starts(5_000));
        i.ready();
        assert_eq!(i.stage, Stage::Ready);
    }

    #[test]
    fn off_is_final_and_says_why() {
        let mut i = Init::default();
        i.off("VICTORY_TRAINER_ACTIONS=0");
        assert_eq!(i.next(0), Next::Stop);
        assert!(!i.hooked());
        i.off("something else");
        assert_eq!(
            i.reason(0).unwrap(),
            "Not available: VICTORY_TRAINER_ACTIONS=0 (see ghst-trainer.log)."
        );
    }

    #[test]
    fn nothing_moves_out_of_order() {
        let mut i = Init::default();
        assert!(!i.scan_starts(0), "no scan before the hook");
        i.scan_failed("x");
        i.ready();
        assert_eq!(i.stage, Stage::Waiting);
    }
}
