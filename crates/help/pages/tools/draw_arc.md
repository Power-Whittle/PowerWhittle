---
reviewed: 2026-12-04
see-also: draw_circle, draw_curve, span_to_arc
---

## Steps

1. Draw part of a circle: an arc.

   ![Step 1](pictures/draw_arc/step-1.png)

2. On the Design page, press **Draw Arc** (under Create Vectors).

   ![Step 2](pictures/draw_arc/step-2.png)

3. In the 2D view, click where the arc starts, then where it ends, then a point it passes
   through. Until that third click the arc follows the pointer, so you see it bend before you
   place it. Click a fourth time anywhere to begin the next arc.

   ![Click the start, the end, then a point on the arc; with C, the center, the start, then where it stops](pictures/draw_arc/clicks.svg)

4. To draw round a center instead, press **C**. Then click the center, then the start (how far
   out it is sets the radius), then the direction it stops in. It runs counterclockwise from the
   start. Press **C** again to go back to three points. **Backspace** takes back the last
   click. A drag instead of clicks draws half a circle across it.

5. The form shows the arc's center, radius, and start and end angles. Change any of them to
   adjust the arc you just drew, or type them in without clicking at all. It runs
   counterclockwise from the start angle to the end angle.

   ![Step 3](pictures/draw_arc/step-3.png)

6. To change an arc you've drawn, select it on its own. It shows a square on each end and a
   circle half way round instead of the box. Drag any of them: the arc redraws as you go
   and snaps like drawing does (hold **Ctrl** to place it freely). The other two stay put.
   To move, scale or turn the arc, use [Transform](help:transform).

## Good to know

To turn a straight span of a vector into an arc, see [Span to Arc](help:span_to_arc).
