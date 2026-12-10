---
reviewed: 2026-12-09
see-also: settings, tool_database, stepover, check_spindle_range, check_makers_figures, job_setup, layer_properties
---

# Feeds and speeds by material

Name the material you are cutting, and PowerWhittle works out how fast each bit should spin
(the **spindle speed**, rpm) and move (the **feed**, mm/min), and how deep each pass may go.
You do not need to know the sums: pick the bit, pick the material, and the toolpath starts
from safe numbers.

## Steps

1. Tell PowerWhittle about your spindle, once. Open **Machine ▸ Machine Configuration**. Under
   **Limits**, fill in the **Spindle** slowest and fastest speeds, the **Spindle power** (kW;
   the horsepower shows beside it) and the **Rated speed** (the speed it gives full power
   at). Leave any you do not know at 0: PowerWhittle then assumes 10,000 to 24,000 rpm and a
   small 0.5 kW spindle, and says so.
2. Give each bit its **Chip Load** in the [Bit Library](help:tool_database): the bit maker's
   figure for wood, usually on their website (for example 0.05 mm for a 1/8" two-flute bit,
   0.1 mm for a 1/4"). Left empty, the bit's own feed and speed decide it.
3. Name the material for the whole job ([Job Setup](help:job_setup) ▸ Material). A layer cut
   from something else names its own (**Layer Properties ▸ Material**).
4. Pick the bit in a toolpath's form. Its feed, spindle speed and depth per pass come from the
   material, rounded down to whole numbers, and its plunge rate comes down with the feed
   (never above the bit's own). Feeds you typed for that very material in the Bit Library
   win over the worked-out ones.

## What it works out, step by step

1. **Surface speed.** Each material has a surface speed: how fast the bit's edge may rush
   through it, in metres per minute (feet per minute in an inch job). A material that gives
   none takes one from its class, placed between the class's softest and hardest by its
   hardness (halfway when its hardness is not known).
2. **Spindle speed** = 1000 × surface speed ÷ (π × the bit's diameter in mm), or in inches
   12 × surface speed ÷ (π × its diameter). A small bit spins faster than a big one for the
   same material. It is kept between your spindle's slowest and fastest.
3. **Chip load** = the bit's target × the material's **chip factor** × any nudge from your own
   cuts (below), kept between the bit's **Thinnest** and **Thickest**. Like the target, those
   two are for wood and scale with the chip factor: a metal that takes a third of the wood
   chip gets a third of the range.
4. **Chip thinning.** With a stepover under half the bit's width, the bit only grazes the
   wall and takes a thinner chip than it is fed for. For now every cut is worked out as a
   full-width cut, the safe case for profiles, V-carving and engraving, so the feed is not
   raised for a narrow stepover. See [what stepover is](help:stepover).
5. **Feed** = spindle speed × flutes × chip. If that is faster than your machine's slower of
   its X and Y max rates, the spindle slows instead, to keep the chip load.
6. **Safety margin.** The spindle speed comes down 3%, the feed kept, so a slight error leans
   toward a thicker chip, which cuts cool, never a thinner one, which rubs and burns.
7. **Power.** The cut's need (depth × the bit's full width × feed × the material's cutting energy) is
   compared with your spindle's power at that speed. If it needs more, the depth per pass
   comes down and you get more passes; feed and chip load stay. This seldom happens in wood.

A feed is never borrowed from another material: each material is worked out on its own.

## Materials and classes

The **Materials Library** (Bit Library ▸ **Materials Library…**) holds four classes, each
listed softest first:

- **Wood**, by Janka hardness (newtons, or pounds in an inch job): from balsa to ironwood.
- **Metals**: only the soft ones a router can cut, aluminium, brass and copper (Brinell).
- **Plastics**, by Shore D: HDPE, PETG, ABS, nylon, PLA, polycarbonate, acrylic.
- **Composites**: HDU foam, MDF, phenolic, fibreglass (G10), carbon fibre.

Click a material to set its **Hardness**, **Surface speed**, **Chip factor** and **Cutting
energy**. A greyed number comes from its class: type over it to give the material its own,
and press ↺ to hand it back. Click a class to set its **Class defaults**: the surface speed
and cutting energy at its softest and hardest. **New Material** adds your own material to
the class picked; it needs only a name.

The window shows the open job's units, so in a metric job type surface speeds in m/min. A
maker's chart in feet per minute (SFM) × 0.305 gives m/min: 900 SFM is 274 m/min.

The starter numbers are samples that lean slow, not measured data, and the wood cutting
energies especially are guesses. Change any of them to suit your bits and stock.

## Which material a toolpath cuts

Name the board once, in [Job Setup](help:job_setup) ▸ Material: every layer uses it, and so
does a toolpath over the 3D model. A layer cut from something else names its own in
[Layer Properties](help:layer_properties). Across layers of different materials a toolpath
takes the slowest of them. A layer that names a class (Wood) cuts as that class's slowest
material; an old class name (Hardwoods, Acrylics) cuts as the class it became.

With Job Setup left empty, a vector on a layer that names no material keeps the bit's own
feed and speed. Those may be **faster** than the material can take, so name it. A job where
nothing names a material keeps the Bit Library's active material, as before.

## Try a bit and a material

**Edit ▸ Options ▸ Feeds and Speeds** shows what any bit cuts any material with, a bar for
each material to compare them, and which material the numbers are for. All the numbers above
can be changed there too: see [Changing settings](help:settings).

## The safe zone chart

On the same page, a chart shows the feed across and the spindle speed up. Each dot is a
material; click one to try it.

![Feeds and Speeds with the safe zone for a 1/4 in bit in hard maple, the woods as dots along the target chip load](pictures/options-feeds.png)

- **The hatched zone** is where the chips are the right size for the material tried, at a
  speed and feed your machine can reach. Above and left of it the chips are too thin, which
  rubs and burns. Below and right of it they are too thick, which can break the bit.
- **The line of long and short dashes** is the bit's target chip load in that material. The zone's sides are the
  bit's **Thinnest** and **Thickest**.
- **A hollow dot** has no surface speed of its own: its hardness places it in its class.
- **The small square** under the material tried is where the safety margin leaves it: what the
  toolpath gets.
- **The dotted line**, when it shows, is where the spindle runs out of power at the bit's depth
  per pass. Right of it, each pass is made shallower.

The zone is for one material. Another may take thicker or thinner chips, so its dot can sit
outside: click it to see its own zone. What is too far off to show, such as the machine's
fastest feed, is said under the chart.

## A bit's nudges

A bit can keep a nudge for each material, which raises or lowers its chip load for that
material only. The Bit Library's **Chip Load** section lists them, with **Undo** to take
back the last one.

## Changed from earlier versions

There used to be six classes, and a bit could keep a feed range for a whole class. A
Materials Library saved then is made over the first time it loads: your own materials move
into the four classes (Softwoods and Hardwoods into Wood, Acrylics into Plastics, Soft Metals
into Metals), and a hardness on a scale the new class does not use is cleared. Steel,
titanium and other hard metals have no class now: they are kept in the file but not shown,
and a layer naming one cuts with the bit's own feeds. A bit's old class ranges are kept in
its file but no longer used.
