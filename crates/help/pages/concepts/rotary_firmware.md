---
reviewed: 2026-12-17
see-also: post_processor_management, job_setup, save_toolpaths, check_rotary_setup, rotary_machining_toolpath, drag_knife_toolpath
---

# The 4th Axis and Your Firmware

A **4th axis** is a motor besides X, Y and Z: a rotary (A) that turns the material while the
bit cuts, or a knife axis (C) that turns a tangential knife. PowerWhittle drives one at most, so
a machine is X, Y and Z, plus A or C, never both. Your machine can only use one if the **firmware** on its controller can drive a 4th motor together with X, Y and Z.
PowerWhittle asks which firmware you have, so it never writes a file your machine will refuse
part-way through a job.

| Firmware | A or C axis? |
|---|---|
| **GRBL 1.1 (standard)**, the usual one on an Arduino board | No: X, Y and Z only. A line with an A in it stops the job with `error:20`. |
| **grblHAL** | Yes, if its firmware was built with 4 or more axes. Set `$376` to make A rotary. |
| **FluidNC** | Yes, once an A axis is added to its config file. |
| **Mach3 / Mach4** | Yes, up to 6 axes. |
| **Other** | Taken to have the axes you use. |

## Setting it

![Machine Configuration on standard GRBL: the Fourth axis choice is grayed out, with Why grayed out? beside it](pictures/concepts/rotary_firmware.png)

1. Open **Machine ▸ Machine Configuration** and pick your machine.
2. Choose its **Firmware**. Until you choose, PowerWhittle reads it from the **Controller** box
   (for example "grblHAL" or "FluidNC"). If that names none, it takes **standard GRBL**,
   which has no A axis.
3. Set **Fourth axis** to **Rotary (A)** (or **Knife (C)**, below). On standard GRBL both are
   grayed out: standard GRBL supports only 3 axes (X, Y and Z). Press **Why grayed out?** beside
   the choice to see why, with a link to the Firmware choice. For a 4th axis, use custom
   firmware or your controller's own firmware, and choose it under **Firmware**.
4. Press **Apply**.

Picking **Rotary (A)** adds PowerWhittle's rotary posts for your machine, named **Rotary A, cylinder
along X** and **along Y**. GRBL's are named **grblHAL**, since standard GRBL can't run them.
It also brings the rotary toolpaths (4-Axis Rotary Machining and Rotary Lathe) onto the
Toolpaths page: they show only for a machine with a 4th axis its firmware can drive.
Choose posts in [Post-Processor Management](help:post_processor_management), and set up a
rotary job in [Job Setup](help:job_setup), then finish a model all the way round with
[4-Axis Rotary Machining](help:rotary_machining_toolpath).

## Finding the center line

Once **Rotary (A)** is picked, Machine Configuration shows **Rotary (4th axis)**. Set it once:

![Rotary (4th axis) in Machine Configuration, before the center line is found](pictures/concepts/rotary_axis_settings.png)

1. **Lies along**: X if the rotary runs left to right on your bed (most kits), Y if front to
   back.
2. Put a straight, round pin (a drill rod or a dowel) in the chuck.
3. Jog the bit (or a probe) to touch one side of the pin, and note the reading across the bed
   (Y for a rotary along X). Touch the other side and note that reading too.
4. Halfway between the two is the center line. Jog there and set work zero across the bed
   (Y0) there. Then **Center line Y** is 0. If you zero somewhere else, type the distance from
   your zero to the center line instead.
5. For Z, zero where Job Setup says: on the axis (touch the top of the pin, then go down by
   half its diameter) or on the top of the cylinder. Nothing to type here: the job knows which.
6. Tick **Center line found**.
7. Jog A by +10° and watch which way the chuck turns, seen from the chuck end. Set **+A turns**
   to match. [Off center and Indexed](help:rotary_machining_toolpath) toolpaths hold the bit
   to one side of the axis, and this says which side.
8. Set **A top speed** from the controller's settings, and how far the **Chuck** and
   **Tailstock** reach along the axis.

## How far A turns

Below those, three more settings say how A may turn while it cuts:

![A can turn, At the limit and Backlash in Rotary (4th axis)](pictures/concepts/rotary_winding.png)

