---
reviewed: 2026-12-10
see-also: pocket_toolpath
---

# Stepover

![A bit clearing a pocket in rows](pictures/concepts/stepover.gif)

When a bit clears an area, such as the inside of a [pocket](help:pocket_toolpath), it goes
back and forth in rows. The **stepover** (S) is how far over each new row moves.

- It is always less than the bit's width (Dia), so each row overlaps the last one and no thin
  ridge is left standing between them.
- A **smaller** stepover leaves a smoother floor but takes longer.
- A **bigger** stepover is faster but leaves more marks, and loads the bit harder.
- 40 to 50 % of the bit's width is a safe start for most wood. A finishing pass can go
  smaller, around 10 to 20 %.

Stepover is saved with each bit in the Bit Library: it is the most that bit can step over.
Picking the bit in a toolpath's form brings it to the form's **Stepover**, on the **Bit &
Depth** tab, where it can be lowered for that toolpath (a finer floor, a gentler cut) but never
raised above the bit's. A form whose toolpath clears and finishes, such as V-Carve, has a
**Clearing Stepover** and a **Finishing Stepover**. Lower the bit's stepover in the Bit
Library and every form that asked for more comes down to it.

Under half the bit's width, the bit only grazes the wall and takes thinner chips, so a pocket's
feed goes up as you lower its stepover, to keep the chips the right size (see
[Feeds and speeds by material](help:feeds_and_speeds)).

Beside the percentage the form shows what it is on this bit, in your job's units, as you
type: **40 %** on a 1/8" (3.175 mm) bit reads **= 1.27 mm** (0.05 in), and the limit
under it reads the same way, such as **up to 40 % (1.27 mm) for this bit**. The distance is
that share of the bit's diameter.
