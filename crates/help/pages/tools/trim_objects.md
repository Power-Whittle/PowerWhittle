---
reviewed: 2026-12-01
see-also: interactive_vector_trim, cut_vector, weld_vectors, reference_shapes
---

## Steps

1. Trim the selected shapes to the shape you pick last: what is outside it is cut away. Select them, the trimming shape last.

   ![Step 1](pictures/trim_objects/step-1.png)

2. On the Design page, press **Trim Objects** (under Join, Combine and Trim).

   ![Step 2](pictures/trim_objects/step-2.png)

3. Only the parts inside the last shape are kept.

   ![Step 3](pictures/trim_objects/step-3.png)

## Settings

- **Clear**: which side of the last shape is cut away. **Outside boundary** keeps what lies
  inside it; **Inside boundary** keeps what lies outside it.
- **Refit curves after clipping**: turns the pieces back into smooth curves rather than many
  short straight lines.

## Good to know

- Every selected shape is trimmed at once, all against the one boundary. With a rectangle and
  four circles sitting on its edges, make the rectangle the magenta boundary and set **Clear** to **Inside
  boundary**: each circle keeps only its arc outside the rectangle.
- While the form is open the boundary is drawn in magenta: the shape picked last. After
  **Ctrl+A** that is just the shape drawn last; press **Choose** and click the right one. The
  old one is trimmed with the rest. See [Reference shapes](help:reference_shapes).
- A closed shape that crosses the boundary comes back as open pieces. The boundary itself is
  never changed.
