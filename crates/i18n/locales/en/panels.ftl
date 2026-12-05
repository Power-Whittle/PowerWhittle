# src/app/panels.rs
panels-add-new-sheet = Add New Sheet…
panels-appearance = Appearance
panels-auto-rotate = Auto-rotate
panels-check-again = Check Again
panels-checking-the-toolpaths-a-big = Checking the toolpaths: a big 3D toolpath takes a little while
panels-close = Close
# The round buttons under a component picked in the 3D view, in Transform mode.
panels-handle-total-height = Total height: drag up or down
panels-handle-shape-height = Shape height: drag up or down
panels-handle-base-height = Base height: drag up or down
panels-handle-settings = Combine mode, fade, tilt and appearance
panels-color = Color…
panels-combine-with-other-components = Combine with other components…
panels-cut-craft-s-version-help = PowerWhittle's version (Help ▸ About). Right-click to check for updates
panels-drop-here-to-cut-it = Drop here to cut it last, in no group
panels-fade = Fade
# Setting a fade's or tilt's direction in the 3D view: two clicks on the model.
panels-fade-click-first = Click the point that keeps its height
panels-fade-click-second = Click the point the component fades down toward
panels-faster = Faster
panels-fit = Fit
panels-hide-these-controls-the-preview = Hide these controls: the preview stays as it is
panels-how-quickly-the-job-turns = How quickly the job turns, degrees a second
panels-leave-out-the-layers-with = Leave out the layers with nothing on the active sheet
panels-make-a-toolpath-or-tick = Make a toolpath (or tick one in the list) to check it here
panels-more-previews = More Previews
panels-more-detail = More detail
panels-more = More…
panels-no-components-yet = No components yet
panels-no-toolpaths-yet-each-one = No toolpaths yet: each one you make is listed here
panels-out-of-date = Out of date
panels-perspective = Perspective
panels-preview-watch-it-cut = Preview: watch it cut
panels-run-the-checks-before-cutting = Run the checks before cutting on these toolpaths again
panels-run-to-retract = Run to Retract
panels-save-the-file-your-machine = Save: the file your machine runs
panels-set = Set
panels-sheets-list = Sheets List
panels-show-all-tools = Show All Tools
panels-show-only-layers-used-on = Show only layers used on this sheet
panels-show-or-hide-the-vectors = Show or hide the vectors drawn over the model (View ▸ Draw Vectors in 3D View)
panels-show-or-hide-this-toolpath = Show or hide this toolpath; Undo takes it back in one step
panels-single-step = Single Step
panels-stop-the-preview-here-keeping = Stop the preview here, keeping what is cut so far (Esc)
panels-stop = Stop
panels-the-checks-were-cancelled-so = The checks were cancelled, so nothing has been checked yet
panels-the-checks-wait-for-the-work-running = The checks start once the work running now is done
panels-tilt = Tilt
panels-tilt-click-first = Click the point that does not move
panels-tilt-click-second = Click the point tilted up
panels-toolpath-list = Toolpath List
panels-vectors = Vectors
panels-by-rule = by rule
panels-every-toolpath-matches-what-it = ✔ Every toolpath matches what it was made from

# The buttons under the Toolpath List.
toolpaths-move-up = Move Up
    .tooltip = Cut the picked toolpath, or the picked group with everything inside it, sooner
toolpaths-move-down = Move Down
    .tooltip = Cut the picked toolpath, or the picked group with everything inside it, later
toolpaths-delete = Delete
    .tooltip = Delete Toolpath: take the picked toolpath out of the job. Del does the same just after you click it in the list
toolpaths-group = Group
    .tooltip = Put the picked toolpaths (Ctrl-click to pick several) in a new group, which cuts them one after another and moves them together. Picked inside a group, the new group goes inside that one; a picked group goes inside a new group
toolpaths-ungroup = Ungroup
    .tooltip = Take the picked toolpaths out of their group, or take the picked group apart, keeping its toolpaths. Either moves up one level, into the group around it if there is one
toolpaths-new-group = New Group
    .tooltip = Create Empty Group (inside the picked group, if one is picked): toolpaths made while it is picked join it; drag toolpaths or groups onto its name to put them in it
