//! The machines, kept between runs; one is active.

use serde::{Deserialize, Serialize};
use std::path::Path;

/// The Machine Configuration: what the machine is, and the posts it uses.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Machine Configuration's own tick boxes"
)]
pub struct Machine {
    pub name: String,
    pub manufacturer: String,
    pub model: String,
    pub controller: String,
    /// The firmware its controller runs, as picked in Machine Configuration; `None` when
    /// never picked, read from [`Self::controller`] instead (see [`Self::firmware`]).
    pub firmware: Option<Firmware>,
    /// Bed size, mm (0 when not given).
    pub width: f64,
    pub height: f64,
    /// Z travel, mm (0 when not given).
    pub depth: f64,
    /// The fastest each axis moves, X, Y, Z, mm/min (0 when not given): rapids run at it and
    /// no feed may pass it: the controller's max rate (velocity in Mach3).
    pub max_rate: [f64; 3],
    /// Each axis's acceleration, X, Y, Z, mm/s² (0 when not given).
    pub acceleration: [f64; 3],
    /// How far from a sharp corner the controller lets the bit stray to keep its speed
    /// through the corner (junction deviation, GRBL's $11), mm; 0 for the usual 0.01 mm.
    /// Only the cutting time estimates use it (added with better cutting times).
    pub junction_deviation: f64,
    /// The spindle's slowest and fastest speed, rpm (0 when not given).
    pub spindle: [f64; 2],
    /// The spindle's power, kW (0 when not given: feeds by material then assume a small
    /// spindle, 0.5 kW). Added with feeds and speeds by material.
    pub spindle_kw: f64,
    /// The speed the spindle gives its full power at, rpm; below it the power falls with
    /// the speed (0 when not given: its fastest speed).
    pub rated_rpm: f64,
    /// Show the bed size in inches.
    pub inches: bool,
    /// The associated posts by name (`POST_NAME`), in the order shown.
    pub posts: Vec<String>,
    /// The one toolpaths are saved through; else the first.
    pub default_post: Option<String>,
    /// An automatic tool changer: the tool loaded in each slot by name, slot 1 first;
    /// empty when the machine has none (bit changes are by hand).
    pub slots: Vec<Option<String>>,
    /// Allow auto tool numbering for bits not in the magazine: with a tool changer, a bit not
    /// loaded in a slot is given its own number past the last slot (the same in every file of
    /// a save) and changed by hand. Off (the default, and for machines saved before it): a
    /// toolpath using such a bit is refused when it is made and when it is saved.
    pub auto_numbers: bool,
    /// A 4th axis (A) turning the material, for rotary jobs (2.5 axes + A): those are saved
    /// through the machine's post that wraps their side round onto A.
    pub rotary: bool,
    /// A laser on the head (Laser fitted): only then are the laser toolpaths offered.
    pub laser: bool,
    /// Where the 4th axis lies, which way it turns, how fast, and its chuck and tailstock:
    /// used once [`Self::has_rotary`]. A machine saved before these settings loads with
    /// [`RotaryAxis::saved_before`](powerwhittle_core::rotary_axis::RotaryAxis::saved_before), so
    /// its files keep unwinding A as they did.
    #[serde(default = "powerwhittle_core::rotary_axis::RotaryAxis::saved_before")]
    pub rotary_axis: powerwhittle_core::rotary_axis::RotaryAxis,
    /// A knife axis (C) turning a tangential knife so its blade faces along the cut (added
    /// with the knife axis): the machine's 4th axis instead of a rotary, never both.
    /// See [`Self::fourth_axis`].
    pub knife: bool,
    /// Which way the blade faces at C=0, which way C turns, and when it unwinds: used once
    /// [`Self::has_knife_axis`].
    pub knife_axis: powerwhittle_core::knife_axis::KnifeAxis,
    /// Areas of the bed a tool must never pass over in any job (clamps fixed to the bed),
    /// in the machine's millimeters from the job's XY origin, as its G-code is.
    pub keep_out: Vec<Zone>,
    /// A drill bank: several drills on the head, dropped together to drill rows of holes in
    /// one plunge (Drill Bank Toolpath); `None` when the machine has none.
    pub drill_bank: Option<powerwhittle_core::drill_bank::DrillBank>,
    /// Where its G-code programs are saved, and the folder its files are sent to.
    pub send_to: crate::send::SendTo,
    /// What holds the bits: the collet nut and the spindle above it, checked for hitting
    /// the material on deep cuts (added with collision checks).
    pub holder: powerwhittle_core::collision::Holder,
    /// Holder per bit: each bit can have a holder of its own in the Bit Library, used
    /// instead of [`Self::holder`] (a tool changer's bits each sit in their own holder).
    pub holder_per_bit: bool,
    /// Protect the Machine: which checks refuse a job as a risk of damage to it (keep-out
    /// zones, bed size, Z travel, spoilboard depth), all on unless switched off here, and how
    /// deep a cut may go into the spoilboard.
    pub protect: powerwhittle_core::preflight::Protect,
    /// How a job with several bits is saved when the machine has no tool changer: a file
    /// for each bit (the default), or one file whose bit changes the sender carries out.
    pub hand_changes: HandChanges,
    /// No longer read: where the head goes for a bit change is the controller's or the
    /// sender's to say, not the G-code's. Kept so machines saved by older versions load
    /// without a word about it.
    #[serde(default, skip_serializing)]
    pub change_position: serde_json::Value,
    /// No longer read: how long the spindle takes to come up to speed is set in the
    /// controller (FluidNC's `spinup_ms`), not waited for in the G-code. Kept so machines
    /// saved by older versions load without a word about it.
    #[serde(default, skip_serializing)]
    pub spin_up: f64,
    /// Group by bit: toolpaths using the same bit are cut together, saving bit changes,
    /// though the order they are listed in changes. Off: always cut in list order.
    pub group_by_bit: bool,
}

