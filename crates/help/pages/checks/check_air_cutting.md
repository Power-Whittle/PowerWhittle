---
reviewed: 2026-11-28
see-also: checks_before_cutting, check_rapids, air_removal
---

# Not cutting air

![A second pass over a pocket already cleared](pictures/checks/air-cutting.svg)

## What it looks for

While cutting the job in order, how much of each toolpath's cutting is where the material
is already gone. It is mentioned when it is at least 30% of the toolpath and more than
100 mm, with roughly how much time it wastes.

## Why it matters

Cutting air does no harm, but it wastes time: often a toolpath that repeats one before
it, or starts its passes above the material.

## How to fix it

[Air removal](help:air_removal) already takes out the passes through air that an earlier
toolpath in the same save cleared, so what this check still finds is air it could not take
out: a toolpath saved without the one before it, a cut too close to a wall to be sure, or
**Remove air cutting** switched off in **Edit ▸ Options ▸ Toolpath Settings**.

If an earlier toolpath cleared this area, save the two together, or cut less with this one:
a smaller area, fewer passes, or a deeper **Start Depth**. If two toolpaths do the same job,
delete one.

See also [Checks before cutting](help:checks_before_cutting).
