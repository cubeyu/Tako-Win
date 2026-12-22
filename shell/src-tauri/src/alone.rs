//! One shell per session: the second double-click steps aside instead of
//! starting a second tray icon and a second brain.
//!
//! The guard is a named mutex in the session's own namespace (`Local\`). The
//! object lives exactly as long as somebody holds a handle to it, so a shell
//! that was killed leaves nothing behind — the next start finds the name free,
//! with no lock file to go stale and nothing to clean up. No ownership is taken
//! (`binitialowner: false`); closing the handle on the way out is the whole
//! release, and the tests below are what say so on a real Windows.

/// The argument that asks a second copy of this program one question and leaves: is somebody
/// already holding the name?
///
/// Double-clicking twice is two hands and two eyes on the tray. This is the same question asked
/// from a child of the running shell, so `--self-check` can answer it with one hand and say so.
pub const PROBE: &str = "--alone-probe";

/// What the probe child leaves with when the name was taken: it stepped aside, the way a second
/// double-click does.
pub const PROBE_ASIDE: i32 = 3;

/// What the probe child leaves with when the name could not even be asked for.
///
/// Neither answer: the guard never ran, so the child learned nothing about a second shell. Folded
/// into `0` it would have the check blame a second tray that was never opened.
pub const PROBE_UNSURE: i32 = 4;

/// The probe child's whole life: ask for the name, answer in the exit code, leave.
pub fn probe_exit() -> i32 {
    probe_code(claim())
}

/// The exit code for what asking the name came to.
///
/// [`PROBE_ASIDE`] means another shell holds it. `0` means the name was free, so a second Tako
/// would have opened — the failure this question exists for, and the check has to show it as one.
/// [`PROBE_UNSURE`] is the guard not having run at all, which is a third thing and says so.
///
/// Split out from [`probe_exit`] so each answer can be pinned by a test that does not need a second
/// shell to find.
pub fn probe_code(alone: Alone) -> i32 {
    match alone {
        Alone::Already => PROBE_ASIDE,
        Alone::Mine(_) => 0,
        Alone::Unsure => PROBE_UNSURE,
    }
}

/// What the shell found when it asked for the name.
#[cfg_attr(not(windows), allow(dead_code))]
pub enum Alone {
    /// This process owns the name. Hold this for as long as the shell runs.
    Mine(Claim),
    /// Another shell already owns it: this one should step aside.
    Already,
    /// The name could not be made at all. Rare enough that refusing to start
    /// would be the worse mistake — a broken guard is not worth a Tako that
    /// will not open — so the shell carries on, unguarded.
    Unsure,
}

/// The open handle that keeps the name taken; dropped when the shell ends.
#[cfg_attr(not(windows), allow(dead_code))]
pub struct Claim {
    #[cfg(windows)]
    handle: windows::Win32::Foundation::HANDLE,
}

#[cfg(windows)]
impl Drop for Claim {
    fn drop(&mut self) {
        unsafe {
            let _ = windows::Win32::Foundation::CloseHandle(self.handle);
        }
    }
}

#[cfg(windows)]
impl Claim {
    fn hold(handle: windows::Win32::Foundation::HANDLE) -> Claim {
        Claim { handle }
    }
}

#[cfg(windows)]
mod imp {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{
        CloseHandle, GetLastError, SetLastError, ERROR_ALREADY_EXISTS, ERROR_SUCCESS,
    };
    use windows::Win32::System::Threading::CreateMutexW;

    use super::{Alone, Claim};

    /// The name one shell owns. `Local\` keeps it to this login session: two
    /// people signed in at once each get their own Tako, and neither blocks the
    /// other.
    pub const NAME: &str = r"Local\top.techisle.tako.shell";

    /// Ask for the name the shell uses.
    pub fn claim() -> Alone {
        claim_named(NAME)
    }

    /// Ask for any name. The tests bring their own so they never fight a real
    /// Tako, and never each other.
    pub fn claim_named(name: &str) -> Alone {
        let mut wide: Vec<u16> = OsStr::new(name).encode_wide().collect();
        wide.push(0);
        // `CreateMutexW` answers `Ok` both for "made it" and for "it was already
        // there"; which one it was is in the last error, and that has to be read
        // straight away — the next call of any kind overwrites it. The error is
        // cleared first: a stale 183 left by something earlier in the process
        // would otherwise read as "already running" and keep the shell shut.
        unsafe { SetLastError(ERROR_SUCCESS) };
        match unsafe { CreateMutexW(None, false, PCWSTR(wide.as_ptr())) } {
            Ok(handle) => {
                if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
                    // Somebody else's handle is what keeps the name alive; ours
                    // is of no use, so it is closed at once rather than held.
                    unsafe {
                        let _ = CloseHandle(handle);
                    }
                    Alone::Already
                } else {
                    Alone::Mine(Claim::hold(handle))
                }
            }
            Err(_) => Alone::Unsure,
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Alone;

    /// Off Windows there is no name to own: the shell is a Windows program, and
    /// this branch exists only so the file still type-checks elsewhere.
    pub fn claim() -> Alone {
        Alone::Unsure
    }

    pub fn claim_named(_name: &str) -> Alone {
        Alone::Unsure
    }
}

pub use imp::{claim, claim_named};

#[cfg(all(windows, test))]
mod tests {
    use super::{claim_named, Alone, Claim};

    fn take(name: &str) -> Claim {
        match claim_named(name) {
            Alone::Mine(claim) => claim,
            _ => panic!("{name} should be free at the start of its own test"),
        }
    }

    fn taken(name: &str) -> bool {
        matches!(claim_named(name), Alone::Already)
    }

    #[test]
    fn the_second_shell_finds_the_name_taken() {
        let name = r"Local\top.techisle.tako.shell.test.taken";
        let first = take(name);
        assert!(taken(name), "the second double-click has to see the name and step aside");
        drop(first);
    }

    #[test]
    fn a_stale_last_error_does_not_look_like_a_running_shell() {
        let name = r"Local\top.techisle.tako.shell.test.stale";
        // Something earlier in the process may have left 183 behind. Read as
        // is, that would tell a first shell to step aside and it would never
        // open; the guard clears the error before asking.
        unsafe {
            windows::Win32::Foundation::SetLastError(windows::Win32::Foundation::ERROR_ALREADY_EXISTS)
        };
        let first = take(name);
        drop(first);
    }

    #[test]
    fn the_name_goes_free_again_when_the_shell_leaves() {
        let name = r"Local\top.techisle.tako.shell.test.free";
        // Closing the handle is what a killed process does for us: the object
        // goes with the last handle, so nothing has to be cleaned up later.
        let first = take(name);
        drop(first);
        let second = take(name);
        assert!(taken(name), "and it is taken again while the second shell runs");
        drop(second);
    }

    #[test]
    fn a_name_that_could_not_be_asked_is_neither_answer() {
        // `CreateMutexW` failing leaves the shell running unguarded. That is
        // not "the name was free": a report that said so would send the owner
        // looking for a second tray nobody ever opened.
        assert_eq!(super::probe_code(Alone::Already), super::PROBE_ASIDE);
        assert_eq!(super::probe_code(Alone::Unsure), super::PROBE_UNSURE);
        assert_ne!(super::probe_code(Alone::Unsure), 0);
        let name = r"Local\top.techisle.tako.shell.test.probe";
        assert_eq!(
            super::probe_code(claim_named(name)),
            0,
            "a name this shell got is still the answer that means failure"
        );
    }
}