/// How bits are changed on a machine without a tool changer (Machine Configuration).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum HandChanges {
    /// A file for each bit, run one after another: change the bit and set Z zero between
    /// files. The safest, and the only way when neither the controller nor the sender
    /// carries out the post's bit change (`M6`).
    #[default]
    SeparateFiles,
    /// One file with the post's own bit change (`M6` and the bit number), carried out by
    /// the sender or controller: gSender's settings for bit changes, a FluidNC macro for M6.
    /// Saved as `Pause`, its name when PowerWhittle wrote a stop (`M0`) there instead.
    #[serde(rename = "Pause")]
    BySender,
}

/// The firmware a machine's controller runs: it decides whether the machine can have a 4th
/// axis (A) at all.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Firmware {
    /// Standard GRBL 1.1: X, Y and Z only. Also what an unknown firmware is taken for.
    #[default]
    Grbl,
    /// grblHAL, which can be built with up to 8 axes.
    GrblHal,
    /// FluidNC, whose axes are set in its config file.
    FluidNc,
    /// Mach3 or Mach4, 6 axes.
    Mach,
    /// Another firmware, picked as such (it is trusted to have the axes it is used with).
    Other,
}

/// What a 4th axis says on a machine whose firmware has none.
pub const NO_A_AXIS: &str = "Standard GRBL supports only 3 axes (X, Y and Z). For an A axis, \
                             use custom firmware or your controller's own firmware.";

/// Why Knife (C) is grayed out on a machine whose firmware has no 4th axis.
pub const NO_KNIFE_AXIS: &str = "Standard GRBL supports only 3 axes (X, Y and Z), so it can't \
                                 turn a knife. A knife axis (C) needs grblHAL, FluidNC or \
                                 Mach3/Mach4: pick that firmware above if your controller runs it.";

/// A machine's 4th axis, if any (Machine Configuration's Fourth axis): PowerWhittle drives 4
/// axes at most, so a machine is XYZ, XYZ + A or XYZ + C, never both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FourthAxis {
    /// X, Y and Z only.
    #[default]
    None,
    /// A rotary (A) turning the material, for rotary jobs.
    Rotary,
    /// A knife axis (C) turning a tangential knife, for Drag Knife toolpaths.
    Knife,
}

impl FourthAxis {
    /// Every choice, in the order shown.
    pub const ALL: [Self; 3] = [Self::None, Self::Rotary, Self::Knife];

    /// Its name in the Fourth axis list.
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Rotary => "Rotary (A)",
            Self::Knife => "Knife (C)",
        }
    }

    /// What it is, for its hover.
    pub fn hint(self) -> &'static str {
        match self {
            Self::None => "X, Y and Z only: most routers",
            Self::Rotary => "An A axis turning the material, for cutting round a cylinder",
            Self::Knife => {
                "A C axis turning a tangential knife so the blade always faces along the cut, \
                 for vinyl, card, leather and foam board"
            }
        }
    }
}

impl Firmware {
    pub const ALL: [Self; 5] = [
        Self::Grbl,
        Self::GrblHal,
        Self::FluidNc,
        Self::Mach,
        Self::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Grbl => "GRBL 1.1 (standard)",
            Self::GrblHal => "grblHAL",
            Self::FluidNc => "FluidNC",
            Self::Mach => "Mach3 / Mach4",
            Self::Other => "Other",
        }
    }

    /// What it is, for its hover.
    pub fn hint(self) -> &'static str {
        match self {
            Self::Grbl => {
                "The GRBL most hobby routers ship with (often on an Arduino board): X, Y and Z \
                 only. Pick this if you are not sure"
            }
            Self::GrblHal => {
                "GRBL rewritten for faster boards. For an A axis, its firmware must be built \
                 with 4 or more axes and $376 set to make A rotary"
            }
            Self::FluidNc => "For ESP32 boards, often WiFi; an A axis is added in its config file",
            Self::Mach => "Mach3 or Mach4 on a PC, with up to 6 axes",
            Self::Other => "Another firmware; PowerWhittle takes it to have the axes you use",
        }
    }

    /// It can drive an A axis together with X, Y and Z.
    pub fn has_a_axis(self) -> bool {
        self != Self::Grbl
    }

    /// The firmware a machine's Controller text names; standard GRBL when it names none
    /// (unknown firmware is taken for standard GRBL, which has no A axis).
    pub fn guess(controller: &str) -> Self {
        let text = controller.to_ascii_lowercase().replace(' ', "");
        // first-time setup's "grbl or grblHAL" does not say which
        if text.contains("grblorgrblhal") {
            Self::Grbl
        } else if text.contains("grblhal") {
            Self::GrblHal
        } else if text.contains("fluidnc") {
            Self::FluidNc
        } else if text.contains("mach3") || text.contains("mach4") {
            Self::Mach
        } else {
            Self::Grbl
        }
    }
}

