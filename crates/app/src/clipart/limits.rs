use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

static RELIST: AtomicU64 = AtomicU64::new(super::RELIST.as_secs());
static MOST: AtomicUsize = AtomicUsize::new(super::MOST);
static UNUSED_DAYS: AtomicU64 = AtomicU64::new(super::preview::UNUSED_DAYS);
static KEEP: AtomicUsize = AtomicUsize::new(super::preview::KEEP);
static RECENT_DAYS: AtomicU64 = AtomicU64::new(super::RECENT_DAYS);

/// Sets how often the folders are read again, the most files listed, how many days an
/// unused preview is kept, and how many previews stay on the graphics card; each at
/// least 1.
pub fn set(relist_seconds: u64, most: usize, unused_days: u64, keep: usize) {
    RELIST.store(relist_seconds.max(1), Ordering::Relaxed);
    MOST.store(most.max(1), Ordering::Relaxed);
    UNUSED_DAYS.store(unused_days.max(1), Ordering::Relaxed);
    KEEP.store(keep.max(1), Ordering::Relaxed);
}

/// How often the folders are read again.
pub fn relist() -> Duration {
    Duration::from_secs(RELIST.load(Ordering::Relaxed))
}

/// The most files listed.
pub fn most() -> usize {
    MOST.load(Ordering::Relaxed)
}

/// How long an unused preview is kept.
pub fn unused() -> Duration {
    Duration::from_hours(24 * UNUSED_DAYS.load(Ordering::Relaxed))
}

/// How many previews stay on the graphics card.
pub fn keep() -> usize {
    KEEP.load(Ordering::Relaxed)
}

/// Sets how many days a file counts as used recently, at least 1.
pub fn set_recent(days: u64) {
    RECENT_DAYS.store(days.max(1), Ordering::Relaxed);
}

/// How long a file counts as used recently after it was brought into a job.
pub fn recent() -> Duration {
    Duration::from_hours(24 * RECENT_DAYS.load(Ordering::Relaxed))
}

/// Library files read and drawn at once, across every lane that reads them whole (previews
/// drawn, models measured): more only fights over the disk and the cores, and the tiles fill
/// no sooner.
pub const AT_ONCE: usize = 4;

/// Files being worked on now, and the wait for one to finish.
static WORKING: std::sync::Mutex<usize> = std::sync::Mutex::new(0);
static ONE_DONE: std::sync::Condvar = std::sync::Condvar::new();

/// One file's turn, let go when dropped.
struct Done;

impl Drop for Done {
    fn drop(&mut self) {
        let mut working = WORKING
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *working = working.saturating_sub(1);
        ONE_DONE.notify_one();
    }
}

/// Files worked on at once now: [`AT_ONCE`], or one while a calculation someone is waiting on
/// runs ([`powerwhittle_core::work::waited_on`]), so the cores go to it.
fn at_once() -> usize {
    if powerwhittle_core::work::waited_on() {
        1
    } else {
        AT_ONCE
    }
}

/// Runs `work` on a file once fewer than [`at_once`] are being worked on, waiting (not
/// counted as calculating) until then.
pub fn in_turn<T>(work: impl FnOnce() -> T) -> T {
    {
        let mut working = WORKING
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        while *working >= at_once() {
            // looked at again now and then: a calculation ending lets more in at once
            working = powerwhittle_core::work::waiting(|| {
                ONE_DONE.wait_timeout(working, Duration::from_millis(250))
            })
            .map_or_else(|e| e.into_inner().0, |(w, _)| w);
        }
        *working += 1;
    }
    // let go however `work` ends, a panic too
    let _done = Done;
    work()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    /// However many threads ask at once, no more than [`AT_ONCE`] work at a time, and every
    /// one gets its turn.
    #[test]
    fn no_more_than_at_once_work_at_a_time() {
        static NOW: AtomicUsize = AtomicUsize::new(0);
        static MOST: AtomicUsize = AtomicUsize::new(0);
        let threads: Vec<_> = (0..4 * AT_ONCE)
            .map(|_| {
                std::thread::spawn(|| {
                    in_turn(|| {
                        let now = NOW.fetch_add(1, Ordering::SeqCst) + 1;
                        MOST.fetch_max(now, Ordering::SeqCst);
                        std::thread::sleep(Duration::from_millis(20));
                        NOW.fetch_sub(1, Ordering::SeqCst);
                    });
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        assert!(MOST.load(Ordering::SeqCst) <= AT_ONCE);
        assert!(MOST.load(Ordering::SeqCst) > 1, "they do run side by side");
    }

    /// While a calculation someone is waiting on runs, the Library works on one file at a time,
    /// and every one still gets its turn.
    #[test]
    fn one_at_a_time_while_a_calculation_is_waited_on() {
        static NOW: AtomicUsize = AtomicUsize::new(0);
        static MOST: AtomicUsize = AtomicUsize::new(0);
        let waited_on = powerwhittle_core::work::WaitedOn::start();
        let threads: Vec<_> = (0..AT_ONCE * 2)
            .map(|_| {
                std::thread::spawn(|| {
                    in_turn(|| {
                        let now = NOW.fetch_add(1, Ordering::SeqCst) + 1;
                        MOST.fetch_max(now, Ordering::SeqCst);
                        std::thread::sleep(Duration::from_millis(10));
                        NOW.fetch_sub(1, Ordering::SeqCst);
                    });
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        drop(waited_on);
        assert_eq!(MOST.load(Ordering::SeqCst), 1);
    }
}
