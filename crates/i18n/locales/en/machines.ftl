# Machine Configuration and Post-Processor windows: sentences with a value put in. Their
# other words are in text.ftl.

machines-showing = Showing { $shown } of { $total }
machines-fit = { $controller } posts
machines-fit-axis = { $controller } posts, { $axis }
machines-fit-any = Every controller's posts
machines-fit-any-axis = Every controller's posts, { $axis }
machines-delete-post = Delete { $name }? Its file is removed, which cannot be undone.
machines-post-renamed = Renamed { $name }: machines using { $old } need it chosen again
machines-post-will-not-load = Will not load: { $why }
machines-centre-line = Centre line { $across }
machines-centre-line-hint = From work zero across to the turning axis, in { $across }. 0 when you zero { $across } on the axis, as is usual. (Its height comes from Job Setup: Z zero on the turning axis or on the material's top)
machines-bit-changes = { $grouped ->
    [yes] Bit Changes: { $how }, grouped by bit
   *[no] Bit Changes: { $how }
}
machines-both-arms = { $name } (both arms)
# A toolpath refused as it is made: $toolpaths, the toolpaths (joined by ", "); $bit, the bit they use; $machine, the active machine's name.
machines-not-in-magazine = Not made: { $toolpaths } uses { $bit }, which is not in the magazine of { $machine }'s tool changer, and auto tool numbering is off. Load { $bit } in a slot in Machine Configuration, or tick "Allow auto tool numbering for bits not in the magazine" there
machines-spindle-hp = { $hp } hp
