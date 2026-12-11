//! The thread's priority as the system sees it, and the process's processor time.

use std::time::Duration;

#[test]
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn a_lowered_thread_stays_lowered_and_others_are_not() {
    // the tests themselves may run lowered (`nice cargo test`): a fresh thread starts as they do
    let fresh = || {
        std::thread::spawn(powerwhittle_priority::this_thread_is_lowered)
            .join()
            .unwrap()
    };
    let started = fresh();
    let lowered = std::thread::spawn(|| {
        let did = powerwhittle_priority::lower_this_thread();
        (did, powerwhittle_priority::this_thread_is_lowered())
    })
    .join()
    .unwrap();
    assert_eq!(lowered, (true, true), "the call, and after it");
    assert_eq!(
        fresh(),
        started,
        "a thread nobody lowered keeps the priority it started with"
    );
}

#[test]
fn lowering_twice_is_harmless() {
    std::thread::spawn(|| {
        let first = powerwhittle_priority::lower_this_thread();
        assert_eq!(powerwhittle_priority::lower_this_thread(), first);
    })
    .join()
    .unwrap();
}

#[test]
#[cfg(any(unix, windows))]
fn processor_time_grows_while_working() {
    let before = powerwhittle_priority::process_time().expect("the system says");
    // work until the processor has run us for 100 ms: on a busy computer that takes longer than
    // 100 ms by the clock, so the clock only limits how long to try
    let start = std::time::Instant::now();
    let mut x = 0u64;
    let mut after = before;
    while after.saturating_sub(before) < Duration::from_millis(100)
        && start.elapsed() < Duration::from_secs(30)
    {
        for _ in 0..100_000 {
            x = std::hint::black_box(x.wrapping_mul(31).wrapping_add(7));
        }
        after = powerwhittle_priority::process_time().expect("the system says");
    }
    assert!(
        after.saturating_sub(before) >= Duration::from_millis(100),
        "{before:?} → {after:?} in {:?}",
        start.elapsed()
    );
}

/// A program started lowered runs at the lowered priority (or lower), whatever the thread
/// that started it.
#[test]
#[cfg(target_os = "linux")]
fn a_program_started_lowered_runs_lowered() {
    let mut command = std::process::Command::new("nice");
    powerwhittle_priority::lower_program(&mut command);
    let out = command.output().unwrap();
    let nice: i32 = String::from_utf8_lossy(&out.stdout).trim().parse().unwrap();
    assert!(nice >= powerwhittle_priority::NICE, "nice {nice}");
}
