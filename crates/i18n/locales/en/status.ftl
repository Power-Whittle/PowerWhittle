# The status line along the window's foot: what the app says it did, or why it did not.
# A value put in ({ $tool }, { $path }, { $error }) is filled in by PowerWhittle: keep it as it is.

## Undo, the preview, gadgets and imports
# $problems: what went wrong with each, separated by semicolons.
status-gadgets-not-loaded = Some gadgets could not be loaded: { $problems }
# $problems: each module that could not be used and why, joined by "; ".
status-modules-not-loaded = Some modules could not be used: { $problems }
# $toolpath: its name; $zones: the zones' names joined by "and"; $setting: where clipping is turned on.
status-cuts-into-keep-out = { $toolpath } cuts into keep-out zone { $zones } and will not be saved: move the part or the zone, or turn on clipping ({ $setting })
status-undone = Undone
status-redone = Redone
status-no-machine-yet = No machine yet: add one in Machine ▸ Machine Configuration
status-undid-last-preview = Undid the last preview
status-preview-reset = Preview reset: Undo Last Preview brings it back
# $path: the file it was saved in.
status-saved-brush = Saved sculpting brush { $path }
# $path: the imported file.
status-import-changed = Warning: { $path } has changed since it was imported; imported again as it is now
# $name: the toolpath's name.
status-notes-kept = Notes kept with { $name }

## Work done in the background
# $what: what was being worked out, such as a toolpath's name.
status-not-used-job-changed = { $what } was not used: the job changed while it worked. Try again
# $what: what was being worked out.
status-cancelled-nothing-changed = { $what } canceled: nothing changed
status-already-up-to-date = Already up to date: nothing changed, so nothing was calculated

## Tool forms
# $error: what was wrong.
status-suggest-could-not-read = Suggest could not read the form: { $error }
status-saved-texture = Saved texture { $path }
status-loaded-texture = Loaded texture { $path }
status-depth-estimated = Depth estimated
status-cut-depth-is-thickness = Cut depth set to the material's thickness
# $path: the file written.
status-exported = Exported { $path }

## Drawing
status-shift-click-to-edit = Shift-click a shape this tool drew to edit it
status-drawing-curves = Drawing curves (S swaps)
status-drawing-lines = Drawing straight lines (S swaps)
status-arc-by-centre = Arc by its center: click the center, the start, then where it stops (C swaps)
status-arc-through-points = Arc through three points: click its start, its end, then a point on it (C swaps)
# $typed: what has been typed so far.
status-next-point = Next point: { $typed }
status-type-a-point = Type a length, x,y, or an angle A length L
status-drawing-on-from-end = Drawing on from the end: Space or Esc finishes, Tab closes it

## Tools applied, changed and canceled
# $count: how many were saved.
status-saved-job-sheets = { $count ->
        [one] Saved { $count } job sheet
       *[other] Saved { $count } job sheets
    }
# $tool: the tool that drew it.
status-editing-the-shape = Editing the shape in { $tool }: change the form to change it
# After a tool's name and "applied" (status-applied). $level: the level's name.
status-placed-on-level = : new component on level { $level }
status-placed-on-hidden-level = : new component on level { $level } (hidden: show the level to see it)
# $tool: the tool. $placed: where what it made went (status-placed-on-level), or nothing.
status-applied = { $tool } applied{ $placed }
# $turns: a number with two decimals.
status-strand-revolutions = Each strand makes { $turns } revolutions
# $tool: the tool whose settings changed.
status-changed = { $tool } changed
# $warnings: each warning, separated by semicolons.
status-warning = Warning: { $warnings }
status-model-imported = Model imported
# $tool: the tool whose form was canceled.
status-cancelled = { $tool } canceled

## Saving and sending toolpaths
status-nothing-saved-job-changed = Nothing saved: the job changed while saving. Save again, so the checks before cutting look at it as it is now
status-toolpaths-not-sent = Toolpaths not sent
status-toolpaths-not-saved = Toolpaths not saved
status-previewing-one = Previewing { $name }
status-previewing-many = Previewing { $count } toolpaths
status-previewed-one = Previewed { $name }
status-previewed-many = Previewed { $count } toolpaths

