//! Every tip's words, in the order startup shows them. Each tip's first word is its id, which
//! never changes once given, even when the tip is reworded: `videos.json` names its video by it.

use super::{Area, Tip, icon, scene, tool};
use std::sync::LazyLock;
mod later;

/// Every tip, in the order startup shows them: the first few are what a beginner needs on day
/// one, the rest make the work quicker, safer or easier to find. Each is true of PowerWhittle as
/// it is: check a tip whenever the tool it names changes.
pub(in super::super) static TIPS: LazyLock<Vec<Tip>> =
    LazyLock::new(|| [FIRST, later::LATER].concat());

/// The first half of [`TIPS`] (split in two to keep each file short).
const FIRST: &[Tip] = &[
    scene(
        "sample_project",
        Area::Start,
        "tips/sample_project.svg",
        "New to PowerWhittle? On the blank sheet it opens with, **Try a sample project** opens a \
         finished sign with its toolpaths already made, so you can see the whole journey from \
         drawing to cutting file before you start your own.",
        "getting_started",
    ),
    scene(
        "f1_help",
        Area::Start,
        "tips/f1_help.svg",
        "Press **F1** with a tool's settings open to read the help for that tool. With nothing \
         open, F1 opens Help Contents, where you can search every tool.",
        "finding_help",
    ),
    scene(
        "hover_note",
        Area::Start,
        "tips/hover_note.svg",
        "Not sure what a setting means? Hover the pointer over its name for a short note about \
         it.",
        "finding_help",
    ),
    scene(
        "tool_list",
        Area::Start,
        "tips/tool_list.svg",
        "The **?** at the top of the Design and Toolpaths pages lists every tool on that page, \
         each with a page of help.",
        "design",
    ),
    scene(
        "design_then_toolpaths",
        Area::Start,
        "tips/design_then_toolpaths.svg",
        "PowerWhittle works in two steps. **Design** is where you draw what you want. \
         **Toolpaths** is where you tell the machine how to cut it.",
        "getting_started",
    ),
    scene(
        "preview_cut",
        Area::Start,
        "tips/preview_cut.svg",
        "Always **Preview** a toolpath before you cut. It shows the bit carving the material on \
         screen, so a mistake costs nothing but a click.",
        "toolpaths",
    ),
    scene(
        "closed_shape",
        Area::Drawing,
        "tips/closed_shape.svg",
        "Most toolpaths need a **closed** shape: one whose line meets itself all the way round. \
         **View ▸ Show Open Vector Ends** marks the gaps, and **Edit ▸ Join Open Ends** closes \
         them.",
        "join_open_ends",
    ),
    scene(
        "common_lines",
        Area::Drawing,
        "tips/common_lines.svg",
        "Lines drawn in **red** are common lines: two vectors on the same layer lying exactly \
         on top of each other, as Paste or a copy that lands on its original leaves them. A \
         profile would cut that line twice, so delete or move the extra copy.",
        "design",
    ),
    scene(
        "tool_database",
        Area::Toolpaths,
        "tips/tool_database.svg",
        "Picking a bit from the **Bit Library** fills in its speeds, feeds and depth per pass \
         for you. Set them once for each bit and every toolpath uses them.",
        "tool_database",
    ),
    scene(
        "out_of_date",
        Area::Toolpaths,
        "tips/out_of_date.svg",
        "Changed a shape, or the material's thickness in Job Setup, after making its toolpath? \
         The toolpath is marked out of date, and PowerWhittle offers to recalculate it. Saving or \
         sending an out-of-date toolpath always stops to ask first.",
        "toolpaths",
    ),
    scene(
        "number_sums",
        Area::Program,
        "tips/number_sums.svg",
        "Number fields take sums. Type **W/2** for half the material's width, or **T** for its \
         thickness, and the answer is worked out when you press Enter.",
        "number_fields",
    ),
    scene(
        "number_arrows",
        Area::Program,
        "tips/number_arrows.svg",
        "Every number field has small up and down arrows. Hold **Shift** while clicking them \
         for steps ten times as big.",
        "number_fields",
    ),
    scene(
        "units",
        Area::Start,
        "tips/units.svg",
        "Switching between millimetres and inches converts every measurement in the job, so \
         nothing changes size. Work in whichever your rulers and bits use.",
        "getting_started",
    ),
    scene(
        "mouse_zoom",
        Area::Start,
        "tips/mouse_zoom.svg",
        "Roll the mouse wheel to zoom in and out about the pointer. Drag with the middle mouse \
         button to move around the drawing.",
        "view_2d",
    ),
    scene(
        "views_2d_3d",
        Area::Start,
        "tips/views_2d_3d.svg",
        "**F2** shows the 2D view and **F3** the 3D view. **F11** and **F12** switch between \
         the layout for designing and the layout for machining.",
        "view_2d",
    ),
    scene(
        "esc_close",
        Area::Program,
        "tips/esc_close.svg",
        "Press **Esc** to close the open tool's settings without making anything.",
        "keyboard_shortcuts",
    ),
    scene(
        "edit_again",
        Area::Drawing,
        "tips/edit_again.svg",
        "Select a shape and press **E** to change it in the tool that made it, with the same \
         settings you used.",
        "keyboard_shortcuts",
    ),
    scene(
        "snapping",
        Area::Drawing,
        "tips/snapping.svg",
        "Drawing snaps to the grid, guides and the ends and middles of lines. **F4** chooses \
         what it snaps to, and holding **Ctrl** while you draw turns snapping off (or on, if it is off). A shape \
         stays on what it snapped to until you move it on its own.",
        "snapping",
    ),
    scene(
        "undo",
        Area::Start,
        "tips/undo.svg",
        "Made a mistake? **Ctrl+Z** undoes it, as many times as you need. **Ctrl+Y** puts it \
         back.",
        "getting_started",
    ),
    scene(
        "favourites",
        Area::Program,
        "tips/favourites.svg",
        "Use a tool all the time? Right-click its button ▸ **Add to Favourites**, then \
         right-click the page's tab to show just your favourites.",
        "favourites",
    ),
    scene(
        "bigger_bits_first",
        Area::Toolpaths,
        "tips/bigger_bits_first.svg",
        "Pockets with fine detail cut much faster with **Clear with bigger bits first**: a \
         large bit clears the open space and the small bit only cuts the corners it can't \
         reach.",
        "pocket_toolpath",
    ),
    scene(
        "toolpath_time",
        Area::Cutting,
        "tips/toolpath_time.svg",
        "**Toolpath Summary**, on the Toolpaths page, says how long each toolpath takes to cut, \
         so you know how long the machine will be busy before you start.",
        "toolpath_summary",
    ),
    scene(
        "increment_save",
        Area::Program,
        "tips/increment_save.svg",
        "**File ▸ Increment and Save** saves a new copy with the next number on its name (sign_1, \
         then sign_2), so you can always go back to an earlier version.",
        "saving_jobs",
    ),
    scene(
        "recovery_copy",
        Area::Program,
        "tips/recovery_copy.svg",
        "PowerWhittle keeps a recovery copy of unsaved work every 30 seconds. If the power goes \
         off, your work opens again next time, and the copy is kept until you save or close \
         it. **Edit ▸ Options ▸ General** sets how often.",
        "saving_jobs",
    ),
    scene(
        "trace_bitmap",
        Area::Drawing,
        "tips/trace_bitmap.svg",
        "Have a picture or logo? **Trace Bitmap** turns it into vectors you can carve.",
        "trace_bitmap",
    ),
    scene(
        "relief_from_photo",
        Area::Modelling,
        "tips/relief_from_photo.svg",
        "**Relief from Photo** (Modeling ▸ Shape Creation) turns a picture into a 3D shape to \
         carve.",
        "relief_from_photo",
    ),
    scene(
        "job_sheet",
        Area::Cutting,
        "tips/job_sheet.svg",
        "**Toolpaths ▸ Print Job Sheet** prints what the job needs at the machine: the file \
         names, each bit and where it goes, and how long it all takes.",
        "print_job_sheet",
    ),
    scene(
        "report_bug",
        Area::Program,
        "tips/report_bug.svg",
        "Something not working as it should? Right-click ▸ **Report a Bug Here…** sends a \
         report about the part of the window you clicked on.",
        "bug_reports",
    ),
    scene(
        "first_setup",
        Area::Program,
        "tips/first_setup.svg",
        "Got a new machine, or set it up wrong the first time? **Help ▸ Run First-Time Setup \
         Again** asks the starting questions again, starting from your answers, and corrects \
         a machine you set up as not listed, keeping the posts you added to it and the rest \
         of your default job.",
        "first_time_setup",
    ),
    scene(
        "keyboard",
        Area::Program,
        "tips/keyboard.svg",
        "**Help ▸ Keyboard Shortcuts** lists the key for every tool, so you can work without \
         the menus. **Edit ▸ Options ▸ Mouse and Shortcuts** changes them, and can put a tool \
         or panning on your mouse's thumb buttons.",
        "keyboard_shortcuts",
    ),
    tool(
        "draw_rectangle",
        Area::Drawing,
        "draw_rectangle",
        "**Draw Rectangle** can round or notch the corners as it draws: pick the **Corner Type** \
         and set its **Radius**, and a plaque's outline is done in one step.",
    ),
    tool(
        "draw_rectangle_from_center",
        Area::Drawing,
        "draw_rectangle_from_center",
        "To centre a rectangle on a point, pick **Center** under **Draw from** at the top of \
         **Draw Rectangle**'s form, then drag from the middle out to a corner.",
    ),
    tool(
        "draw_circle_from_edge",
        Area::Drawing,
        "draw_circle_from_edge",
        "Pick **Edge** under **Draw from** in **Draw Circle**'s form to drag from one side \
         straight across to the other: handy when you know where a circle's edges must touch \
         rather than where its centre is.",
    ),
    tool(
        "draw_polygon",
        Area::Drawing,
        "draw_polygon",
        "**Draw Polygon** makes any regular shape: 3 **Sides** for a triangle, 6 for a hexagon. \
         At a **Rotation** of 0, a corner points straight up.",
    ),
    tool(
        "draw_star",
        Area::Drawing,
        "draw_star",
        "**Draw Star** sets the tips and the notches between them on their own, with **Outer \
         radius** and **Inner radius**: close together for a fat star, far apart for a spiky one.",
    ),
    tool(
        "draw_freehand",
        Area::Drawing,
        "draw_freehand",
        "Drawing with a mouse is shaky. **Draw Freehand**'s **Stabilize** setting only pulls the \
         line on once the pointer reaches the edge of a small circle, so little wobbles are \
         ignored.",
    ),
    tool(
        "draw_curve",
        Area::Drawing,
        "draw_curve",
        "**Draw Curve** makes a smooth curve through the points you click, with no handles to \
         drag. Tick **Closed** to join it smoothly back to where it started.",
    ),
    tool(
        "draw_polyline",
        Area::Drawing,
        "draw_polyline",
        "With **Draw Line / Polyline**, click for straight spans, or drag between two points to \
         make that span a smooth curve.",
    ),
    tool(
        "draw_text",
        Area::Drawing,
        "draw_text",
        "**Draw Text** can bend a line of words into an arc: drag the green handles above and \
         below the text, or set **Arc angle**. Above zero it bends up, below zero down.",
    ),
    tool(
        "edit_text",
        Area::Drawing,
        "edit_text",
        "Spotted a spelling mistake? Double-click the text to open it in **Edit Text** and change \
         its words, font or size, even when it is inside a group.",
    ),
    tool(
        "convert_text_to_curves",
        Area::Drawing,
        "convert_text_to_curves",
        "Want to reshape one letter? **Convert Text to Curves** turns text into plain vectors you \
         can node edit. Check the spelling first: afterwards it can't be edited as text.",
    ),
    tool(
        "text_on_a_curve",
        Area::Drawing,
        "text_on_a_curve",
        "**Text along a Path** lays a line of text along any curve, above, on or below it. The text \
         stays editable and keeps its curve, so you can change the words later.",
    ),
    tool(
        "draw_text_draw_text",
        Area::Drawing,
        "draw_text",
        "**Draw Text** can fill a shape: pick **In a Shape**, select a closed vector, and the \
         words wrap to follow its outline, as big as they will go with a border kept clear.",
    ),
    tool(
        "dimensions",
        Area::Drawing,
        "dimensions",
        "**Dimensions** draws real measurements onto the job (lengths, angles and radii) as \
         vectors: useful on a plan you print. Keep them on a layer you never make toolpaths from.",
    ),
    tool(
        "create_fillets",
        Area::Drawing,
        "create_fillets",
        "A round bit can't cut a sharp inside corner, so a square tenon won't go into its slot. \
         **Create Fillets** can cut dog-bone or T-bone relief into the corners so the joint fits.",
    ),
    tool(
        "offset_vectors",
        Area::Drawing,
        "offset_vectors",
        "**Offset Vectors** draws a copy of a shape a set distance outside it (positive) or \
         inside it (negative): an easy border round a sign or a frame round a picture.",
    ),
    tool(
        "weld_vectors",
        Area::Drawing,
        "weld_vectors",
        "Letters or shapes overlapping? **Weld Vectors** merges them into one outline and takes \
         away the lines inside, so a profile cuts round the outside only.",
    ),
    tool(
        "subtract_vectors",
        Area::Drawing,
        "subtract_vectors",
        "**Subtract Vectors** works like a cookie cutter: the other selected shapes are cut out \
         of the largest one.",
    ),
    tool(
        "overlap_intersect",
        Area::Drawing,
        "overlap_intersect",
        "**Overlap** keeps only the part where all the selected shapes overlap, such as the \
         corner a circle and a square share.",
    ),
    tool(
        "interactive_vector_trim",
        Area::Drawing,
        "interactive_vector_trim",
        "**Interactive Vector Trim** removes the piece of line between two crossings with one \
         click. Drag across several pieces and every piece the drag crosses goes.",
    ),
    tool(
        "join_vectors",
        Area::Drawing,
        "join_vectors",
        "Press **J** to **Join Vectors**: selected open vectors whose ends lie close together \
         become one, and it is closed when its ends meet.",
    ),
    tool(
        "join_smooth_curve",
        Area::Drawing,
        "join_smooth_curve",
        "**Join Smooth Curve** bridges the gap between two open ends with a curve that carries on \
         smoothly, where a straight line would leave a kink.",
    ),
    tool(
        "close_extend_vector",
        Area::Drawing,
        "close_extend_vector",
        "**Close / Extend Vector** can close shapes by extending their end lines until they meet. \
         Its **Max gap** stops it closing ends that are far apart.",
    ),
    tool(
        "vector_validator",
        Area::Drawing,
        "vector_validator",
        "Toolpath won't calculate? Run **Vector Validator**: it finds and selects vectors that \
         overlap, cross each other or have zero-length spans, and can remove those spans for you.",
    ),
    tool(
        "vector_validator_checking_letters",
        Area::Drawing,
        "vector_validator",
        "Checking letters for a V-carve? Tick **V-Carving Mode** in **Vector Validator**: letters \
         overlapping within one text are let be, since V-carving cuts them fine.",
    ),
    tool(
        "fit_curves_to_vectors",
        Area::Drawing,
        "fit_curves_to_vectors",
        "Traced or imported shapes made of thousands of tiny lines cut slowly and roughly. **Edit \
         ▸ Fit Curves to Vectors** redraws them as arcs and smooth curves within a tolerance.",
    ),
    icon(
        "copy_duplicate",
        Area::Drawing,
        "common/copy_duplicate.png",
        "**Edit ▸ Selection ▸ Select All Duplicate Vectors** picks the extra copies of vectors \
         drawn exactly on top of others, so you can delete them and keep one of each.",
        "design",
    ),
    tool(
        "select",
        Area::Drawing,
        "select",
        "**Edit ▸ Selection ▸ Select Vectors Inside** adds every vector lying wholly inside a \
         selected closed shape, so a part and all its holes are picked in one go.",
    ),
    tool(
        "node_edit",
        Area::Drawing,
        "node_edit",
        "Press **N** for **Node Edit** to drag the points a vector is made of. Right-click a \
         point or a span to add, delete or change points.",
    ),
    tool(
        "transform",
        Area::Drawing,
        "transform",
        "Click a shape with **Transform** to size it with handles you drag; click it again to \
         switch to turning it.",
    ),
    tool(
        "move",
        Area::Drawing,
        "move",
        "For exact positions and sizes, press **M** for **Move**, **T** for **Set Size** and \
         **R** for **Rotate**, then type the numbers.",
    ),
    tool(
        "set_size",
        Area::Drawing,
        "set_size",
        "In **Set Size**, tick **Link XY** and type only the width or the height: the other is \
         worked out for you, so the shape is never stretched.",
    ),
    tool(
        "mirror",
        Area::Drawing,
        "mirror",
        "**Mirror** with **Create mirrored copy** ticked keeps the original and adds a flipped \
         copy: ideal for the left and right halves of a symmetrical design.",
    ),
    tool(
        "center_in_material",
        Area::Drawing,
        "center_in_material",
        "Press **F9** to move the selection to the very middle of the material.",
    ),
    tool(
        "left_to_right",
        Area::Drawing,
        "left_to_right",
        "**Space Left to Right** spreads the selected objects evenly across while the outer ones \
         stay put, so place the two end ones first. A word of text counts as one object.",
    ),
    tool(
        "array_copy",
        Area::Drawing,
        "array_copy",
        "**Array Copy** makes a grid of copies in one go. **Row displacement** shifts every other \
         row along, for a brick or honeycomb pattern.",
    ),
    tool(
        "circular_copy",
        Area::Drawing,
        "circular_copy",
        "**Circular Copy** spaces copies evenly round a centre, like the numbers on a clock. Tick \
         **Rotate copies** so each one turns with its place on the circle.",
    ),
    tool(
        "copy_along_vectors",
        Area::Drawing,
        "copy_along_vectors",
        "**Copy Along Vectors** spaces copies of an object along a line or curve, such as studs \
         round a border. Tick **Align to vector** so each copy follows the line.",
    ),
    tool(
        "nest_parts",
        Area::Drawing,
        "nest_parts",
        "Cutting lots of parts from one board? **Nest Parts** packs them in a bit's width apart, \
         and with **True shape** small parts go into the holes of bigger ones.",
    ),
    tool(
        "name_part",
        Area::Drawing,
        "name_part",
        "**Name Part** gives a part a name such as \"Left side\". **Save Cut List** and **Print \
         Part Labels** use it, so every piece is easy to tell apart once cut.",
    ),
    tool(
        "engrave_part_names",
        Area::Drawing,
        "engrave_part_names",
        "**Engrave Part Names** writes each part's number and name in its middle, on a Part Names \
         layer, so a Quick Engrave from that layer marks every piece.",
    ),
    tool(
        "import_cut_list",
        Area::Drawing,
        "import_cut_list",
        "Have a cut list in a spreadsheet? Save it as CSV and use **Import Cut List**: a part is \
         drawn for each row, ready for **Nest Parts**.",
    ),
    tool(
        "plate_production",
        Area::Drawing,
        "plate_production",
        "Making a set of name badges? **Plate Production** fills a template's text from a data \
         file, one plate per row, swapping words such as `!!name!!` for each row's own.",
    ),
    tool(
        "document_variables",
        Area::Drawing,
        "document_variables",
        "Use one value in many places: make a **Document Variable** such as `depth`, even a sum \
         like `thickness - 2`, then type `depth` or `depth/2` in any number field. Fields filled \
         in earlier keep their numbers.",
    ),
    tool(
        "import_into_shape",
        Area::Drawing,
        "import_into_shape",
        "**Import into Selected Shape** brings in a drawing or picture sized to fit inside a \
         selected shape, or bent along a selected line, like lettering round an arc.",
    ),
    tool(
        "clipart_library",
        Area::Drawing,
        "clipart_library",
        "The **Library** tab holds ready-made drawings, pictures and 3D clipart. Drag one onto \
         the job to use it.",
    ),
    tool(
        "paste_in_place",
        Area::Drawing,
        "paste_in_place",
        "**Ctrl+Shift+V** (Paste in Place) puts what you copied exactly where it was copied from: \
         the way to move shapes into another job at the same spot.",
    ),
    tool(
        "vector_texture",
        Area::Drawing,
        "vector_texture",
        "**Create Vector Texture** fills a shape with wavy lines or decorative fills. Keep its \
         **Smallest gap** wider than your bit cuts, or neighbouring cuts run together.",
    ),
    tool(
        "embellish",
        Area::Drawing,
        "embellish",
        "**Embellish** fills a closed shape with ornament designed for it, or runs a pattern such \
         as a rope or leaves along an open line, as a border.",
    ),
    tool(
        "quick_trace",
        Area::Drawing,
        "quick_trace",
        "**Quick Trace** traces a picture with no settings to choose, picking them itself. Open \
         **Trace Bitmap** when you want to see a preview and change them.",
    ),
    tool(
        "trace_bitmap_trace_bitmap",
        Area::Drawing,
        "trace_bitmap",
        "**Trace Bitmap** can trace one line down the middle of each stroke instead of round its \
         outline: set **Trace type** for handwriting or line drawings to engrave.",
    ),
    tool(
        "edit_picture",
        Area::Drawing,
        "edit_picture",
        "A faint scan traces badly. **Edit Picture** raises a picture's contrast and brightness \
         before you trace it, and a colour trace sees the change too.",
    ),
    tool(
        "crop_bitmap",
        Area::Drawing,
        "crop_bitmap",
        "**Crop Bitmap** trims a picture to a selected shape, clearing everything outside it to \
         white, so tracing leaves the background out.",
    ),
    tool(
        "vector_boundary",
        Area::Drawing,
        "vector_boundary",
        "**Vector Boundary** draws one closed outline round the selected shapes. Tick **Rubber \
         Band Boundary** for the outline a rubber band stretched round them would make.",
    ),
    tool(
        "measure_inspect",
        Area::Drawing,
        "measure_inspect",
        "**Measure** reads the distance and angle between two points you drag between, both ends \
         snapping as drawing does. Click an object instead to see its size.",
    ),
    tool(
        "notes",
        Area::Drawing,
        "notes",
        "**Notes** keep text with the job, such as which board it is for. Start them with a full \
         stop (.) and they open by themselves whenever the job is opened.",
    ),
    tool(
        "distort_object",
        Area::Drawing,
        "distort_object",
        "**Distort Object** bends vectors, or 3D components, into an envelope, such as the band \
         above a curve: the quick way to an arched sign.",
    ),
    tool(
        "create_shape_round",
        Area::Modelling,
        "create_shape_round",
        "**Create Shape** raises a closed vector into 3D: **Round** for a dome, **Angled** for a \
         roof, **Smooth** for gently curving sides and **Flat** for a plateau.",
    ),
    tool(
        "create_shape_smooth",
        Area::Modelling,
        "create_shape_smooth",
        "In **Create Shape**, **Total height** scales the whole shape, base and all, to an exact \
         height, so it fits the material you have.",
    ),
    tool(
        "create_shape_angled",
        Area::Modelling,
        "create_shape_angled",
        "Tick **Blend to inner vectors** in **Create Shape**, and a shape drawn inside the \
         outline becomes the top instead of a hole: the sides rise from the edge up to it.",
    ),
    tool(
        "sculpt",
        Area::Modelling,
        "sculpt",
        "**Sculpting** smooths, smudges, adds or removes height as you brush over a component. \
         Keys **1** to **5** switch brushes, and each stroke undoes on its own.",
    ),
    tool(
        "smooth_selected_components",
        Area::Modelling,
        "smooth_selected_components",
        "Model looks bumpy? **Smooth Selected Components** averages each height with its \
         neighbours: more **Passes** make it smoother.",
    ),
    tool(
        "emboss",
        Area::Modelling,
        "emboss",
        "**Emboss Component** makes a model much lower while keeping its surface detail, turning \
         a deep 3D model into a shallow carving for thin material.",
    ),
    tool(
        "scale_model_z_height",
        Area::Modelling,
        "scale_model_z_height",
        "**Scale Model Z Height** stretches or squashes the whole model to a new height in one \
         step, every visible component together.",
    ),
    tool(
        "slice",
        Area::Modelling,
        "slice",
        "Model thicker than your board? **Slice Model** divides it into bands, each a component \
         on a level of its own, to carve from separate boards and glue up.",
    ),
    tool(
        "material_setup",
        Area::Modelling,
        "material_setup",
        "A 3D model is usually thinner than its board. **Material Setup**'s **Model Position in \
         Material** sets the gap above and below it: type one, and the other is what is left.",
    ),
    icon(
        "material_size_xyz",
        Area::Modelling,
        "job_setup/material_size_xyz.png",
        "Not sure where to put the model in the board? In **Material Setup**, press **⬆ Top at \
         material top**: the least material is cut away, and it is the usual choice.",
        "material_setup",
    ),
    icon(
        "slice_model_drawn",
        Area::Safety,
        "slice",
        "A model drawn in red pokes out of the material: out of the bottom, the bit would cut \
         your spoilboard. Lower the model, or cut it into boards with **Slice Model**.",
        "material_setup",
    ),
    icon(
        "3d_view",
        Area::Modelling,
        "view/3d_view.png",
        "To change one model's height in the 3D view, double-click it, then double-click it \
         again: four round buttons appear. Drag one up to make it taller, down to make it lower.",
        "view_3d",
    ),
    icon(
        "recalculate_toolpath",
        Area::Modelling,
        "toolpaths/recalculate_toolpath.png",
        "**Auto-rotate**, the last of the 3D view's buttons at its top left, turns the job round \
         and round, so you can check every side of it.",
        "view_3d",
    ),
    icon(
        "zoom_to_job",
        Area::Modelling,
        "zoom_to_job",
        "In the 3D view, press **F** or double-click off the job to fit it all in view. Click a \
         face of the cube in the corner to look from that side.",
        "view_3d",
    ),
    icon(
        "component_levels",
        Area::Modelling,
        "component_levels",
        "Rather type a model's heights than drag them? Right-click it in the 3D view and choose \
         **Component ▸ Properties**: **Shape Height** and **Base Height** are there.",
        "view_3d",
    ),
    tool(
        "replace_below",
        Area::Modelling,
        "replace_below",
        "**Replace Below** removes or flattens the parts of a component lower than a height you \
         set: a quick way to trim the base off an imported model.",
    ),
    tool(
        "split",
        Area::Modelling,
        "split",
        "**Split Component** cuts a component in two with a selected closed vector, like a cookie \
         cutter: the inside is named \"- A\" and the outside \"- B\".",
    ),
    tool(
        "turn_and_spin",
        Area::Modelling,
        "turn_and_spin",
        "**Turn and Spin** makes a lathe-turned shape or a dish from one open line: draw half the \
         outline, and it is swept round to make the rest.",
    ),
    tool(
        "two_rail_sweep",
        Area::Modelling,
        "two_rail_sweep",
        "**Two Rail Sweep** stretches a cross-section between two rails all the way along: \
         frames, handles and curved mouldings.",
    ),
    tool(
        "extrude_and_weave",
        Area::Modelling,
        "extrude_and_weave",
        "**Extrude and Weave** can send rails over and under each other where they cross, \
         alternately along each one, for woven and knotwork designs.",
    ),
];
