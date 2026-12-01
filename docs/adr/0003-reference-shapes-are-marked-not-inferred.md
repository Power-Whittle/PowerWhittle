# Reference shapes are marked, not inferred from pick order

Several tools give one or more selected shapes a job of their own (a **Reference shape**, see
CONTEXT.md): Trim Objects' boundary, Mirror's line, Distort Object's curves or envelope, the
rails of Two-Rail Sweep and Extrude and Weave, Moulding's profile, and the frame of Space
Horizontally/Vertically Inside Last Vector. They used to find it from pick order alone, the
shape picked last (or, for rails, first). That order can't be seen, and after Ctrl+A it is the
order the shapes were drawn, so a user can't tell which shape a tool will use or choose it
without deselecting and reselecting.

The rule for every tool, new or changed:

- The user marks reference shapes with **Ctrl+click** (Cmd+click on a Mac) in the 2D view.
  Marked shapes are drawn solid magenta, numbered 1, 2, 3 in the order marked. Ctrl+click
  again takes a mark off; deselecting a shape takes its mark off too. Shift+click keeps its
  add/remove meaning.
- A tool gets its references from `Selection::references(n, End)`: the marked shapes in mark
  order, then, if it needs more, unmarked ones from its usual end of the pick order
  (`End::Last` for a boundary, line, curve, profile or frame; `End::First` for rails). What it
  works on is `Selection::others`. No tool reads `selection.last()` or slices the pick order
  to find a reference.
- With nothing marked, every tool behaves as before, so existing habits and jobs still work.
- What a reference must be (closed, open, a line with its ends apart) is each tool's own
  check, and its message names the mark.
- Pick order alone stays right where it is only an order (cutting sequence, "first picked on
  the left"), not a role.
- Pictures keep their own selection; picture tools use the picture picked last.

Ctrl+click was chosen because it was unused in the 2D view, while Shift+click already adds and
removes. Matthew agreed the design on 2026-12-01, after Trim Objects with Ctrl+A was found to
depend on drawing order.
