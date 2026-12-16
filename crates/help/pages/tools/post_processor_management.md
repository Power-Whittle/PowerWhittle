---
reviewed: 2026-12-16
see-also: save_toolpaths, check_tool_changer, job_setup, rotary_firmware
---

A **post-processor** (post for short) turns your toolpaths into G-code written the way your
machine's controller reads it. PowerWhittle comes with many: one for each controller, in
millimetres or inches, with arcs, straight lines only, or a 4th axis (rotary). The filters at
the top of **Machine ▸ Post-Processor Management** narrow the list to the ones that suit you.

## Finding your post

![Post-Processor Management, filtered to millimetre posts with arcs or straight lines](pictures/post_processor_management/filters.png)

1. Open **Machine ▸ Post-Processor Management**. The list shows only the posts that fit your
   machine: those for its controller (its **Firmware** in Machine Configuration) and its
   **Fourth axis**. The line beside the search box says which, such as "GRBL / grblHAL posts,
   Knife (C)". A machine with no 4th axis sees flat posts; a **Rotary (A)** machine sees flat
   and rotary posts, so it can still save flat jobs; a **Knife (C)** machine sees its Knife C
   posts, which cut flat work too. Posts you installed whose controller PowerWhittle can't tell
   always show. The units (**mm** or **inch**) start from your machine, with **Arcs** and
   **Straight** ticked.

   For an unusual setup, tick **Show all posts** under the list: the controller choice and the
   **Rotary (A)** and **Knife (C)** filters come back, to pick by hand. A post for another
   controller can stop your machine part-way through a job, so leave it off unless you know you
   need it. If the list is empty, tick more filters or **Show all posts**, or check the
   machine's **Firmware** and **Fourth axis**.
2. Tick or untick the filters. A post shows when its units **and** its moves are ticked:
   - **mm** / **inch**: the units the G-code is written in. Use the units your controller is
     set to.
   - **Arcs**: curves written as arcs (G2 / G3). Smaller files and smoother curves. Pick these
     if your controller does arcs (grbl, grblHAL, FluidNC and Mach3 all do).
   - **Straight**: lines only (G1), for controllers that can't do arcs.
   - **Rotary (A)** (with **Show all posts**): for a 4th axis. The side that goes round the cylinder is written as A, in
     degrees. These posts are named **Rotary A, cylinder along X** (or **Y**): pick the one
     that matches which way the rotary lies on your bed. **G93** at a name's end means its
     feeds are in inverse time. Standard GRBL has no A axis, so GRBL's rotary posts are named
     **grblHAL** (see [The 4th axis and your firmware](help:rotary_firmware)).
   - **Knife (C)** (with **Show all posts**): for a tangential knife turned by a knife axis. C is written in degrees.
     These posts are named **Knife C Arcs** or **Knife C Straight**; they show on a machine whose
     Fourth axis is Knife (C). Standard GRBL has no C axis, so there are
     none for it (see [Drag Knife](help:drag_knife_toolpath)).
3. With **Show all posts**, pick a controller in **Any controller** to see only its posts. Or type part of a name
   in **Search posts…**.
4. The posts are grouped: **Installed by you** first, then PowerWhittle's own under their
   controller. Hover a post to read what it is for.
5. Click a post and press **Select** to make it the one your machine saves toolpaths through.

If nothing is left, the list says so and how to see more: tick more filters or **Show all
posts** (with no machine, press **Show All**). The filters
start afresh each time the window opens.

![The same window with Show all posts ticked, then only Rotary (A) ticked and GRBL / grblHAL picked](pictures/post_processor_management/rotary.png)

The same filters sit at the top of **Add a post-processor** in **Machine ▸ Machine
Configuration**, so you can find a post to add to a machine the same way: only the posts that
fit it, unless you tick **Show all posts**.

## A post from somewhere else

A post you install (**Install Post-Processor**) is sorted by what its own lines say: its
units, whether it has arc moves, whether it wraps onto a rotary axis, and the controller its
name or notes mention. If that is wrong, or it names no controller (it then shows under
**Other**), correct it:

![Edit Capabilities: the controller, units and moves the filters see](pictures/post_processor_management/capabilities.png)

1. Right-click the post, or open its **Inspect ▾**, and choose **Edit Capabilities…**.
2. Pick its **Controller**, **Units** and **Moves**, and tick **Inverse-time feeds (G93)** for a
   rotary post that uses them. Add a line under **What it is for**; it shows when you hover
   the post.
3. Press **Save**. **Read From the Post** forgets the correction.

This only changes how the filters see the post, never the post itself. Corrections are kept
in `capabilities.json` in your custom posts' folder.

### When a post is refused

PowerWhittle refuses a post, and says why, if its G-code could move the machine somewhere the
preview does not show. Its **HEADER** block must do three things before the first cut:

- **Set the units its `UNITS` line names:** `G21` for millimetres, `G20` for inches. A
  millimetre post with `G20` anywhere in it would make every move 25.4 times too long.
- **Set absolute positions:** `G90`. A block that switches to `G91` (incremental) must switch
  back to `G90` before it ends. `G91.1`, for arc centres, is fine.
- **Start the spindle:** `M3` or `M4`, with its speed. A **TOOLCHANGE** that stops the
  spindle (`M5`) must start it again, or leave that to a **SPINDLE_ON** block. A laser post may
  start in its **JET_TOOL_ON** block instead.

To use a refused post, open it in a text editor, add the missing line to its **HEADER**, and
install it again.

Saving with the post your machine uses is covered in [Save Toolpaths](help:save_toolpaths); a
rotary job is set up in [Job Setup](help:job_setup).