## Selecting and snapping
# $kind: what it snapped to, such as midpoint.
status-snap-picked = Snap picked: this point is kept on the { $kind }. Press Delete to let it go.
# $kind: the constraint, such as horizontal.
status-rule-picked = { $kind } picked: kept until you free it. Press Delete to free it.
status-rule-freed = Freed the { $kind } constraint: those shapes move freely again

## Constraints that clash: first come, first stay
# $kind: the one not added. $with: the one already there, such as end or horizontal.
clash-already = Not kept as { $kind }: it is already kept that way ({ $with })
clash-direction = Not kept as { $kind }: that line's direction is already set by { $with }
clash-length = Not kept as { $kind }: that line's length is already set by { $with }
clash-radius = Not kept as { $kind }: that circle's size is already set by { $with }
clash-held = Not kept as { $kind }: that point is already held by { $with }. Free that first to change it
clash-moves = Not kept as { $kind }: { $with } already holds that shape another way, so the two would fight
clash-unsuited = Not kept as { $kind }: Horizontal, Vertical and Parallel need straight lines, Concentric needs circles or arcs, and Equal needs two lines or two circles
# $kind: a constraint that is kept but can't be met just now.
constraint-held-not-met = The { $kind } constraint can't be met just now; it is kept, and holds again once it can
status-choose-reference = Click the shape the tool should work against (the magenta one). Esc stops choosing.
# $number: how many it has chosen so far.
status-reference-chosen = Chosen: shape { $number }, shown in magenta. The rest of the selection is worked on.
status-stepped-out-to-group = Stepped out to the group around it
status-stepped-out-of-group = Stepped out of the group: a click picks whole groups again

## Gadgets
# $file: the gadget's file. $error: what was wrong.
status-gadget-not-used = { $file } could not be used: { $error }
status-no-gadgets-folder = PowerWhittle has no settings folder on this computer to keep gadgets in
status-could-not-open-gadgets-folder = Could not open the My Gadgets folder, { $path } ({ $error })

## Jobs and files
# $material: the material's size and kind.
status-new-job = New job: { $material }
status-saved-template = Saved template { $path }
status-not-made-yet = { $tool }: not implemented yet
# $file: the file to import.
status-set-up-then-import = Set up the material, then OK makes the job and imports { $file } into it
# $path: the folder recovery copies go in.
status-no-recovery-copies = Warning: unsaved work cannot be copied for recovery, because { $path } cannot be written. Save often
status-recovery-copy-not-kept = could not keep the recovery copy: { $error }
status-new-jobs-start-so = New jobs will start with these settings
status-new-job-created = New job created
# A system message box asking before a save replaces a file. $name: the file's name.
status-file-already-exists = { $name } already exists. Replace it?

## Keys
status-end-let-go = End let go
status-preview-stopped = Preview stopped: what it had cut is kept
# $tool: the tool whose form is open again.
status-back-to = Back to { $tool }, as you left it
status-could-not-print = could not print: { $error }
status-could-not-open-folder = could not open the folder: { $error }
status-recovered-save = Recovered unsaved work from the last run: save it (File ▸ Save) or close it
status-recovered-save-as = Recovered unsaved work from the last run: save it (File ▸ Save As) or close it

## First-time setup
# $machine: the machine's name and a comma, or nothing. $size: new jobs' material size.
status-set-up-blank = Set up: { $machine }new jobs { $size }. Draw on the sheet, or Try a sample project. Change these any time in Machine ▸ Machine Configuration and Edit ▸ Options ▸ Job Defaults.
status-set-up-start = Set up: { $machine }new jobs { $size }. Press Create a new file to start, or Try a sample project. Change these any time in Machine ▸ Machine Configuration and Job Setup.
status-setup-skipped = Setup skipped. Help ▸ Run First-Time Setup Again asks the questions again.

