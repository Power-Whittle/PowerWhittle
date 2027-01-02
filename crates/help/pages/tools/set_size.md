---
reviewed: 2027-01-01
see-also: transform, measure_inspect, dimensions, scale_model_z_height, draw_text, convert_text_to_curves
---

## Steps

1. Make the selection an exact size. Select it.

   ![Step 1](pictures/set_size/step-1.png)

2. On the Design page, press **Set Size** (under Transform Objects).

   ![Step 2](pictures/set_size/step-2.png)

3. Type the width or height; keep **Link** ticked to keep its proportions. Then press **Apply**.

   ![Step 3](pictures/set_size/step-3.png)

## Sizing text

Text you size with **Link XY** ticked (or with the width and height grown by the same share)
stays text. [Edit Text](help:draw_text) still opens it, at its new size, so you can change its
words or font later. This works for every kind of text: plain, arched, in a box, in a shape,
and [text on a curve](help:text_on_a_curve).

Text stretched more one way than the other can't stay text, because Edit Text can only make
letters sized evenly. Set Size turns it into curves, as
[Convert Text to Curves](help:convert_text_to_curves) would, and says so. The same happens if
only some of its letters are selected. To keep it editable, undo, select the whole text and
size it again with **Link XY** ticked.

## Sizing components and their heights

When components are selected, the form also shows **Z**, what happens to their heights:

- **Keep heights** (the first choice): they get wider or narrower, but no taller or lower.
- **Auto Scale Z**: their heights grow or shrink with them. With **Link XY** ticked they get
  taller by the same share as they get wider, so a model made twice as wide is twice as tall.
  With Link XY unticked they go by the smaller of the two shares.
- **Set Z Height**: type the **Z Height**, how high they reach above the zero plane. It is a
  length in the job's units even with Percent ticked. With **Scale items individually** each
  component is made that high.

Heights scale from the zero plane, and a component's base height and tilt scale with it. The
change goes into each component's Shape Height in
[Component Properties](help:component_properties), so a shape or texture area made again from
its settings keeps its new height. Components that multiply the model keep their heights,
since those are factors and not heights. To make the whole model taller or lower instead, use
[Scale Model Z Height](help:scale_model_z_height).
