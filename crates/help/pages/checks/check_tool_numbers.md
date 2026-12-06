---
reviewed: 2026-12-05
see-also: checks_before_cutting, check_tool_changer
---

# Each bit its own number

![The Bit Library warns when a bit number is taken](pictures/checks/tool-number-taken.png)

## What it looks for

Whether two **different** bits in the job have the same bit number. The same bit used by
several toolpaths may of course keep its number. **Bit number 0** means the bit has no
number of its own, so any number of bits may share 0.

## Why it matters

A tool changer picks bits by number (T1, T2...). Two bits with one number means one of
them is cut with the wrong bit: the wrong size, the wrong shape, the wrong depth.

## The number each bit is saved with

PowerWhittle works the numbers out once for the whole job, so a bit has the same number in
every file of a save (a file for each bit, or each tile) and in every save, and no two bits
are ever written with the same number:

- **On a machine with a tool changer**, a bit in a slot is that slot's number. A bit not in
  a slot is refused, unless **Allow auto tool numbering for bits not in the magazine** is
  ticked in Machine Configuration: then it gets a number after the last slot. See
  [Bits loaded in the tool changer](help:check_tool_changer).
- **Without a tool changer**, a bit is its own Bit Number. A bit with 0 gets the lowest
  number no other bit of the job has, so it never takes another bit's number. If two bits
  do share a number, the first one listed keeps it and the other gets the next free one, and
  this check still warns so you can put the Bit Library right.

## How to fix it

Open the **Bit Library**, pick one of the bits, and give it a **Bit Number** of its
own, or 0 to let PowerWhittle number it. The Bit Library says in red when you type a number
another bit already has. A bit loaded in a tool changer takes its slot's number: move it to
another slot instead.

See also [Checks before cutting](help:checks_before_cutting).
