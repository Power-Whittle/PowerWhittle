# Bit Library window: sentences with a value put in. Its other words are in text.ftl.

tool-database-no-cutting-data = No cutting data for { $material }: its feeds are worked out for it from the bit's chip load
tool-database-tool-changer = Tool changer: { $machine }
tool-database-back-to-default = Back to this type's default: { $default }
tool-database-chip-load = Chip load: { $load }
tool-database-loaded-in = Loaded in { $machine }
tool-database-no-data-yet = No cutting data for { $material } yet: feeds worked out for it are shown, and a change keeps them as { $material }'s own
tool-database-points = { $count ->
    [one] { $count } point
   *[other] { $count } points
}
tool-database-from-slot = from slot T{ $slot } of { $machine }'s tool changer
tool-database-taken-as = not set: taken as { $shown }
tool-database-class-span = From { $soft } ({ $soft_hardness }) to { $hard } ({ $hard_hardness }), { $scale }: a material between them with no surface speed of its own takes one between the class's defaults, by its hardness
tool-database-nudge = { $material }: { $percent }
# Materials Library… pressed with changes in the Bit Library not applied yet
tool-database-library-unapplied = Some changes here are not applied yet. Keep them (as Apply does) or discard them (as Cancel does) before the Materials Library opens?
tool-database-library-unapplied-deleting = Some changes here are not applied yet, among them { $deletions }. Keep them (as Apply does, so Cancel can no longer bring those back) or discard them before the Materials Library opens?
tool-database-library-keep = Keep and Open
    .tooltip = Keep the changes, as Apply does, then open the Materials Library
tool-database-library-discard = Discard and Open
    .tooltip = Throw the changes away, as Cancel does, then open the Materials Library
tool-database-library-not-now = Not Now
