---
reviewed: 2026-12-04
see-also: draw_polyline, draw_arc, node_edit
---

## Steps

1. Draw a smooth curve that passes through every point you click.

   ![Step 1](pictures/draw_curve/step-1.png)

2. On the Design page, press **Draw Curve** (under Create Vectors).

   ![Step 2](pictures/draw_curve/step-2.png)

3. Click the points in the 2D view, one after another. The curve bends smoothly through each
   one, and on to the pointer, so you see where the next click takes it. To shape the curve
   at a point yourself, press there and drag instead of clicking: the drag pulls out the
   point's handle, and the curve leaves along it and arrives along its mirror on the other
   side. You see the handle and the curve change as you drag. Hold **Alt** to pull out only
   the side it leaves along (a sharp point), or **Shift** to turn the handle in 15° steps.

   ![Click point after point; the curve runs on to the pointer until you finish it](pictures/draw_curve/clicks.svg)

4. Finish it open with a double-click on the last point, a right-click, **Space**, **Enter**
   or **Esc**. To close it, click the first point again or press **Tab**. **Backspace** takes
   back the last point. The tool stays open for the next curve.

5. The form lists the points. Type a point's numbers to move it, or tick **Closed** to join
   the end back to the start. To reshape a curve you've drawn, click it again for
   [Node Edit](help:node_edit) and drag its handles ([Move Handle](help:move_handle)).

   ![Step 3](pictures/draw_curve/step-3.png)

## Good to know

For straight spans, or a mix of straight and curved, use
[Draw Line / Polyline](help:draw_polyline).
