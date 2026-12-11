---
reviewed: 2026-12-09
see-also: drilling_toolpath, keyhole_toolpath
---

## Steps

1. A drill bank is a head with several drills side by side, found on some panel machines. Draw a circle for each hole and select them.

   ![Step 1](pictures/drill_bank_toolpath/step-1.png)

2. On the Toolpaths page, press **Drill Bank** (under Holes). It shows once the machine's **Drill Bank** is set up in Machine Configuration.

   ![Step 2](pictures/drill_bank_toolpath/step-2.png)

3. Set the **Depth** of the holes. The hole sizes come from the drills themselves.

   ![Step 3](pictures/drill_bank_toolpath/step-3.png)

4. The drills come from **Machine Configuration**. Describe your machine's drill bank there first: each drill's place and size. Then press **Calculate**: each plunge drops the drills that line up with holes and keeps the others up.

   ![Step 4](pictures/drill_bank_toolpath/step-4.png)

## Good to know

No drill bank? Use [Drilling](help:drilling_toolpath): one drill, changed by hand like any bit, drills the holes one at a time. Drill Bank stays off the Toolpaths page until Machine Configuration says the head has one.

The **Bit** box on the form says which bit cuts it: **Select…** picks another from the [Bit Library](help:tool_database), and **Edit…** changes its sizes, feeds and speeds there.
