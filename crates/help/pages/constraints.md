---
reviewed: 2026-12-04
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
- **Rules you put on.** Horizontal, Vertical, Parallel, Equal, Concentric and Fixed
  (below), from the right-click menu or the **Constraints** ▾ drop-down.

## Putting a rule on

![Two lines picked, then Constraints ▸ Parallel: the line picked last stays still and the other turns to match](pictures/constraints-by-hand.svg)

1. **Select** the shape, or the two shapes, the rule is about. For Parallel, Equal and
   Concentric, pick the shape that should **stay still last**: it is drawn magenta.
2. **Right-click** the shape. On a shape with several sides, right-click the side you mean.
3. Point at **Constraints** and choose a rule. Only the rules that fit what you picked are
   listed: two lines offer Parallel and Equal, two circles offer Equal and Concentric.

The rule is put on straight away, and the shape moves to obey it. **Undo** takes it off
again in one step.

The **Constraints** ▾ drop-down at the top right of the 2D view, next to **Snaps** ▾, lists
all six rules for the selection. A greyed one says why when you point at it: what to select
first, or the rule already there that it would clash with. Its **Choose Which Stays Still…**
item lets you click the shape that should stay still instead of the one you picked last.

- **Fixed** holds the whole shape. To hold just one point, pick that node in
  [Node Edit](help:node_edit) first.
- **Horizontal** and **Vertical** move a line's far end. If that end is already held, they
  move the start end instead. If both ends are held, the rule can't be added.

## The rules

![Each rule: the shape as it was in grey, as it is kept in blue](pictures/constraint-kinds.svg)

| Rule | What it keeps |
|---|---|
| **Horizontal** | A straight line level: one end keeps the other end's height. |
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
