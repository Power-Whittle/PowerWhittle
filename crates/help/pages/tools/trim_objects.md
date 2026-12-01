---
reviewed: 2026-12-01
see-also: interactive_vector_trim, cut_vector, weld_vectors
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

- Every selected shape is trimmed at once, all against the shape picked last. With a rectangle
  and four circles sitting on its edges, pick the rectangle last and set **Clear** to
  **Inside boundary**: each circle keeps only its arc outside the rectangle.
- A closed shape that crosses the last shape comes back as open pieces. The last shape itself
  is never changed.
- After **Ctrl+A**, the boundary is whichever shape was picked last. To choose it, take it
  out of the selection and pick it again.
