---
reviewed: 2026-12-24
see-also: feeds_and_speeds, preview_detail, rotary_machining_toolpath, rotary_locked_angles_toolpath, rotary_firmware, job_setup
---

# Toolpaths

The Toolpaths page (the **Toolpaths** tab in the Ribbon, down the right in Classic) turns the
selected vectors and the 3D model into toolpaths, lists them, previews them cutting the material and saves them for the machine.
Pick a toolpath's tool to open its form; choose the cutter from the bit library there. Until you
choose one, a new form starts with a common 6 mm two-flute end mill (6 mm shank, 22 mm of
flute), so it can already say how deep the bit reaches; pick your own bit with Select… so
the sizes and speeds are really yours.

## The bit comes first

Every toolpath form opens with its **Bit**: what cuts decides the rest, as its depth per pass
sets how many passes a depth takes and a V-bit's angle sets how deep it carves. Clearing
bits (Pocket, V-Carve) and 3D Finishing's bits come right under it, then the Cutting Depths
and which side to cut. Rest Machining and the vector selector stay under the depths.

A very long bit name, such as a whole catalogue listing brought in with the bit, is cut
short with **…** so the form never gets wider; point at it to read it whole. Rename the bit
in the Bit Library to give it a short name everywhere.

Beside the bit's name is a small drawing of it, to scale: the orange part is what cuts, the
grey part is the shank the collet holds. An end mill shows a flat bottom, a ball nose a round
one, a V-bit its point. Point at the drawing to see it bigger with its flute length and
shank. Dashed lines are sizes the Bit Library has not been given yet; **Edit…** sets them.

The job keeps each toolpath's own copy of its bit, with every size, so it opens and cuts the
same on another computer. When the Bit Library's bit of the same name has another shape
(edited since, or another computer's), the form says how they differ and offers **Use the Bit
Library's**; press Calculate after it. The checks before cutting say so too
([Each toolpath cut with its own bit](help:check_bit_shapes)).

A toolpath's form shows its lengths in the job's units, whatever the bit's own units are.
In an inch job, picking a metric bit (a 6 mm end mill, say) leaves Cut Depth, Allowance
Offset, lead lengths and the rest in inches; only the bit's own sizes show as the Bit
Library keeps them. Change the job's units in [Job Setup](help:job_setup).

Reordering the toolpath list (a drag, Move Up or Down, Group), or undoing or redoing that,
leaves each toolpath what it was: a toolpath open in its form stays the one its Calculate
makes again, notes being written in the Toolpath Summary stay with their toolpath, and
what the preview has cut keeps each toolpath's colour. A change made in the list (a
reorder, group, delete, or a tick showing or hiding a toolpath) while a tool's form is open
beside it is kept when that form is cancelled: Cancel takes back only what the form did.


## The pictures beside the settings

A block of sizes, such as Cutting Depths, has a small drawing at its right. Each size is
marked on it with a letter, and its field has the same letter in front of its name: the **D**
on the drawing is the **D Cut Depth** beside it. The letters are always the size of the
form's text, so they stay easy to read however small the drawing is. On a narrow panel the
drawing sits above the settings instead. For bigger drawings across the form, set
**Options ▸ Appearance ▸ Form pictures** to **Full width** (see
[Changing settings](help:settings)).

A thin line runs between one setting and the next, so a setting's stacked choices (such as
3D Roughing's **Profile**: First, Last, None) read as one. **Options ▸ Appearance ▸ Setting
rows** can shade every other setting instead, do both, or turn the split off.

## The tabs across a toolpath's form

A toolpath's form is split into tabs across its top, the same on every toolpath, so its
settings are a few short pages instead of one long list:

- **Bit & Depth**: the bit, the bigger bits that clear first, how deep it cuts, and which side
  of the line.
- **The toolpath's own tab**, named for it (**Pocket**, **Profile**, **V-Carve**…): how it
  clears, its pattern or its strategy.