impl Machine {
    /// What feeds and speeds by material may use: its spindle's speeds and power, and its
    /// fastest cutting feed, the slower of X and Y's max rates (one not given is left out).
    /// 0 for each not given.
    pub fn spindle_limits(&self) -> powerwhittle_core::feeds_speeds::SpindleLimits {
        let feeds = self.max_rate[..2].iter().copied().filter(|r| *r > 0.0);
        powerwhittle_core::feeds_speeds::SpindleLimits {
            min_rpm: self.spindle[0],
            max_rpm: self.spindle[1],
            max_feed: feeds.fold(0.0, |a, r| if a > 0.0 { a.min(r) } else { r }),
            power_kw: self.spindle_kw,
            rated_rpm: self.rated_rpm,
        }
    }

    /// The firmware its controller runs: the one picked, else the one its Controller text
    /// names, else standard GRBL.
    pub fn firmware(&self) -> Firmware {
        self.firmware
            .unwrap_or_else(|| Firmware::guess(&self.controller))
    }

    /// Whether its controller refuses a bit change (`M6`) itself, so the sender must carry
    /// it out: standard GRBL does; grblHAL, FluidNC and Mach3 have their own.
    pub fn refuses_m6(&self) -> bool {
        self.firmware() == Firmware::Grbl
    }

    /// It has a 4th axis (A) its firmware can drive: ticked, on firmware other than standard
    /// GRBL. A tick kept from before stays, and counts again if the firmware is changed.
    pub fn has_rotary(&self) -> bool {
        self.rotary && self.firmware().has_a_axis()
    }

    /// Its 4th axis as picked: a rotary wins over a knife if a hand-edited file has both.
    pub fn fourth_axis(&self) -> FourthAxis {
        if self.rotary {
            FourthAxis::Rotary
        } else if self.knife {
            FourthAxis::Knife
        } else {
            FourthAxis::None
        }
    }

    /// Picks its 4th axis: the one picked, and no other.
    pub fn set_fourth_axis(&mut self, axis: FourthAxis) {
        self.rotary = axis == FourthAxis::Rotary;
        self.knife = axis == FourthAxis::Knife;
    }

    /// It has a knife axis (C) its firmware can drive: Knife (C) picked, on firmware other
    /// than standard GRBL (which has no 4th axis).
    pub fn has_knife_axis(&self) -> bool {
        self.fourth_axis() == FourthAxis::Knife && self.firmware().has_a_axis()
    }

    /// The knife axis its posts turn, when it has one ([`Self::has_knife_axis`]).
    pub fn knife_axis(&self) -> Option<powerwhittle_core::knife_axis::KnifeAxis> {
        self.has_knife_axis().then_some(self.knife_axis)
    }

    /// Whether it has what a toolpath `needs` ([`Needs`](powerwhittle_core::Needs)): a laser
    /// fitted, or a 4th axis it can drive.
    pub fn has(&self, needs: powerwhittle_core::Needs) -> bool {
        use powerwhittle_core::Needs;
        match needs {
            Needs::Nothing => true,
            Needs::Laser => self.laser,
            Needs::Rotary => self.has_rotary(),
            Needs::DrillBank => self.drill_bank.is_some(),
        }
    }

    /// How it holds its bits, for the collet and holder checks.
    pub fn holding(&self) -> powerwhittle_core::collision::Holding {
        powerwhittle_core::collision::Holding {
            holder: self.holder,
            per_bit: self.holder_per_bit,
        }
    }
}

/// A rectangle of the bed kept out of: its lower-left corner and its size, mm, and what its
/// label calls it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Zone {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    /// Its name ("Front clamp"); empty for "Machine clamp 1" and so on, by its place.
    pub name: String,
    /// How tall the clamp stands above the material's top, mm, for the collet and spindle
    /// checks; 0 for not given (taken as the usual clamp's; added with collision checks).
    pub stands: f64,
}

impl Zone {
    /// What its label calls zone `index` (from 0) of a machine's.
    pub fn name_at(&self, index: usize) -> String {
        if self.name.trim().is_empty() {
            format!("Machine clamp {}", index + 1)
        } else {
            self.name.trim().to_owned()
        }
    }

    /// The zone as a closed path.
    pub fn path(&self) -> powerwhittle_core::geometry::Path {
        use powerwhittle_core::geometry::{Path, Point};
        let (a, b) = (
            Point::new(self.x, self.y),
            Point::new(self.x + self.width, self.y + self.height),
        );
        Path::polyline(&[a, Point::new(b.x, a.y), b, Point::new(a.x, b.y)], true)
    }
}

impl Machine {
    /// Sets how many slots the tool changer has (0: none), keeping what is loaded in the
    /// slots that remain.
    pub fn set_slot_count(&mut self, count: usize) {
        self.slots.resize(count, None);
    }

    /// The slot `tool` is loaded in, counted from 1.
    pub fn slot_of(&self, tool: &str) -> Option<usize> {
        self.slots
            .iter()
            .position(|s| s.as_deref() == Some(tool))
            .map(|i| i + 1)
    }

    /// Loads `tool` into holder `slot` (from 1), taking it out of any other holder.
    pub fn load_tool(&mut self, tool: &str, slot: usize) {
        for s in &mut self.slots {
            if s.as_deref() == Some(tool) {
                *s = None;
            }
        }
        if let Some(s) = slot.checked_sub(1).and_then(|i| self.slots.get_mut(i)) {
            *s = Some(tool.to_owned());
        }
    }

