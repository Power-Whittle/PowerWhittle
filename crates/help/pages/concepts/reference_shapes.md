---
reviewed: 2026-12-01
see-also: trim_objects, mirror, distort_object, two_rail_sweep, extrude_and_weave, moulding_toolpath, space_horizontally, space_vertically
---

# Reference shapes

Some tools work **against** one or more of the selected shapes rather than on them: the
boundary that [Trim Objects](help:trim_objects) cuts against, the line [Mirror](help:mirror)
flips about, the curve [Distort Object](help:distort_object) bends along, the rails of a sweep.
These are the **reference shapes**.

While the tool's form is open, its reference shapes are drawn in **magenta**, each with a
number at its start, so you can see which one it will use before you press Apply.

## Which shape it uses

Unless you choose one, it is the shape you picked **last** (the boundary, the mirror line, the
curve, the profile, the frame), or for the sweeps the shapes you picked **first** (the rails).
The form says which, beside **Choose**.

After **Ctrl+A**, "picked last" is the shape drawn last, which may not be the one you want.
The magenta shows you; if it is wrong, choose another.

## Choosing another

1. Open the tool with everything selected that it should work on.
2. Press **Choose** in the form.
3. Click the shape it should work against. It turns magenta. A shape that wasn't selected is
   added to the selection.
4. For a tool that needs more than one (two rails), click the next: it gets a **2**.

The shape it replaces stays selected and is worked on like the rest: with Trim Objects, the old
boundary is trimmed too. Press **Choose** again or **Esc** to stop choosing. Closing the form
forgets the choice, so the next tool starts from the shape picked last again.

## Good to know

- Each tool checks its own reference shapes. Trim Objects needs a closed boundary; Mirror needs
  a line whose ends are apart; Moulding needs an open profile. The message says which.
- Pictures are picked the old way: the picture tools use the picture you picked last.
