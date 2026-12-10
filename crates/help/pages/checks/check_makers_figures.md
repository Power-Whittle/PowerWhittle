---
reviewed: 2026-12-10
see-also: checks_before_cutting, check_generic_tool, check_machine_speeds, feeds_and_speeds
---

# Feeds and speeds as the maker gives

![A feed rate changed from the maker's figure](pictures/checks/makers-figures.svg)

## What it looks for

For a bit from a maker's catalogue, whether the toolpath's feed rate, plunge rate or
spindle speed is more than 10% away from what picking the bit gives for the material it
cuts: the maker's figure for that material, or the feeds worked out for it from the bit's
chip load ([Feeds and speeds by material](help:feeds_and_speeds)). It says how far, and
which way.

## Why it matters

Faster than the maker says can break the bit or overload the machine. Slower rubs, heats
the bit and burns the wood. Either may be what you want, but it should never be a typing
slip.

## How to fix it

If you meant it, tick it. If not, open the toolpath with **Edit Toolpath**, press **Use
These Feeds** under its bit, then **Calculate**: the figures for the material come back.

See also [Checks before cutting](help:checks_before_cutting).
