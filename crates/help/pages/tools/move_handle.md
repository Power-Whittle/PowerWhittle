---
reviewed: 2026-12-09
see-also: span_to_bezier, node_edit, move_node, smooth_point
---

**Move Handle** bends a curved side by dragging one of its handles. You do it in
[Node Edit](help:node_edit): there is no button for it.

## Steps

1. Select the shape and press **Node Edit** (or N).
2. If the side is still straight or an arc, right-click it and pick
   [Convert Span to Bezier](help:span_to_bezier). Two round handles appear on it.
3. Drag a round handle (not a square: squares are the corners). The side bends towards
   where you let go; its corners stay put.

![Dragging a handle bends the side](pictures/span_to_bezier/step-4.png)

## How it behaves

- Each curved side has two handles. The one nearer a corner shapes the curve as it leaves
  that corner: a longer handle pulls the curve further out.
- At a smooth corner (made with [Smooth Point](help:smooth_point)) the handles either side
  line up. Dragging one turns the other the opposite way, keeping its length, so the corner
  stays smooth. At a sharp corner the other handle stays where it is. This is **Keep Bezier
  Tangency**, on to start with: right-click a node in Node Edit to untick it, and every handle
  then moves on its own.
- To bend a curve without finding its handles, drag the curve itself
  ([Move Span](help:move_span)).
- Hold **Alt** while you drag to move one handle on its own: the other stays put, and a
  smooth corner becomes a sharp one. Hold **Shift** to turn the handle in 15° steps round
  its corner, keeping its length. The status bar names what each key does while you hold
  it over a handle.
- The side, its corners and both handles redraw as you drag, so you see the curve before you
  let go.
- If a handle sits right on its corner, a drag there always moves the corner. To get the
  handle back out, right-click the span, pick [Convert Span to Line](help:span_to_line), then
  [Convert Span to Bezier](help:span_to_bezier) again: the handles return to a third of the
  way along. This undoes any bend that side had, so shape it again afterwards.
- Snapping never pulls a handle drag onto a nearby node: press on the round dot and it is the
  handle that moves.
- Undo (Ctrl+Z) takes back a drag, the whole drag in one step.

## Settings

- **The handle to move**: which shape, where you pressed, and how close you had to be.
  Node Edit fills these in from your drag.
- **Where it goes**: where you let go.
