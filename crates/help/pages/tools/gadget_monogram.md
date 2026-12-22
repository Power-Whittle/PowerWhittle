---
reviewed: 2026-12-14
see-also: draw_text, offset_vectors, subtract_vectors, create_shape, create_shape_angled, bake_components, embellish, export_as_stl
---

**Monogram** turns letters and the ornaments round them (scrolls, leaves, a border) into one
raised 3D piece, ready to carve or to export as an STL. Each letter stands a little taller
than the ornaments, and a narrow flat gap is cleared round every letter so it stands apart.
It works with any font and any closed ornament shapes, so you can monogram almost anything.

![A serif M with a scroll and a leaf on each side, raised as one chiseled piece](pictures/gadget_monogram/result.png)

## Steps

1. Write the letters with the [Text tool](help:draw_text), in any font. Two or three
   capitals work best.
2. Draw or import the ornaments round them, letting them run into the letters if you like:
   the gap is cleared for you. Any closed shape will do, for example from
   [Embellish](help:embellish), the [clipart library](help:clipart_library) or a drawing of your
   own.
3. Select the letters and the ornaments together (drag a box round them all).
4. Pick **Gadgets ▸ Monogram**. The settings open with safe starting values.
5. Press **Apply**. The letters and ornaments are raised and joined into one component.
   **Edit ▸ Undo** takes the whole monogram back in one step if you want to change something.

## Settings

- **Gap round the letters**: how much ornament is cleared away round each letter
  (1.5 mm, about 1/16 in, to start). The gap stays a flat floor, so you can write a name in
  it afterwards.
- **Letter shape** and **Ornament shape**: **Angled** rises to a sharp ridge down the middle
  of each stroke, like a hand-chiseled letter; **Round** domes over; **Flat** is one height
  all over. Both start as Angled.
- **Letter height** and **Ornament height**: how high each stands at its highest point
  (4.5 mm and 3 mm to start). Keep the letters taller so they stand out.
- **Bake into one component**: joins the letters and ornaments into one
  [component](help:bake_components). Your other components are left as they are. Untick it
  to keep them as two, **Monogram letters** and **Monogram ornaments**, to change one alone.

## What it does

![Cut through a letter and an ornament: the letter's tall ridge, a flat gap, the ornament's lower ridge](pictures/gadget_monogram/gap.svg)

Monogram does what you could do by hand with five tools, in one go:

1. Turns the text into curves, as [Convert Text to Curves](help:convert_text_to_curves) does.
2. Draws an outline the gap's width outside the letters, as
   [Offset Vectors](help:offset_vectors) does.
3. Cuts that outline out of each ornament, as [Subtract Vectors](help:subtract_vectors) does,
   even where the outline is bigger than the ornament piece.
4. Raises the letters and the ornaments with [Create Shape](help:create_shape), each at its
   own height.
5. [Bakes](help:bake_components) only those two shapes into one.

## Good to know

- Only closed shapes can be ornaments. Open lines are left out and the status bar says so:
  give a line some width with [Offset Vectors](help:offset_vectors) first.
- With no ornaments selected, Monogram just raises the letters.
- An ornament that lies wholly inside the gap is cleared away. Make the gap smaller to keep it.
- To make a file for a 3D printer, export the result with
  [Export as STL](help:export_as_stl).
