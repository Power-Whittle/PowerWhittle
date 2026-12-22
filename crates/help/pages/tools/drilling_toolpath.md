---
reviewed: 2026-12-22
see-also: drill_bank_toolpath, profile_toolpath, check_spoilboard
---

## Steps

1. Draw a small circle where each hole goes, then select them all. Each circle's middle is where the bit goes down.

   ![Step 1](pictures/drilling_toolpath/step-1.png)

2. On the Toolpaths page, press **Drilling** (under Holes).

   ![Step 2](pictures/drilling_toolpath/step-2.png)

3. Set the **Cut Depth** (D): how deep each hole goes. Dowel holes that go on into the
   spoilboard (to flip a two-sided job) need the machine to allow that depth: see
   [Cutting into the spoilboard on purpose](help:check_spoilboard).

   ![Step 3](pictures/drilling_toolpath/step-3.png)

4. On the **Movement** tab, turn on **Peck** for deep holes: the bit lifts out now and then to clear the chips, so it does not jam or burn.

   ![Step 4](pictures/drilling_toolpath/step-4.png)

5. Press **Calculate** to make the toolpath. Each circle becomes one straight plunge.

   ![Step 5](pictures/drilling_toolpath/step-5.png)

## Good to know

The bit is yours to choose. Drilling goes straight down at each centre with the bit on the form, and says nothing when that bit is wider or narrower than the circles you drew. Before you start the job, make sure the right drill is in the chuck. Its number in the G-code (T1, T2…) tells you which one.

For a hole much bigger than any drill you have, cut it with a [Profile](help:profile_toolpath) set to Inside instead.

The **Bit** box on the form says which bit cuts it: **Select…** picks another from the [Bit Library](help:tool_database), and **Edit…** changes its sizes, feeds and speeds there.
