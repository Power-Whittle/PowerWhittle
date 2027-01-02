---
reviewed: 2027-01-02
see-also: transform, measure_inspect, dimensions, scale_model_z_height, edit_text, convert_text_to_curves
---

## Steps

1. Make the selection an exact size. Select it.

   ![Step 1](pictures/set_size/step-1.png)

2. On the Design page, press **Set Size** (under Transform Objects).

   ![Step 2](pictures/set_size/step-2.png)

3. Type the width or height; keep **Link** ticked to keep its proportions. Then press **Apply**.

   ![Step 3](pictures/set_size/step-3.png)

## Sizing text

Text you size stays text, whether you keep **Link XY** ticked or stretch it more one way
than the other. [Edit Text](help:edit_text) still opens it, and when you change its words or
font it is made again at its new size, stretched just as you left it. This works for plain,
arched, boxed and in-a-shape text, and for [text on a curve](help:text_on_a_curve).

Sized evenly, the text's own size changes too, so Edit Text shows its new height. Stretched
unevenly, the stretch is kept with the text, and Edit Text shows the height it had before.

If only some letters of a text are selected, they can't be kept as text: they become curves,
and the status bar says so. Press **Undo** to get the text back, then select all of it.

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
