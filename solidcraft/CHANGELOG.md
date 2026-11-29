# Printable Threads for SolidCraft 0.3.2

A release-process update; the plugin's commands and geometry are unchanged from 0.3.1.

- Published by the corrected release workflow, which also refreshes the one-click
  `solidcraft-latest` downloads (`PrintableThreads-SolidCraft.zip` for SolidCraft 0.50+,
  `PrintableThreads-SolidCraft-0.47.zip` for 0.47–0.49) in the same run.
- Tested in SolidCraft 0.51.1: `plugin check` clean for both packages and all host tests passing.

# Printable Threads for SolidCraft 0.3.1

- **Panel placement**: the Printable Threads panel docks on the left, below the Browser (or on
  the right), never at the bottom, so the History bar keeps its space. Create and Apply no longer
  open it; Thread List and its Refresh button fill it. Its columns fit the Browser's width.
- **Presets in tool calls**: `{"preset": "small"}` from an agent, script or MCP client now builds
  the 8 mm screw; preset-controlled fields no longer carry fixed defaults that overrode the preset.
- Releases download in one click: `PrintableThreads-SolidCraft.zip` (0.50+) and
  `PrintableThreads-SolidCraft-0.47.zip` from the rolling `solidcraft-latest` release.

# Printable Threads for SolidCraft 0.3.0

- **Long threads**: threads longer than 12 turns are swept 4 leads at a time and the segment
  repeated along the axis (Create: a pattern that follows the length parameters; Apply: segments
  welded into one tool). A 30 x 100 mm rod now threads in about 10 s instead of about 39 s, which
  ran past the 30 s plugin time limit.
- **Edge chamfer** (new field, default 0.2 mm, 0 for none): a 45° bevel where a groove meets the
  screw's surface or the nut's bore, capped at min(size / 10, (pitch - width) / 4) as in the Fusion
  add-in. It is part of the swept section (`PTn_chamfer`), so it costs no extra time.
- Tested in SolidCraft 0.51.1: 9 host tests including the long rod, screw/nut and shaft/bore fits
  with zero interference.

# Printable Threads for SolidCraft 0.2.0

- **Printable Threads panel** (SolidCraft 0.50+): Thread List opens a docked table of the
  design's threads with their live parameter values. Double-click a row to edit it. Create,
  Apply and Edit refresh it; a Refresh button covers changes made by hand.
- **Edit** of an applied thread now opens ready to apply: the stored face pick is moved onto the
  threaded face.
- **Apply** accepts faces picked in the viewport, whose points lie on the display mesh.
- Circular threads use Coil's own circular section, so no section sketch is left showing.
- Ribbon buttons are labelled Create Thread, Apply Thread, Edit Thread and Thread List, and form
  fields keep their declared order.
- A second package, `printable-threads-<version>-solidcraft-0.47.zip`, is the same plugin
  without the panel for SolidCraft 0.47–0.49.

# Printable Threads for SolidCraft 0.1.0

First release of the SolidCraft plugin, built from the Fusion add-in's thread logic.

- **Create Printable Thread**: knob screws, nuts, blind caps and matched pairs; circular On
  Center or rounded trapezoid sections; grooved-screw or ribbed-screw pairing; 1–4 starts;
  left or right hand; lobed or round knobs with automatic, thread-linked sizes; entry taper.
- **Size presets**: knob screws of 8, 12, 20 and 30 mm and 40 and 70 mm containers with lids.
- **Apply Printable Thread**: threads selected shafts and bores, detected automatically,
  across several coaxial faces and bodies with one helix, ending flush at each face's ends.
- **Edit Printable Thread**: reopens the form that made a body with its stored values and
  rebuilds the operation in place.
- Every dimension is a `PTn_*` user parameter: Change Parameters reshapes a thread live.
- Verified in SolidCraft 0.47 by `solidcraft-cli plugin test`. Mating screws and nuts, and
  applied shafts and bores, were checked for zero interference at 0.2 mm tolerance.
  A negative tolerance or a half-lead offset was checked to collide, as a control.
