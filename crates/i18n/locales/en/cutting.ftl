# src/app/cutting.rs
cutting-anticlockwise = Counterclockwise
cutting-back-and-forth-climb-then = Back and forth, climb then conventional: quicker
cutting-clearing-settings = Clearing Settings…
cutting-clockwise = Clockwise
cutting-cutting = Cutting
cutting-cutting-2 = Cutting…
cutting-direction-passes-motion-and-loops = Direction, passes, motion and loops, with a picture of them
cutting-each-loop-cuts-climb = Each loop cuts climb
cutting-each-loop-cuts-conventional = Each loop cuts conventional
cutting-every-cut-climb-a-cleaner = Every cut climb: a cleaner wall, a little longer
cutting-for-a-light-bite-at = Trochoidal loops follow the rows or rings you picked. For a light bite that follows the pocket's shape by itself, pick Adaptive under Clear Pocket.
cutting-for-the-whole-job-the = For the whole job: the light step, the loops, and whether rows and loops keep climb on the way back
cutting-how-wide-each-loop-is = How wide each loop is, of the bit's diameter
cutting-keep-climb = Keep climb
cutting-light-step = Light Step
# Under the Light Step slider: $step is a percent of the bit, $bite and $diameter lengths
# with their unit, $degrees a whole number of degrees.
cutting-light-step-explain = { $step }% of the bit: { $bite } with a { $diameter } bit, about { $degrees }° of its edge in the wood at a time. Adaptive clearing takes this bite; trochoidal loops move on this far. 5 to 15% suits most work.
cutting-loop-width = Loop Width
cutting-loops-turn = Loops Turn
cutting-on-the-way-back = On the Way Back
cutting-trochoidal-loops = Trochoidal Loops
cutting-alternate = Alternate

# The words put into the lines below: which way round, and which kind of cut.
cutting-word-clockwise = clockwise
cutting-word-anticlockwise = counterclockwise
cutting-word-climb = climb
cutting-word-conventional = conventional
# What the cutting choices make, in plain words.
cutting-headline-outside = Cuts round the outside of each shape, going { $way }
cutting-headline-inside = Cuts round the inside of each shape, going { $way }
cutting-headline-on = Cuts along the line itself, going { $way }
cutting-headline-rows = Clears the pocket in rows
cutting-headline-rows-loops = Clears the pocket in rows of small loops
cutting-headline-adaptive = Clears the pocket with a thin, steady bite, then once round the wall
cutting-headline-rings = Clears the pocket in rings, going { $way }
# What each pass does, a line each.
cutting-told-adaptive-spirals = Spirals out from the roomiest spot, cutting { $cut } all the way
cutting-told-adaptive-tighter = Turns tighter where the bite would grow, so corners are cut in thin slices
cutting-told-adaptive-wall = Then once round the wall, { $way }, for a clean edge
cutting-told-rows-keep-climb = Every row cuts { $cut }: the bit comes back through the row it just cut, then steps over along the wall without lifting
cutting-told-rows-alternate = Rows go back and forth, stepping over along the wall without lifting: one row cuts climb, the next conventional
cutting-told-rows-loops = Rows go back and forth, looping on along the wall from one row to the next without lifting
cutting-told-first-part = Pass 1: { $cut }, { $way } round the part
cutting-told-first-hole = Pass 1: { $cut }, { $way } round the hole
cutting-told-first-line = Pass 1: { $cut }, { $way } along the line
cutting-told-first-pocket = Pass 1: { $cut }, { $way } round the pocket
cutting-told-second-loops = Pass 2: back the other way, { $way }, its loops still turning the same way; and so on
cutting-told-second = Pass 2: back the other way, { $cut }, { $way }; and so on
cutting-told-rings-outline-in = Rings from the outline in: they cut { $cut }
cutting-told-rings-alternate = Rings middle out ({ $first }), then outline in ({ $then }), pass by pass
cutting-told-rings-middle-out = Rings from the middle out: they cut { $cut }
cutting-told-loops = In loops turning { $way }: each loop cuts { $cut }
# A profile's side, said under its form.
cutting-side-inside = Cuts a hole: the bit goes round the inside of each shape, so the hole is the size drawn.
cutting-side-on = Follows the line: the middle of the bit runs along it, so the cut is as wide as the bit. Use it for open lines and grooves.
cutting-side-outside = Cuts a part out: the bit goes round the outside of each shape, so the part is the size drawn.
# The job's Clearing Settings in a line.
cutting-this-job-keeps-climb = This job: light step { $step }% ({ $bite } with this bit), keeps climb on the way back
cutting-this-job-alternates = This job: light step { $step }% ({ $bite } with this bit), alternates climb and conventional
cutting-loops-said = Loops { $across } across, each { $on } on; the cutter { $cutter }
# The choices in the Cutting window.
cutting-choice-direction = Direction
cutting-choice-climb = Climb
    .tooltip = The cutter's edge meets the material head on: clockwise round a part or along a closed line (an open line runs the way it was drawn)
cutting-choice-conventional = Conventional
    .tooltip = The other way round
cutting-choice-passes = Passes
cutting-choice-single-direction = Single direction
    .tooltip = Every pass the direction's way
cutting-choice-both-directions = Both directions
    .tooltip = Each pass back the way the last came
cutting-choice-rings = Rings
cutting-choice-middle-out = From the middle out
    .tooltip = Cut the direction chosen
cutting-choice-outline-in = From the outline in
    .tooltip = Cut the other direction
cutting-choice-alternate = Alternate
    .tooltip = Middle out, then outline in, pass by pass
cutting-choice-motion = Motion
cutting-choice-straight = Straight
    .tooltip = Along the path, the cutter's whole side cutting
cutting-choice-trochoidal = Trochoidal
    .tooltip = In small loops, a sliver of the edge cutting
# What an Auto pocket picked, said under its Clear Pocket in place of the Cutting picture.
cutting-auto-headline = Auto clears the pocket with a thin, steady bite, then once round the wall
cutting-auto-bite = The bit bites { $bite } into the wood at a time, never its full width, even in corners
cutting-auto-passes = { $passes ->
    [one] One pass, { $depth } deep
   *[other] { $passes } passes, { $depth } deep each
}
cutting-auto-feed = Feed { $feed }, faster than a full-width cut because each tooth takes a thinner chip
cutting-auto-manual = Pick Manual under Clearing to choose the pattern, motion and passes yourself