## Options
status-title-bar-next-start = The title bar changes next time PowerWhittle starts.

## The 3D view's handles
status-let-go-off-material = Let go off the material: nothing was changed
status-pointer-off-material = The pointer is off the material: bring it back, or let go to cancel
status-cancelled-nothing-done = Canceled: nothing was changed
status-removed-piece-cut-free = Removed the piece cut free, in the preview only: Preview All again brings it back
status-tip-remove-cut-free = Tip: double-click a piece that is cut free (a part, or the waste round it) in the 3D view to take it away; tabs snap

## The Library
status-could-not-show = Couldn't show { $path }: { $error }
status-file-gone = Couldn't add { $path }: the file isn't there any more.

## The preview
status-preview-closed-job-changed = The job changed, so the preview's controls closed: preview again to play it
status-preview-new-material = Job Setup changed the material, so the preview starts again on the new block

## The 3D view
# $number: the button's number.
status-spacemouse-button-unused = SpaceMouse button { $number } does nothing in PowerWhittle yet

## The sample project
status-sample-opened = Sample sign opened with its toolpaths made. Press Preview All Toolpaths on the Toolpaths page to watch it cut
status-sample-toolpaths-not-made = The sample's toolpaths could not be made: { $error }

## Saving toolpaths
status-still-checking = Still checking the toolpaths before cutting: save again once the checks finish
status-checked-after-work = The toolpaths are checked before cutting once the work running now is done: save again then
status-checks-cancelled = The checks before cutting were canceled: press Check Again, then save

## The Bit Library and the Materials Library
# $error: why the library could not be read.
status-materials-not-saved = { $error }; material changes will not be saved
status-tools-not-saved = { $error }; bit changes will not be saved
# $first: the first bit joined. $more: how many more.
status-bits-joined = Bits listed once per material are now one bit each. { $first }{ $more ->
        [0] {""}
        [one] {" "}(and 1 more; see the log)
       *[other] {" "}(and { $more } more; see the log)
    }
# $library: the library's name (Bit library, Materials Library). $path: its file.
status-library-not-saved = { $library } not saved: { $path } could not be read when PowerWhittle started, so it is not written over. Fix or rename that file, then restart PowerWhittle; your changes are kept only until it closes
# $machine: the machine whose tool changer the Bit Library loaded.
status-bit-library-saved-loaded = Bit library saved; { $machine } loaded
# $count: how many bits. $file: the file's name.
status-exported-bits = { $count ->
        [one] Exported { $count } bit to { $file }
       *[other] Exported { $count } bits to { $file }
    }
status-imported-bits = { $count ->
        [one] Imported { $count } bit from { $file }
       *[other] Imported { $count } bits from { $file }
    }
# $done: what was done (status-imported-bits).
status-ok-keeps-them = { $done }; OK keeps them
# $done: what was done. $note: what else happened, as the Bit Library said it.
status-done-and-note = { $done }; { $note }

## Machines and posts
# $error: why the file could not be read. $path: where a copy of it is kept.
status-machines-not-read-copied = Your machines could not be read ({ $error }); a copy is kept as { $path }. Machine changes will not be saved until it is fixed or moved away and PowerWhittle is restarted
status-machines-not-read = Your machines could not be read ({ $error }); it is left as it is. Machine changes will not be saved until it is fixed or moved away and PowerWhittle is restarted
# $done: what was changed, such as "Machines saved".
status-machines-not-saved = { $done }, but not saved: the machines file could not be read when PowerWhittle started, so it is not saved over
status-apply-or-ok-keeps = { $done }; Apply or OK keeps them
# $done: what was changed, said as if it were applied.
status-once-machine-configuration-applied = { $done } once Machine Configuration is applied
# $added: how many machines were added. $here: how many were here already by name.
status-installed-machines = { $added ->
        [one] Installed { $added } machine
       *[other] Installed { $added } machines
    }{ $here ->
        [0] {""}
       *[other] , { $here } already here
    }
