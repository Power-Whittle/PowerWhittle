+ PowerWhittle's post for hobby routers on grblHAL, millimetres. A bit change is
+ M6 with the bit number, carried out by the sender or controller (gSender's tool change
+ options, grblHAL's tool change mode): standard grbl does not carry out M6 itself.
+ Written for PowerWhittle from the documented .pp format (re/SPEC.md).
+ Knife C: a tangential knife, its blade turned by a C axis to face the way it cuts.
+ C is written in degrees and turns evenly along each move and arc.
+ Needs a C axis: grblHAL built with 4 or more axes, C set as rotary ($376). GRBL 1.1 has none.
+ Made from this controller's Arcs post: change the two together.

+ History
+ Who        When       What
+ ========== ========== ==========================================
+ PowerWhittle  2026-10-27 First version: arcs, tool change by hand (M0)
+ PowerWhittle  2026-10-31 Dwell written as G4
+ PowerWhittle  2026-12-05 Bit change is M6 for the sender or controller; no spin-up wait
+ PowerWhittle  2026-12-16 Knife C: the blade turned by a C axis

POST_NAME = "PowerWhittle grblHAL Knife C Arcs (mm) (*.nc)"
FILE_EXTENSION = "nc"
UNITS = "MM"
LINE_ENDING = "[10]"
+ round brackets start G-code comments, so names use curly ones
SUBSTITUTE = "({)}"
KNIFE_AXIS = "C"

VAR SPINDLE_SPEED = [S|A|S|1.0]
VAR FEED_RATE = [F|C|F|1.1]
VAR X_POSITION = [X|C|X|1.3]
VAR Y_POSITION = [Y|C|Y|1.3]
VAR Z_POSITION = [Z|C|Z|1.3]
VAR KNIFE_ANGLE = [KNIFE|C|C|1.3]
VAR ARC_CENTRE_I_INC_POSITION = [I|A|I|1.3]
VAR ARC_CENTRE_J_INC_POSITION = [J|A|J|1.3]
VAR X_HOME_POSITION = [XH|A|X|1.3]
VAR Y_HOME_POSITION = [YH|A|Y|1.3]
VAR Z_HOME_POSITION = [ZH|A|Z|1.3]
VAR SAFE_Z_HEIGHT = [SAFEZ|A|Z|1.3]
VAR TOOL_NUMBER = [T|A|T|1.0]
VAR DWELL_TIME = [DWELL|A|P|1.2]

begin HEADER
"([TP_FILENAME])"
"(Made by [PRODUCT] on [DATE] at [TIME])"
"(Material: X [XLENGTH] Y [YLENGTH] Z [ZLENGTH], Z zero on the [Z_ORIGIN], XY zero at the [XY_ORIGIN])"
"(Toolpaths:)"
"( [TOOLPATHS_OUTPUT])"
"(Tools:)"
"( [TOOLS_USED])"
"G94 G21 G17 G90"
"G0 [ZH]"
"G0 [XH] [YH]"
"(First tool [T]: [TOOLNAME], fitted and zeroed before starting)"
"(Toolpath: [TOOLPATH_NAME], tool: [TOOLNAME])"
"[S] M3"

begin INITIAL_RAPID_MOVE
"G0 [X] [Y] [KNIFE]"
"G0 [Z]"

begin RAPID_MOVE
"G0 [X] [Y] [KNIFE] [Z]"

begin FIRST_FEED_MOVE
"G1 [X] [Y] [KNIFE] [Z] [F]"

begin FEED_MOVE
"G1 [X] [Y] [KNIFE] [Z]"

+ arcs: centres relative to their start (I, J)
begin FIRST_CW_ARC_MOVE
"G2 [X] [Y] [KNIFE] [Z] [I] [J] [F]"

begin CW_ARC_MOVE
"G2 [X] [Y] [KNIFE] [Z] [I] [J]"

begin FIRST_CCW_ARC_MOVE
"G3 [X] [Y] [KNIFE] [Z] [I] [J] [F]"

begin CCW_ARC_MOVE
"G3 [X] [Y] [KNIFE] [Z] [I] [J]"

begin FIRST_CW_HELICAL_ARC_MOVE
"G2 [X] [Y] [KNIFE] [Z] [I] [J] [F]"

begin CW_HELICAL_ARC_MOVE
"G2 [X] [Y] [KNIFE] [Z] [I] [J]"

begin FIRST_CCW_HELICAL_ARC_MOVE
"G3 [X] [Y] [KNIFE] [Z] [I] [J] [F]"

begin CCW_HELICAL_ARC_MOVE
"G3 [X] [Y] [KNIFE] [Z] [I] [J]"

begin DWELL_MOVE
"G4 [DWELL]"

begin TOOLCHANGE
"G0 [SAFEZ]"
"M5"
"M6 [T]"
"(Toolpath: [TOOLPATH_NAME], tool: [TOOLNAME])"
"[S] M3"

begin NEW_SEGMENT
"(Toolpath: [TOOLPATH_NAME], tool: [TOOLNAME])"

begin FOOTER
"G0 [ZH]"
"M5"
"G0 [XH] [YH]"
"M30"