- **Where**: what is cut and what is left alone: the Vector Selector, rest machining, a
  boundary, and Project onto 3D Model.
- **Movement**: how the bit gets in and moves: ramps, leads, order, start points, corners
  and tabs.
- **Finishing**: what is left on for a last, cleaner pass.
- **Defaults**: the toolpath's name, its saved settings and its default (see below).

A tab with nothing on it for this toolpath is left out, and a tab that would hold only one
setting is folded into its neighbour, under its own heading, so you never open a tab for one
thing: **Where** goes onto the toolpath's own tab (Drill Bank's Vector Selector is on its
**Drill Bank** tab), **Finishing** onto **Movement**, **Movement** onto the toolpath's own tab,
and an own tab of one setting onto **Bit & Depth**. A **Bit & Depth** holding only the bit goes
onto the toolpath's own tab, with the bit still first. The form opens on its first tab, the one
with the bit.

A **red dot** on a tab means a warning at the foot of the form is about a setting on it, and
the form turns to that tab when the warning comes. A **blue dot** means a setting on it is
changed from what a new form opens with; that setting has a thin blue bar at its left.
**Calculate**, Close and the warnings stay at the foot of every tab.

The small windows a form opens stay one page each, short enough to need no tabs, and open
from the tab they belong to: **Edit Passes…** under the bit on **Bit & Depth**,
**Cutting…** on the toolpath's own tab, **Entry…** and **Edit Tabs…** on **Movement**.

### What the bit can take

The bit's stepover and pass depth in the [Bit Library](help:tool_database) are what the bit can
do; the form says what this toolpath asks of it. On the **Bit & Depth** tab, **Stepover**
starts at the bit's and can be lowered, never raised: it shows "up to 40 % for this bit".
In **Edit Passes…**, no pass can go deeper below the one above it than the bit's pass depth: a
dragged pass stops there, a pass that cannot come out says why when you point at it, and
**Spread Evenly** takes at least as many passes as the bit needs.

### Edit Passes

**Edit Passes…**, under the bit on **Bit & Depth**, shows the cut from the top of the material
down to the cut depth, with a line for each pass and its depth beside it.

1. **Passes** says how many passes there are now. Type a number, or use its arrows, to spread
   that many passes evenly down the cut.
2. **Pass Depth** is how deep each pass goes in this toolpath. Type one, such as 2 mm, and the
   passes go down 2 mm at a time; **Passes** changes to match. It can't be deeper than the
   bit's own pass depth in the Bit Library, and it stays with this toolpath: make the cut
   deeper later and the new passes go on at it. Pick another bit that can't cut that deep in
   one pass and the toolpath goes back to the new bit's own pass depth, and says so.
3. **Click the picture** to add a pass where you click; click a pass to take it away. Drag a
   pass to move it. **Passes** follows every click. Passes placed by hand are often uneven:
   **Pass Depth** then shows the deepest of them, marked "(uneven)", and **Spread Evenly**
   evens them out at the same number of passes.
4. **Last Pass Thickness** leaves a thin last pass, for a clean floor.
5. **From Pass Depth** puts everything back to the bit's own pass depth.

When a Pass Depth doesn't go into the cut a whole number of times, such as 2 mm passes on a
5 mm cut, **Edit ▸ Options ▸ Toolpath Settings ▸ Pass Depth leftover** decides what happens. **Short
last pass** (the usual) cuts exactly 2 mm each time and 1 mm last: 2, 4 and 5 mm. **Even
passes** makes every pass the same and no deeper than you typed: 1.67, 3.33 and 5 mm.

### Saved settings and defaults

On the **Defaults** tab, **Save as…** keeps the form's settings under a name you type, such as
"Deep hardwood". Pick it from the **Saved settings** list on any later job to fill the form
with them again; **Rename…** and **Delete** change the one picked. Each toolpath has its own
list. **Set as Default** makes the form's settings what every new form of this toolpath opens
with. **Reset**, beside it, puts every setting back to PowerWhittle's own, keeping the bit you picked.
Clicking **Close** with the mouse wheel does **Set as Default** and closes the form in one go
(change the click in **Edit ▸ Options ▸ Mouse and Shortcuts ▸ Close and keep these settings**).
A toolpath always shows its saved settings; a drawing tool's are hidden until switched on
(see [Design](help:design)).

