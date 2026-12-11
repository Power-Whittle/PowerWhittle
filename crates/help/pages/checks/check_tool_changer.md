---
reviewed: 2026-12-10
see-also: checks_before_cutting, check_tool_numbers, check_bit_changes, save_toolpaths
---

# Bits loaded in the tool changer

![The tool changer's slots in Machine Configuration](pictures/checks/tool-changer.svg)

## What it looks for

On a machine with a tool changer, every bit the job uses should be loaded in one of its
slots in Machine Configuration. A bit in a slot is always written with that slot's number
(`M6 T3` for slot 3).

What happens to a bit that is **not** in a slot depends on one check box in **Machine ▸
Machine Configuration ▸ Automatic Tool Changer**: **Allow auto tool numbering for bits not
in the magazine**.

- **Unticked** (the default): the bit has no number to be written with. A toolpath that
  uses it is refused when you make it, with a message naming the bit and the machine, and
  this check marks it **must fix** when you save, whichever way the bits are changed.
  Nothing is saved with it.
- **Ticked**: the bit gets a number of its own after the last slot. With 6 slots, the first
  such bit is T7, the next T8, in the order the toolpaths list them. The bit keeps that
  number in every file of a save, and in every save of the job. The check warns that the
  machine will stop for you to change it by hand.

A laser or a drill bank is never in a slot, so its toolpaths are never refused: each gets a
number after the last slot, ticked or not.

It also warns when **Tool changer (ATC)** is chosen under Bit changes for a machine with no
tool changer set up.

Changing a slot, a slot's holder or the check box, in Machine Configuration or the Bit
Library, runs the checks again, so the list always matches the machine as it is now.

## Why it matters

Your controller picks bits by number, and skips a bit change to the number it already
holds: FluidNC does nothing for an `M6` asking for the bit already loaded. Two bits sharing a
number (for example two bits changed by hand both written `T0`) would leave the first bit in
the spindle and cut the second toolpath with it. That is why a bit outside the magazine is
refused until you load it or allow it a number of its own.

## How to fix it

- Load the bit into a slot in **Machine Configuration** (or with **Machine ▸ Tool
  Changer…**). This is the safe choice: the tool changer fits it for you.
- Or tick **Allow auto tool numbering for bits not in the magazine** there, to change that
  bit by hand when the machine stops for it.
- If the bit is no longer in the Bit Library, pick it again with the toolpath's **Select…**.

On a machine without a tool changer this check says *not checked: you change the bits*. Each
bit is then written with its own **Bit Number**, or the lowest number no other bit of the
job has: see [Each bit its own number](help:check_tool_numbers).

See also [Checks before cutting](help:checks_before_cutting).
