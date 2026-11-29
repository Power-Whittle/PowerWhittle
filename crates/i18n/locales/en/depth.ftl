# src/app/depth.rs
depth-back-to-the-form-cutting = Back to the form, cutting no deeper than the material
depth-cancel = Cancel
depth-cut-this-deep-anyway-the = Cut this deep anyway: the settings are not changed
depth-ok-makes-the-toolpath-as = OK makes the toolpath as it is set. Cancel goes back to the form, with the cut depth set to the material's thickness.
depth-ok = OK
depth-warning-deeper-than-the-material = Warning: deeper than the material

depth-cuts-into-the-bed = This toolpath is set to cut { $depth } deep, { $past } past the bottom of the { $thickness } thick material, so the bit will cut into the machine bed or spoilboard.

# Under a toolpath's depth field set past the material's bottom; each value comes with its unit.
depth-field-past-material = { $depth } is { $past } deeper than your { $thickness } material, so the bit cuts into the spoilboard or machine bed. Use { $thickness } to cut right through, or check the thickness in Material Setup.
# Under a toolpath's depth field set to exactly the material's thickness.
depth-field-right-through = Cuts right through the { $thickness } material: anything cut out comes loose unless tabs or something else hold it.
