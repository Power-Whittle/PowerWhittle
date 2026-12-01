# Reference shapes: picked last by default, shown magenta, Choose to change

Several tools give one or more selected shapes a job of their own (a **Reference shape**, see
CONTEXT.md): Trim Objects' boundary, Mirror's line, Distort Object's curves or envelope, the
rails of Two-Rail Sweep and Extrude and Weave, Moulding's profile, and the frame of Space
Horizontally/Vertically Inside Last Vector. They find it from pick order: the shape picked last
(or, for rails, first). That order can't be seen, and after Ctrl+A it is the order the shapes
were drawn.

The rule for every tool, new or changed:

- A tool says which shapes it works against with `Command::references`, built on
  `Selection::references(n, End)`, and its `run` uses that same answer. What it works on is
  `Selection::others`. No tool reads `selection.last()` or slices the pick order itself.
- Pick order stays the default: `End::Last` for a boundary, line, curve, profile or frame,
  `End::First` for rails.
- While the tool's form is open its reference shapes are drawn solid magenta, numbered, and the
  form says "Works against: ..." with a **Choose** button. Choose, then a click on a shape,
  makes that shape the reference (marked in the selection, added to it if need be); the one it
  replaces stays selected and is worked on like the rest. Closing the form clears the choice,
  so the next tool starts from pick order again.
- There is no hidden gesture for it in the 2D view.
- What a reference must be (closed, open, a line with its ends apart) is each tool's own check,
  and its message names Choose.
- Pick order alone stays right where it is only an order (cutting sequence, "first picked on
  the left"), not a role. Pictures keep their own selection; picture tools use the picture
  picked last.

History: a first version (PR #875) marked references with Ctrl+click at any time. On
2026-12-01 Matthew asked to keep picked-last as the rule, shown in magenta, with Choose in the
form as the only way to change it.
