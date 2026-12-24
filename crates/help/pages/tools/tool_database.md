---
reviewed: 2026-12-23
see-also: feeds_and_speeds, first_time_setup, pocket_toolpath, profile_toolpath, stepover, collisions, check_tool_numbers, check_makers_figures
---

## Steps

1. The Bit Library keeps your bits, each with its size, shape, feeds and speeds. On the Toolpaths page, press **Bit Library** (under Job and Bits).

   ![Step 1](pictures/tool_database/step-1.png)

2. The window opens wide enough to show the bit list beside the whole bit drawing, and the list runs down to the material row. A question (before deleting a group, say) shows under the list while it waits for your answer.

   **My Bits** are the bits you own; a maker's catalogue you bring in from their bit library file with **Import Bits** shows below them under **Catalogues**, for copying from. A new Bit Library has none yet. Click a bit to see its drawing and settings, or add your own. Every toolpath's **Select…** picks from My Bits, and brings that bit's feeds, speeds and depth per pass with it. A laser toolpath's **Select…** lists only lasers, and every other toolpath's lists only bits.

   ![Step 2](pictures/tool_database/step-2.png)

## Good to know

Each bit's stepover and depth per pass decide how fast it cuts: see [what stepover is](help:stepover). They are the most the bit can take: a toolpath's form can step over less and cut shallower passes in **Edit Passes…**, never more.

Each bit reads in its own **Units**, whatever the job's: inch bits such as the **1/4 in End
Mill** in inches, metric bits in millimetres. A bit you add in an inch job starts as a 1/4 in
bit in inches; in a millimetre job, a 6 mm bit. Change **Units** to read a bit the other way:
the bit stays the same size.

## Chip Load

Under **Feeds and Speeds**, the **Chip Load** section holds how thick a chip each flute takes:

- **Target**: the bit maker's chip load for wood, from their chart (0.05 mm is common for a
  1/8" two-flute bit, 0.1 mm for a 1/4"). Left empty, the bit's own feed and spindle speed
  decide it, and the box says what it is taken as.
- **Thinnest** and **Thickest**: the chips it may cut. Thinner rubs and burns; thicker strains
  or breaks the bit. Left empty, half and one and a half times the target. Like the target
  they are for wood: each material's chip factor scales all three.

From these, PowerWhittle works out the bit's feed and speed for every material in the
Materials Library: see [Feeds and speeds by material](help:feeds_and_speeds). With a
material picked at the top, the feeds shown are those worked out for it; change one and it
becomes the bit's own for that material, which then wins. Below, **Adjusted from cut
results** lists the bit's nudge for each material, with **Undo**. The nudges come from the
**How did it cut?** buttons on a toolpath's form.

## Bit numbers

A tool changer picks bits by their **Bit Number** (T1, T2...). Give each bit its own number;
**0** means the bit has no number of its own, and any number of bits may share 0: when you
save, PowerWhittle writes it with the lowest number no other bit of the job has (on a machine
with a tool changer, its slot). When you type a number another bit already has, the Bit
Library says so in red under it. Nothing is refused, and the checks before cutting call it
out again when you save
([Each bit its own number](help:check_tool_numbers)).

![The red note under a bit number another bit has](pictures/checks/tool-number-taken.png)

## A maker's feeds and speeds

A bit copied from a maker's catalogue keeps the maker's feeds and speeds. When a toolpath's
feed rate, plunge rate or spindle speed ends up more than a tenth away from them, the checks
before cutting ask you to tick it, so a typing slip is not cut
([Feeds and speeds as the maker gives](help:check_makers_figures)).

## Stick-out and Own holder

Under **Bit Shape**, **Stick-out** is how far the bit pokes out below the collet nut, from
its tip up to the nut's face. Measure it once the bit is tightened in. Until you set it,
PowerWhittle guesses it from the length that cuts (flutes, or a V-bit's V height) plus any neck
plus 5 mm, or 25 mm when none of those are set, and says so.
On a deep cut the collet nut or spindle can hit wood beside the cut: see
[Collet and Holder Collisions](help:collisions).

**Own holder** (folded below it) gives this bit its own collet nut and spindle sizes. It is
only used on a machine with **Holder per bit** ticked in Machine Configuration, such as one
with a tool changer; otherwise every bit uses the machine's sizes.
