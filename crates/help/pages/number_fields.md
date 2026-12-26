---
reviewed: 2026-12-14
see-also: document_variables, setup_material, getting_started, keyboard_shortcuts
icon: diagrams/size_wh.svg
---

# Number fields

Every size, depth, speed and count in PowerWhittle is typed into a number field: a box with
the value in it and small up and down arrows on its right. You can type a number, nudge it
with the arrows, drag it, or type a formula, with units if you like, and let PowerWhittle work it out.

## Nudging with the arrows

![A number field's arrows, and Shift for steps ten times as big](pictures/basics/number_arrows.svg)

1. Click the **up** or **down** arrow on the right of the field. The value moves one step.
2. Hold the arrow down to keep going.
3. Hold **Shift** while you click for steps **ten times as big**.

The step suits the field: 0.1 mm or 0.01 in for a length, 1 for a percentage, an angle or
a count, 100 mm/min (5 in/min) for a feed rate, 1000 rpm for a spindle speed. A field with
a small range takes a smaller step. The arrows stop at the field's lowest and highest
values, so you can't nudge a setting somewhere it doesn't work.

A value between steps goes to the next step first. The 5 mm clearance shows as 0.19685 in
an inch job; one click up makes it exactly 0.2 in, so the G-code says Z0.2000.

## Dragging for fine changes

Point at the value: the pointer shows a two-way arrow. Hold the left button down and drag
**sideways**. Each point you move changes it by a tenth of a step: 0.01 mm or 0.001 in for
a length. Drag right to raise it, left to lower it.

## Typing a formula

![W/2 typed in a number field becomes half the material's width](pictures/basics/number_sums.svg)

A number field takes a formula as well as a number. Type it, then press **Enter** (or click
elsewhere) and the answer takes its place.

- `+ - * /` add, take away, times and divide; `^` raises to a power; brackets work too.
  Times and divide come before add and take away, as on a calculator: `2 + 3 * 4` is 14.
- **W** or **X**: the material's width. **H** or **Y**: its height. **T** or **Z**: its
  thickness. Type `W/2` for half the width, or `T - 3` for 3 below the full thickness.
- **P**: π (about 3.1416). A circle's distance round is 2 × π × its radius, so for a 50 mm
  radius type `2*P*50`.
- **Words**: `width`, `height` and `thickness` work as well as their letters, and `pi` as
  well as **P**: `thickness - 3` reads better than `T - 3`.
- A [document variable](help:document_variables) you set up, by its whole name: `depth`, or
  `depth/2`. Letters side by side are one name, never multiplied: `whelm` is the variable
  `whelm`. (Older jobs may show `{depth}`; that still works.)

## Units in a formula

![3-1/2" is three and a half inches, 3 - 1/2" is a sum, and 2' 3-1/2" adds up like a tape](pictures/basics/number_units.svg)

Write a unit straight after a number and PowerWhittle converts it to the field's units, so
you can type sizes as they are written on a plan or a tape:

| Unit | Write it as | Example |
|---|---|---|
| inches | `"` or `in` | `1.25"`, `3/4 in` |
| feet | `'` or `ft` | `2'`, `6ft` |
| millimeters | `mm` | `12mm` |
| centimeters | `cm` | `2.5cm` |
| meters | `m` | `1m + 250mm` |

Curly quotes (″ ′ ” ’), as phones and word processors type them, count the same.

1. Each size is converted to the field's units first: in a millimeter field, `1" + 2` is
   25.4 + 2 = 27.4 mm.
2. Then the formula is worked out in the usual order.
3. A plain number in a `+` or `-` is in the field's units. A plain number next to `*` or `/`
   is a count: `2 * 3"` is two lots of three inches.

**Spaces matter.** Written together is one size; spaces split it into pieces:

- `3-1/2"` is three and a half inches. `1-1/2` with no unit is one and a half.
- `3 - 1/2"` (with spaces) is a sum: three take away a half, 2.5 in.
- `T-1/8"` is T take away an eighth: a letter never starts a mixed number.
- `2' 3-1/2"` (feet, a space, then inches) adds up as a tape reads: 27.5 in. That is the
  only place two pieces side by side add up. Anywhere else, put `*` between them.

The result shown next to the formula is your safety net: if you type `10-1/4` meaning
nine and three quarters, it shows 10.25 before anything is changed.

**Working in other units.** Start a formula with `in|`, `ft|`, `mm|`, `cm|` or `m|` to work
in those units, whatever the field shows. The answer is converted back to the field's units:
`in|1 + 1/2` in a millimeter field is 1.5 in, so 38.1 mm.

Multiplying two sizes together (`1.25" * W`) needs that prefix, because the answer would
otherwise change when the job's units change. The field says *Start with in| or mm| to say
which units to work in*; type `in|1.25" * W` and it works. A setting that is no length, such
as a count, an angle or a percentage, takes no units at all.

## Picking a variable from the list

![Typing a letter opens the list of names under the field](pictures/basics/number_typing.svg)

You don't have to remember the names. There are three ways to the same list of the
material's letters, your document variables, **P** and the units, each with what it is and
what it comes to now:

1. **Type a letter** at the start of a word. The list opens under the field, showing only
   the names that fit. Press **↑** or **↓** to pick one and **Enter** or **Tab** to put it
   in, or click it. **Esc** closes the list and lets you go on typing. Numbers, signs and
   quotes never open it, and units are offered only straight after a number.
2. **Click ƒ** beside the field. The formula builder opens: the formula, what it comes to
   (or, in red, why it can't be worked out), buttons for `+ − × ÷ ( )`, and the whole list.
   Double-click a name, drag it into the formula, or pick it and press **Insert**. Press
   **Use** to put the formula in the field, or **Cancel** (or **Esc**) to leave it as it was.
3. **Right-click the field** and choose **Insert variable…** for the same builder.

![Click ƒ beside a field to build a formula from the list](pictures/basics/number_builder.svg)

The **ƒ** is faint while the field holds a plain number and solid once it holds a formula;
point at it to see the formula. A toolpath field keeps the formula you gave it and follows
when its variables change (see [Document Variables](help:document_variables)).

## When a formula can't be worked out

The field keeps the last number it had, so a slip never sets a setting to nonsense, and a
note under it, in red, says why and how to fix it:

- *No variable called dpeth*: check the spelling, or add it in
  [Document Variables](help:document_variables). A name that isn't a variable is never
  taken as 1.
- *Put \* between 2 and w*: two pieces side by side need a sign between them.
- *This already has units*: `(1" + 2)"` gives a size a second unit.
- *Start with in| or mm|*: see Working in other units above.

## Typing a number or a fraction

What you type counts once you press **Enter**, press **Tab** or click elsewhere, never half
way through: `31.5` stays 31.5 while you type it. Press **Esc** to leave the field as it was.

Every field also takes a fraction, as bit sizes and rulers are written: `1/4` is 0.25, and
`1-1/2` is 1.5. In an inch job, type a 1/4 in bit's diameter just as it is printed on the box.

Some settings boxes, such as the Bit Library's and Machine Configuration's, take numbers
and fractions only, not formulas. They also take `1 1/2`, with a space, for one and a half.

## Millimeters or inches

A number field shows the job's units: **mm** or **in** beside the value. Change the units
for the whole job with **Edit ▸ Units**, or in [Set Up Material](help:setup_material).
Every measurement in the job converts exactly, so nothing changes size. See
[Your first job](help:getting_started).

Not sure what a setting means? Point at its name for a short note about it.
