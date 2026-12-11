---
reviewed: 2026-12-10
see-also: checks_before_cutting, check_machine_speeds
---

# Spindle speeds the spindle can turn

![A spindle speed outside the spindle's range](pictures/checks/spindle-range.svg)

## What it looks for

Each bit's spindle speed (rpm) against the slowest and fastest the machine's spindle
turns. Lasers are left out: they have no spindle.

## Why it matters

A spindle asked for a speed it cannot do turns at its nearest speed instead. The bit then
takes bigger or smaller bites than planned: too big can break it, too small rubs and burns
the wood.

## How to fix it

Press **Use** under the warning (such as **Use 24000 rpm**): the toolpath's settings open with
the nearest speed the spindle can turn filled in, and the feed rate changed with it so
each tooth still takes the same bite (the chip load). Then press **Calculate**. There is no Use
button when the machine could not feed that fast: pick another bit. If it says *not checked*, give the
machine its spindle range in Machine Configuration.

See also [Checks before cutting](help:checks_before_cutting).
