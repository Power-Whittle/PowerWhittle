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