panels-move-up = Move Up
panels-move-down = Move Down
panels-a-toolpath-group-its-toolpaths = A toolpath group: everything inside it cuts one after another, and moves with it. Toolpaths made while it is picked join it, and so do toolpaths and groups dragged onto its name
panels-check-the-toolpaths-and-write = Check the toolpaths and write the G-code file your machine runs, using its post processor
panels-give-the-machine-a-folder = Give the machine a folder or web address to send to in Machine Configuration first
panels-how-finely-the-3d-view = How finely the 3D view draws the model, and how many pictures a second it draws while it moves (Options ▸ Performance)
panels-turn-the-job-round-and = Turn the job round and round to see it from every side. Drag in the view, or click here again, to stop
panels-1-plays-at-the-machine = ×1 plays at the machine's own speed, as the Toolpath Summary times it: feeds, rapids, speeding up, slowing down and corners. ×10 plays ten times faster
# The Components list's heading: the active sheet's name.
panels-components-of-sheet = Components ({ $sheet })
# The status bar's units button. $other is the units it switches to.
panels-switch-to-inches = Switch to inches (Edit ▸ Units)
panels-switch-to-millimetres = Switch to millimetres (Edit ▸ Units)
panels-current-tool = Tool: { $tool }
# The status bar while the ADV-Lib and Tag add-on looks at the Library's pictures.
panels-tagging-pictures = Tagging pictures: { $done } of { $all }
panels-tagging-pictures-help = The ADV-Lib and Tag add-on is looking at your Library's pictures and suggesting tags, in the background. It carries on while you work, with the Library open or not, and each picture is looked at only once.
# A layer in the Layers list: how many vectors are on it.
panels-layer-vectors = { $count ->
    [one] { $count } vector
   *[other] { $count } vectors
}
# crates/core/src/document.rs: the selection count in the status bar and on toolpath forms.
panels-vectors-selected-closed = { $count ->
    [one] { $count } vector selected: closed
   *[other] { $count } vectors selected: all closed
}
panels-vectors-selected-open = { $count ->
    [one] { $count } vector selected: open
   *[other] { $count } vectors selected: all open
}
# Some closed and some open: $count is $closed and $open together.
panels-vectors-selected-mixed = { $count ->
    [one] { $count } vector selected: { $closed } closed, { $open } open
   *[other] { $count } vectors selected: { $closed } closed, { $open } open
}
# $tool: the toolpath's name, as Pocket.
panels-open-vectors-left-out = { $count ->
    [one] { $count } open vector will be left out: { $tool } only cuts closed shapes, and it is not closed
   *[other] { $count } open vectors will be left out: { $tool } only cuts closed shapes, and they are not closed
}
# A toolpath in the list, out of date. $tool is its bit's name.
panels-toolpath-out-of-date = { $tool }
    Out of date: what it was made from has changed since. Recalculate it.
panels-shank-guessed = ⚠ { $name } has no shank diameter set, so its shank is drawn from a guess: set it in the Bit Library
panels-drag-to-change-the-cut-order = Drag to change the cut order: the blue line shows where it lands. Drop on a group's name to put it in that group
panels-open-or-close-this-group = Open or close this group: closed, only its name shows
panels-show-or-hide-this-group = Show or hide every toolpath in this group, its groups' too; Undo takes it back in one step
panels-group-count = { $count ->
    [one] 1 toolpath
   *[other] { $count } toolpaths
}
# The status bar while a calculation runs: how briskly it is going, and why. $cores of $all
# cores may be used, $share percent of them.
panels-pace-crawl = Crawl
    .tooltip = Limiting performance: other programs are using most of the processor, so this calculation is going slowly. Click to change how much of the computer PowerWhittle may use
panels-pace-walk = Walk
    .tooltip = Sharing the processor with other programs, up to { $cores } of { $all } cores. Click to change how much of the computer PowerWhittle may use
panels-pace-run = Run
    .tooltip = Calculating on up to { $cores } of { $all } cores ({ $share }%), giving way to your other programs. Click to change how much of the computer PowerWhittle may use
panels-pace-sprint = Sprint
    .tooltip = No limit: calculating on all { $all } cores at full speed, so other programs may stutter meanwhile. Click to set a limit
panels-toolpaths-changed = ⚠ { $count ->
    [one] { $count } toolpath changed since it was made: recalculate before cutting
   *[other] { $count } toolpaths changed since they were made: recalculate before cutting
}
preview-coarse = ⚠ Coarse preview: { $spacing } apart
preview-coarse-big-area = The toolpaths cover a big area, so the preview is drawn about { $spacing } apart to stay quick. Slide toward More detail for finer, if this computer can take it
preview-coarse-card = This computer's graphics card takes no more points, so the preview is drawn about { $spacing } apart. The toolpaths and their G-code are not affected
# A toolpath preview's sliders and the line under them.
panels-progress = Progress
    .tooltip = Where the bit is in this preview: drag to move it on or back
panels-close-up = Close up
    .tooltip = The 2 minutes of machine time either side of the bit: drag to go back and forth over one spot
panels-note-cutting-up-to = Cutting up to { $goal }%: { $done }% so far. Stop (Esc) stops it here
panels-note-time-left = Machine time left: about { $left }. Speed it up, drag Progress on, or Stop (Esc) to keep what is cut
panels-note-time-left-watch = Machine time left: about { $left }, { $watch } at ×{ $speed }. Speed it up, drag Progress on, or Stop (Esc) to keep what is cut
panels-note-played-through = Played through. Drag Progress to look back over it; Run plays it again
panels-note-played-through-close-up = Played through. Drag Progress or Close up to look back over it; Run plays it again
panels-note-stopped = Stopped at { $done }%. Drag Progress to look again; Run goes on
panels-note-stopped-close-up = Stopped at { $done }%. Drag Progress or Close up to look again; Run goes on
panels-note-paused = Paused. Run goes on; Stop (Esc) keeps what is cut
# Where the bit is among all the job's toolpaths, under a preview's controls.
panels-in-job = Toolpath { $number } of { $count } in the job, { $percent }% through the whole job
