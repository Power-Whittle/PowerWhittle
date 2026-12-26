# A tool form's buttons, along its foot.

# The commit button: named for what pressing it does. Its tooltip says what that is.
commit-create = Create
    .tooltip = Make a new one with these settings
    .tooltip-drawing = Make the shape from these numbers. You can also drag on the canvas to draw it
commit-calculate = Calculate
    .tooltip = Work out the toolpath with these settings
    .tooltip-again = Work out this toolpath again with these settings
commit-apply = Apply
    .tooltip = Make these changes
commit-generate = Generate
    .tooltip = Ask for a new one with these settings, and save it in your Library

# Where a form with no commit button would have one: why it has none.
commit-none-canvas = Use it on the canvas: each change shows as you make it
commit-none-drawing = Changes show on the selected shape as you make them
commit-none = Changes show as you make them

form-close = Close
    .tooltip = Close, keeping what is there
form-job-material = Job's material ({ $material })
# Close and keep these settings: a click on Close (Wheel Click unless set otherwise in
# Options ▸ Mouse and Shortcuts) keeps the form's settings for next time, then closes it.
form-close-keep = Close and keep these settings
# On Close's tooltip and in the status bar: { $keys } is the click it is set to, as the
# shortcut writes it (Wheel Click, Alt+Click…).
form-close-keep-hint = { $keys }: close, and open this tool with these settings next time.
form-close-keep-done = { $tool } opens with these settings next time. Its Reset puts back its own.
form-cancel = Cancel
    .tooltip = Cancel: undo what this tool did since it opened, and close it. A change made in the toolpath list meanwhile is kept
    .disabled = Cancel: nothing done yet to take back

# A new job's setup form.
job-setup-ok = OK
    .tooltip = Accept these settings and start the job
job-setup-cancel = Cancel
    .tooltip = Cancel: leave the job as it was
job-setup-set-as-default = Set as Default
    .tooltip = Start every new job with these settings (your Clearing Settings default is kept)

# Set Up Material and Job Defaults (open straight to a blank job).
setup-material-more-tip = Show every Job Setup setting here: Z zero, X0 Y0, the rapid heights, home and the material, for this job only
setup-material-defaults-tip = Edit ▸ Options ▸ Job Defaults: what every new job starts with
job-defaults-note = Every new job starts with these. Changing them leaves the job that is open as it is: its own are in Set Up Material ▸ More settings for this job…

# A toolpath form's bit: picked from the Bit Library.
tool-select = Select…
    .tooltip = Pick the bit this toolpath cuts with in the Bit Library: it brings its own feeds, speeds and pass depth
    .tooltip-laser = Pick the laser this toolpath burns with in the Bit Library (its Lasers): it brings its own kerf and speed
    .tooltip-another = Pick another bit for this in the Bit Library: it brings its own feeds, speeds and pass depth
    .tooltip-another-bit = Pick another bit for this in the Bit Library
tool-edit = Edit…
    .tooltip = Change this bit in the Bit Library
    .tooltip-bit = Change this bit in the Bit Library
tool-list-add = Add a bit…
    .tooltip = Pick one more in the Bit Library
tool-list-remove = Remove
tool-not-the-library-bit = Not the Bit Library's bit of this name: { $differences }. This toolpath was made for its own copy; Calculate it again with the Bit Library's, or put this one in the machine
tool-shape-difference = { $ours } here, { $theirs } in the Bit Library
tool-use-library = Use the Bit Library's
    .tooltip = Put the Bit Library's bit of this name in this toolpath, then press Calculate so it is worked out for that bit
tool-picture-flutes = Flutes { $length } long
tool-picture-shank = Shank { $diameter } across
tool-picture-key = Orange is the part that cuts; the shank is gray. Dashed lines are sizes not set yet: Edit… sets them in the Bit Library
# A toolpath form's bit of the wrong kind, said in red as it is picked; $bit is its name.
form-not-a-laser = { $bit } is not a laser: this toolpath takes its diameter as the kerf and its feed as the laser's speed. Select… a Laser from the Bit Library
form-laser-cannot-cut = { $bit } is a laser, which cannot cut this toolpath: Select… a bit

