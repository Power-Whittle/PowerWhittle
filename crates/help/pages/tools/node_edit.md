---
reviewed: 2026-12-09
see-also: move_node, move_handle, move_span, span_to_bezier, insert_point, smooth_point
---

## Steps

1. Node editing moves the points (nodes) a shape is made of, to reshape it. Select the shape.

   ![Step 1](pictures/node_edit/step-1.png)

2. Click the selected shape again, or press **Node Edit** (under Select and Edit, key **N**).

   ![Step 2](pictures/node_edit/step-2.png)

3. Drag a node (a square) to move it. Right-click a node or a span for more: add or delete nodes, make a span straight or curved. A curved span shows round handles: drag one to bend it ([Convert Span to Bezier](help:span_to_bezier), [Move Handle](help:move_handle)). Or drag a span itself: a curve or arc bends through the pointer, a straight line moves whole ([Move Span](help:move_span)).

   ![Step 3](pictures/node_edit/step-3.png)

## Good to know

Clicking a shape once selects it with the box for moving, sizing and turning it. Clicking it
again goes into Node Edit on it. This works on any one vector selected on its own; a group or
text keeps its double-click instead ([Select](help:select)).

**Keep Bezier Tangency** (right-click a node; ticked to start with) keeps a smooth node smooth:
dragging a handle or a curve next to it turns the handle across the node to stay in line,
keeping its length. Untick it, or hold **Alt** while dragging, to move one side alone and make
the node a sharp corner. The choice is kept from one run to the next.

A drag that starts on a node, a handle or a span moves that; to pick several nodes with a box,
start the box away from the shape.

Every drag, of a node, a handle or a span, is one step to undo (Ctrl+Z).

To leave Node Edit, press **Esc** or **N**, or click empty space.
