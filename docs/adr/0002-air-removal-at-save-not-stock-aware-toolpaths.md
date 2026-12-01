# Air removal at save time, not stock-aware toolpaths

Flat toolpaths plan their passes from the top of the material and know nothing of what the
toolpaths before them cut. To stop them cutting air, we take the air out when the toolpaths
are saved (**Air removal**, `powerwhittle_core::air_removal`): the toolpaths being saved are cut
in list order on the height-grid simulation the checks before cutting already use, and cutting
moves clear of what the earlier ones in that save left (by a margin below and to the side) are
lifted over, or crossed at a fast feed. It runs once, before posting, so every post processor
gets it; the checks before cutting and the Web API check the same result.

We chose this over toolpaths that plan from the material left (a stock model carried between
flat toolpaths), and over a "start from that toolpath's depth" link on each form, because both
make a toolpath depend on others in the list. Saved alone, such a toolpath would take a
full-depth first bite on a fresh board. Air removal only ever counts toolpaths in the same
save, so a toolpath saved alone keeps every pass, and passes planned from the top never bite
deeper than one pass depth. It also needs no form fields and no new stale rules. Rotary jobs
keep their own "what's left" (ADR 0001). Matthew decided it on 2026-11-28.
