---
reviewed: 2026-12-22
see-also: draw_text, notes, dimensions, number_fields, job_setup
---

## Steps

1. Variables are named values kept with the job, such as `depth`, to use in any number box.

   ![Step 1](pictures/document_variables/step-1.png)

2. On the Design page, press **Document Variables** (under Create Vectors).

   ![Step 2](pictures/document_variables/step-2.png)

3. Press **+ Add variable**: give it a name, then a number or a formula such as
   `thickness - 2`. Type the name in any number box to use it, alone or in a sum: `depth`,
   `depth/2` or `depth + 1.5`. Each row shows what it comes to as you type, and the job keeps
   the variables once every row works out.

   ![Step 3](pictures/document_variables/step-3.png)

## A value can be a sum

A value need not be a plain number. It can add, take away, multiply and divide (`+ - * /`,
with brackets), using the material and your other variables, and sizes with units such as
`1/4"` or `3mm` ([Units in a formula](help:number_fields)):

| Name | Value | Comes to, on 18 mm material |
|---|---|---|
| `depth` | `thickness - 2` | 16 |
| `pocket` | `depth / 2` | 8 |
| `margin` | `6` | 6 |
| `inside` | `width - 2 * margin` | the width less 12 |
| `lip` | `1/4"` | 6.35 |

The order of the list does not matter: each one is worked out from those it uses. A value
that uses the material follows it, so after a change to the thickness in Job Setup, `depth`
is 2 less than the new thickness.

Some names are kept for the material, π and the units, so a variable can't have them:
`width`, `height`, `thickness` and `pi`; the letters **T**, **Z**, **W**, **H** and **P**; and the
units `in`, `ft`, `mm`, `cm` and `m`. A name can't have `"` or `'` in it either. Other
letters are free, **I** and **M** included: make variables `X` and `y`, then `Q` as `X + y`
and `A` as `Q + y`. Two variables that use each other (`a` is `b + 1` and `b` is `a * 2`)
can't be worked out, and **Apply** says so, as it does for a name that isn't a variable.

A job saved before these names were kept opens with any such variable renamed: a variable
`T` becomes `T_1`, in every formula that uses it, and the status bar says so. Formulas that
used the old **I** and **M** letters to convert inches and millimeters are rewritten with
units (`2*M` in a millimeter job becomes `2"`), so every one still comes to the same number.

## The Material rows

The top of the list, in gray, shows the names every formula already has: the material's
**thickness**, **width** and **height**, and **pi** (π). Each shows what it comes to now, in
the job's units, and its short letters: `T` or `Z` for thickness, `W` or `X` for width, `H` or
`Y` for height, and `P` for pi. So `Z - 2` is the same as `thickness - 2`. The same names
are in the list that opens from any number box (see
[Picking a variable from the list](help:number_fields)).

These rows can't be changed, renamed or deleted here. Change the material in
[Job Setup](help:job_setup), and the rows, and every variable that uses them, follow at once.

Make a variable named `X` or `Y` and that letter means your variable from then on. The
Material row says so: **also W; X is your variable**.

## When a variable changes

A toolpath box that holds a formula remembers it: the **ƒ** beside the box turns solid, and
pointing at it shows the formula. Change a variable here and every toolpath whose boxes use it
takes the new numbers and is marked to recalculate. Its cuts change only when you press
**Recalculate**, so nothing you have checked changes behind your back. Type a plain number in
a box, or drag it, and the box lets its sum go.

Shapes follow too. Draw a circle, type `DIA1` in its **Radius** box while it is still selected,
and changing `DIA1` here draws the circle again at its new size, where it is now, even if
you moved it. A toolpath cutting it is marked to recalculate. A shape you have resized by
hand, or trimmed or node-edited into something its tool no longer draws, keeps the size you
gave it.

Rules between shapes are kept. A circle held **Equal** to the one that follows, or
**Concentric** with it, follows along. If a rule holds the shape drawn from a variable to
another size (it is **Equal** to a different circle, or **Fixed**), the rule wins: the shape
keeps that size and a note says so. Free the rule and it follows again.

A sum that stops working out (its variable deleted, say) leaves the box at its last number.
Notes are different again:
`{{var.depth}}` in [Notes](help:notes) always shows the value as it is now.
