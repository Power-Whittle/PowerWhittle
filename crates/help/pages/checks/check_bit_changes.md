---
reviewed: 2026-12-05
see-also: checks_before_cutting, save_toolpaths, check_tool_changer, check_zeroing
---

# Bit changes you can make

## What it looks for

Jobs with more than one bit, when the bits are changed by hand rather than by a tool
changer:

- **Z zero again with each bit.** It reminds you, every time, how many bit changes there
  are and in what order (for example "End Mill, then V-Bit, then End Mill").
- **A bit change your controller can carry out.** If you save one file whose bit changes
  are `M6` on a machine with standard GRBL, it warns that GRBL refuses `M6` itself, so your
  sender has to carry the change out.
- **The cutting order.** If **Group by bit** is on in Machine Configuration, it lists the
  order the toolpaths will really be cut in.

## Why it matters

A new bit never sits at quite the same height in the collet. Every cut after the change is
measured from where you set Z zero, so a bit you forget to zero cuts too deep or in the air.

PowerWhittle writes what to cut, with which bit and at what speed. How your machine changes
a bit is up to it: each bit change in the file is the post's own bit change, `M6` with the
bit number (such as `M6 T2`), then the spindle started again and a lift straight up before
the next cut. Your sender or controller carries the `M6` out: it stops the job and says
which bit to fit, and, as you set it up, takes the head where you change bits and lets you
set Z zero again:

- **gSender**: in its settings for bit changes, pick how you change bits (pause, or re-zero with
  the touch plate).
- **FluidNC**: a macro for `M6`, or its tool changer settings.
- **grblHAL** and **Mach3** carry out `M6` themselves, as their own settings say.

Standard GRBL refuses `M6` on its own. With it, a sender that carries out bit changes is a
must, or save a separate file for each bit.

PowerWhittle doesn't add a wait for the spindle to come up to speed, either. Set that in
your controller (`spinup_ms` on FluidNC's spindle), so every file on that machine gets it.

Group by bit saves bit changes, but it can cut a part free before the work inside it is done.

## How to fix it

- Read the bit order, tick the warning, and set Z zero the same way as the first bit after
  each change (Job Setup says where: on top of the material or on the bed).
- On standard GRBL, set your sender to carry out bit changes, or choose **Separate file for
  each bit** in Save Toolpaths. To make that the default, use **Machine ▸ Machine
  Configuration ▸ Bit Changes**. If your controller is not standard GRBL, pick its
  **Firmware** there instead.
- If Group by bit puts a cut-out before the cuts inside it, turn **Group by bit** off, or
  give the cut-out its own bit.

## Settings for bit changes

**Machine ▸ Machine Configuration ▸ Bit Changes** (for a machine without a tool changer):

- **A separate file for each bit** (the default) or **One file, the sender changes the bits
  (M6)**: what Save Toolpaths starts on for this machine.
- **Group by bit**: off by default, so the toolpaths are cut in list order.

On a machine with a tool changer, a bit that is not in one of its slots is changed by hand
only when **Allow auto tool numbering for bits not in the magazine** is ticked under
**Automatic Tool Changer**: it then gets its own number after the last slot, and the machine
stops for you to fit it. Unticked, it is refused: see
[Bits loaded in the tool changer](help:check_tool_changer).

Where the head goes for a bit change and how long the spindle gets to come up to speed are
not set here: they belong to your sender and controller. A machine set up in an older
version keeps every other setting; those two are no longer used.

See also [Checks before cutting](help:checks_before_cutting) and
[Save Toolpaths](help:save_toolpaths).
