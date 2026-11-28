---
reviewed: 2026-11-28
see-also: check_air_cutting, checks_before_cutting, save_toolpaths, collisions, settings, pocket_toolpath
---

# Air removal: not cutting where the wood is already gone

Every toolpath works out its passes from the top of the material. It does not know what the
toolpaths before it already cut. Say you cut a pocket 6 mm deep, then a smaller pocket
12 mm deep in its middle. The second pocket's first passes, at 2 mm and 4 mm, would run
through air where the first pocket already took the wood away. That costs time, not wood.

![A second pass over a pocket already cleared](pictures/checks/air-cutting.svg)

**Air removal** takes those passes out for you when you save. You do not set anything on the
toolpath forms.

## How it works

1. When you press **Save Toolpaths** (or Send to Machine), PowerWhittle cuts the toolpaths
   you are saving, in their order in the list, on the same material as the preview.
2. For each toolpath it looks at what the toolpaths **before it in the same save** left.
   A cut that stays clear of that wood, below and to the side, is air.
3. The bit then gets across the air the way **Across air** says (see below), and cuts as
   before wherever it meets wood.

Each toolpath's passes are still planned from the top, so the first pass that meets wood
takes a normal pass depth, never a full-depth bite.

## Saving one toolpath on its own

Only toolpaths in the **same save** count. Save the inner pocket on its own and nothing
before it is cut, so nothing is taken out: the file is safe to run on a fresh board. To get
the time back, save both pockets together (one file, or one file per bit from the same
save: those files are checked together, in order).

## What is kept

- A cut that touches wood at all, such as a finishing pass or a spring pass along a wall
  already cut, is kept.
- A cut close to a wall still standing is kept. PowerWhittle keeps a margin to the side as
  well as below, because the preview's material is made of small squares.
- Rotary and double-sided jobs, lasers and drill banks are saved as they are.

## Across air

Set in **Edit ▸ Options ▸ Toolpath Settings**:

- **Lift and rapid** (the usual): the bit lifts to the clearance height, moves across at the
  rapid rate, comes down quickly to just above where the cut goes on, and plunges the last
  millimetre. It only does this where it is quicker than cutting the air.
- **Stay down at a fast feed**: the bit follows the same path at the machine's fastest feed
  (from **Machine Configuration**), with no extra lifts or plunges. It slows back to the
  cutting feed a bit's radius before it meets wood again. Plunges keep their plunge rate.

To save every pass as calculated, untick **Remove air cutting** in the same place.

## Checks before cutting

The [checks before cutting](help:checks_before_cutting) look at the toolpaths as they are
saved, with the air already taken out, so [Not cutting air](help:check_air_cutting) only
mentions air that is left, and the [collision check](help:collisions) sees the new lifts.

The toolpath list's times and the preview's tool animation still show each toolpath as
calculated.
