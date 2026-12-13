---
reviewed: 2026-12-12
see-also: job_setup, feeds_and_speeds, add_layer, set_current_layer, show_hide, import_vectors
---

Change a layer's **Name**, whether it is **Visible**, and whether it is **Locked** (drawn, but
its vectors can't be picked or changed).

**Material** names what this layer's vectors are cut from, from the Materials Library. Leave
it empty and the layer uses [Job Setup](help:job_setup)'s material, and the box says so, for
example **Job's material (Red Oak)**. Name the board there once,
and only layers cut from something else need their own. If Job Setup names none but another
layer does, a toolpath on this layer keeps its bit's own feeds, which may be too fast for a
hard material. If nothing in the job names one, the material picked in the Bit Library is used.
Over layers of different materials, a toolpath's feeds are for the slowest of them. See
[Feeds and speeds by material](help:feeds_and_speeds).

**Own Colour** draws this layer's vectors in a colour of their own, picked in **Colour**
below, so you can tell the layers apart at a glance in the 2D and 3D views. Untick it and
they go back to the usual vector colour (set in Options under Appearance). The colour only
changes how the vectors look: it never changes how they are cut.

To change it:

1. In the **Layers** tab, click the small coloured square before the layer's name (or
   double-click the name).
2. Tick **Own Colour**.
3. Click **Colour** and pick one.
4. Press **Apply**.

A drawing brought in from a DXF keeps the colours its layers had: see
[Import Vectors](help:import_vectors).

## Steps

1. Open **Layers** and double-click a layer's name (or click its coloured square).

   ![Step 1](pictures/layer_properties/step-1.png)

2. Change its **Name**, and name the **Material** its vectors are cut from.

   ![Step 2](pictures/layer_properties/step-2.png)

3. Tick **Own Colour** and pick a **Colour** to tell this layer's vectors apart, then press **Apply** to keep the changes.

   ![Step 3](pictures/layer_properties/step-3.png)