Saved settings and defaults stay inside PowerWhittle: nothing is saved to a file you pick.
They are kept with your templates, so **Back Up Settings** keeps them too (see
[Backups](help:backups)). Settings saved to a file with an older version's **Save
Settings…** show in their toolpath's list.

To have the whole form on one page instead, set **Options ▸ Appearance ▸ Tool forms** to
**One page**. To have **Calculate** only on the last tab, with **Next** on the others, set
**Options ▸ Appearance ▸ Calculate button** to **Last tab only** (see
[Changing settings](help:settings)).

## Pressing Calculate again

A toolpath's form stays open after Calculate, so it is easy to press Calculate a second
time without noticing the toolpath is already made. That never makes a second copy:

1. **Nothing changed** (the same settings, the same vectors picked, and the toolpath not
   edited or out of date since): the toolpath is kept as it is, and the form says
   *Already up to date* under its settings. Nothing is added to Undo.
2. **A setting changed** (a deeper cut, another bit, a new name), or the vectors or the
   material changed so the toolpath is marked ⚠ out of date: Calculate works the same
   toolpath out again **in its place**. It keeps its spot in the cut order and its group in
   the list, and one Undo takes the update back.
3. **Other vectors picked**: Calculate makes a new toolpath for them and keeps the first
   one. With nothing picked, it uses the vectors the toolpath was made from.

To add another toolpath with the same settings on purpose (a second pass, say), press
**Calculate as New**, just above Calculate once a toolpath is made. The form then follows the
new one. A toolpath opened with Edit Toolpath (double-click it in the list) works the same
way: Calculate with nothing changed says *Already up to date*. This is about toolpaths in
the job; what happens to G-code files saved before is set when you save them
([Save Toolpaths](help:save_toolpaths)).

![The Profile form after Calculate was pressed again with nothing changed: Already up to date, and Calculate as New above Calculate](pictures/calculate-again.png)

