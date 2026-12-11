---
reviewed: 2026-12-09
see-also: guide_lines, constraints, settings, draw_polyline, keyboard_shortcuts
icon: snapping/grid_snapping_on.png
---

# Snapping

When you draw or drag a point near something worth lining up with, PowerWhittle pulls the
point onto it: the end of a line, the middle of a line, the centre of a circle, a corner of
the material, a [guide line](help:guide_lines) or the grid. That pull is **snapping**. It
makes shapes meet exactly, with no tiny gaps that spoil a toolpath.

![The pointer snapping to the end of a line, and F4 for what it snaps to](pictures/basics/snapping.svg)

## What you see

A small green marker shows where the point will land, with a word beside it. The status bar
says what it means, such as "halfway along a line or curve".

![Each snap's marker: a square on an end, a triangle on a middle, a plus on a center, a diamond on a quadrant, a circled X where lines cross, an hourglass on the nearest point, a circle where a line touches a curve, a right angle where it meets a line square on, and three dots running on past an end](pictures/snap-kinds.svg)

| Marker | Name | Where the point lands |
|---|---|---|
| Square | **End** | where a line or curve starts or ends |
| Triangle | **Middle** | halfway along a line or curve |
| Plus | **Center** | the center of a circle or arc |
| Plus | **Shape center** | the middle of a shape's outline box |
| Diamond | **Quadrant** | the top, bottom, left or right of a circle or arc |
| Circled X | **Intersection** | where two lines or curves cross |
| Hourglass | **Nearest** | the point on a line or curve nearest the pointer (off to start with) |
| Circle | **Tangent** | while drawing a line: where it just touches a curve without crossing it |
| Right angle | **Perpendicular** | while drawing a line: where it meets a line or curve square on |
| Three dots | **Extension** | straight on past the end of a line or curve, the way it was heading |
| Square | **Material** | a corner or the center of the material |
| Cross | **Guide**, **Lined up**, **Grid** | on a [guide line](help:guide_lines), lined up with a snap point, or on the grid |

- To place a point **freely**, hold **Ctrl** while you click or drag. Snapping is off
  while Ctrl is held. With every kind of snapping turned off, Ctrl does the opposite: it
  snaps as the starting choices do, while it is held.
- **Intersection** finds where lines, arcs and curves cross, two shapes or one shape
  crossing itself. Where one line ends on another, that's its **End**. Two curves lying
  along each other, such as a curve drawn twice, don't cross anywhere, so they don't
  snap.
- **Nearest** starts off because it catches the pointer anywhere along a line, so points
  land a hair from where you meant. Turn it on when you want a point *on* a line but not at
  any particular spot.

## Auto Constrain: snapped points stay joined

With **Auto Constrain** on (it starts on), a point drawn onto a snap stays tied to it: move
the shape it snapped to and the point goes with it, so a line drawn to a rectangle's corner
stays joined to that corner. Each tied point shows a small blue mark.

1. To free one point, click its blue mark and press **Delete**.
2. To stop new points being tied at all, untick **Auto Constrain** in the snap bar (below).
   Snaps then only *place* the point, and nothing follows anything. Points already tied stay
   tied, in this job and in saved ones.

Every snap on a shape can keep its point: an Intersection follows the crossing, a Nearest
point stays the same share of the way along its line, and an Extension point stays the same
distance past the end. A snap that would clash with a point already kept still places the
point but doesn't keep it; the status bar says why.

Stretch a circle into an ellipse (a corner dragged without Shift) and the points tied to
its centre or its quarter points stay tied, to the ellipse's middle and ends. Points along
its edge, touching it, or tied to be as big round as it are let go, since an ellipse has no
one radius. Hold **Shift** while you drag to keep it a circle.

See
[Constraints](help:constraints) for the rules that keep shapes level, parallel, equal
and more, and for **first come, first stay**.

## Turning snapping on and off

At the top right of the 2D view:

- **Snaps** ▾ is the **snap bar**: click it for a tick box for each snap above and one for
  **Auto Constrain**. Tick and untick as many as you like; the list stays open until you
  click elsewhere. These are the same settings as in Snapping Options, used straight away.
  The snaps on shapes are greyed while Geometry Snapping is off.
- **Constraints** ▾, left of the snap bar, puts a rule on the selected shapes: keep a line
  level or upright, two lines parallel or the same length, two circles on one centre or the
  same size, or a shape where it is. The right-click menu has the same rules under
  **Constraints**. See [Constraints](help:constraints).
- **Geometry Snapping** (points on your shapes), **Smart Snapping** (lining up across or up
  and down with those points) and **Grid Snapping** switch the main kinds on and off. A
  pressed-in button is on.

## Snapping Options (F4)

**Edit ▸ Snap Options** (**F4**) chooses exactly what drawing snaps to:

![Snapping Options, with a change waiting for Apply](pictures/snapping-not-applied.png)

- **Snap to grid** and its **Grid spacing**: points land on a grid of that size. Off to
  start with. The arrow keys nudge the selection by one square of it.
- **Snap to job center and corners**: the material's corners and middle.
- **Geometry snapping**, and the points it uses: **Object centers**, **End points**,
  **Middle points**, **Arc centers**, **Quadrants**, **Intersections**, **Nearest**,
  **Tangent**, **Perpendicular** and **Extension** (see the table above). The snap bar has
  the same ticks.
- **Smart snapping**: lines the pointer up with the snap points, across or up and down,
  when none is near. The point it lines up with lights up as a small green square, with a
  dashed green line from it to the pointer, so you can see what your point is level with or
  straight above.
- **Auto Constrain**: keeps a snapped point tied to what it snapped to (see above).
- **Snapping radius**: how near, in screen pixels, the pointer must come to a point to snap
  to it. Raise it if snapping is hard to catch, lower it if points jump about.
- **Fixed nudge distance**: how far **Ctrl** and an arrow key move the selection.
- **Rotate snap angle with Shift** and **with Ctrl**: the angles a rotate drag clicks to.

Changes here wait for **Apply**, like every settings window: see
[Changing settings](help:settings).
