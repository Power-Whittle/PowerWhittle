//! Programs PowerWhittle starts (add-ons that do their own calculating), lowered as a whole.

use std::process::Command;

/// Unix: the child's nice value goes up to [`super::NICE`] between its start and the program
/// it runs, so every thread the program starts is lowered too. A child already nicer keeps
/// its own (raising it back is refused, harmlessly).
#[cfg(unix)]
#[allow(unsafe_code)]
pub fn lower_program(command: &mut Command) {
    use std::os::unix::process::CommandExt as _;
    // SAFETY: the hook runs in the child between fork and exec, where only async-signal-safe
    // calls may be made: setpriority is one, and changes only the child's own nice value
    unsafe {
        command.pre_exec(|| {
            libc::setpriority(libc::PRIO_PROCESS, 0, super::NICE);
            Ok(())
        });
    }
}

/// Windows: the program's priority class is "below normal", and it starts with no console
/// window flashing up.
#[cfg(windows)]
pub fn lower_program(command: &mut Command) {
    use std::os::windows::process::CommandExt as _;
    use windows_sys::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW};
    command.creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS);
}

/// Anything else: nothing changes.
#[cfg(not(any(unix, windows)))]
pub fn lower_program(_command: &mut Command) {}