# $post: the post-processor's name. $machine: the machine's name.
status-post-installed = Installed { $post }
status-post-installed-for = Installed { $post }; { $machine } saves toolpaths through it
status-post-installed-as-copy = Installed as { $post }: a post with its name was already listed, so this one is kept beside it. Pick it in Machine Configuration to use it
status-saves-through = { $machine } now saves through { $post }
# Picking a post that suits other jobs than this one. $axis: the axis it wraps onto A, or
# none for a post for flat jobs. $wraps: yes when this job wraps round, else no. $used: the
# post this job saves through instead.
status-saves-other-jobs-through = { $machine } now saves { $axis ->
        [none] flat jobs
       *[other] rotary jobs wrapping { $axis } onto A
    } through { $post }; { $wraps ->
        [yes] this job wraps round
       *[no] this job is flat
    }, so it saves through { $used }
status-saves-other-jobs-none-suits = { $machine } now saves { $axis ->
        [none] flat jobs
       *[other] rotary jobs wrapping { $axis } onto A
    } through { $post }; { $wraps ->
        [yes] this job wraps round
       *[no] this job is flat
    }, and none of its posts suits it: add one in Machine Configuration

## Importing
status-import-cancelled = Import canceled
status-open-a-job-to-import = Open or make a job to import { $file } into

## After a crash
status-closed-with-error = PowerWhittle closed with an error last time. To send crash reports, change Edit ▸ Options ▸ Bug Reports.
# $path: where its crash log is kept.
status-closed-with-error-log = PowerWhittle closed with an error last time. Its crash log is kept in { $path }. To send crash reports, change Edit ▸ Options ▸ Bug Reports.
status-select-to-zoom = select something to zoom to

## The Web API
status-new-web-api-token = Made a new Web API token: scripts need the new one from now on
status-copied = Copied

## Tracing, tabs, joining ends and measuring
status-tracing-whole-picture = Tracing the whole picture
status-no-colours-traced = No colors traced: click one on the picture, or tick it in the trace window
# $colours: the colors, separated by commas.
status-colours-to-trace = Colors to trace: { $colours }
status-drop-tab-on-vector = drop a tab on a selected vector to move it there
status-tab-moved = Tab moved
status-tab-removed = Tab removed
status-tab-added = Tab added
status-click-to-add-tab = click on a selected vector to add a tab, or on a tab to remove it
status-no-open-end = No open end there: click one of the circles at the ends of open vectors
status-end-picked = End picked: now click the end to join it to
status-click-to-measure = click a vector, or drag between two points

## Drawing tools with no step of their own
# $about: what the tool does (its tooltip).
status-drag-in-the-view = { $about }: drag in the view
status-rule-added = { $kind } added: kept until you free it. To free it, click its mark and press Delete
rules-select-line = Select one straight line first. On a shape with several sides, right-click the side you mean
rules-select-two-lines = Select two straight lines first
rules-select-two-alike = Select two straight lines, or two circles or arcs, first
rules-select-two-round = Select two circles or arcs first
rules-select-one = Select one shape first, or one node in Node Edit
rules-select-two = Select two shapes first
rules-about = { $kind }: { $means }. Kept until you free it.{ $still }
rules-about-still = { " " }The magenta shape stays still and the other one moves.
rules-choose-hover = Click the shape that should stay still. Otherwise the shape you picked last stays still.
status-choose-rule-reference = Click the shape that should stay still (it turns magenta). Esc stops choosing.
# Set Size stretched text more one way than the other (or sized only some of its letters), so
# it can no longer be edited as text. $count: how many blocks of text.
set-size-text-to-curves = { $count ->
    [one] The text was stretched more one way than the other, or only some of its letters were sized, so it is curves now: Edit Text can only make letters sized evenly. To keep it editable, undo, select the whole text and size it with Link XY ticked.
   *[other] { $count } blocks of text were stretched more one way than the other, or only some of their letters were sized, so they are curves now: Edit Text can only make letters sized evenly. To keep them editable, undo, select the whole texts and size them with Link XY ticked.
}
