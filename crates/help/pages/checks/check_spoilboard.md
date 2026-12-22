---
reviewed: 2026-12-22
see-also: checks_before_cutting, check_reach, protect_the_machine
---

# Not cutting into the spoilboard

![A cut going well below the material](pictures/checks/spoilboard.svg)

## What it looks for

How far below the bottom of the material the deepest cut goes, against the machine's
**Allowed into spoilboard** depth (1 mm unless set). Cutting a part out cleanly goes a
little into the spoilboard on purpose. Flattening the spoilboard itself (Surfacing,
Spoilboard) is a reminder, not a problem.

- Deeper than the depth allowed: **⛔ Could damage the machine**, never saved, with no tick.
- More than 1 mm in but within the depth allowed: a ⚠ to read and tick, unless the
  machine's **Warn about cuts more than 1 mm into the spoilboard** is unticked.

Both are set per machine in [Protect the Machine](help:protect_the_machine), where
**Spoilboard depth** can also be switched off.

## On the toolpath's form

You don't have to wait for the save to find out. On every toolpath's form, a depth set
deeper than the material (Cut Depth, Flute Depth, Max Depth and the like, with any Start
Depth added) turns red: its letter, a red frame round the box, and a line under it saying
how far past the bottom it goes. **Calculate** then asks first: **OK** makes it as set,
**Cancel** goes back with the depth set to the material's thickness.

A depth of exactly the material's thickness gets an amber line instead: it cuts right
through, so anything cut out comes loose unless tabs or something else hold it.

A toolpath projected onto the 3D model is measured from the model, so its depth isn't
judged on the form.

## Why it matters

Cutting deep into the spoilboard (the board under your work) wears it away, and if it is
thin, cuts into the machine's bed. It usually means the material thickness or the cut
depth is wrong.

## How to fix it

Measure the material and check the **Thickness** in Job Setup, then the toolpath's
**Cut Depth**. If the thickness is right, press **Use** under the problem (such as **Use 20 mm**):
the cut then ends at the bottom of the material. Press **Calculate** to make it.

## Cutting into the spoilboard on purpose

Some holes are meant to go into the spoilboard, such as dowel holes drilled through the
material and on down, so a two-sided job can be flipped onto the dowels and line up. To
allow them:

1. Open **Machine Configuration** and pick the machine.
2. Open **Protect the Machine**.
3. Set **Allowed into spoilboard** to at least how far below the material the holes go
   (the message says how far, such as *10.0 mm below the material*).
4. Press **Apply**, then save the toolpaths again.

Set it back afterwards if you want the check to catch a wrong thickness on other jobs.
See [Protect the Machine](help:protect_the_machine).

See also [Checks before cutting](help:checks_before_cutting).