    /// Ticking the 4th axis: for each of PowerWhittle's flat posts the machine has, its rotary
    /// twins in `library` (`… Rotary A, cylinder along X, G93 (units)` and the same along
    /// Y), so both directions of cylinder can be cut. GRBL's twins are grblHAL's: standard
    /// GRBL has no A axis. Custom posts have no twins to find.
    pub fn add_rotary_posts(&mut self, library: &[String]) {
        let mut twins = vec![];
        for post in &self.posts {
            let base = post.replace(" Arcs (", " (").replace(" Straight (", " (");
            let Some(at) = base.find(" (") else { continue };
            let controller = base[..at].replace("PowerWhittle GRBL", "PowerWhittle grblHAL");
            for along in ["X", "Y"] {
                let twin = format!(
                    "{controller} Rotary A, cylinder along {along}, G93{}",
                    &base[at..]
                );
                if library.contains(&twin) && !self.posts.contains(&twin) && !twins.contains(&twin)
                {
                    twins.push(twin);
                }
            }
        }
        self.posts.extend(twins);
    }

    /// Picking Knife (C): for each of PowerWhittle's flat posts the machine has, its Knife C
    /// twin in `library` (`… Knife C Arcs (units)` or `… Straight (units)`). GRBL's twins
    /// are grblHAL's: standard GRBL has no 4th axis. Custom posts have no twins to find. The
    /// default post's twin becomes the default, since a knife post also writes toolpaths that
    /// don't turn the knife (with no C).
    pub fn add_knife_posts(&mut self, library: &[String]) {
        let twin_of = |post: &str| {
            if post.contains(" Rotary A") || post.contains(" Knife C") {
                return None;
            }
            let (base, moves) = if post.contains(" Straight (") {
                (post.replace(" Straight (", " ("), "Straight")
            } else {
                (post.replace(" Arcs (", " ("), "Arcs")
            };
            let at = base.find(" (")?;
            let controller = base[..at].replace("PowerWhittle GRBL", "PowerWhittle grblHAL");
            let twin = format!("{controller} Knife C {moves}{}", &base[at..]);
            library.contains(&twin).then_some(twin)
        };
        let default = self.post().and_then(twin_of);
        let mut twins = vec![];
        for twin in self.posts.iter().filter_map(|p| twin_of(p)) {
            if !self.posts.contains(&twin) && !twins.contains(&twin) {
                twins.push(twin);
            }
        }
        self.posts.extend(twins);
        if default.is_some() {
            self.default_post = default;
        }
    }

    /// Its posts named as PowerWhittle's own rotary posts were before they were renamed
    /// ("… Wrap Y to A …"), given their names now.
    pub fn rename_old_posts(&mut self) {
        for name in self.posts.iter_mut().chain(&mut self.default_post) {
            if let Some(new) = powerwhittle_post::renamed(name) {
                *name = new;
            }
        }
    }

