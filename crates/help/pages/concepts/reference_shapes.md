---
reviewed: 2026-12-01
see-also: trim_objects, mirror, distort_object, two_rail_sweep, extrude_and_weave, moulding_toolpath, space_horizontally, space_vertically
---

# Reference shapes

Some tools give one or more of the selected shapes a job of their own: the boundary that
[Trim Objects](help:trim_objects) cuts against, the line [Mirror](help:mirror) flips about, the
curve [Distort Object](help:distort_object) bends along, the rails of a sweep. These are the
**reference shapes**.

## Choosing them

1. Select everything the tool should work on, the reference shapes too. **Ctrl+A** is fine.
2. **Ctrl+click** a reference shape. It turns magenta, with a **1** at its start. A shape
   that isn't selected yet is selected and marked in one click.
3. If the tool needs more than one (two rails, say), **Ctrl+click** the next: it gets a **2**.
4. Run the tool. The shapes marked 1, 2, 3 are its references, in that order, and the rest
   of the selection is what it works on.

**Ctrl+click** a marked shape again to take its mark off; the others move up one. Taking a
shape out of the selection (**Shift+click**) takes its mark off too.

## With nothing marked

The tools work as they always have: the reference is the shape you picked **last** (the
boundary, the mirror line, the curve, the profile, the frame), or for the sweeps the rails
are the shapes you picked **first**. After **Ctrl+A** that order is the order the shapes
were drawn, not one you chose, so mark the reference instead.

## Good to know

- Each tool checks its own references. Trim Objects needs a closed boundary; Mirror needs a
  line whose ends are apart; Moulding needs an open profile. The message says which.
- A mark is kept while its shape stays selected, and is saved with the job.
- Pictures are picked the old way: the picture tools use the picture you picked last.
