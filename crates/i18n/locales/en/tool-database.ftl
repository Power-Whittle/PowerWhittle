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
