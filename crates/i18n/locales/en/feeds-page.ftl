# Edit ▸ Options ▸ Feeds and Speeds, and the lines that say where a bit's feeds came from.

feeds-page-intro = How fast each bit cuts each material. Try a bit and a material first; change a number below only if your cuts need it.
feeds-page-blocked = Close the Bit Library, Materials Library and Machine Configuration windows to make changes here: they hold the same numbers.

feeds-try = Try it
    .tooltip = What a toolpath with this bit on this material would cut with, by the numbers on this page, before you apply them
feeds-try-bit = Bit
feeds-try-material = Material
feeds-try-depth = Cut depth
    .tooltip = How deep the whole cut goes, to see how many passes it takes. 0 leaves it out
feeds-try-none = No material
feeds-try-class = { $class } (any)
feeds-try-no-bit = Pick a bit. If the list is empty, add one to My Bits in the Bit Library

feeds-result-feed = Feed
feeds-result-speed = Spindle speed
feeds-result-plunge = Plunge
feeds-result-depth = Depth per pass
feeds-result-passes = Passes
feeds-result-chip = Chip load
feeds-result-power = Spindle power
feeds-result-power-of = { $needed } W of { $available } W

feeds-source-none = No material set: using this bit's own feeds and speeds
feeds-source-unknown = { $material } is not in the Materials Library: using this bit's own feeds and speeds
feeds-source-unknown-active = No material set in this job, and { $material }, picked in the Bit Library, is not in the Materials Library: using this bit's own feeds and speeds
feeds-source-category = Category only: using the most conservative material in { $class } ({ $material })
feeds-source-category-active = No material set in this job: using the most conservative material in { $class } ({ $material }), picked in the Bit Library
feeds-source-material = Worked out for { $material }
feeds-source-bit-data = Using this bit's own data for { $material }
feeds-source-active = No material set in this job: using { $material }, picked in the Bit Library
feeds-source-not-by-material = This bit's own feeds and speeds, whatever the material

feeds-limit-rpm-max = Spindle speed held to the machine's fastest
feeds-limit-rpm-min = Spindle speed raised to the machine's slowest
feeds-limit-chip-raised = Chip load raised to the thinnest this bit may cut, so it cuts and doesn't rub
feeds-limit-chip-lowered = Chip load lowered to the thickest this bit may cut
feeds-limit-feed-max = Feed held to the machine's fastest, with the spindle slowed to match
feeds-limit-chip-thin = The machine can't feed fast enough: each flute takes only { $chip }, which may rub and burn. Use a bit with fewer flutes
feeds-limit-power = Depth per pass lowered from { $from } to { $to }, all the spindle has the power for
feeds-assumed-range = This machine's spindle speeds aren't set: 10,000 to 24,000 rpm assumed
feeds-assumed-power = This machine's spindle power isn't set: 0.5 kW assumed
feeds-assumed-rated = This machine's full-power speed isn't set: its fastest speed assumed

feeds-materials = Materials
    .tooltip = What each material in the Materials Library is cut with. They are the same numbers as in that window

feeds-zone = Safe zone for { $bit }
    .tooltip = Feed across, spindle speed up. The zone lies between the bit's thinnest and thickest chip loads, inside the machine's speeds and fastest feed
feeds-zone-about = Each dot is a material: click one to try it. In the hatched zone the chips are the right size for { $material }. Above and left of it they are too thin, which rubs and burns; below and right of it too thick, which can break the bit.
feeds-zone-read = Chart of feed against spindle speed, with the safe zone for { $bit } in { $material }. The same feeds are in the list under it
feeds-zone-dot = { $material }: { $feed } at { $rpm } rpm
feeds-zone-across = Feed, { $unit }
feeds-zone-up = Spindle speed, rpm
feeds-zone-target = target chip load { $chip }
feeds-zone-slowest = machine's slowest
feeds-zone-fastest = machine's fastest
feeds-zone-max-feed = machine's fastest feed
feeds-zone-key-safe = Safe zone
feeds-zone-key-target = Target chip load
feeds-zone-key-dot = Material
feeds-zone-key-hollow = Material placed by its hardness
feeds-zone-key-square = After the safety margin
feeds-zone-key-power = Spindle power limit
feeds-zone-power-far = The spindle has power to spare: its limit is off this chart
feeds-zone-feed-far = The machine's fastest feed, { $feed }, is off this chart
feeds-chart = Feed for { $bit }
    .tooltip = How fast this bit cuts each material, softest first. Click one to try it above
feeds-chart-held = Bars the same length? With this bit, the spindle is at the end of its speed range for those materials, so they cut at the same feed
feeds-numbers = Numbers
feeds-table-hardness = Hardness, { $scale }
    .tooltip = Places a material between its class's softest and hardest, when it has no surface speed of its own
feeds-field-hardness = Hardness of { $material }
feeds-new-name = New material
feeds-new-add = Add to { $class }
    .tooltip = Adds a material of your own. Give it a hardness, and the rest comes from its class
feeds-new-taken = { $material } is already in the Materials Library
feeds-margin = Safety margin
    .tooltip = How much the spindle slows at the end, with the feed kept, for every bit and material: each chip leans thicker and cooler, not thin enough to rub and burn

feeds-bit = This bit's chip load
    .tooltip = For the bit picked under Try it. It is the same number as in the Bit Library
feeds-machine = Machine
    .tooltip = The spindle of the machine in use. They are the same numbers as in Machine Configuration
feeds-machine-none = No machine is set up: add one in Machine Configuration to use its spindle's limits
feeds-machine-slowest = Slowest speed
feeds-machine-fastest = Fastest speed
feeds-machine-power = Power
feeds-machine-rated = Full power at
feeds-page-applied = Feeds and speeds saved
feeds-page-not-applied = Feeds and Speeds changes not applied yet: close the Bit Library, Materials Library and Machine Configuration windows first, then press Apply again