    /// The post toolpaths are saved through, by name.
    pub fn post(&self) -> Option<&str> {
        self.default_post
            .as_deref()
            .filter(|d| self.posts.iter().any(|p| p == d))
            .or_else(|| self.posts.first().map(String::as_str))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Machines {
    pub machines: Vec<Machine>,
    /// The active machine, by index.
    pub active: usize,
}

impl Machines {
    /// The machines kept at `path`; none when there is no file yet. A file that cannot be
    /// read or understood (half written, edited by hand, or from a newer PowerWhittle) is an
    /// error naming it, so it is never taken for no machines and saved over.
    pub fn load(path: &Path) -> Result<Self, String> {
        let bytes = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        let mut machines: Self =
            serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        for machine in &mut machines.machines {
            machine.rename_old_posts();
        }
        Ok(machines)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_vec_pretty(self).expect("machines serialize");
        powerwhittle_core::file::write_atomic(path, &json)
            .map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn active(&self) -> Option<&Machine> {
        self.machines.get(self.active)
    }

    pub fn active_mut(&mut self) -> Option<&mut Machine> {
        self.machines.get_mut(self.active)
    }

    /// `name`, else `name 2`, `name 3`... not already a machine's (two cannot share one).
    pub fn unused_name(&self, name: &str) -> String {
        let taken = |n: &str| self.machines.iter().any(|m| m.name == n);
        let mut n = 1;
        loop {
            let candidate = if n == 1 {
                name.to_owned()
            } else {
                format!("{name} {n}")
            };
            if !taken(&candidate) {
                return candidate;
            }
            n += 1;
        }
    }

    /// Add Machine: a new one, made active.
    pub fn add(&mut self) {
        let name = self.unused_name("My Machine");
        self.machines.push(Machine {
            name,
            ..Machine::default()
        });
        self.active = self.machines.len() - 1;
    }

    /// Duplicate Machine: a copy of the active one, made active.
    pub fn duplicate(&mut self) {
        let Some(mut copy) = self.active().cloned() else {
            return;
        };
        copy.name = self.unused_name(&format!("{} (copy)", copy.name));
        self.machines.insert(self.active + 1, copy);
        self.active += 1;
    }

    /// Delete Machine: the active one; the one above it becomes active.
    pub fn delete(&mut self) {
        if self.active < self.machines.len() {
            self.machines.remove(self.active);
            self.active = self.active.saturating_sub(1);
        }
    }

    /// Install Offline Package: `package`'s machines (a machines file of its own) added after
    /// these, each unless one of the same name is here already. How many were added, and
    /// how many were here already.
    pub fn install(&mut self, package: Self) -> (usize, usize) {
        let offered = package.machines.len();
        let before = self.machines.len();
        for mut machine in package.machines {
            machine.rename_old_posts();
            if !self.machines.iter().any(|m| m.name == machine.name) {
                self.machines.push(machine);
            }
        }
        let added = self.machines.len() - before;
        (added, offered - added)
    }

    /// Whether two machines share a name.
    pub fn names_clash(&self) -> bool {
        self.machines
            .iter()
            .enumerate()
            .any(|(i, m)| self.machines[..i].iter().any(|o| o.name == m.name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn machines_are_added_duplicated_and_deleted_with_unique_names() {
        let mut m = Machines::default();
        assert!(m.active().is_none());
        m.add();
        m.add();
        assert_eq!(m.machines[1].name, "My Machine 2");
        assert_eq!(m.active, 1);
        m.active_mut().unwrap().posts = vec!["A".into(), "B".into()];
        m.duplicate();
        assert_eq!(
            (m.active, m.machines[2].name.as_str()),
            (2, "My Machine 2 (copy)")
        );
        assert_eq!(m.machines[2].posts.len(), 2, "with its posts");
        m.delete();
        assert_eq!((m.machines.len(), m.active), (2, 1));
        m.machines[0].name = "My Machine 2".into();
        assert!(m.names_clash());
    }

    #[test]
    fn the_default_post_else_the_first_saves_toolpaths() {
        let mut machine = Machine {
            posts: vec!["A".into(), "B".into()],
            ..Machine::default()
        };
        assert_eq!(machine.post(), Some("A"));
        machine.default_post = Some("B".into());
        assert_eq!(machine.post(), Some("B"));
        machine.posts.pop();
        assert_eq!(
            machine.post(),
            Some("A"),
            "a default no longer associated is passed over"
        );
        assert_eq!(Machine::default().post(), None);
    }

    /// Laser and rotary toolpaths are offered only on a machine that has a laser fitted or
    /// a 4th axis its firmware drives; a machine saved before Laser fitted has none.
    #[test]
    fn a_machine_has_what_a_toolpath_needs_only_when_fitted() {
        use powerwhittle_core::Needs;
        let mut machine = Machine {
            controller: "grblHAL".into(),
            ..Machine::default()
        };
        assert!(machine.has(Needs::Nothing));
        assert!(!machine.has(Needs::Laser));
        assert!(!machine.has(Needs::Rotary));
        machine.laser = true;
        assert!(machine.has(Needs::Laser));
        machine.rotary = true;
        assert!(machine.has(Needs::Rotary));
        machine.firmware = Some(Firmware::Grbl);
        assert!(
            !machine.has(Needs::Rotary),
            "standard GRBL drives no A axis"
        );
        let old: Machine = serde_json::from_str(r#"{"name": "Old"}"#).unwrap();
        assert!(!old.laser);
    }

    #[test]
    fn feeds_by_material_get_the_spindle_and_the_slower_of_x_and_y() {
        let old: Machine = serde_json::from_str(r#"{"name": "Old"}"#).unwrap();
        let limits = old.spindle_limits();
        assert_eq!(
            (limits.power_kw, limits.rated_rpm, limits.max_feed),
            (0.0, 0.0, 0.0)
        );
        let m = Machine {
            spindle: [8000.0, 24000.0],
            spindle_kw: 1.5,
            rated_rpm: 24000.0,
            max_rate: [6000.0, 4000.0, 1000.0],
            ..Machine::default()
        };
        let limits = m.spindle_limits();
        assert_eq!((limits.min_rpm, limits.max_rpm), (8000.0, 24000.0));
        assert_eq!((limits.power_kw, limits.rated_rpm), (1.5, 24000.0));
        assert_eq!(limits.max_feed, 4000.0, "the slower of X and Y, never Z");
        let y_unset = Machine {
            max_rate: [6000.0, 0.0, 1000.0],
            ..Machine::default()
        };
        assert_eq!(
            y_unset.spindle_limits().max_feed,
            6000.0,
            "one not given is left out"
        );
    }

    #[test]
    fn a_tool_changer_keeps_its_loaded_tools_as_it_is_resized() {
        let mut machine = Machine::default();
        machine.set_slot_count(5);
        machine.slots[3] = Some("6 mm End Mill".into());
        assert_eq!(machine.slot_of("6 mm End Mill"), Some(4));
        machine.set_slot_count(4);
        assert_eq!(machine.slot_of("6 mm End Mill"), Some(4));
        machine.set_slot_count(3);
        assert_eq!(
            machine.slot_of("6 mm End Mill"),
            None,
            "a slot taken away unloads it"
        );
        assert_eq!(machine.slots.len(), 3);
    }

    #[test]
    fn auto_numbering_is_off_for_a_machine_saved_before_it_and_kept_once_ticked() {
        let old: Machine =
            serde_json::from_str(r#"{"name": "Old", "slots": ["6 mm End Mill", null]}"#).unwrap();
        assert!(!old.auto_numbers, "off unless ticked");
        assert_eq!(old.slots.len(), 2);
        let ticked = Machine {
            auto_numbers: true,
            ..old
        };
        let again: Machine =
            serde_json::from_str(&serde_json::to_string(&ticked).unwrap()).unwrap();
        assert!(again.auto_numbers);
    }

    #[test]
    fn machines_are_kept_between_runs() {
        let path =
            std::env::temp_dir().join(format!("cut-craft-machines-{}.json", std::process::id()));
        let mut m = Machines::default();
        m.add();
        m.machines[0].width = 1220.0;
        m.machines[0].depth = 80.0;
        m.machines[0].max_rate = [5000.0, 5000.0, 1500.0];
        m.machines[0].acceleration = [500.0, 500.0, 200.0];
        m.machines[0].spindle = [8000.0, 24000.0];
        m.machines[0].drill_bank = Some(powerwhittle_core::drill_bank::DrillBank::new(
            5, 3, 32.0, 5.0,
        ));
        m.save(&path).unwrap();
        assert_eq!(Machines::load(&path), Ok(m));
        let _ = std::fs::remove_file(&path);
        assert_eq!(Machines::load(&path), Ok(Machines::default()));
    }

    #[test]
    fn a_machines_file_that_cannot_be_read_is_an_error_not_no_machines() {
        let path = std::env::temp_dir().join(format!(
            "cut-craft-machines-broken-{}.json",
            std::process::id()
        ));
        std::fs::write(&path, b"{\"machines\": [{\"width\": \"wide\"}]}").unwrap();
        let e = Machines::load(&path).unwrap_err();
        assert!(e.contains(&path.display().to_string()), "{e}");
        let _ = std::fs::remove_file(&path);
    }
}

#[cfg(test)]
mod packages {
    use super::*;

    /// The machine packages in `machines/`, as Install Offline Package reads them.
    const PACKAGES: [(&str, &str); 5] = [
        (
            "carbide3d",
            include_str!("../../../machines/carbide3d.json"),
        ),
        ("foxalien", include_str!("../../../machines/foxalien.json")),
        ("genmitsu", include_str!("../../../machines/genmitsu.json")),
        ("sienci", include_str!("../../../machines/sienci.json")),
        ("twotrees", include_str!("../../../machines/twotrees.json")),
    ];

    fn package(text: &str) -> Machines {
        serde_json::from_str(text).expect("a package reads")
    }

    #[test]
    fn a_4th_axis_adds_the_rotary_twins_of_cut_crafts_posts() {
        let library: Vec<String> = powerwhittle_post::BUILT_IN
            .iter()
            .map(|(_, text)| powerwhittle_post::Post::parse(text).unwrap().name)
            .collect();
        let mut genmitsu = package(PACKAGES[2].1).machines.remove(0);
        genmitsu.posts.push("My Own (*.nc)".into());
        genmitsu.add_rotary_posts(&library);
        genmitsu.add_rotary_posts(&library);
        let added: Vec<&str> = genmitsu.posts[5..].iter().map(String::as_str).collect();
        assert_eq!(
            added,
            [
                "PowerWhittle grblHAL Rotary A, cylinder along X, G93 (mm) (*.nc)",
                "PowerWhittle grblHAL Rotary A, cylinder along Y, G93 (mm) (*.nc)",
                "PowerWhittle grblHAL Rotary A, cylinder along X, G93 (inch) (*.nc)",
                "PowerWhittle grblHAL Rotary A, cylinder along Y, G93 (inch) (*.nc)",
            ],
            "both directions in both units, once; a custom post has none"
        );
        let mut atc = Machine {
            posts: vec!["PowerWhittle FluidNC ATC (mm) (*.nc)".into()],
            ..Machine::default()
        };
        atc.add_rotary_posts(&library);
        assert_eq!(
            atc.posts.len(),
            3,
            "the default post's twins: {:?}",
            atc.posts
        );
    }

    #[test]
    fn knife_c_adds_the_knife_twins_of_cut_crafts_posts() {
        let library: Vec<String> = powerwhittle_post::BUILT_IN
            .iter()
            .map(|(_, text)| powerwhittle_post::Post::parse(text).unwrap().name)
            .collect();
        let mut genmitsu = package(PACKAGES[2].1).machines.remove(0);
        let before = genmitsu.posts.len();
        genmitsu.posts.push("My Own (*.nc)".into());
        genmitsu.add_knife_posts(&library);
        genmitsu.add_knife_posts(&library);
        let added: Vec<&str> = genmitsu.posts[before + 1..]
            .iter()
            .map(String::as_str)
            .collect();
        assert!(!added.is_empty(), "{:?}", genmitsu.posts);
        assert!(
            added
                .iter()
                .all(|p| p.starts_with("PowerWhittle grblHAL Knife C ")),
            "GRBL's twins are grblHAL's, once each; a custom post has none: {added:?}"
        );
        let mut atc = Machine {
            posts: vec![
                "PowerWhittle FluidNC ATC (mm) (*.nc)".into(),
                "PowerWhittle FluidNC ATC Straight (inch) (*.nc)".into(),
                "PowerWhittle FluidNC ATC Rotary A, cylinder along X (mm) (*.nc)".into(),
            ],
            ..Machine::default()
        };
        atc.add_knife_posts(&library);
        assert_eq!(
            atc.posts[3..],
            [
                "PowerWhittle FluidNC ATC Knife C Arcs (mm) (*.nc)",
                "PowerWhittle FluidNC ATC Knife C Straight (inch) (*.nc)",
            ],
            "arcs and straight kept apart; a rotary post has no knife twin"
        );
        assert_eq!(
            atc.post(),
            Some("PowerWhittle FluidNC ATC Knife C Arcs (mm) (*.nc)"),
            "the default post's knife twin saves from now on"
        );
    }

    #[test]
    fn a_machine_has_one_4th_axis_at_most_and_knife_c_needs_a_4th_axis_firmware() {
        let mut machine = Machine {
            rotary: true,
            ..Machine::default()
        };
        assert_eq!(
            machine.fourth_axis(),
            FourthAxis::Rotary,
            "rotary ticked before"
        );
        machine.set_fourth_axis(FourthAxis::Knife);
        assert!(!machine.rotary && machine.knife);
        assert!(
            !machine.has_knife_axis() && machine.knife_axis().is_none(),
            "unknown firmware is standard GRBL: no C"
        );
        machine.firmware = Some(Firmware::GrblHal);
        assert!(machine.has_knife_axis() && !machine.has_rotary());
        assert!(machine.knife_axis().is_some());
        machine.set_fourth_axis(FourthAxis::None);
        assert_eq!(machine.fourth_axis(), FourthAxis::None);
        // a hand-edited file with both reads as rotary, and so has no knife
        let both: Machine =
            serde_json::from_str(r#"{"rotary": true, "knife": true, "firmware": "Mach"}"#).unwrap();
        assert_eq!(both.fourth_axis(), FourthAxis::Rotary);
        assert!(!both.has_knife_axis());
        // the knife's setup is kept between runs
        let mut saved = Machine::default();
        saved.set_fourth_axis(FourthAxis::Knife);
        saved.knife_axis.blade_zero = 90.0;
        saved.knife_axis.reverse = true;
        saved.knife_axis.unwind_after = 3;
        let text = serde_json::to_string(&saved).unwrap();
        assert_eq!(serde_json::from_str::<Machine>(&text).unwrap(), saved);
    }

    #[test]
    fn the_firmware_is_the_one_picked_else_read_from_the_controller_else_standard_grbl() {
        let on = |controller: &str| Machine {
            controller: controller.into(),
            ..Machine::default()
        };
        for (controller, firmware) in [
            ("", Firmware::Grbl),
            ("GRBL", Firmware::Grbl),
            ("Carbide Motion (GRBL)", Firmware::Grbl),
            ("grbl or grblHAL", Firmware::Grbl),
            ("grblHAL", Firmware::GrblHal),
            ("FluidNC", Firmware::FluidNc),
            ("Mach3", Firmware::Mach),
            ("Mach 4", Firmware::Mach),
            ("LinuxCNC", Firmware::Grbl),
        ] {
            assert_eq!(on(controller).firmware(), firmware, "{controller}");
        }
        let mut picked = on("GRBL");
        picked.firmware = Some(Firmware::FluidNc);
        assert_eq!(picked.firmware(), Firmware::FluidNc);
    }

    #[test]
    fn a_4th_axis_counts_only_on_firmware_with_an_a_axis() {
        let mut machine = Machine {
            rotary: true,
            ..Machine::default()
        };
        assert!(!machine.has_rotary(), "unknown firmware is standard GRBL");
        machine.firmware = Some(Firmware::GrblHal);
        assert!(machine.has_rotary());
        machine.firmware = Some(Firmware::Grbl);
        assert!(!machine.has_rotary());
        assert!(
            machine.rotary,
            "the tick is kept for when the firmware changes"
        );
        assert!(
            Firmware::ALL
                .iter()
                .filter(|f| !f.has_a_axis())
                .eq([&Firmware::Grbl])
        );
    }

    #[test]
    fn old_rotary_post_names_are_renamed_on_loading() {
        let path =
            std::env::temp_dir().join(format!("cut-craft-renamed-{}.json", std::process::id()));
        let old = "Cut Craft GRBL Wrap Y to A G93 (mm) (*.nc)";
        let machines = Machines {
            machines: vec![Machine {
                posts: vec!["PowerWhittle GRBL Arcs (mm) (*.nc)".into(), old.into()],
                default_post: Some(old.into()),
                ..Machine::default()
            }],
            active: 0,
        };
        machines.save(&path).unwrap();
        let loaded = Machines::load(&path).unwrap();
        std::fs::remove_file(&path).ok();
        let new = "PowerWhittle grblHAL Rotary A, cylinder along X, G93 (mm) (*.nc)";
        assert_eq!(
            loaded.machines[0].posts,
            ["PowerWhittle GRBL Arcs (mm) (*.nc)", new]
        );
        assert_eq!(loaded.machines[0].default_post.as_deref(), Some(new));
        let mut mine = Machines::default();
        mine.install(machines);
        assert_eq!(
            mine.machines[0].posts[1], new,
            "a package's are renamed too"
        );
    }

    #[test]
    fn installing_adds_the_new_machines_and_leaves_ones_already_here() {
        let mut mine = Machines::default();
        mine.add();
        mine.machines[0].name = "Genmitsu 4040-PRO".into();
        mine.machines[0].width = 1.0;
        let offered = package(PACKAGES[2].1).machines.len();
        assert_eq!(mine.install(package(PACKAGES[2].1)), (offered - 1, 1));
        assert_eq!(mine.machines[0].width, 1.0, "the user's own is kept");
        assert_eq!(mine.machines.len(), offered);
        assert_eq!(
            mine.install(package(PACKAGES[2].1)),
            (0, offered),
            "again adds none"
        );
    }

    #[test]
    fn every_package_reads_names_cut_crafts_posts_and_gives_a_size() {
        let posts: Vec<String> = powerwhittle_post::BUILT_IN
            .iter()
            .map(|(_, text)| powerwhittle_post::Post::parse(text).unwrap().name)
            .collect();
        let mut names = vec![];
        for (file, text) in PACKAGES {
            let machines = package(text).machines;
            assert!(!machines.is_empty(), "{file}");
            for m in machines {
                assert!(m.width > 0.0 && m.height > 0.0, "{file}: {}", m.name);
                assert!(
                    m.post().is_some_and(|p| posts.iter().any(|n| n == p)),
                    "{file}: {}",
                    m.name
                );
                // metric and SAE, arcs and straight, each a post PowerWhittle has
                assert_eq!(m.posts.len(), 4, "{file}: {}", m.name);
                assert!(
                    m.posts.iter().all(|p| posts.contains(p)),
                    "{file}: {}",
                    m.name
                );
                let units = if m.inches { "(inch)" } else { "(mm)" };
                let arcs = |p: &str| p.contains("Arcs") && p.contains(units);
                assert!(
                    m.post().is_some_and(arcs),
                    "defaults to its own units: {}",
                    m.name
                );
                assert!(!names.contains(&m.name), "{} is in two packages", m.name);
                names.push(m.name);
            }
        }
    }
}

#[cfg(test)]
mod holder_tests {
    use super::Machine;

    #[test]
    fn a_machine_saved_before_holders_has_the_usual_one() {
        let machine: Machine = serde_json::from_str(r#"{"name": "Shapeoko"}"#).unwrap();
        let holding = machine.holding();
        assert_eq!(
            holding.holder,
            powerwhittle_core::collision::Holder::default()
        );
        assert!(!holding.per_bit);
    }
}

#[cfg(test)]
mod rotary_tests {
    use super::Machine;
    use powerwhittle_core::rotary_axis::{AtLimit, RotaryAxis, Turning};

    #[test]
    fn a_rotary_machine_saved_before_a_can_turn_keeps_unwinding_a() {
        // saved with a rotary but none of its settings, or some settings but not "A can turn"
        for old in [
            r#"{"name": "Old 4th axis", "rotary": true}"#,
            r#"{"name": "Old 4th axis", "rotary": true, "rotary_axis": {"centre_set": true}}"#,
        ] {
            let machine: Machine = serde_json::from_str(old).unwrap();
            let axis = machine.rotary_axis;
            assert_eq!(axis.turning, Turning::Unwind, "{old}");
            assert_eq!(axis.at_limit, AtLimit::SpinBack, "{old}");
            assert_eq!(axis.limit(), Some(360.0), "{old}");
        }
        // a new machine turns freely, and keeps that when saved and loaded
        let new = Machine::default();
        assert_eq!(new.rotary_axis.turning, Turning::Free);
        let again: Machine = serde_json::from_str(&serde_json::to_string(&new).unwrap()).unwrap();
        assert_eq!(again.rotary_axis, RotaryAxis::default());
    }
}

#[cfg(test)]
mod bit_change_tests {
    use super::{HandChanges, Machine};

    #[test]
    fn a_machine_saved_with_the_old_pause_settings_still_loads() {
        // saved before the controller or sender was left to change bits and wait for the
        // spindle: the bit change position and the spin-up are read and let go, the rest kept
        let old = r#"{
            "name": "Old router",
            "controller": "grbl",
            "width": 800.0,
            "hand_changes": "Pause",
            "change_position": {"x": 10.0, "y": 250.0, "z": 60.0},
            "spin_up": 7.5,
            "group_by_bit": true
        }"#;
        let machine: Machine = serde_json::from_str(old).expect("an old machine loads");
        assert_eq!(machine.name, "Old router");
        assert!((machine.width - 800.0).abs() < f64::EPSILON);
        assert_eq!(machine.hand_changes, HandChanges::BySender);
        assert!(machine.group_by_bit);
        // saved again: one file still, and neither retired setting written
        let saved = serde_json::to_value(&machine).unwrap();
        assert_eq!(saved["hand_changes"], "Pause");
        assert!(saved.get("change_position").is_none(), "{saved}");
        assert!(saved.get("spin_up").is_none(), "{saved}");
        let again: Machine = serde_json::from_value(saved).unwrap();
        assert_eq!(again.hand_changes, HandChanges::BySender);
        // and through the machines file, as the app keeps them
        let path = std::env::temp_dir().join(format!(
            "cut-craft-machines-old-pause-{}.json",
            std::process::id()
        ));
        std::fs::write(&path, format!(r#"{{"machines": [{old}], "active": 0}}"#)).unwrap();
        let machines = super::Machines::load(&path);
        let _ = std::fs::remove_file(&path);
        let machines = machines.expect("the machines file loads");
        assert_eq!(
            machines.active().map(|m| m.name.as_str()),
            Some("Old router")
        );
    }
}
