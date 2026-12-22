//! The later tips, after [`super::FIRST`]: the ones that make the work quicker, safer or easier
//! to find.

use super::super::{Area, Tip, icon, scene, tool};
use crate::options::WindowLayout;

/// Every tip after [`super::FIRST`], in the order startup shows them.
pub(super) const LATER: &[Tip] = &[
    tool(
        "texture_area",
        Area::Modelling,
        "texture_area",
        "**Create Texture Area** tiles a component over a shape, with gaps, shifts and mirrored \
         tiles, for a repeating 3D texture such as scales or studs.",
    ),
    tool(
        "ornament",
        Area::Modelling,
        "ornament",
        "**Ornament** carves a design you generated round the edge of a shape, or across its \
         inside. It keeps the design's shape and fits whole repeats, so the ends meet.",
    ),
    tool(
        "decorative_relief",
        Area::Modelling,
        "decorative_relief",
        "**Create Decorative Relief** fills a shape with carved 3D scrolls. Set **Finishing bit** \
         to the ball nose you will use, and nothing in it is finer than that bit can carve.",
    ),
    tool(
        "create_component_from_bitmap",
        Area::Modelling,
        "create_component_from_bitmap",
        "**Create Component from Bitmap** turns a picture's tones into heights, white high or \
         black high: a quick relief from a drawing or a depth map.",
    ),
    tool(
        "relief_from_photo_relief_photo",
        Area::Modelling,
        "relief_from_photo",
        "In **Relief from Photo**, tick **Only what the bit can carve** to see the relief as your \
         bit will really cut it, with grooves too narrow for it filled in.",
    ),
    tool(
        "add_draft",
        Area::Modelling,
        "add_draft",
        "Making a mould? **Add Draft to Model** leans every wall steeper than the draft angle, so \
         the cast comes out cleanly.",
    ),
    tool(
        "export_as_stl",
        Area::Modelling,
        "export_as_stl",
        "**Export Model as STL** saves the 3D model for a 3D printer, so you can print a small \
         test before carving the real thing.",
    ),
    tool(
        "export_as_3d_clipart",
        Area::Modelling,
        "export_as_3d_clipart",
        "Made a 3D part you will want again? **Export Model as 3D Clipart** saves it, to drop \
         into other jobs from the Library.",
    ),
    tool(
        "reset_inside_selected_vectors",
        Area::Modelling,
        "reset_inside_selected_vectors",
        "**Reset Inside Selected Vectors** flattens the model back to its base inside a selected \
         shape: room cleared for a name or a logo.",
    ),
    tool(
        "job_setup",
        Area::Modelling,
        "job_setup",
        "**Job Setup**'s **Modeling Resolution** sets how finely 3D shapes are worked out. \
         Standard suits most work; High is about three times slower, Highest slower still.",
    ),
    icon(
        "preview_toolpaths",
        Area::Toolpaths,
        "toolpaths/preview_toolpaths.png",
        "The Toolpaths page runs in the order a job goes: **Create** a toolpath, **Preview** it, \
         **Analyse** it for problems, then **Output** the file your machine runs.",
        "toolpaths",
    ),
    icon(
        "side_outside",
        Area::Toolpaths,
        "toolpaths/side_outside.png",
        "In **Profile Toolpath**, **Outside** cuts a part out, **Inside** cuts a hole and **On \
         the Line** follows the line. Pick the wrong one and the part comes out a bit's width too \
         small or too big.",
        "profile_toolpath",
    ),
    tool(
        "profile_toolpath",
        Area::Toolpaths,
        "profile_toolpath",
        "Profile's **Allowance Offset** leaves a part a little bigger (positive), to trim later \
         or sand to fit, or cuts into it (negative) for a looser fit.",
    ),
    icon(
        "side_inside",
        Area::Toolpaths,
        "toolpaths/side_inside.png",
        "Tick **Add tabs to toolpath** on a Profile: small bridges hold the part in place on the \
         last pass, so it can't come loose and be caught by the bit. Cut them off afterwards.",
        "profile_toolpath",
    ),
    icon(
        "depth_profile",
        Area::Toolpaths,
        "diagrams/depth_profile.svg",
        "Tab sizes can come from the bit: as thick as its pass depth (at most half the cut) and \
         twice as long, so a 1/4\" bit taking 1/4\" passes leaves 1/2\" x 1/4\" tabs.",
        "profile_toolpath",
    ),
    icon(
        "cut_climb_outside",
        Area::Toolpaths,
        "toolpaths/cut_climb_outside.png",
        "Want tabs in exact places? Set the tabs to **Where clicked**, then, with the form open, \
         click a vector in the 2D view to add a tab there, and click a tab to take it off.",
        "profile_toolpath",
    ),
    icon(
        "passes_one",
        Area::Toolpaths,
        "toolpaths/passes_one.png",
        "**3D Tabs** rise to the tab's thickness and down the other side without stopping, while \
         **2D Tabs** go up, across and down again.",
        "profile_toolpath",
    ),
    icon(
        "cut_conventional_outside",
        Area::Toolpaths,
        "toolpaths/cut_conventional_outside.png",
        "A Profile always cuts the shapes inside others first, so a part stays held by the board \
         round it for as long as it can.",
        "profile_toolpath",
    ),
    icon(
        "motion_trochoidal",
        Area::Toolpaths,
        "toolpaths/motion_trochoidal.png",
        "Every Profile and Pocket has **Entry…**: the bit goes down in a **Helix**, a \
         **Zig-zag**, a **Ramp** or **Straight down**. Straight down is quickest but hardest on \
         the bit, and only for bits that cut at their centre.",
        "pocket_toolpath",
    ),
    icon(
        "loops_anticlockwise",
        Area::Toolpaths,
        "toolpaths/loops_anticlockwise.png",
        "An entry fits the room it has: a helix gets smaller in a tight spot, then turns into a \
         zig-zag. Only where there is no room at all does it go straight down, and the checks \
         before cutting say where.",
        "pocket_toolpath",
    ),
    icon(
        "engraving",
        Area::Toolpaths,
        "toolpaths/engraving.png",
        "A V-Carve never goes down in a helix, which would carve outside the groove: the bit \
         slides in along the groove's own centre line instead.",
        "vcarve_engrave_toolpath",
    ),
    tool(
        "pocket_toolpath",
        Area::Toolpaths,
        "pocket_toolpath",
        "**Pocket Toolpath** clears in **Offset** rings, **Raster** lines or **Adaptive**, which \
         keeps a thin, steady bite so the bit never cuts its full width in a corner.",
    ),
    icon(
        "adaptive_channel",
        Area::Toolpaths,
        "diagrams/adaptive_channel.svg",
        "With **Adaptive** clearing the bit takes only a thin bite everywhere, so it can go a \
         full pass deep with confidence: gentler on the bit and on the machine.",
        "pocket_toolpath",
    ),
    icon(
        "light_step",
        Area::Toolpaths,
        "diagrams/light_step.svg",
        "**Toolpaths ▸ Clearing Settings** sets adaptive clearing's **Light Step**, the bite it \
         takes. 5 to 15% of the bit suits most work.",
        "pocket_toolpath",
    ),
    icon(
        "passes_both",
        Area::Toolpaths,
        "toolpaths/passes_both.png",
        "**Clearing Settings ▸ On the Way Back**: **Keep climb** cuts every row climb, for a \
         cleaner wall; **Alternate** cuts back and forth, which is quicker.",
        "pocket_toolpath",
    ),
    icon(
        "edge_pass",
        Area::Toolpaths,
        "diagrams/edge_pass.svg",
        "Pocket's **Leave for Edge Pass** stops the clearing just short of the wall, then one \
         thin, even skim takes it off, for a straighter, cleaner wall.",
        "pocket_toolpath",
    ),
    icon(
        "rings_outline_in",
        Area::Toolpaths,
        "toolpaths/rings_outline_in.png",
        "Tick Pocket's **Edge Pass at Full Depth** and the wall is finished in one pass at the \
         full depth, with no lines between passes, where the bit's flutes reach that deep.",
        "pocket_toolpath",
    ),
    tool(
        "vcarve_engrave_toolpath",
        Area::Toolpaths,
        "vcarve_engrave_toolpath",
        "V-Carve's **Carve** setting: **Fill** carves the whole shape as deep as its width needs; \
         **Inside**, **On the Line** and **Outside** carve a groove of the depth you set.",
    ),
    icon(
        "depth_vcarve",
        Area::Toolpaths,
        "diagrams/depth_vcarve.svg",
        "Big letters V-carved deep take ages with a V-bit alone. Set a **Flat depth** and add an \
         end mill under **Clearance Bits**: it clears the flat bottom first, and the V-bit cuts \
         only what is left.",
        "vcarve_engrave_toolpath",
    ),
    tool(
        "vcarve_inlay_toolpath",
        Area::Toolpaths,
        "vcarve_inlay_toolpath",
        "**V-Carve Inlay Toolpath** makes a pocket and a plug that fit together. The plug goes on \
         a sheet of its own, called Inlay plug, as it is cut from a second board.",
    ),
    icon(
        "vcarve_inlay_fit",
        Area::Toolpaths,
        "diagrams/vcarve_inlay_fit.svg",
        "In a V-Carve Inlay, the **Glue gap** is the room left between the top of the plug and \
         the bottom of the pocket once fitted.",
        "vcarve_inlay_toolpath",
    ),
    tool(
        "inlay_toolpath",
        Area::Toolpaths,
        "inlay_toolpath",
        "**Inlay Toolpath** rounds every corner to the bit's radius first, so the part's outside \
         corners match the cavity's, which a round bit can't cut sharp.",
    ),
    tool(
        "drilling_toolpath",
        Area::Toolpaths,
        "drilling_toolpath",
        "**Drilling Toolpath** drills straight down at the centre of each shape picked, with the \
         bit you choose: you make sure the right drill is in the chuck.",
    ),
    icon(
        "depth_drill",
        Area::Toolpaths,
        "diagrams/depth_drill.svg",
        "**Use Peck Drilling** drills a pass depth at a time, rising between pecks, which suits \
         deep holes better than one long plunge.",
        "drilling_toolpath",
    ),
    tool(
        "chamfer_toolpath",
        Area::Toolpaths,
        "chamfer_toolpath",
        "**Chamfer Toolpath** cuts a sloped edge with a V-bit's side: a 90° V-bit cuts a 45° \
         chamfer.",
    ),
    tool(
        "fluting_toolpath",
        Area::Toolpaths,
        "fluting_toolpath",
        "**Fluting Toolpath** ramps the depth along each line so the cut tapers in and out, for \
         decorative flutes on columns and panels.",
    ),
    tool(
        "prism_toolpath",
        Area::Toolpaths,
        "prism_toolpath",
        "**Prism Carving** runs a V-bit round each shape deep enough to leave it standing as a \
         raised, ridged bevel, like chiselled letters.",
    ),
    tool(
        "surfacing_toolpath",
        Area::Toolpaths,
        "surfacing_toolpath",
        "New spoilboard or a cupped board? **Surfacing Toolpath** flattens it with a wide bit, \
         always going down beside the work and feeding in from the side, as a surfacing bit must \
         never plunge.",
    ),
    tool(
        "quick_engrave_toolpath",
        Area::Toolpaths,
        "quick_engrave_toolpath",
        "**Quick Engrave** (**Ctrl+Q**, except on a Mac) marks lines at a shallow depth, or fills \
         shapes with hatching: the quickest way to put a name or a mark on a part.",
    ),
    tool(
        "texture_toolpath",
        Area::Toolpaths,
        "texture_toolpath",
        "**Texture Toolpath** cuts rows of shallow scallops of random depth and length for a \
         hand-tooled finish. Change its **Seed** for another random pattern.",
    ),
    tool(
        "keyhole_toolpath",
        Area::Toolpaths,
        "keyhole_toolpath",
        "**Keyhole Toolpath** cuts hanging slots in the back of a sign with a keyhole cutter. \
         **Create preview vectors** draws how the slots will look.",
    ),
    tool(
        "thread_milling_toolpath",
        Area::Toolpaths,
        "thread_milling_toolpath",
        "**Thread Milling Toolpath** cuts a thread inside a hole or round a post. Tick **Create \
         Circles for Internal Threads** for circles to pocket the hole out first.",
    ),
    tool(
        "drag_knife_toolpath",
        Area::Toolpaths,
        "drag_knife_toolpath",
        "A drag knife needs a flat surface: make **Drag Knife Toolpath** the first toolpath, or \
         put it straight after a Surfacing toolpath.",
    ),
    tool(
        "3d_roughing_toolpath",
        Area::Toolpaths,
        "3d_roughing_toolpath",
        "Carving a 3D model? Rough it first with **3D Roughing Toolpath**, which leaves an \
         **Allowance**, then finish with **3D Finishing Toolpath** and a ball nose.",
    ),
    tool(
        "3d_finishing_toolpath",
        Area::Toolpaths,
        "3d_finishing_toolpath",
        "**3D Finishing Toolpath** can take several bits at once: each later bit cuts only what \
         the ones before it left (rest machining).",
    ),
    tool(
        "3d_pencil_toolpath",
        Area::Toolpaths,
        "3d_pencil_toolpath",
        "After a 3D finish, **3D Pencil Toolpath** runs a smaller ball nose along only the \
         valleys and inside corners the big bit could not reach: minutes, not hours.",
    ),
    icon(
        "3d_finishing_toolpath_3d_pencil",
        Area::Toolpaths,
        "toolpaths/3d_finishing_toolpath.png",
        "For a 3D Pencil toolpath, pick a ball nose about half the size of the finishing bit: a 3 \
         mm ball after a 6 mm one, or 1/16\" after 1/8\".",
        "3d_pencil_toolpath",
    ),
    icon(
        "fluting_toolpath_profile_pocket",
        Area::Toolpaths,
        "toolpaths/fluting_toolpath.png",
        "Profile, Pocket, V-Carve, Fluting and more can **Project toolpath onto 3D Model**, \
         cutting their depth below the model's surface: lettering on a dome, say.",
        "toolpaths",
    ),
    tool(
        "keep_out_zones",
        Area::Toolpaths,
        "keep_out_zones",
        "Clamps on the board? **Keep-Out Zones** marks areas a bit must not pass over, such as \
         round each clamp. A toolpath that would cut into one is not made, unless Options let it \
         be clipped.",
    ),
    icon(
        "tool_database_renaming_bit",
        Area::Toolpaths,
        "common/tool_database.png",
        "Renaming a bit in the **Bit Library** renames it in this job's toolpaths too, and in \
         other jobs when they open.",
        "tool_database",
    ),
    tool(
        "save_selected_toolpath_as_template",
        Area::Toolpaths,
        "save_selected_toolpath_as_template",
        "Make the same cuts often? **Save Toolpath as Template** keeps a toolpath's settings and \
         bits, and **Load Toolpath Template** adds them to another job, ready to pick vectors and \
         calculate.",
    ),
    tool(
        "merged_toolpath",
        Area::Toolpaths,
        "merged_toolpath",
        "**Merge Visible Toolpaths** joins toolpaths that use the same bit into one, in whichever \
         order leaves the least travelling between cuts.",
    ),
    tool(
        "array_copy_toolpath",
        Area::Toolpaths,
        "array_copy_toolpath",
        "Cutting the same part many times? Make its toolpaths once, then **Array Copy Toolpath** \
         copies them in a grid, and recalculating copies them again.",
    ),
    tool(
        "toolpath_tiling",
        Area::Toolpaths,
        "toolpath_tiling",
        "Job bigger than your machine? **Toolpath Tiling** splits the toolpaths into tiles, a \
         file each, and says in red when a tile is bigger than the machine's bed.",
    ),
    tool(
        "laser_cut_fill_toolpath",
        Area::Toolpaths,
        "laser_cut_fill_toolpath",
        "**Laser Cut / Fill** keeps the laser off while it comes down to the surface, so no dot \
         is burned where a line starts.",
    ),
    tool(
        "laser_picture_toolpath",
        Area::Toolpaths,
        "laser_picture_toolpath",
        "Tick **Dither image** in **Laser Picture** and the laser switches full on and off to \
         give a photo's tones: for materials that either burn or don't.",
    ),
    tool(
        "laser_cut_fill_toolpath_laser_machine",
        Area::Toolpaths,
        "laser_cut_fill_toolpath",
        "Have a laser on your machine? Tick **Laser fitted** in **Machine ▸ Machine \
         Configuration** and the **Laser** toolpaths show on the Toolpaths page.",
    ),
    tool(
        "photo_vcarve_toolpath",
        Area::Toolpaths,
        "photo_vcarve_toolpath",
        "**Photo V-Carve Toolpath** carves a photo with nothing but a V-bit, as grooves that are \
         deeper, and so wider, where the picture is darker.",
    ),
    tool(
        "rounding_toolpath",
        Area::Toolpaths,
        "rounding_toolpath",
        "On a rotary job, **Rounding Toolpath** turns a square or round blank down to the job's \
         diameter first, ready for the carving.",
    ),
    tool(
        "rotary_roughing_toolpath",
        Area::Toolpaths,
        "rotary_roughing_toolpath",
        "On a rotary job, **Rotary Roughing** takes the bulk off a level at a time, and cuts only \
         what the toolpaths above it in the list leave.",
    ),
    tool(
        "rotary_finishing_toolpath",
        Area::Toolpaths,
        "rotary_finishing_toolpath",
        "On a rotary job, **Rotary Finishing** keeps the bit on the model all the way round, and \
         with **Off centre** the side of the ball cuts, not its slow tip, for a cleaner finish.",
    ),
    tool(
        "rotary_locked_angles_toolpath",
        Area::Toolpaths,
        "rotary_locked_angles_toolpath",
        "On a rotary job, **Rotary Locked Angles** holds A still at the angles that reach the \
         most, one after another, and stops when nothing worth another is left: four for a \
         square part.",
    ),
    tool(
        "rotary_details_toolpath",
        Area::Toolpaths,
        "rotary_details_toolpath",
        "On a rotary job, **Rotary Details** runs a smaller bit after the finish, only where \
         the bigger bits before it could not reach.",
    ),
    tool(
        "rotary_machining_toolpath",
        Area::Toolpaths,
        "rotary_machining_toolpath",
        "On a rotary job, **4-Axis Rotary Machining** finishes the model ring by ring all the \
         way round, worked out round the turning axis itself so a bit cutting deep never \
         catches the part beside it.",
    ),
    tool(
        "rotary_lathe_toolpath",
        Area::Toolpaths,
        "rotary_lathe_toolpath",
        "On a rotary job, **Rotary Lathe** spins the material like a lathe: face an end flat, \
         turn the part round to its outline, or part it off, leaving a small stub to hold it.",
    ),
    tool(
        "materials",
        Area::Cutting,
        "materials",
        "In the preview, each toolpath cuts in the colour of the swatch beside it in the toolpath \
         list, so you can see which toolpath cut what. **Toolpaths ▸ Preview Colors** sets how.",
    ),
    icon(
        "preview_toolpaths_want_preview",
        Area::Cutting,
        "toolpaths/preview_toolpaths.png",
        "Want a preview straight away? Turn off **Toolpaths ▸ Toolpath Drawing ▸ Animate \
         Preview** and it shows all at once instead of cutting step by step.",
        "toolpaths",
    ),
    icon(
        "zoom_box",
        Area::Cutting,
        "view/zoom_box.png",
        "Small, fine carving looks rough in the preview? **Toolpaths ▸ Toolpath Drawing ▸ Preview \
         Simulation Quality** draws it finer, from High (twice as slow) up to Maximum.",
        "toolpaths",
    ),
    icon(
        "2d_toolpath_drawing_on",
        Area::Cutting,
        "view/2d_toolpath_drawing_on.png",
        "**Toolpaths ▸ Toolpath Drawing ▸ Draw Rapid Moves** shows the fast moves the bit makes \
         above the material between cuts, so you can see where it travels.",
        "toolpaths",
    ),
    icon(
        "3d_view_create_component",
        Area::Cutting,
        "view/3d_view.png",
        "**Create Component from Toolpath Preview**, on the Model menu, turns what the preview \
         cut into a 3D component, to carve on or use again.",
        "toolpaths",
    ),
    tool(
        "save_toolpaths",
        Area::Cutting,
        "save_toolpaths",
        "**View G-code** in Save Toolpaths shows the file it would write, to read or copy, \
         without saving anything.",
    ),
    icon(
        "hide_toolpaths",
        Area::Cutting,
        "toolpaths/hide_toolpaths.png",
        "Save Toolpaths can put every shown (ticked) toolpath in one file, or each in a file of \
         its own: untick any you don't want in this file.",
        "save_toolpaths",
    ),
    icon(
        "single_sided_job",
        Area::Cutting,
        "job_setup/single_sided_job.png",
        "No tool changer? Save Toolpaths can write a file for each bit in turn, so you change \
         bits by hand between files: the safest way without one.",
        "save_toolpaths",
    ),
    icon(
        "open_folder",
        Area::Cutting,
        "file/open_folder.png",
        "Can this computer see your machine's card or shared folder? **Send to Machine** in Save \
         Toolpaths saves the files straight into it. Set the folder in **Machine ▸ Machine \
         Configuration**.",
        "save_toolpaths",
    ),
    icon(
        "open",
        Area::Cutting,
        "common/open.png",
        "**Machine ▸ Machine Files** shows what is on the machine's card or shared folder, to \
         upload, rename or delete files without walking over to the machine.",
        "save_toolpaths",
    ),
    icon(
        "save_toolpaths_saving_where",
        Area::Cutting,
        "toolpaths/save_toolpaths.png",
        "Saving where an earlier save left G-code? It can replace the old files, numbered ones \
         too so none is run by mistake, or archive them. **Edit ▸ Options ▸ Confirmation \
         Choices** sets which.",
        "save_toolpaths",
    ),
    tool(
        "import_toolpaths_file",
        Area::Cutting,
        "import_toolpaths_file",
        "Got a G-code file from somewhere else? **Import Toolpaths (G-code)** reads it back in, \
         so you can preview and check it before it runs.",
    ),
    icon(
        "recalculate_toolpath_toolpaths_recalculate",
        Area::Cutting,
        "toolpaths/recalculate_toolpath.png",
        "**Toolpaths ▸ Recalculate All Toolpaths** brings every out-of-date toolpath, marked ⚠ in \
         the list, up to date in one go.",
        "toolpaths",
    ),
    icon(
        "save_toolpaths_too_many",
        Area::Cutting,
        "toolpaths/save_toolpaths.png",
        "Too many post-processors to find yours? **Machine ▸ Post-Processor Management** has \
         filters: tick **mm** or **inch**, **Arcs**, **Straight** or **Rotary (A)**, pick your \
         controller, or type part of a name. They start from your machine each time.",
        "post_processor_management",
    ),
    tool(
        "cut_list",
        Area::Cutting,
        "cut_list",
        "**Save Cut List** writes the job's parts and their sizes as a spreadsheet (CSV), to \
         check against your boards before you cut.",
    ),
    tool(
        "create_job_sheet",
        Area::Cutting,
        "create_job_sheet",
        "**Gadgets ▸ Job Sheet Editor** chooses what the job sheet shows: the job, its bits \
         and its toolpaths.",
    ),
    icon(
        "github_link",
        Area::Program,
        "file/github_link.png",
        "An update is one click: **Install Now** downloads it, checks it is genuine, installs it \
         and reopens PowerWhittle on your job, asking you to save first.",
        "updates",
    ),
    icon(
        "recalculate_toolpath_skip_version",
        Area::Program,
        "toolpaths/recalculate_toolpath.png",
        "**Skip This Version** stops PowerWhittle offering that update when it starts. A newer one \
         is still offered, and **Help ▸ Check for Updates** still finds it.",
        "updates",
    ),
    icon(
        "save",
        Area::Program,
        "common/save.png",
        "Updates never touch your jobs, settings, bits or machines, and nothing is downloaded \
         until you press **Install Now**.",
        "updates",
    ),
    icon(
        "interface_layout",
        Area::Program,
        "view/interface_layout.png",
        "**Edit ▸ Options ▸ Web API** lets a script or program drive PowerWhittle. It is off until \
         you turn it on, and every step it takes shows in the window and can be undone.",
        "web_api",
    ),
    icon(
        "notes_web_api",
        Area::Program,
        "file/notes.png",
        "With the Web API on, **Open Docs Page** in Options lists every call and tool, ready to \
         try in your web browser, and works without the internet.",
        "web_api",
    ),
    icon(
        "2d_view",
        Area::Program,
        "view/2d_view.png",
        "While the Web API is on, the status bar shows green **WEB API Running**, or red if it \
         could not start: point at it to see why.",
        "web_api",
    ),
    icon(
        "zoom_box_remember_where",
        Area::Program,
        "zoom_box",
        "Can't remember where a tool lives? Press **Ctrl+K** for **Find Tool**, type part of its \
         name, and press Enter to open the first match.",
        "find_tool",
    ),
    scene(
        "four_layouts",
        Area::Program,
        "tips/four_layouts.svg",
        "PowerWhittle can arrange its window four ways: **Ribbon**, **Rail**, **Canvas** or \
         **Classic**. Press **Window Layout** (under 2D View Control) to see each and pick \
         one. Every tool is in every layout.",
        "interface_layout",
    ),
    scene(
        "canvas_layout",
        Area::Program,
        "tips/canvas_layout.svg",
        "Want more room to draw? The **Canvas** layout gives the drawing the whole window: the \
         tools float in a small palette at the left and open as you point at them, and the \
         open form floats on the right. Press **Try Canvas** to switch, and **Window \
         Layout** to switch back.",
        "layout_canvas",
    )
    .tries(WindowLayout::Canvas)
    .weighted(5),
    icon(
        "materials_appearance",
        Area::Program,
        "common/materials_appearance.png",
        "Find vectors and toolpaths hard to tell apart? **Edit ▸ Options ▸ Appearance** has \
         color-blind friendly colours, or pick your own.",
        "colors_on_screen",
    ),
    icon(
        "materials_appearance_changes_edit",
        Area::Program,
        "common/materials_appearance.png",
        "Changes in **Edit ▸ Options** wait for **Apply**, so you can try a setting and \
         **Cancel** it. **Close** asks first if anything is still waiting.",
        "settings",
    ),
    icon(
        "edit",
        Area::Program,
        "common/edit.png",
        "Hover over a greyed-out menu item or tool to see what it is waiting for, such as a \
         selection or a toolpath picked in the list.",
        "finding_help",
    ),
    icon(
        "zoom_selected",
        Area::Program,
        "zoom_selected",
        "**Search help**, along the top of the Help window, finds every page with your words: a \
         tool's name, a setting such as stepover, or what you want to do.",
        "finding_help",
    ),
    icon(
        "add_tool",
        Area::Program,
        "common/add_tool.png",
        "Every tool's help page shows the picture on its button, and the **?** lists show every \
         tool by its icon, so you can find a tool by how it looks.",
        "finding_help",
    ),
    icon(
        "pan",
        Area::Program,
        "pan",
        "Drag a guide line out of a ruler to line things up against. **View ▸ Guide Lines** \
         shows, locks or deletes them all at once.",
        "guide_lines",
    ),
    icon(
        "open_open_drawing",
        Area::Program,
        "open",
        "Open a drawing or picture with PowerWhittle from your file manager and it is brought into \
         a new, blank job: change the material's size with **Set Up Material**.",
        "saving_jobs",
    ),
    icon(
        "open_job_won",
        Area::Program,
        "file/open.png",
        "A job that won't open says why, and stays in **Recent Files** to try again. \"Damaged\" \
         usually means a copy or sync didn't finish: open a backup.",
        "saving_jobs",
    ),
    icon(
        "reset_undo",
        Area::Program,
        "common/reset_undo.png",
        "Started dragging the wrong thing? Press **Esc** while still dragging, in the 2D or 3D \
         view, and the drag is cancelled with nothing changed.",
        "view_2d",
    ),
    icon(
        "motion_straight",
        Area::Program,
        "toolpaths/motion_straight.png",
        "Drag sideways on a number to change it finely: each point you move changes it by a tenth \
         of a step, 0.01 mm or 0.001 in for a length.",
        "number_fields",
    ),
    icon(
        "size_wh",
        Area::Program,
        "diagrams/size_wh.svg",
        "Number fields know units: in a millimetre job type `2*M` for two inches, and in an \
         inch job `3'` for three feet or `6*I` for 6 mm.",
        "number_fields",
    ),
    icon(
        "arc_radius",
        Area::Program,
        "diagrams/arc_radius.svg",
        "Need a circle's distance round? Number fields know **P** is π: type 2*P*50 for a 50 mm \
         radius.",
        "number_fields",
    ),
    icon(
        "z_zero_material_surface",
        Area::Safety,
        "job_setup/z_zero_material_surface.png",
        "Zero Z where **Material Setup** says, on the material's top or on the machine bed. The \
         G-code's heights depend on it: the wrong one cuts too deep, or in the air.",
        "material_setup",
    ),
    icon(
        "clearance_z1",
        Area::Safety,
        "job_setup/clearance_z1.png",
        "Set **Rapid Z Gaps above Material** higher than your clamps and hold-downs, so the bit \
         clears them as it travels between cuts.",
        "job_setup",
    ),
    icon(
        "xy_datum_bottom_left",
        Area::Safety,
        "job_setup/xy_datum_bottom_left.png",
        "**XY Datum Position** says which point of the material is X0, Y0 on the machine. Set \
         your machine's zero on that same point before you run the file.",
        "job_setup",
    ),
    tool(
        "save_toolpaths_saving_sending",
        Area::Safety,
        "save_toolpaths",
        "Saving or sending toolpaths runs the **checks before cutting** first, and lists anything \
         that would stop or spoil the cut, each with how to put it right.",
    ),
    icon(
        "print_job_sheet",
        Area::Safety,
        "toolpaths/print_job_sheet.png",
        "Before each toolpath runs, check the bit in the machine is the one the job sheet lists \
         for it: a different bit cuts a different size.",
        "print_job_sheet",
    ),
    tool(
        "inlay_toolpath_inlay_part",
        Area::Safety,
        "inlay_toolpath",
        "An inlay part or hole cut right through has no tabs to hold it: hold it down, or leave a \
         thin skin to cut off by hand, so it can't be thrown loose.",
    ),
    tool(
        "keep_out_zones_view_draw",
        Area::Safety,
        "keep_out_zones",
        "**View ▸ Draw Keep-Out Zones in 3D View** shows the areas round your clamps in 3D, so \
         you can see the cuts keep clear of them.",
    ),
    icon(
        "drag_knife_pressure",
        Area::Safety,
        "diagrams/drag_knife_pressure.svg",
        "**Edit ▸ Options ▸ Confirmation Choices ▸ Warn when material left is over** sets \
         when the checks warn that a bit's taper or shape will leave material on the model.",
        "confirmation_choices",
    ),
];
