//! Where a check before cutting sends the person to put right what it found: each
//! [`crate::preflight::Finding`] carries its places, so the checks list can offer a button
//! that goes there. The first place is the setting the finding's sentence says to change.
//! Going there changes nothing: what is found, and what it stops, stay as they are.

use crate::check_list::Check;

/// One place a finding is put right.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Place {
    /// Nothing to change: the toolpath is only to be calculated again.
    Recalculate,
    /// The toolpath's form, nothing in it singled out.
    Form,
    /// The toolpath's form at its bit: which one, and its feeds and speeds.
    Bit,
    /// The toolpath's form at how deep it cuts.
    Depth,
    /// The toolpath's form at how the bit goes down into the material.
    Entry,
    /// The toolpath's form at its tabs.
    Tabs,
    /// The toolpath's form at Project toolpath onto 3D Model.
    OntoModel,
    /// The drawing: the toolpath picked and the keep-out zones it cuts into lit.
    KeepOut,
    /// Job Setup at the material's size and thickness.
    MaterialSize,
    /// Job Setup at the clearance (Z1) rapid moves keep over the material.
    Clearance,
    /// Job Setup at which way a rotary job's cylinder lies.
    CylinderDirection,
    /// Material Setup at where the bit is zeroed.
    Zero,
    /// Machine Configuration at the bed's size.
    MachineBed,
    /// Machine Configuration at how far Z travels.
    MachineZ,
    /// Machine Configuration at the fastest and slowest spindle speed.
    MachineSpindle,
    /// Machine Configuration at its Rotary.
    MachineRotary,
    /// Machine Configuration at its tool changer.
    MachineToolChanger,
    /// Machine Configuration at how bits are changed (Group by bit).
    MachineBitChanges,
    /// Machine Configuration at the firmware the controller runs.
    MachineFirmware,
    /// The Tool Changer window, which loads its slots.
    ToolChanger,
    /// The Bit Library.
    BitLibrary,
}

/// The one number known to put a finding right, to fill in on the toolpath's form. Only for
/// a limit that is known: where several answers could be right, the sentence lists them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Instead {
    /// The bit's feed rate, mm a minute.
    Feed(f64),
    /// The bit's plunge rate, mm a minute.
    Plunge(f64),
    /// The spindle speed, rpm; the feed rate goes with it, so each tooth takes the same bite.
    Spindle(f64),
    /// As deep as the material is thick.
    MaterialDepth,
}

impl Place {
    /// Whether it is a place of one toolpath: no use without knowing which.
    #[must_use]
    pub fn of_a_toolpath(self) -> bool {
        matches!(
            self,
            Self::Recalculate
                | Self::Form
                | Self::Bit
                | Self::Depth
                | Self::Entry
                | Self::Tabs
                | Self::OntoModel
                | Self::KeepOut
        )
    }
}

impl Check {
    /// Where what this check finds is usually put right, the likeliest first. A finding
    /// with a fix of its own says so ([`crate::preflight::Finding::at`]).
    #[must_use]
    pub fn places(self) -> &'static [Place] {
        match self {
            Self::UpToDate => &[Place::Recalculate],
            Self::Zeroing => &[Place::Zero],
            Self::Bed => &[Place::MaterialSize, Place::MachineBed],
            Self::ZTravel => &[Place::Clearance, Place::MachineZ],
            Self::SpindleRange => &[Place::Bit, Place::MachineSpindle],
            Self::ToolChanger => &[Place::ToolChanger],
            Self::ToolNumbers => &[Place::BitLibrary],
            // a reminder to zero each new bit: nothing to change
            Self::BitChanges => &[],
            Self::KeepOut => &[Place::KeepOut],
            Self::RotarySetup => &[Place::MachineRotary],
            Self::Rapids => &[Place::Clearance, Place::Recalculate],
            Self::AirCutting | Self::OnMaterial => &[Place::Form],
            Self::Spoilboard => &[Place::Depth, Place::MaterialSize],
            Self::Plunges => &[Place::Entry],
            Self::LooseParts => &[Place::Tabs],
            Self::CanCut
            | Self::MachineSpeeds
            | Self::BitShapes
            | Self::Collisions
            | Self::Reach
            | Self::Drilling
            | Self::MissedSpots
            | Self::Material
            | Self::ChipLoad
            | Self::GenericTool
            | Self::MakersFigures => &[Place::Bit],
        }
    }
}
