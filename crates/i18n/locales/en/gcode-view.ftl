# src/app/gcode_view.rs
gcode-view-check-before-cutting = Check before cutting
gcode-view-checks-cancelled = The checks before cutting were cancelled: press Refresh to run them again.
gcode-view-checks-found = What the checks before cutting found. It is your call what to change: viewing saves nothing.
gcode-view-checks-passed = ✔ The checks before cutting found nothing to put right.
gcode-view-checks-running = Checking the toolpaths before cutting…
gcode-view-check-the-toolpaths-and-save = Check the toolpaths and save the files for the machine
gcode-view-copy-all = Copy All
gcode-view-error = ✖ Must fix: { $message }
gcode-view-damage = ⛔ Could damage the machine: { $message }
gcode-view-refused-copy = Not copied: the checks found something that could damage the machine. Put it right, or switch its check off in Machine Configuration's Protect the Machine
gcode-view-copy-this-file-s-g = Copy this file's G-code, to paste somewhere else
gcode-view-don-t-save = Don't Save
gcode-view-don-t-send = Don't Send
gcode-view-file = File:
gcode-view-go-ahead-with-errors = Save past the errors: you have read each one and take responsibility for the cut. The files say so at the top.
gcode-view-go-back = Go Back
gcode-view-go-ahead-you-have-read = Go ahead: you have read these and they are what you want
gcode-view-make-the-g-code-again = Make the G-code again from the toolpaths as they are now
gcode-view-post-processor = Post-processor:
gcode-view-refresh = Refresh
gcode-view-save-anyway = Save Anyway
gcode-view-save-toolpaths = Save Toolpaths…
gcode-view-save-nothing-to-put-the = Save nothing, to put the toolpaths right first
gcode-view-save-with-these-errors = Save the toolpaths with these errors? Tick each one to say you have read it.
gcode-view-save-the-toolpaths-anyway = Save the toolpaths anyway?
gcode-view-saving-makes-these-files-run = Saving makes these files, run in this order: pick one to read
gcode-view-send-anyway = Send Anyway
gcode-view-tick-each-error = Tick each error to say you have read it. Saving asks again next time.
gcode-view-there-is-nothing-to-cut = There is nothing to cut in the toolpaths shown.
gcode-view-will-not-run = The job as it stands will not run on the machine. Go Back to put it right, or tick each error to save it anyway.
gcode-view-warning = ⚠ { $message }
gcode-view-what-saving-would-write-through = What saving would write, through the machine's post-processor. Nothing is saved.
# $time is when the G-code was made, as 21:04:09.
gcode-view-lines-made-at = { $count ->
    [one] { $count } line, made at { $time }
   *[other] { $count } lines, made at { $time }
}
# src/app/output.rs, src/app/toolpath_output.rs: what saving says
gcode-view-saved-one = Saved toolpaths to { $path }
gcode-view-saved-many = { $count ->
    [one] Saved { $count } toolpath file beside { $path }
   *[other] Saved { $count } toolpath files beside { $path }
}
# $said is what saving said (gcode-view-saved-one or gcode-view-saved-many).
gcode-view-saved-tiled = { $said }, one for each tile with something to cut: Toolpath Tiling is on (Toolpaths ▸ Toolpath Tiling to turn it off)
# $toolpaths: the names of the toolpaths with no moves, comma-separated; $count: how many.
gcode-view-left-out = { $said }. Left out, as it has no moves to cut: { $toolpaths }
gcode-view-saved-with-job-sheet = { $said }, with the job sheet { $sheet }
# $folder: where an earlier save's files were archived.
gcode-view-earlier-archived = { $said }; the earlier files are in { $folder }
gcode-view-job-sheet-not-saved = Toolpaths saved, but not the job sheet: { $why }
gcode-view-job-sheet-not-written = Toolpaths saved, but not the job sheet: could not write { $path }: { $why }
# $zones: the keep-out zones' names, joined by "and".
gcode-view-would-cut-into = { $toolpath } would cut into { $zones }
# $setting: where clipping at keep-out zones is turned on.
gcode-view-move-or-clip = Move the part or the zone, or let toolpaths be clipped there ({ $setting })
# $refused: "Not made, to keep out of a keep-out zone"; $toolpaths: what each would cut into, joined by "; "; $way: how to put it right.
gcode-view-keep-out-refused = { $refused }: { $toolpaths }. { $way }
