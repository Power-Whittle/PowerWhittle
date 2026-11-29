---
reviewed: 2026-11-29
see-also: checks_before_cutting, check_collisions, check_spoilboard
---

# Bit long enough for the depth

![A bit cutting uncut wood taller than its flutes in one go](pictures/checks/reach.svg)

## What it looks for

A bit cuts with its flutes, mostly the tip. Going deeper than the flutes are long is fine
as long as the flutes only ever have to cut what is in reach of them: in passes, or after
another toolpath has cleared the material first.

Save Toolpaths cuts your toolpaths in order, starting from uncut material, and looks at
every step of each cut. It warns only where a bit has to cut **uncut material standing
taller than its flutes** in one go, such as:

- a single pass deeper than the flutes (a Pass depth longer than the **Flute length**),
- a plunge or drill straight down deeper than the flutes,
- a cut along a wall that no earlier pass or toolpath took down.

For example, a Profile 16 mm deep with 15 mm flutes after a pocket has cleared the
material round it to 15 mm is fine: the bit only takes the last 1 mm.

The warning says how much stands above the flutes and where (X and Y). For a V-bit the
height of its V counts as its flutes. A bit with no flute length set is taken to have
flutes as long as any cut, so it is never flagged: set its real Flute length to have it
checked.

The line under **Tool** in a toolpath's form says the same before anything is calculated:
red when each pass is deeper than the flutes, and "Reaches everything in passes" when the
cut is deeper than the flutes but each pass is not. Only Save Toolpaths can tell whether a
pass runs along a wall nothing cut first.

On a rotary job the toolpaths are not cut in order this way, so there any cut deeper than
the flutes is flagged.

## Why it matters

Above its flutes the bit's smooth shank cannot cut. Pushed through wood, it rubs, heats,
burns the wood and can snap the bit.

A bit that goes deeper than its flutes in passes still has its shank down in a slot as
wide as the cut. That is not warned about, but in a deep narrow slot the chips pack in
and it runs hot: slow the feed or clear a wider pocket first.

## How to fix it

- Cut in passes no deeper than the flutes (the Pass depth under Tool).
- Clear the material round the cut first with another toolpath.
- Pick a bit with longer flutes, or cut less deep.
- Set the bit's real **Flute length** in the Bit Library (measure the cutting part).
- For a V-bit, a deeper cut needs a wider V-bit.

See also [Checks before cutting](help:checks_before_cutting) and
[Collet and holder collisions](help:check_collisions).