- **A can turn**: **Freely** if nothing stops the chuck turning one way for as long as the job
  likes, like a lathe. A then never turns back by itself: the next ring of cutting carries on
  from where the last one ended. Choose **Up to … turns each way** when a cable, a hose or a
  limit switch on the rotary means it must not wind on and on. It counts from where A was
  zeroed. A machine set up before this setting existed starts on **Up to 1 turn each way**
  with **Lift and spin back**, which is how its files always turned A; change it if you like.
  If one pass on its own turns A further than the limit allows, [Rotary set
  up](help:check_rotary_setup) names the toolpath and asks before every save, because the file
  then has to turn A past the limit: allow more turns, or choose **Freely**.
- **At the limit** (with **Up to**): what the file does when the next pass would turn A too far.
  - **Cut both ways**: the next pass is cut the other way round, so A comes back as it cuts and
    no time is spent spinning. A pass that ramps into the material, or steps down to more than
    one depth, can't be cut backwards (it would start at its deepest), so it spins back
    instead. Cutting the other way round turns climb cuts into conventional ones, so
    the finish on alternate passes can differ a little.
  - **Lift and spin back**: the bit lifts clear, then A spins back whole turns before the next
    pass, and the file ends with A back where it started. If A has lost steps, the work no
    longer lines up with the start: an easy way to spot it.
- **Backlash**: how far A turns before the material moves when it changes direction, from a
  little play in its gears or belt. Turn A one way, then the other, and watch the chuck: the
  degrees before it starts moving are the backlash. The file turns that much further each time
  A changes direction. Leave it at 0 if you see none.

Turning whole turns further cuts the same place on the material, so none of these change what
is carved, only how A gets there. Rotary files are timed where the bit actually cuts (nearer
the axis when it cuts deep), and A is never asked to turn faster than **A top speed**.

## Room to turn

Material on the rotary needs room all the way round as it turns: a board's edges swing out
much further than its top. Three settings at the foot of **Rotary (4th axis)** say how much
room there is. Measure them once, with the rotary on the machine:

![A board on the rotary: the axis height above the spoilboard, the spoilboard, and the room above up to the bit lifted all the way](pictures/concepts/rotary_room.svg)

1. **Axis height**: from the top of the spoilboard up to the turning axis (the middle of the
   chuck). Material can swing out no further than this below the axis. As a rule of thumb, it
   is about half of what Z can travel.
2. **Spoilboard**: how thick the spoilboard under the rotary is. Tick **Taken out** if you
   take it out from under the rotary: the material can then swing down past where its top was,
   to the bed.
3. **Room above**: jog Z all the way up, then measure from the turning axis up to the tip of
   the bit. Material can only turn under the bit if it swings out less than this.

Leave a setting at 0 until you have measured it. The [Rotary set up](help:check_rotary_setup)
check warns when the material won't clear the spoilboard or the bit, when a toolpath turns A
with the bit too low to clear a board's edges, and when a toolpath lifts higher than Z can go.
Set the material's shape in [Job Setup](help:job_setup).

The [Rotary set up](help:check_rotary_setup) check before cutting asks until **Center line
found** is ticked.

If you change the firmware back to standard GRBL, the 4th axis is grayed out and a red warning
says why, with a link to the Firmware choice. [Save Toolpaths](help:save_toolpaths) won't save
a rotary job for that machine.

## A knife axis (C)

A **tangential knife** has a motor of its own, the **knife axis (C)**, that turns the blade to face
along the cut. Set it up once:

![The knife seen from above at C0, its blade facing +X, and the way it turns as C goes up](pictures/concepts/knife_axis_blade_zero.svg)

1. In **Machine ▸ Machine Configuration**, choose the **Firmware** (grblHAL, FluidNC or
   Mach3/Mach4; standard GRBL has no C), then set **Fourth axis** to **Knife (C)**. PowerWhittle
   adds its **Knife C** posts for the machine and makes the one matching your default post the
   default.
2. **Knife axis (C)** opens below. Send the machine to C0 (`G0 C0`), look down on the knife from
   above and click the arrow the blade's cutting edge points along. For a blade set at an angle,
   type the degrees instead: 0 is +X (right), 90 is +Y (back).
3. Lift the knife clear, send `G0 C90` and watch which way it turns. Choose **Counterclockwise** or
   **Clockwise** to match.
4. **Unwind after**: leave it off if the knife turns freely for ever (on a slip ring). If a
   cable to the knife would wind up, tick it and give the whole turns it may make one way: once C
   has gone that far, it is turned back while the knife is lifted, never in the material.
5. Press **Apply**. [Drag Knife](help:drag_knife_toolpath) now offers **Blade turned by: Knife
   axis (C)**.

C is written in degrees, in inch posts too, and counts on past a whole turn rather than snapping
back to 0. The rotary toolpaths don't show for a knife machine, and a knife post won't save a
rotary job.