While a preview plays, its controls sit over the 2D and 3D views: Pause or Run, Single
Step, Run to Retract, Stop, the speed, and Progress to drag the bit along everything being
previewed. When the job has more than one toolpath, the line under the controls also says
which toolpath the bit is in and how far through the whole job that is, so previewing one
toolpath still shows where it falls among the rest. A finer Close up slider, for going back
and forth over the 2 minutes either side of the bit, can be switched on under YAGNI features
([Settings](help:settings)). At
Speed ×1 the preview plays as fast as the machine would cut: each move at its bit's feed
or plunge rate, rapids at the Toolpath Summary's rapid rate. A preview starts at ×10, ten
times faster than the machine; the slider goes from ×0.25 to ×1000, and Options sets where
it starts. The line under the controls gives the machine time left, and how long that
takes to watch at the chosen speed. A finishing toolpath with a small bit can take hours,
so speed it up, drag Progress on, or press Stop (or Esc) to keep what is cut so far. Once
stopped or played to the end the controls stay with the 3D view, so you can scrub back over
it, until another preview, Reset Preview, or Close (Undo Last Preview brings back a preview
Reset Preview cleared). Back in the 2D view on its own they step aside, leaving the sheet its
room, and come back with the 3D view. New, Open and Close on the File menu clear the
preview, its controls and Undo Last Preview, so nothing of the old job shows in the next. Any
change to the job (an edit, a recalculation, Undo) stops a playing preview where it is and
closes the controls, as its moves are out of date: preview again to play the new ones. A
change in Job Setup to the material's size, thickness or place clears the preview, so the
3D view shows the new block and the next Preview cuts into that. To take away the waste
and look at the part on its own, see **Taking away the waste** below. A cut
right through the material shows as a gap you can see through, not a floor, whatever the thickness (3/4" or 19 mm). Going back starts from the nearest point saved
while it played, so it is quick once played through. A jump is cut across the
cores [Options ▸ Performance](help:performance) allows, and the 3D view keeps its full detail while the preview plays (it is
redrawn a few times a second; the bit moves smoothly in between). If a bit has no shank
diameter set in the Bit Library, the preview draws a common one (1/4" for a V-bit, up
to 1/2" for others) and says so under the controls. The preview cuts a grid of small
squares, as finely as the [Preview detail](help:preview_detail) slider on the Preview tab
says, and only where the toolpaths cut; a bit narrower than two of them (a 1/64" bit with
the slider toward Faster, say)
still cuts every square its tip passes through, but its thin cuts can look broken or
dotted, so a line under the controls says so for as long as the preview plays (or the
status bar after how many were previewed, with Animate Preview off). The line gives the bit's size and the squares', says the toolpath and its G-code are right, and names the slider setting that draws the bit: slide it there and the preview is worked out again when you let go. The Vectors button above the 3D view
(or View ▸ Draw Vectors in 3D View) shows or hides the vectors over the model, and is
remembered next time. Turn off Animate Preview (the
Toolpaths menu, Toolpath Drawing) to cut the whole preview at once, with a progress window
you can Cancel (or press Esc); the status bar then names the toolpath previewed, or says
how many. Either way, Preview All and Preview Visible start again
from uncut material, so old cuts never stay in the result; previewing one toolpath cuts
into what is already previewed. In a double-sided job the preview turns over with Swap
Sides, and back again with its Undo (and over with Redo); a side not previewed yet comes
up uncut, with the side that was up kept underneath.

### Taking away the waste

Once a preview has cut a piece right free, take the waste away to see the part on its own,
solid from every side. When a preview finishes with a piece cut free, the status bar says so.
This only changes what the preview shows: the design, the toolpaths and the G-code stay as
they are.

1. Preview the toolpaths (Preview All, say) and wait for it to finish.
2. In the 3D view, double-click the waste round a part. It goes, and the part is left.
3. Double-click a part to take the part away instead, to see what is left of the sheet.
4. Changed your mind? Press **Preview All** again: it starts from uncut material, so every
   piece is back. (Previewing one toolpath cuts into what is shown, so it does not.)
   Taking a piece leaves **Undo Last Preview** alone: it still goes back to the preview before.

A part held by [tabs](help:tabs) counts as cut free: the double-click snaps its tabs, as you
would once the job is done. The tabs stay standing on the part as stubs, the way they look
after the real cut, so you can see what needs sanding. Take the part away and its stubs go
with it. To see the part as if already sanded flush, turn off **Edit ▸ Options ▸ Toolpaths
▸ Show tab stubs**: the tabs then go with the waste. A double-click on a tab itself takes
the part it holds.

Where nothing is cut free (uncut material, a pocket, or a part still joined to the sheet by
material its cut never ran over), even after another piece was taken, a double-click selects
a component or fits the view as usual. Only a cut that goes right through somewhere can
leave tabs: material another toolpath left, such as a rebate round the part or a carving,
stays with the piece it is on.

When you save toolpaths, the post processor writes them as G-code for your machine. A post
with arcs (the PowerWhittle GRBL Arcs, Mach3 Arcs and FluidNC ATC Arcs posts) turns runs of
short lines that follow a curve into single G2 (clockwise) and G3 (anticlockwise) arc
moves, so the file is smaller and the machine keeps its speed round curves. Each arc's two
ends are kept the same distance from its centre to well within 0.005 mm, once rounded to
the places the post prints, inch posts included: controllers such as GRBL stop the job
(error 33, invalid arc target) when they are not. Pick a post without arcs (GRBL Straight,
say) only if your controller cannot cut arcs.

Saving again where an earlier save left G-code (the file itself, or the numbered, tile and
side files saved beside it) asks first. Replace deletes all of them, so an old file for a
toolpath you have since removed is not left to run by mistake. Archive moves them into a
dated folder under Archive beside them (a second one saved in the same second gets its own
folder), then adds the new ones. If the new files cannot be saved (no toolpath
shown, say), the earlier ones are put back as they were. Tick Do this every time to
stop being asked; Edit ▸ Options ▸ Confirmation Choices ▸ G-code from an earlier save changes it.
Send to Machine asks the same of an earlier send's files in the project's folder on the
machine (old tile files from another layout too): Replace sends the new files and deletes
the old ones left over; Archive moves them into a dated folder under Archive there first.
A name typed with a dot of its own (sign v1.5) keeps it: the file is sign v1.5.nc.

A drill brought in from a tool library (.vtdb) is kept as a drill: it cuts only straight
down. Its Drill only tick sits beside its Bit Type in the Bit Library, to see or change.
Picked for any toolpath but Drilling, the form says so in red at its foot, and the checks
before saving warn of it too.

A laser is a bit type of its own in the Bit Library (Laser, under Metric Bits ▸
Lasers): its Kerf is the width it burns and its Speed how fast it moves; it has no pass
depth, flutes or spindle. The Laser Cut / Fill and Laser Picture forms start with it and
read it as "Laser, 0.15 mm kerf, 1500 mm/min"; Select… there picks another laser. A router
bit picked on a laser form, or a laser on a router's toolpath, is said in red at the
form's foot. A bit library saved before lasers were a bit type gets the starter laser.

When one file changes tools, the change is the post's own (`M6` with the bit number), and
your sender, controller or tool changer carries it out. The spindle then starts again, and
the first move after the change lifts the new bit straight up to the safe height, and only
then moves across to the next cut, giving both X and Y. You may set Z zero for the new bit
during the change, and the machine may have moved the head to change it, so it never
travels sideways at the height the bit was left at.
If the next toolpath uses the same bit at another spindle speed (another material, say),
the file sets the new speed there, without stopping, so each toolpath cuts at its own rpm.
A bit renamed in the Bit Library keeps its tool changer slot: this job's toolpaths take
the new name at once, and a job saved before the rename takes it when it opens (Undo puts
the old name back), so the file still gives the bit its slot's bit number.
If the Bit Library's or Materials Library's file (tools.json, materials.json) cannot be
read when PowerWhittle starts, it is left as it is: changes are kept until PowerWhittle closes but
not saved, and each OK says "not saved". Fix or rename that file, then restart. The bits'
feeds edited in the Materials Library live in tools.json, so they are still saved when only
materials.json could not be read.
The Materials Library can stay open while you use the Bit Library: its OK adds only its
own feeds and materials, so bits added, deleted, changed or renamed there meanwhile stay as
they are. In its Add Bit picker, Select keeps the picker's changes at once (a catalogue bit
copied into My Bits, say); the library's own feeds still wait for its OK.
Deleting a whole group in the Bit Library asks first, under the tree, counting its bits,
those Hide Unset Bits hides, those loaded in the tool changer and the job's toolpaths that
cut with them; Cancel still brings them back until OK.
Its Materials Library… button closes the Bit Library to open the Materials Library. With
changes not applied yet, it asks first, under the tree: **Keep and Open** keeps them, as
Apply does; **Discard and Open** throws them away, as Cancel does; **Not Now** stays in the
Bit Library with them still waiting. When the changes delete bits or materials, the question
names them, as Cancel could not bring those back once kept (a bit only renamed is not
counted). With nothing changed it opens straight away, and saves nothing.

Which material a toolpath's feeds are for: name the board once in
[Job Setup](help:job_setup) ▸ Material, and every layer uses it. Only a layer cut from
something else needs a material of its own ([Layer Properties](help:layer_properties) ▸
Material). A toolpath's feeds, spindle speed and depth per pass are worked out for the
materials its vectors are on, the slowest of them taken: see
[Feeds and speeds by material](help:feeds_and_speeds). A toolpath over no vectors (over the
3D model) uses Job Setup's material. With Job Setup left empty, a vector on a layer that
names no material keeps the bit's own feeds. A job where no layer or sheet names a material
keeps cutting with the Bit Library's active material, as before.

The line under the form's bit says which material its feeds are for. In orange, the material
isn't known: press **Pick Material…** beside it. While the form is open, the feeds follow the
vectors you pick, their material and the stepover. A toolpath opened with **Edit Toolpath**
keeps the feeds it was made with until you press **Use These Feeds**. Once it is calculated and
cut, the buttons under **How did it cut?** tune the bit for that material:
see [Tell it how it cut](help:feeds_and_speeds).

Toolpaths ▸ Clearing Settings (or Clearing Settings… in a Pocket or Profile form's Cutting
window) sets how the light-cut clearing styles cut, for the whole job. It is saved with the
job, so the job cuts the same on any computer, whatever that computer's own defaults are;
Use as My Default makes new jobs start with them, and Reset to My Defaults puts this job
back. Light Step is how wide a bite Adaptive clearing takes and how far each trochoidal
loop moves on, as a share of the bit's diameter: the same share gives every bit the same
gentle bite B (10% keeps about 37° of the edge in the wood at once; 5 to 15% suits most
work). The window draws the bite, the loops at your bit's size, and the rows. On the Way
Back chooses Keep climb (every raster row cuts climb, the bit coming back through the row
it just cut, and loops on a pass back keep turning the same way, so they cut climb too) or
Alternate (rows back and forth, climb then conventional, and loops turning the other way
on a pass back: quicker, with a rougher wall). Changing them is an edit you can undo, and
marks the toolpaths they shape as needing to be calculated again.

![Light Step: the bit (Dia across) bites B into the wall as it goes along; B is the Light Step's share of Dia](bytes://icons/diagrams/light_step.svg)

A raster pocket's rows step over to the next along the wall without lifting, so the bit
goes down into the material once per pass instead of at the start of every row.

In a pocket, the path and the motion along it are two separate choices. The path is
picked under Clear Pocket: Offset rings or Raster rows. The motion is picked in the
Cutting window: **Straight**, or **Trochoidal** (small loops, only a sliver of the bit's
edge cutting at a time). So you can have rings of loops or rows of loops:

1. Under **Clear Pocket**, pick **Offset** or **Raster** (and the Raster Angle for rows).
2. Press **Cutting…** and pick **Trochoidal** under Motion.
3. The window says what you get, for example "Clears the pocket in rows of small loops".
   Rows of loops go back and forth, looping on along the wall from one row to the next
   without lifting, so the bit never cuts straight across uncut wood.

The loops' turn sets climb or conventional, whichever way a row runs: anticlockwise loops
cut climb with a spindle turning clockwise. Set it, and the loops' width and step, in
**Clearing Settings…**. Adaptive needs no Motion choice: it is loops already, following
the pocket's shape by itself.

Adaptive sweeps a narrow channel (up to about four bit widths wide) in one trip from end to
end, in D-shaped loops: the round front of each cuts from wall to wall, a Light Step further
along than the last, keeping the bit in the wood at the same light bite, then it comes
straight back across (through what the loops before cut, without lifting) to the next.
The loops shrink where the channel narrows. The bit goes down once per channel, and the
round fronts post as arcs instead of many short lines. The rest of the pocket, including
each channel's ends and corners, is cleared the usual adaptive way. A tip narrower than
the bit can't be reached by it: clear it with a smaller bit or a V-bit.

![A narrow channel from above: down in the middle, out in a spiral, then D-shaped loops a Light Step apart from wall to wall](bytes://icons/diagrams/adaptive_channel.svg)

A corner is cleared in a few curved slices, each one Light Step deeper into it and each
running from one wall across to the other, with a short move back through the cleared
space (at depth, without lifting) to start the next. The last sliver in the corner, thinner
than the bit can reach, is left for the pass round the edge.

In open areas the loops grow out evenly round from where the bit went down, each a Light
Step out from the last, so the bite stays the same all the way round and the loops stay
smooth instead of picking up waves.

Round an island (a shape inside the pocket that is left standing), the bit first clears a
band about one and a half bits wide all the way round it, in the same D-shaped loops as a
channel. Then the loops go round the island and grow out from it to the walls, each taking
on a little less of the island's shape and a little more of the wall's. Started anywhere
else, the cleared space would reach the island and the wall and leave the uncut part as a
strip across the gap between them, which takes many short slices and moves back to sweep.

Adaptive works out every step the bit takes, so a big pocket can take a little while to
calculate. The progress window says which step it is on (finding the narrow channels,
sweeping each one, clearing the wider areas), how far it has got and about how long is
left ([Long jobs and the time left](help:progress)); big open areas take longer than the
rest. Cancel stops it and leaves the toolpath as it was.

![Leave for Edge Pass: the clearing stops A short of the wall, then the bit goes round once at the full depth D and skims A off; Pocket Allowance PA stays on the walls after all of it](bytes://icons/diagrams/edge_pass.svg)

Pocket's Clear Pocket section has two settings for straighter walls. Leave for Edge Pass
(A in the picture) stops the clearing that far short of the walls, so the pass round the edge takes one thin,
even skim instead of whatever the clearing left (0 clears right up to them). Edge Pass at
Full Depth goes round the edge once, at the bottom, after all the clearing passes: one
clean wall with no lines where the passes met. It needs a bit whose flutes reach the full
depth; with shorter flutes (from the Bit Library) the edge is cut at each pass instead.
Raster and Adaptive pockets can also leave the edge pass out (Profile Pass: None); offset
rings always end on the edge. Only Raster offers First, round the edge before the rows:
Adaptive always goes round the edge last, so switching a pocket set to First over to Adaptive
picks Last.

## Flat cuts on a rotary job

On a rotary job, a flat toolpath (Profile, Pocket, Drilling, V-Carve and the others) is
usually wrapped round the part: A turns as the bit moves round, so a line drawn round the sheet
is cut round the material. To cut a flat face instead, such as a pocket on one side of a
square bar or a flat spot on a dowel, tick **Flat on a locked face** at the foot of the
toolpath's form.

1. Draw the vectors on the sheet where the face is: the middle of what they cut sets the angle
   A turns to.
2. Tick **Flat on a locked face** and press **Calculate**.

A turns to that angle and stays there. The bit moves across the face instead of A turning,
and the depth is measured down from the face, so a pocket 3 mm deep is 3 mm deep all across
it. On a square or a board, A turns to the nearest flat face. On a round blank, the face is
the flat touching the top of the material, so it cuts deepest in the middle. Tick **Set the
angle myself** to type the angle in instead.

The bit is held to one side of the turning axis, so this needs a post that moves the bit
across the axis: the **Rotary A** posts do.

## Previewing a rotary job

On a rotary job the animated preview plays your toolpaths the way the machine will run
them. PowerWhittle writes each toolpath through the machine's own post processor (the one Save
Toolpaths uses), reads the file back move by move, and cuts the material
[Job Setup](help:job_setup) describes (round, square or a flat board) with exactly those
moves. The 3D view shows the material turning with A while the bit moves along, across and
up and down over it, as on the machine, so what you see cut is what the file cuts.

![The preview of a rotary job paused part way: a star's outline already cut round a dowel that has turned with A, and the bit cutting a pocket further along](pictures/rotary-turning-preview.png)

1. Set the job up as rotary in Job Setup, with the material's shape.
2. Pick a machine with a 4th axis (A) and a Rotary A post in Machine Configuration (see
   [The 4th axis and your firmware](help:rotary_firmware)). With no machine picked, PowerWhittle's
   own rotary post is used.
3. Turn on Animate Preview (Toolpaths menu ▸ Toolpath Drawing) and preview the toolpaths.
4. Run, Pause, Single Step and the Progress slider move the turning material too: drag
   back to see what had been cut by then, and on again.

While it plays, the view is always drawn round the axis, even with Auto-Wrapping View off.
Each move takes as long as the file's feed says (most rotary posts write feeds in inverse
time, G93), and the turning material keeps to the same point through the job as the
Progress slider. Previewing one toolpath after others carries on from what those cut. The
material is cut as small cells and drawn smoothed. How small follows the Performance ◀ ▶
Detail slider on the Preview tab: in the middle, about a third of a millimetre on a 300 mm by
80 mm blank, fine enough to show a finish's passes. If the preview looks striped or stepped,
move the slider towards Detail and preview again; towards Performance it plays faster. If the job can't be saved for the active machine (a machine
on standard GRBL has no A axis, say), the preview plays unrolled as before, and Save
Toolpaths says why.

## Checks before cutting (the Checks tab)

The **Checks** tab (the **Analyse** tab in the Classic layout), and Save Toolpaths before it
writes a file, checks the shown toolpaths
before you cut. Every check is listed by name, with how it came out: passed, ⚠ to read
and tick, ✖ must fix, or not checked (and why). Press a check's **?** for its own page.
See [Checks before cutting](help:checks_before_cutting) for every check, what it protects
you from, and how to fix what it finds, and [Collet and Holder Collisions](help:collisions)
for the collet nut, spindle or shank hitting wood beside a deep cut.

The checks cut every toolpath in order, so a big 3D finish (millions of tiny moves with a
small ball nose) takes a little while: a few seconds on a fast computer, longer on a slow
one. They run in the background with a progress window that says which step they are on,
and PowerWhittle keeps drawing while they work. Cancel (or Esc) stops them; the tab then says
nothing has been checked yet, with a Check Again button, and Save Toolpaths and Send to
Machine wait until the checks have run. Each ⚠ the checks find is ticked to say you have
read it; Save Toolpaths and Send to Machine wait, greyed, until every one is ticked, and the
save then goes on without asking again. While the save asks
its questions and you name the file, the Save Toolpaths window steps aside so nothing hides
behind it, and comes back afterwards. They run again only when a toolpath, the job or
the machine changes, so going back to the tab is instant. See also
[Save Toolpaths](help:save_toolpaths) and [Toolpath Summary](help:toolpath_summary).

## Looking at the G-code (View G-code)

Sometimes you only want to read the G-code, not save it: to check a feed rate, see where the
bit changes are, or copy a few lines into a forum post. **View G-code…** on the Output tab
(beside Machine Files), in **Save for the Machine** on the Canvas, Rail and Ribbon layouts'
tool groups, and in the Save Toolpaths window, shows the G-code saving would
write, in a window of its own, without saving a file.

![The View G-code window over the main window: the post-processor, what the checks before cutting found, the file, its lines numbered, and Copy All, Save Toolpaths… and Refresh](pictures/view-gcode.png)

1. Make your toolpaths and tick the ones you want in the toolpath list.
2. Press **View G-code…** under **Save for the Machine** (on the **Output** tab in Classic).
3. The window says which post-processor made it (the machine's default, or the one picked
   in Save Toolpaths), the file's name and how many lines it has. Each line is numbered.
4. Above the G-code, the [checks before cutting](help:checks_before_cutting) list what they
   found, the same checks Save Toolpaths runs: **✖ Must fix** lines in red, **⚠** warnings
   in amber, or a green line when they found nothing. While they run, a spinner says so.
   Nothing is stopped here: you decide what to change, and the G-code stays there to read.
5. When saving would make several files (one per bit, or one per tile), pick which to read
   from **File**.
6. **Copy All** copies the file's G-code to paste somewhere else. **Save Toolpaths…** opens
   Save Toolpaths with the same choices, to check the toolpaths and save the files.
   **Refresh** makes the G-code again after you change a toolpath.

Nothing is saved until you save. See also [Save Toolpaths](help:save_toolpaths) and
[Checks before cutting](help:checks_before_cutting).
