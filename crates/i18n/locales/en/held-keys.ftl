# What holding Ctrl, Alt or Shift does where the pointer is, in the status bar while they
# are held. { $keys } is the keys, as a shortcut writes them (Alt, Ctrl+Alt…).

held-keys-from-centre = { $keys }+drag: draw it out from its centre
held-keys-square = { $keys }+drag: keep its sides equal
held-keys-square-from-centre = { $keys }+drag: from its centre, sides equal
held-keys-snap-flip = { $keys }+click or drag: snapping off while held (on, if it is off)
held-keys-text-apart = { $keys }+click between letters or lines: move them apart
held-keys-text-more = { $keys }+click between letters or lines: move them by more
held-keys-text-every-pair = { $keys }+click between letters: every pair in the block
held-keys-scale-centre = { $keys }+drag: size it about its centre
held-keys-scale-proportion = { $keys }+drag: size it in proportion
# { $step } is the angle in degrees.
held-keys-rotate-step = { $keys }+drag: turn it in steps of { $step }°
held-keys-handle-alone = { $keys }+drag: move this side of the handle alone
held-keys-handle-step = { $keys }+drag: turn the handle in steps of { $step }°
held-keys-span-alone = { $keys }+drag: bend this span alone, the handles across its nodes staying put
held-keys-move-axis = { $keys }+drag: move it straight across or up and down
