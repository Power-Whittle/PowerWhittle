---
reviewed: 2026-12-08
see-also: draw_curve, draw_freehand, node_edit
---

## Steps

1. Draw lines through points you click: a zigzag, an outline, a path.

   ![Step 1](pictures/draw_polyline/step-1.png)

2. On the Design page, press **Draw Line / Polyline** (under Create Vectors).

   ![Step 2](pictures/draw_polyline/step-2.png)

3. Click each corner in the view, or drag for a curved span: the round handles you pull show as you drag, and the span bends with them. Click the first point again to close the shape, or press Esc to finish an open line. You can also type the points in the form: each point is one numbered row, its X and Y side by side, with a line between one point and the next (on a narrow form X sits over Y); **+** adds a point and **×** takes one off. To reshape the line later, click it, then click it again for its points and handles.

   ![Step 3](pictures/draw_polyline/step-3.png)

4. For a line of an exact length, set **Draw** to **Length and angle**. Type its **Start Point**, its **Length**, and its **Angle**: 0 points right, 90 up, counter-clockwise like the rest of the app. A line you have just drawn by clicking keeps its place when you switch: the form shows its length and angle, and typing a new length stretches it from its start. Shift-click a line this tool drew to change it later. The length can be a [variable](help:document_variables) or a sum such as `L * 2`, and the line follows when the variable changes.
