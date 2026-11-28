# Printable Threads for SolidCraft

A [SolidCraft](https://solidcraft.io/) plugin with the same printable thread logic as the
Fusion add-in in this repository: circular On Center and rounded trapezoid sections, 1–4
starts, left/right hand, lobed or round knob screws, matching nuts and blind caps, and threads
applied to existing shafts and bores. It runs inside SolidCraft's sandbox as a WebAssembly
component. It needs no Python and no installer, and has no file or network access.

Everything it makes is **ordinary, parameter-driven SolidCraft history**: a Coil with its own
circular section (or a sketched rounded trapezoid), a circular pattern for extra starts, and booleans,
grouped in one timeline folder per operation and driven by `PTn_*` user parameters.

## Install

1. Download
   [PrintableThreads-SolidCraft.zip](https://github.com/ealitt/PrintableThreads/releases/download/solidcraft-latest/PrintableThreads-SolidCraft.zip)
   (SolidCraft 0.50 or later), or for SolidCraft 0.47–0.49
   [PrintableThreads-SolidCraft-0.47.zip](https://github.com/ealitt/PrintableThreads/releases/download/solidcraft-latest/PrintableThreads-SolidCraft-0.47.zip),
   the same plugin without the panel. Versioned zips are on the
   [Releases page](https://github.com/ealitt/PrintableThreads/releases) (tags `solidcraft-v*`),
   or build them (below).
2. In SolidCraft open **File › Plugins…** (Preferences › Plugins) and choose **Install**.
   Pick the zip. The review lists the commands the plugin may call; it asks for no folders and
   no command groups. Confirm.
3. The **Model** tab's **Plugins** group gains **Create Thread**, **Apply Thread**,
   **Edit Thread** and **Thread List**. Every entry is also in the **Plugins** menu, and is a
   tool for SolidCraft's assistant and MCP clients (`printable-threads.create` and so on).
   If the buttons don't appear right after installing, restart SolidCraft.

Tested in SolidCraft 0.50 and 0.51.1 (host tests and the app). The plugin asks for capabilities
`commands@0.2`, `storage@0.1`, `forms@0.1` and, for the panel, `ui@0.1`. To remove it, use **Remove** in the same Preferences page. Designs keep their
threads, which are plain features; the stored recipes stay in the file untouched.

## Commands

### Create Printable Thread

Makes a screw, a nut or cap, or a matched pair, standing on the XY plane with axes along +Z
(screws on their knob, caps on their floor), ready to print. SolidCraft previews the result while the form is open.

| Field | Meaning |
|---|---|
| Preset | Knob screws of 8, 12, 20 and 30 mm, and 40 mm and 70 mm containers with screw-on lids. Choosing one fills the fields; any value can still be changed. |
| Make | Screw and nut, screw only, or nut/cap only |
| Thread style | **Grooved screw, ribbed nut** (the default, as in Fusion): the screw keeps its diameter. **Ribbed screw, grooved nut**: the screw grows by the section. |
| Section | **Circular, on center**: Diameter is the circle's centre line, as in Coil › On Center. **Rounded trapezoid**: Section size is the radial height, with base 1.5 h, crest 0.5 h and crest radius 0.15 h. |
| Diameter, Pitch, Section size, Screw length, Starts, Left-hand | The thread. Lead = pitch × starts. |
| Edge chamfer | A 45° bevel where a groove meets the screw's surface or the nut's bore, so the edges print cleanly. Capped at a tenth of the section size; 0 for none. A bevelled section is a sketch, which stays visible: hide the Sketches folder in the browser if it's in the way. |
| Print tolerance | Clearance per side on the female member only: 0.2 mm widens the bore by 0.4 mm and the groove or rib by the same all round. The screw stays nominal. |
| Nut outside diameter, Nut thread length, Closed cap, Cap floor | The female member |
| Head, Knob diameter, Knob height, Lobes, Entry taper | The screw's grip and tip. A knob size of 0 follows the thread: max(outside + 2 mm, 1.6 × outside) by 0.3 × outside (2–12 mm). |
| X, Y | Placement. A pair puts the nut beside the screw. |

### Apply Printable Thread

Select one or more cylindrical faces. Shafts get the screw thread and bores get the nut thread,
detected automatically. Faces of several bodies that share one axis and diameter get one
continuous helix, with one phase across gaps. A bore first grows by the tolerance, then gets
its rib or groove. Apply a shaft and a bore with the same pitch, section and style and they
screw together. Length 0 threads the whole face. **Start offset** and **Start from the other
end** place the thread; the thread ends flush at the face's ends and never cuts past them into
a shoulder or a blind hole's floor.

### Edit Printable Thread

Select a body made by Create or Apply and click Run. Its form reopens, filled with the values
it was made with. For an applied thread, the stored face pick is moved onto the threaded face, so
the form opens ready to apply. Apply replaces the operation in place under the same `PTn_`
prefix, as one undo step.

### The Printable Threads panel

**Thread List** fills a small panel docked on the left, below the Browser; it can also dock on
the right, but never at the bottom, so the History bar keeps its space. It lists every thread in
the design: prefix, part, diameter, pitch, section size and tolerance, read from the live
`PTn_*` parameters. **Double-click a row** to reopen its form, as Edit does. The list changes only
when you click Thread List or **Refresh**: SolidCraft opens a plugin panel whenever the plugin
sends it data and doesn't yet tell plugins when the design changes, so Create and Apply leave it
alone. SolidCraft shows the panel when it starts; collapse it with the arrow in its header (a plugin
cannot declare a panel collapsed).

### Changing a thread without the plugin

Open **Modify › Change Parameters** and edit any `PTn_*` value: `PTn_pitch`, `PTn_size`,
`PTn_length`, `PTn_tolerance`, `PTn_diameter`, `PTn_engagement`, `PTn_knob_diameter`, ….
Multi-start threads also have `PTn_starts` (1–4). Derived values (`PTn_lead`, `PTn_height`,
`PTn_width`, `PTn_major`, `PTn_overshoot`) follow automatically. For an applied thread,
`PTn_diameter` records the selected face. Leave it alone and use Edit to move the thread to
another face.

## How it differs from the Fusion add-in

| | Fusion add-in | SolidCraft plugin |
|---|---|---|
| Construction | Imported Coil template, offset faces, move/pattern features | Native sketch + Coil + pattern + booleans; no template file |
| Trapezoid section | Legacy, non-parametric base feature | Fully parametric, live through Change Parameters |
| Starts | Always four pattern copies, rearranged | A live pattern for multi-start threads; none at all for one start |
| Presets | Fit presets for tolerance | Size presets that fill the whole form (and stay editable) |
| Edit | Latest creation only, by base feature | Any Create or Apply, rebuilt in place from the recipe stored in the design |
| Preview | Beta cached solid snapshot | SolidCraft's live preview of the real features |
| Agents | — | Each command is an MCP / assistant tool, with a read-only `list` of recipes |
| Install | Signed or unsigned OS installers | One zip, reviewed and installed inside SolidCraft |

Threads longer than 12 turns are swept in 4-lead segments repeated along the axis
(`PTn_segment`); a 100 mm thread takes about 10 s. Not yet ported: the Fit Test coupons, the phase
input, and Apply's trimming against interrupted (slotted or partial) cylinders. The panel updates
on Refresh, not by itself, until SolidCraft lets panels follow design changes.

## Develop

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-tools --locked
./solidcraft/build.sh          # unit tests, component, plugin.json, plugin check, host tests, zip
```

- `plugin/src/spec.rs`: recipes, presets and validation (ported from `model/spec.py`)
- `plugin/src/build.rs`: the parametric SolidCraft construction
- `plugin/src/faces.rs`: Apply's face analysis (axis, interval, shaft or bore)
- `plugin/src/ops.rs`: the entries and the recipes kept in the design (`storage@0.1`)
- `plugin/src/panel.rs`: the docked panel's declarations and rows (one definition feeds
  both `plugin.json` and the component's `describe`)
- `plugin/src/manifest.rs`: generates `package/printable-threads/plugin.json`, so the
  presets' form defaults come from the same table the plugin validates against
- `plugin/wit-panel/plugin.wit` (default build, SolidCraft 0.50) and `plugin/wit/plugin.wit`
  (`--no-default-features`, SolidCraft 0.47): the `craft:plugin@0.2.0` WIT of each release,
  plus this plugin's narrowed world
- `package/printable-threads/tests/*.json`: cases `solidcraft-cli plugin test` runs in the real
  host, including Apply on fixture designs

`cargo run --bin pt-dev -- script '{"preset":"small"}'` prints the commands Create sends, as a
script `solidcraft-cli run` replays without the plugin: useful when changing the construction.
