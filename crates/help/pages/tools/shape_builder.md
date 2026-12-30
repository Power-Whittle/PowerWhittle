---
reviewed: 2026-12-29
see-also: create_shape, component_properties, two_rail_sweep
icon: modeling/shape_builder.png
---

**Shape Builder** makes one 3D component out of simple shapes: balls, boxes, rods, rings, cones
and raised vectors. Each shape is added to, cut from or overlapped with the shapes above it in
the list, and its **Blend** rounds the seam where they meet, like a fillet, so they flow into one
smooth part: a knob, a handle, a cartoon animal, a soap-bar sign. What you get is the shape as
seen from above, so it carves like any other component.

## Steps

1. Shape Builder makes a 3D part from simple shapes that melt into each other where they meet. Open **Model** and press **Shape Builder** (under Shape Creation).

   ![Step 1](pictures/shape_builder/step-1.png)

2. Each entry under **Shapes** is one shape: pick its kind, where it is and how big. **Blend** rounds the seam where it meets the shapes above it; **+** adds another shape.

   ![Step 2](pictures/shape_builder/step-2.png)

3. Press **Create**. The shapes become one component; press **E** on it to change them.

   ![Step 3](pictures/shape_builder/step-3.png)

## What Create makes first

Pressing **Create** without changing anything makes two balls melted together in the middle of
the job, so you can see what Blend does before building your own. Each ball's radius is a tenth of
the job's shorter side, and they sit down in the board till their tops stand half their radius
high (or half the board's thickness, if that is less), so they show as two wide, low domes on any
size of job, with board left around them. Any part of a shape below the top of the board is left out: it is
inside the board, with nothing to carve.

## Settings

- **Shapes**: the list, joined in order from the top. **+** under the list adds a copy of the
  last shape to change; **×** beside a shape takes it out. For each shape:
  - **Kind**: **Sphere** (a ball), **Box** (a block with rounded edges), **Cylinder** (an upright
    rod), **Capsule** (a rod lying left to right with round ends), **Ring** (a flat ring),
    **Cone**, or **Raised vector** (made by **Use selected vectors**).
  - **Operation**: **Add** puts it on, **Subtract** cuts it out, **Intersect** keeps only where
    it overlaps the shapes above. The first shape's operation is not used.
  - **X**, **Y**, **Z**: where its middle is. Z is height above the top of the board, so a ball
    at Z 0 shows as a dome, half of it above the board. A cone's and a raised vector's Z is
    their base.
  - **Radius**, **Width**, **Depth**, **Height**, **Round**, **Angle**: its size, how much its
    edges are rounded over, and how far it is turned. Only the sizes its kind uses are shown.
  - **Blend**: how far across the seam is rounded where it meets the shapes above (0: a sharp
    seam). Bigger melts them together more. With Subtract it rounds the edge of the cut.
- **Use selected vectors**: adds a **Raised vector** shape for each selected closed vector,
  **Vector height** tall with its top edge rounded by **Vector edge round**. They stay in the
  list when you edit the shape again, so you need not select the vectors again.
- **Mirror left right** and **Mirror top bottom**: copy all the shapes across the middle of the
  job, for parts that match side to side.
- **Cell size**: how fine the heights are worked out (0: the job's modeling resolution).
  Smaller is smoother but slower.
- **Combine**: how the new component meets the model under it, as in
  [Component Properties](help:component_properties).

## Good to know

- Press **E** on the component, or right-click it and choose **Edit in Shape Builder**, to change
  its shapes: the component is made again in its place, keeping its level, group and properties.
- Moving the component and then editing it puts it back where its shapes say: change X and Y in
  the form instead.
- Only the top surface is kept, as seen from above. A shape hidden under another, or the
  underside of a ball, does not show, because a 3-axis bit cannot reach it.
- For a single shape raised from a vector, [Create Shape](help:create_shape) is quicker. To
  round where any component meets the one under it, use **Blend** in
  [Component Properties](help:component_properties).
