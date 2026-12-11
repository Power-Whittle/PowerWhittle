# src/app/check_list.rs
check-list-checking-the-toolpaths-a-big = Checking the toolpaths: a big 3D toolpath takes a little while
check-list-checks-before-cutting = Checks before cutting
check-list-tick-to-say-you-have = Tick to say you have read this and it is what you want
check-list-tick-to-save-with-error = Tick to say you have read this: the toolpaths can then be saved with it, and Save Anyway asks once more
check-list-not-checked = not checked: { $why }

# The line over the finished checks; the parts are joined with " · ".
check-list-count-passed = ✔ { $count } passed
check-list-count-to-read = ⚠ { $count } to read
check-list-count-damage = ⛔ { $count } could damage the machine
check-list-count-must-fix = ✖ { $count } must fix
check-list-count-not-checked = { $count } not checked
check-list-what-each-check-looks-for = What each check looks for, and how to fix what it finds
check-list-read-each-and-tick = Read each ⚠ and tick it to say you have: Save Toolpaths and Send to Machine wait until every one is ticked
check-list-tick-all = Tick all ⚠
check-list-tick-all-hint = Tick every ⚠ as read at once. Red ✖ items are still ticked one at a time
check-list-untick-all = Untick all
check-list-untick-all-hint = Take the tick off every ⚠, to read them again
check-list-warnings-do-not-wait = Save Toolpaths and Send to Machine do not wait for the ⚠ ticks (Options ▸ Toolpaths): read each before you cut
check-list-refused = ⛔ Not saved or sent while this could damage the machine: put it right, or switch its check off in Machine Configuration's Protect the Machine
check-list-switch-off-to-save = No tick: this could damage the machine. Put it right, or switch the check off in Machine Configuration's Protect the Machine
# A check's problem that could damage the machine: never saved while so.
check-list-damage-message = Could damage the machine: { $message }
# A check's problem that has to be fixed before cutting.
check-list-must-fix-message = Must fix: { $message }

# src/app/go_to.rs: the buttons under what a check found, and what pointing at each says.
check-list-recalculate = Recalculate
check-list-recalculate-hint = Make this toolpath again from the design as it is now, with the same settings. The checks then run again
check-list-go-to-toolpath = Go to toolpath
check-list-go-to-zone = Go to keep-out zone
check-list-go-to-material-size = Go to Job Setup: material size
check-list-go-to-clearance = Go to Job Setup: clearance
check-list-go-to-cylinder = Go to Job Setup: cylinder
check-list-go-to-material-setup = Go to Material Setup
check-list-go-to-machine = Go to Machine Configuration
check-list-go-to-tool-changer = Go to Tool Changer
check-list-go-to-bit-library = Go to Bit Library
check-list-go-to-setting-hint = Open the setting to look at, with a ring round it. Nothing is changed until you change it
check-list-go-to-form-hint = Open this toolpath's settings. Nothing is changed until you change it
check-list-go-to-zone-hint = Show the toolpath and light up the keep-out zone it cuts into. Then move the part or the zone, and recalculate
check-list-go-to-window-hint = Open the window where this is set. Nothing is changed until you change it
# The button that fills in the number known to put a problem right: "Use 4000 mm/min".
check-list-use = Use { $value }
check-list-use-hint = Open this toolpath's settings with this number filled in. Only this toolpath changes, not the bit in your Bit Library, and nothing is cut differently until you press Calculate

# src/app/use_instead.rs: the status bar once Use has filled a number in.
check-list-used-feed = Feed rate set to { $value }, for this toolpath only. Press Calculate to make it
check-list-used-plunge = Plunge rate set to { $value }, for this toolpath only. Press Calculate to make it
check-list-used-spindle = Spindle speed set to { $value } and feed rate to { $feed }, for this toolpath only. Press Calculate to make it
check-list-used-depth = Cut depth set to { $value }, the bottom of the material. Press Calculate to make it
