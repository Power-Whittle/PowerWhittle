---
reviewed: 2026-12-10
see-also: checks_before_cutting, check_chip_load, feeds_and_speeds, job_setup, layer_properties
---

# Material known for every toolpath

![A pocket's form with no material set, and Pick Material… beside the warning](pictures/concepts/form-feeds-no-material.png)

## What it looks for

Every toolpath that cuts something PowerWhittle doesn't know, in one warning that names each
toolpath and why:

- **no material is set**: nothing in the job says what you are cutting;
- **layer Letters has no material**: other layers name theirs, this one doesn't;
- **Steel is not in the Materials Library**: the job or a layer names a material PowerWhittle
  has no numbers for.

Laser toolpaths, drag knives and drill bits are left out: their settings don't go by the
material.

## Why it matters

Without a material, the toolpath cuts with the bit's own feed and speed. Those may suit pine
and be far too fast for oak or aluminium. Too fast can break the bit; too slow rubs and burns
the work.

## How to fix it

1. Open the toolpath: pick it in the Toolpaths list and press **Edit Toolpath**.
2. Under its bit, press **Pick Material…** and choose what you are cutting. That names it for
   the whole job, or for the layer named in the warning if its material wasn't known.
3. Press **Calculate**.
4. Any other toolpath in the warning now offers **Use These Feeds** under its bit: open it,
   press that, then **Calculate**.

If a layer has no material while others do, name it in
[Layer Properties](help:layer_properties), or name the whole board in
[Job Setup](help:job_setup).

If your material isn't in the list, add it in the **Materials Library** (a name and its class
are enough). If the bit's own feeds are right for what you are cutting, tick the warning.

See also [Checks before cutting](help:checks_before_cutting).
