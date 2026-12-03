---
reviewed: 2026-12-03
see-also: node_edit, offset_vectors, profile_toolpath
---

## Steps

1. Round the sharp corners of a shape, cut them off straight (a chamfer), or cut dog-bones into inside corners so a round bit can reach them. Select the shape.

   ![Step 1](pictures/create_fillets/step-1.png)

2. On the Design page, press **Create Fillets** (under Create Vectors).

   ![Step 2](pictures/create_fillets/step-2.png)

3. Choose a rounded corner, a chamfer or a dog-bone, set the radius (for a chamfer, the **Chamfer length**: how far back along each side the cut starts), then click the corners (or do every corner at once).

   ![Step 3](pictures/create_fillets/step-3.png)

## Good to know

- A chamfer takes at most half of each side, so the chamfers at both ends of a side meet in its middle instead of folding the shape flat.
- Chamfer here changes the vector's shape. To cut a bevelled edge with a V bit, use the [Chamfer toolpath](chamfer_toolpath.md) instead.
