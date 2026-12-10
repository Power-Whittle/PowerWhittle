---
reviewed: 2026-12-10
see-also: checks_before_cutting, check_material, check_makers_figures, feeds_and_speeds, stepover
---

# Chip load and power right for the material

![The safe zone: chips the right size between the two slanted sides, too thin above and left, too thick below and right](pictures/concepts/safe-zone.png)

## What it looks for

How big a bite each tooth of the bit takes (its **chip load**) in the material the toolpath
cuts, and whether the spindle is strong enough:

- **Too thin**: less than the bit needs to cut that material.
- **Too thick**: more than the bit can take in it.
- **Too much power**: the pass is so deep and fast that it needs more than the spindle gives
  at that speed. This is checked only when your machine's **Spindle power** is filled in.

It is made for toolpaths with a known material. One without is named by
[Material known for every toolpath](help:check_material) instead.

## Why it matters

A chip that is too thin carries no heat away: the bit rubs, burns the work and goes blunt. One
that is too thick can snap the bit. A spindle without the power slows down or stalls in the
cut.

## How to fix it

1. Open the toolpath (**Edit Toolpath**).
2. Under its bit, press **Use These Feeds**: the feed, spindle speed and depth per pass become
   the ones worked out for the material.
3. Press **Calculate**.

If it still says the chip is too thin, your machine can't feed that bit any faster: use one
with fewer flutes. If you typed the feeds on purpose and have cut with them before, tick the
warning.

How the numbers are worked out is in [Feeds and speeds by material](help:feeds_and_speeds).

See also [Checks before cutting](help:checks_before_cutting).
