---
reviewed: 2026-11-29
see-also: tabs, pocket_toolpath, save_toolpaths
---

## Steps

![The steps, one after another](pictures/profile_toolpath/tour.gif)

1. Draw the part you want to cut out, and click it to select it.

   ![Step 1](pictures/profile_toolpath/step-1.png)

2. On the Toolpaths page, press **Profile** (under Cut Out and Clear).

   ![Step 2](pictures/profile_toolpath/step-2.png)

3. Check the **Bit**, first in the form. The drawing beside its name shows its shape: orange is the part that cuts. **Select…** picks another one from your Bit Library.

   ![Step 3](pictures/profile_toolpath/step-3.png)

4. Set the **Cut Depth** (D, marked in magenta on the picture above it). To cut a part free, make it the thickness of the material.

   ![Step 4](pictures/profile_toolpath/step-4.png)

5. Choose which side the bit runs: **Outside** cuts out a part the size you drew, **Inside** cuts a hole that size, **On** follows the line.

   ![Step 5](pictures/profile_toolpath/step-5.png)

6. On the **Movement** tab, add **Tabs**: small bridges that hold the part in the board until the last pass, so it cannot fly loose. Tabs stand on the board's bottom even when the cut goes a little deeper into the spoilboard, so a cut made deep to come clean through still keeps them. See [Tabs](help:tabs).

   ![Step 6](pictures/profile_toolpath/step-6.png)

7. Press **Calculate** to make the toolpath.

   ![Step 7](pictures/profile_toolpath/step-7.png)

8. The new line is where the middle of the bit will travel: just outside the shape, so the part comes out the size you drew.

   ![Step 8](pictures/profile_toolpath/step-8.png)

9. Press **Preview All Toolpaths** to watch it cut in 3D before you send it to the machine.

   ![Step 9](pictures/profile_toolpath/step-9.png)

When it looks right in the preview, [save it for your machine](help:save_toolpaths).

## Project toolpath onto 3D Model

Ticked, the cut follows the face of a 3D model: a **Cut Depth** of 1 mm rides 1 mm under the
model's surface wherever the bit goes, rising and falling with it. Use it for shallow cuts
drawn on the model's face, such as a line or border engraved on a relief, usually with
**On** and a small V-bit or ball nose.

It is not for cutting a part out. Depths are measured from the model's surface, and where
no model is under the bit, from the model's base, which can be the bottom of the board. A
profile round the outside of a model would then cut right through in one pass, tabs and
all. The form warns about this when projection has more than one pass or tabs, and Checks
before cutting lists it before you save. To cut a model out, untick projection and cut the board's full
thickness with [tabs](help:tabs).

The **Bit** box on the form says which bit cuts it: **Select…** picks another from the [Bit Library](help:tool_database), and **Edit…** changes its sizes, feeds and speeds there.
