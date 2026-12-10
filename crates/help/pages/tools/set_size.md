---
reviewed: 2026-12-09
see-also: transform, measure_inspect, dimensions, scale_model_z_height
---

## Steps

1. Make the selection an exact size. Select it.

   ![Step 1](pictures/set_size/step-1.png)

2. On the Design page, press **Set Size** (under Transform Objects).

   ![Step 2](pictures/set_size/step-2.png)

3. Type the width or height; keep **Link** ticked to keep its proportions. Then press **Apply**.

   ![Step 3](pictures/set_size/step-3.png)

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
