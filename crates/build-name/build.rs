//! Puts the commit this copy is built from into `POWERWHITTLE_BUILD_COMMIT`, for the nightly
//! and test-build names. `POWERWHITTLE_BUILD_KIND` (`release` or `nightly`) is set by the
//! workflow that builds it; nothing sets it for a build made by hand.

fn main() {
    let commit = std::process::Command::new("git")
        .args(["rev-parse", "--short=12", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned());
    if let Some(commit) = commit {
        println!("cargo:rustc-env=POWERWHITTLE_BUILD_COMMIT={commit}");
    }
    println!("cargo:rerun-if-changed=../../.git/HEAD");
    println!("cargo:rerun-if-changed=../../.git/refs/heads");
    println!("cargo:rerun-if-env-changed=POWERWHITTLE_BUILD_KIND");
}
