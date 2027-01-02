---
reviewed: 2027-01-02
see-also: transform, rotate, center_in_material, orientate_3d_model
---

On a rotary job, a full 3D model (imported with [Orientate 3D Model](help:orientate_3d_model)
as a full model) moves with its undercuts: moving it along the axis moves it along the part,
and moving it across the sheet turns it round the axis. It can't be scaled, rotated or
mirrored on the sheet, as the unrolled sheet can't carry its undercuts: change its size or
which way it faces in Orientate 3D Model instead. Rotary toolpaths that cut it are marked out
of date when it moves.

## Steps

1. Move the selection to an exact place, or by an exact distance. Select it.

   ![Step 1](pictures/move/step-1.png)

2. Under **Edit**, press **Move** (under Transform Objects).

   ![Step 2](pictures/move/step-2.png)

3. Type where it goes (X and Y) and which point of it to place there, or how far to move it, then press **Apply**.

   ![Step 3](pictures/move/step-3.png)

## Text stays text

Text you move stays text: [Edit Text](help:edit_text) still opens it, and when you change
its words or font it is made again just where it is now, not where it was first drawn. This works for plain,
arched, boxed and in-a-shape text, and for [text on a curve](help:text_on_a_curve). If
only some letters of a text are selected, they can't be kept as text: they become curves,
and the status bar says so. Press **Undo** to get the text back, then select all of it.
