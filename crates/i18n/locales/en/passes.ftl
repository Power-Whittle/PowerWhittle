# src/app/passes.rs
passes-a-thin-last-pass-for = A thin last pass for a clean floor; the passes above it even
passes-click-the-picture-to-add = Click the picture to add a pass or take one away; drag a pass to move it
passes-edit-passes = Edit Passes
passes-edit-passes-2 = Edit Passes…
passes-even-passes-no-deeper-than = Even passes no deeper than the bit's pass depth, as before
passes-from-pass-depth = From Pass Depth
passes-last-pass-thickness = Last Pass Thickness
passes-passes = Passes
passes-see-and-set-each-pass = See and set each pass down to the cut depth
passes-spread-evenly = Spread Evenly
passes-that-many-passes-each-as = That many passes, each as deep as the next
passes-top = Top
# $depth comes with its unit.
passes-depth-in-passes = { $count ->
    [one] Cut Depth { $depth } in { $count } pass
   *[other] Cut Depth { $depth } in { $count } passes
}
# $most comes with its unit.
passes-most-a-pass = This bit cuts at most { $most } a pass (its Pass Depth in the Bit Library), so no pass can go deeper than that below the one above it
# $gap and $most come with their units.
passes-gap-too-deep = One pass here goes { $gap } below the one above it, deeper than the bit's { $most }: add a pass or Spread Evenly
# $gap and $most come with their units.
passes-cannot-take-out = This pass stays: without it the next would go { $gap } deep, more than the bit's { $most } a pass
passes-fewest = { $count ->
    [one] The bit can cut this depth in one pass
   *[other] The bit needs at least { $count } passes for this depth, at its Pass Depth
}
passes-pass-depth = Pass Depth
passes-pass-depth-hint = How deep each pass goes in this toolpath, no deeper than the bit's Pass Depth in the Bit Library. The Passes box follows it
passes-uneven = (uneven)
# $name is the bit just picked.
passes-step-dropped = { $name } cannot cut as deep a pass as this toolpath's Pass Depth, so its passes now follow the bit's own Pass Depth
