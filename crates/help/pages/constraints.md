---
reviewed: 2026-12-03
see-also: snapping, node_edit, guide_lines
icon: snapping/geometry_snapping_on.png
---

# Constraints: shapes that stay joined

A **constraint** is a rule PowerWhittle keeps for you: this line stays level, these two
circles share a centre, this corner stays where it is. Move or reshape a shape and every
rule on it is put right again straight away. Your drawing is still ordinary lines and arcs,
and nothing is worked out again from a history of steps.

## Where constraints come from

- **Snaps.** With **Auto Constrain** on (it starts on), a point you draw onto a
  [snap](help:snapping) is kept there: on an end, a middle, a centre, a quadrant, a
  crossing, a point along a line, or on past a line's end.
- **Rules between shapes.** Horizontal, Vertical, Parallel, Equal, Concentric and Fixed
  (below) are kept the same way. Buttons to put these on by hand are coming in an update;
  a job that already has them keeps them.

## The rules

![Each rule: the shape as it was in grey, as it is kept in blue](pictures/constraint-kinds.svg)

| Rule | What it keeps |
|---|---|
| **Horizontal** | A straight line level: its far end keeps its start's height. |
| **Vertical** | A straight line straight up and down. |
| **Parallel** | A straight line running the same way as another. It keeps its own length. |
| **Equal** | Two straight lines the same length, or two circles or arcs the same size. A circle grows or shrinks about its own centre. |
| **Concentric** | A circle or arc on another's centre. It moves whole to stay there. |
| **Fixed** | A point, or a whole shape, held where it is. Drag it and it goes back. |

Each one shows a small mark on the shape: a dash for Horizontal, an upright stroke for
Vertical, two slashes for Parallel, an equals sign for Equal, two rings for Concentric and
a pin on a base line for Fixed. Point at a mark to see what it keeps.

## Kept until you free them

A rule stays until you free it. Moving the shape, moving the shape it depends on, or
reshaping either one puts it right again; none of those lets it go.

**To free one:**

1. Click its mark. The mark turns orange and the status bar names the rule.
2. Press **Delete**. The shapes stay where they are and now move freely.

**Undo** takes back a change and everything that followed it as one step.

## First come, first stay

PowerWhittle never lets two rules fight. A new constraint is only added when it fits with
those already there; **the ones already there always win**. When a new one would clash,
it isn't added, and the status bar says why and names the rule in the way:

- **Already kept**: the same rule is already on those shapes, either way round.
- **Direction already set**: a line that is Horizontal can't also be Vertical or Parallel,
  and a line drawn tangent or square onto a curve already has its direction.
- **Length or size already set**: a line can be Equal to only one other, and a circle the
  same size as only one other.
- **Point already held**: a point kept on a snap, or Fixed, can't be pulled somewhere else
  too. Free the first rule to change it.
- **Held another way**: a shape held whole (Fixed or Concentric) can't have one of its
  points pulled on its own, and the other way round.
- **Doesn't suit**: Horizontal, Vertical and Parallel need straight lines, Concentric needs
  circles or arcs, and Equal needs two lines or two circles.

With **Auto Constrain** on, a snap that would clash still places your point exactly; it
just isn't kept, and the status bar says why. To change what a point is kept on, free its
mark first, then drag it to the new snap.

Two rules that fit together are fine: a line can be **Horizontal** and **Equal** to
another, which fixes both its direction and its length.

## Related

- [Snapping](help:snapping): the snaps a point can be kept on, and the Auto Constrain tick.
- [Node Edit](help:node_edit): dragging the points of a shape.