# Toolpath Tiling's tiles too big for the machine: $x by $y in $unit (such as mm), $machine
# the machine's name and $bed_x by $bed_y its bed, in the same unit.
form-tiles-past-bed = A tile with its overlap is { $x } × { $y } { $unit }, bigger than { $machine }'s bed ({ $bed_x } × { $bed_y }): make the tiles or the overlap smaller
# Texture Toolpath with no closed vector selected.
form-texture-open-only = Nothing closed is selected, so the whole material will be textured: close the open vectors, or clear the selection
form-texture-nothing-selected = Nothing selected: the whole material will be textured
# The tooltip on a toolpath refused for cutting into a keep-out zone.
form-keep-out-clip-how =
    Keep-out zones (red outlines, such as clamps) are kept safe: a toolpath that would cut into one is not made.

    To make it anyway with the part under the zone left uncut, open Edit ▸ Options, and under Toolpath Settings tick "Clip toolpaths at keep-out zones". The tool then lifts over each zone and comes back down past it, as if the zone were cut out of whatever is under it.

    To change a zone instead: Toolpaths ▸ Keep-Out Zones… for the job's, Machine Configuration for the machine's.

# Pocket's clearing bits.
clearing-suggest = Suggest clearing bits
    .tooltip = Try your own bigger end mills, one or two at a time, and pick the quickest way to finish this pocket (bits in the tool changer first; Options sets how long a bit change takes)
clearing-add-smaller = Add a smaller clearing bit…
    .tooltip = Another bit, between the ones above and the finishing bit, for corners too tight for them
clearing-remove-bit = Remove this bit
# What Suggest found: $finishing is the finishing bit's name, $bits the clearing bits' names
# (joined by commas), $minutes and $alone whole minutes.
clearing-suggest-alone = Suggest: { $finishing } alone is quickest here, about { $minutes } min; no bigger bit of yours saves time
clearing-suggest-plan = Suggest: { $bits } then { $finishing }, about { $minutes } min against { $alone } min with { $finishing } alone
# Suggest could not work it out; $error says why.
clearing-suggest-failed = Suggest: { $error }

# Texture Toolpath's Load… and Save…: $path is the file, $error what went wrong.
texture-cannot-write = cannot write { $path }: { $error }
texture-cannot-read = cannot read { $path }: { $error }
texture-settings-unreadable = the form's settings do not read: { $error }

# Rest Machining: cutting only what earlier bits left.
rest-title = Rest Machining
    .tooltip = Cut only what the bits that ran before this one could not reach
rest-off = Off: add the bigger bits that cut before this one to cut only what they left
rest-minimum-detail = Minimum detail
    .tooltip = Leave alone unmachined areas narrower than this
rest-overlap = Overlap
    .tooltip = Grow each unmachined area by this

# A flat toolpath on a rotary job: wrapped round the part, or cut flat with A locked.
locked-face = Flat on a locked face
    .tooltip = A turns to one angle and stays there, and this toolpath is cut flat on that face, its depth measured down from the face. Off, it is wrapped round the part
locked-face-own-angle = Set the angle myself
    .tooltip = Off, A turns to where the cut is drawn round the part: the nearest flat face of a square or a board
locked-face-angle = Angle

# A toolpath's Vector Selector: which vectors it takes each time it is calculated.
selector-associate = Associate a Vector Selector with this toolpath
    .tooltip = Take the vectors that pass it each time the toolpath is calculated
selector-open-vectors = Open vectors
selector-closed-vectors = Closed vectors
selector-all-closed = All closed vectors
selector-only-circles = Only circles
    .tooltip = For drilling: only the closed vectors that are circles
