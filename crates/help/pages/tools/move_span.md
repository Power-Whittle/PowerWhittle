---
reviewed: 2026-12-09
see-also: node_edit, move_handle, move_node, span_to_bezier, smooth_point
---

**Move Span** reshapes a side of a shape by dragging the side itself, not its nodes or
handles. You do it in [Node Edit](help:node_edit): there is no button for it.

## Steps

1. Select the shape and press **Node Edit** (or N).
2. Press on a side (a span) away from its nodes, and drag. The side follows the pointer and
   redraws as you drag.
3. Let go where you want it. Undo (Ctrl+Z) takes the whole drag back in one step.

## How it behaves

- **A curve** (a Bézier span) bends so the point you pressed goes where you let go. Its two
  nodes stay put; its two [handles](help:move_handle) move to make the bend, the one nearer
  where you pressed the most.
- **An arc** stays an arc between the same two nodes, bent to pass through where you let go.
  Pulled straight between its nodes, it becomes a line.
- **A straight line** moves whole: both its nodes go with it, and the spans either side
  stretch to follow, as if you had dragged both nodes ([Move Node](help:move_node)). To bend a
  line instead, right-click it and pick [Convert Span to Bezier](help:span_to_bezier) first.
- At a smooth node (made with [Smooth Point](help:smooth_point)) at either end of a curve, the
  handle across the node turns to stay in line, keeping its length, so the node stays smooth.
  This is **Keep Bezier Tangency**, on to start with: right-click a node to turn it off. With
  it off, or with **Alt** held while you drag, the handle across the node stays where it is
  and the node becomes a sharp corner.
- A press on a node moves the node, and a press on a round handle moves the handle: a span
  drag starts only on the line between them. Snapping never moves where you pressed, so the
  drag stays on the side you pressed.
- A drag that starts on a side no longer draws a box to pick nodes: start the box away from
  the shape.

## Settings

- **The span to reshape**: which shape, where you pressed, and how close you had to be.
  Node Edit fills these in from your drag.
- **Where the grabbed point goes**: where you let go.
- **Alone**: leave the handles across the span's nodes where they are, as with Keep Bezier
  Tangency off or Alt held.