selector-all-circles = All circles
selector-circles-of-diameter = Circles of this diameter
selector-diameter = Diameter
selector-tolerance = Tolerance
    .tooltip = How far a circle's diameter may be from it and still pass
selector-circles-of-bit = Circles the bit's size
    .tooltip = Holes this toolpath's bit fits: circles within the tolerance of its diameter. Picking another bit picks the circles of its size
# $size is the bit's diameter with its unit, such as 6 mm.
selector-bit-size = { $size }, follows the bit
selector-no-bit = pick a bit first
# How many vectors pass the selector now; $open and $closed split $count.
selector-count = { $count ->
        [one] 1 vector matches now
       *[other] { $count } vectors match now
    }
selector-count-split = ({ $open } open, { $closed } closed)
selector-none = No vectors match: this toolpath would cut nothing. Turn some filters off, or loosen them
selector-by-z = Only vectors at a Z
    .tooltip = Pick only vectors whose Z (the height a drawing file gave them; none counts as 0) is from one height to the other, both included. A vector must pass this and every filter above
selector-z-from = Z from
selector-z-to = to
selector-depth-from-z = Cut depth from the vectors' Z
    .tooltip = Cut as deep as the Z the drawing file gave these vectors (a DXF's heights), the one furthest from 0, with the offset added. The Cut Depth above follows it, and changes when the vectors do
selector-z-offset = Offset
    .tooltip = Added to the depth the vectors' Z give: more to cut deeper, less (below 0) to leave some
# $depth is how deep it cuts; $z is the vectors' Z, one length or a range from selector-z-range.
selector-depth-gives = Cuts { $depth } deep (the vectors' Z: { $z })
selector-z-range = { $low } to { $high }
selector-no-z = None of these vectors has a Z, so the Cut Depth typed stands. Only vectors imported from a DXF with heights have one
selector-select = Select them
    .tooltip = Select the vectors that match in the drawing, to see which they are

# Toolpaths ▸ Toolpath Summary.
summary-total = Total machining time: { $time }
    .tooltip = Every move: cutting, rapids, getting to each toolpath, bit changes and the trip back home
summary-write-notes = Click to write its notes
summary-each-time = Each time counts every move at the bits' feed rates and the machine's speeds, getting to it from the toolpath before and its bit change included
summary-acceleration = Machine acceleration
summary-notes-for = Notes for { $toolpath }
summary-save-notes = Save Notes
    .tooltip = Keep these notes with the toolpath
# src/app/bit_limits.rs
bit-stepover = Stepover
    .tooltip = How far the bit steps sideways between passes, as a share of its width. It starts at the bit's stepover in the Bit Library, the most this bit can take; lower it here for a gentler cut or a finer finish
bit-stepover-clearing = Clearing Stepover
    .tooltip = How far the bit steps sideways while it clears the bulk of the wood, as a share of its width. It starts at the bit's Clearing Stepover in the Bit Library, the most it can take; lower it here for a gentler cut
bit-stepover-finishing = Finishing Stepover
    .tooltip = How far the bit steps sideways on the passes that leave the surface you see, as a share of its width. It starts at the bit's Finishing Stepover in the Bit Library, the most it can take; lower it here for finer ridges
# $most is a number of percent; $distance is what it is on this bit, such as 1.27 mm.
bit-stepover-most = up to { $most } % ({ $distance }) for this bit
# What the stepover typed is on this bit, such as 1.27 mm.
bit-stepover-distance = = { $distance }

## Choosing the shape a tool works against (its boundary, line or rails)
form-choose-reference = Choose
form-choose-reference-hover = Click a shape in the 2D view to be the one this tool works against, in magenta. It is added to the selection if it isn't in it; the one it replaces is worked on like the rest.
form-reference-picked-last = Works against: the magenta shape (picked last)
form-reference-picked-first = Works against: the magenta shapes (picked first)
form-reference-chosen = Works against: the magenta shape you chose
form-reference-choosing = Click the shape to work against…
