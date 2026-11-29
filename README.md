# Printable Threads

Modeled, printable FDM threads for two CAD programs, built from the same thread logic:
circular On Center and rounded trapezoidal sections, 1–4 starts, left/right hand, knob screws,
matching nuts and blind caps, and threads applied to existing shafts and bores.

- **[Autodesk Fusion add-in](#autodesk-fusion-add-in)**: a dependency-free Python add-in with
  Create, Apply, Edit and Fit Test.
- **[SolidCraft plugin](#solidcraft-plugin)**: a sandboxed WebAssembly plugin with Create,
  Apply, Edit, size presets and a thread list panel. Every thread is parameter-driven
  SolidCraft history.

## Download

One click downloads the newest build of each:

| For | Download | Then |
|---|---|---|
| Fusion on macOS | **[PrintableThreads-Fusion-macOS-unsigned.pkg](https://github.com/ealitt/PrintableThreads/releases/download/fusion-latest/PrintableThreads-Fusion-macOS-unsigned.pkg)** | [Install](#install-the-fusion-add-in) |
| Fusion on Windows | **[PrintableThreads-Fusion-Windows-unsigned.exe](https://github.com/ealitt/PrintableThreads/releases/download/fusion-latest/PrintableThreads-Fusion-Windows-unsigned.exe)** | [Install](#install-the-fusion-add-in) |
| Fusion, manual ZIP | [PrintableThreads-Fusion.zip](https://github.com/ealitt/PrintableThreads/releases/download/fusion-latest/PrintableThreads-Fusion.zip) | [Installation guide](docs/INSTALLATION.md) |
| SolidCraft 0.50 or later | **[PrintableThreads-SolidCraft.zip](https://github.com/ealitt/PrintableThreads/releases/download/solidcraft-latest/PrintableThreads-SolidCraft.zip)** | [Install](#install-the-solidcraft-plugin) |
| SolidCraft 0.47–0.49 (no panel) | [PrintableThreads-SolidCraft-0.47.zip](https://github.com/ealitt/PrintableThreads/releases/download/solidcraft-latest/PrintableThreads-SolidCraft-0.47.zip) | [Install](#install-the-solidcraft-plugin) |

These links point at the rolling `fusion-latest` and `solidcraft-latest` releases, which the
release workflows refresh on every release ([Releases](#releases)). Versioned downloads, signed
Fusion installers when available, and checksums are on the
[Releases page](https://github.com/ealitt/PrintableThreads/releases). The repository is currently
private, so downloads need GitHub access.

## Index

- [Download](#download)
- [Autodesk Fusion add-in](#autodesk-fusion-add-in): [install](#install-the-fusion-add-in),
  [Mac installer blocked](#mac-installer-blocked), [Windows installer blocked](#windows-installer-blocked),
  [Defender](#windows-defender-quarantine-or-malware-detection), [commands](#commands),
  [printing and dimensions](#printing-and-dimensions), [development](#fusion-development),
  [signing setup](docs/SIGNING-SETUP.md)
- [SolidCraft plugin](#solidcraft-plugin): [install](#install-the-solidcraft-plugin),
  [commands](#solidcraft-commands), [panel](#thread-list-panel), [build](#build-the-solidcraft-plugin),
  [full plugin guide](solidcraft/README.md)
- [Releases](#releases)

## Autodesk Fusion add-in

A dependency-free Python add-in for modeled FDM threads: circular On Center and rounded
trapezoidal profiles, 1–4 starts, left/right hand, knob screws, matching nuts/blind caps,
cylindrical-face application, and fit coupons. Dimensions are entered with Fusion's native
unit-aware controls. Source: [`PrintableThreads/`](PrintableThreads).

### Install the Fusion add-in

Download the installer for your system from [Download](#download) (or a specific version
from [Releases](https://github.com/ealitt/PrintableThreads/releases), tags `v*`).

Close Fusion, double-click your installer, then reopen Fusion. Open **Design → Solid → Create → Printable Threads** at the bottom of Create. If missing, press **Shift+S → Add-Ins → PrintableThreads → Run**, then enable **Run on Startup**. Fresh installs default to startup enabled; upgrades can retain Fusion's prior preference.

**No separate Python is needed for the native installers.** Upgrades back up the previous installation and preserve saved settings. The Mac package requests administrator authorization; Windows installs for your user without elevation.

These engineering-preview installers are **unsigned**, and the Mac package is **not notarized**. OS security prompts or blocks are possible. The repository is currently private and requires GitHub access. See the [installation guide](docs/INSTALLATION.md) for security prompts, the manual ZIP method, uninstalling, signing and Autodesk App Store options.

An automated signing workflow is now available, but publisher accounts and credentials
are not configured yet. See [one-time signing setup](docs/SIGNING-SETUP.md). Current
release files keep their unsigned labels until real platform verification succeeds.

#### Mac installer blocked

For the unsigned package downloaded into your **Downloads** folder, open
**Terminal** and remove only its quarantine attribute. The one-click download is named
`PrintableThreads-Fusion-macOS-unsigned.pkg`; a versioned release's file is
`PrintableThreads-<version>-macOS-unsigned.pkg`, so change the name to match:

```sh
xattr -d com.apple.quarantine ~/Downloads/PrintableThreads-Fusion-macOS-unsigned.pkg
```

Then open the installer:

```sh
open ~/Downloads/PrintableThreads-Fusion-macOS-unsigned.pkg
```

Optionally check the remaining attributes:

```sh
xattr -l ~/Downloads/PrintableThreads-Fusion-macOS-unsigned.pkg
```

If `com.apple.quarantine` is absent, it has been removed. An error saying that the
attribute does not exist means it was already absent. Change the path if you saved
the package elsewhere or downloaded another version. Use `xattr -d` instead of
`xattr -c`: `-d` removes just the named attribute; `-c` clears all extended attributes.
No `sudo` or recursive removal is needed for this downloaded package.

This removes the downloaded-file quarantine marker; it does **not** sign, notarize
or scan the installer. Use it only for a release you trust. Other security checks or
managed-device policies can still block installation.

**Without Terminal:** double-click the package, dismiss the warning, then open
**System Settings → Privacy & Security → Security → Open Anyway**. Authenticate and
confirm, then follow the installer. This is [Apple's supported per-file exception](https://support.apple.com/en-us/102445).

#### Windows installer blocked

Windows can attach a **Mark of the Web** (`Zone.Identifier`) to downloaded files.
Its closest equivalent to the Mac command is **Unblock-File**. After checking that
you trust the download, open **PowerShell** and run:

```powershell
Unblock-File -LiteralPath "$env:USERPROFILE\Downloads\PrintableThreads-Fusion-Windows-unsigned.exe"
```

Then double-click the installer in Downloads. If you saved it elsewhere, change the
path. No administrator PowerShell session is normally needed for your own download.

**Without PowerShell:** right-click the `.exe` in File Explorer → **Properties →
General**, select **Unblock** if shown, then **Apply → OK**. Microsoft's
[Unblock-File reference](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.utility/unblock-file)
confirms that this removes the download marker and performs the same action as that checkbox.

For an **unrecognized-app** SmartScreen warning such as **Windows protected your PC**,
**More info → Run anyway** may be available for a download you trust. See
[Microsoft's installer guidance](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/publish-first-app).
Unblocking does not add a signature or override Defender antivirus, Smart App Control,
or organizational policy; some blocks offer no per-file exception.

#### Windows Defender quarantine or malware detection

A Defender antivirus detection is different from an unsigned/unknown-publisher
warning. If the installer disappears or Defender reports a threat, open **Windows
Security → Virus & threat protection → Protection history** and expand the matching
entry to see the detected threat, affected file and action taken.

`Unblock-File` does not restore a quarantined file. Do not assume a detection is a
false positive merely because this installer is unsigned. If it appears incorrect,
record the detection name and file hash and report it to the publisher for review.
Microsoft's [Protection History guide](https://support.microsoft.com/en-us/windows/security/windows-security/protection-history-in-the-windows-security-app)
explains quarantine and restore actions; restoration can cause the file to be detected
again. Avoid disabling antivirus or adding broad folder exclusions to install the add-in.

### Commands

**Create Printable Thread** generates a screw, female member, or matched pair as separate components. The main dialog follows Fusion's Coil workflow and starts with five main values:

- **Diameter** — the Coil diameter: the circular section center follows this diameter. The base shaft also uses this diameter.
- **Pitch** — axial spacing between neighboring thread ridges.
- **Section size** — full diameter of the circular section, matching Fusion Coil’s **Circular / On Center** setting. The section is centered on the shaft surface. In the default cut-screw mode, the screw outside diameter stays at Diameter and the groove reaches half a section size inward. With the swapped joined-screw mode, outside diameter = Diameter + Section size.
- **Starts** — number of intertwined helices, from 1 to 4. Lead is pitch × starts.
- **Thread length** — axial length to cover. Revolutions are calculated as `length ÷ (pitch × starts)`.
- **3D print tolerance** — initially **0.2 mm**. Circular Create and Apply use a uniform offset normal to every nut mating surface, including the straight bore and curved thread. The bore grows by 0.4 mm in diameter; the screw remains nominal.

Outside diameter, lead, revolutions, and fit are shown as derived values. The Output dropdown chooses the part to create. **More Options** is collapsed until needed and contains handedness, fit, custom cross-section, knob, female-part, and placement controls. Female diameter follows the main diameter and section size until edited. **Knob sizing → Automatic** scales diameter and thickness with the thread outside diameter; choosing **Custom** or editing either knob dimension preserves your override. Automatic knob dimensions remain linked to native thread parameters after creation. Create and Apply share the latest valid thread settings while retaining separate head settings. Every input includes a short tooltip and a longer plain-language explanation.

**More Options → Cross-section** defaults to **Circular / On Center**. The diameter and section-size conventions follow [Autodesk’s Coil reference](https://help.autodesk.com/cloudhelp/ENU/Fusion-Model/files/SLD-REF-COIL.htm). For example, diameter 12 mm and section size 2 mm make a cut screw with outside diameter 12 mm and groove-bottom diameter 10 mm; the swapped joined screw has outside diameter 14 mm. Use one start to match Coil pitch directly; with multiple starts the helix lead is Pitch × Starts. Thread length is trimmed to the requested axial interval, and knobs/entries are additional thread-tool features. Circular nut construction offsets the mating geometry by the requested normal clearance.

**Balanced and Custom retain the original legacy construction**, trapezoidal profiles, radial-height sizing, and separate radial/flank allowances. Their native surface-offset rewrite is unfinished: Fusion rejects some rounded-profile offsets. These options remain usable, but they are not part of the native parametric conversion. Existing body recipes preserve their original shape when loaded by Edit. Last-used settings from older versions migrate to a circular section with twice the previous radial height, preserving the outside diameter.

**More Options → Swap cut / join** is off by default: the screw has a cut groove and the nut has a joined inward rib. Turn it on for a joined screw rib and a cut nut groove. The setting is remembered. Existing body recipes retain their original behavior when edited. For circular profiles, the default nut rib is offset inward normally and the entire straight bore is enlarged consistently. Swap uses an outward normal offset of the nut cutting tool.

Nut threads extend full-depth to both planar end faces and are trimmed flush. Entry taper affects the screw only.

Circular Create and Apply finish the cylindrical thread lands with a native **Print edge chamfer**, inside the same timeline group. Its distance is `min(0.2 mm, section size / 10, (pitch − section size) / 4)`: normal sections get 0.2 mm, while small or closely spaced sections get less. Fusion tries smaller distances if the first size fails; an unsolvable finish is skipped rather than failing the thread. Edit `PT…_edge_chamfer` in Change Parameters to adjust it. The fast mesh preview shows placement and thread dimensions; the small chamfer appears in the completed solid. Existing operations and legacy Balanced/Custom geometry are unchanged.

New standalone parts are placed for printing on the **ZX plane (Y=0)**, with their thread axes pointing along **+Y**. Screws rest on their flat knob/head face or, without a head, their end. Nuts rest on their flat face, and blind caps on their outside floor. Position Y offsets this print plane. Top/Bottom views look along the thread axes when Fusion uses its default Y-up orientation. Apply preserves the selected cylinder’s axis and placement.

The construction component’s local Z remains its screw axis; positions use the root component's coordinates. Phase is measured from +X toward +Y. The default is a 12 mm Coil diameter, 3 mm pitch, 18 mm thread, 2 mm circular section and six-lobe knob; the default cut screw has a 12 mm outside diameter. Female engagement is independent of shaft length. Caps have a floor below Z=0; the floor is a designed stop, not guaranteed tip clearance for every insertion depth.

Fusion's current New Document command creates an empty Part design, which cannot contain the separate components used by this add-in. Printable Threads promotes a completely empty Part document to Hybrid design intent when you click OK. Opening and cancelling the dialog leaves the document unchanged. Create and Apply can also promote populated Part documents on OK. Fit Test requires Hybrid or Assembly intent for populated Part documents.

**Apply Printable Thread** accepts one or more cylindrical or circular drafted faces across separate solid bodies and component occurrences. Faces must share a rotational surface in assembly coordinates; planar faces, mismatched diameters/tapers and unrelated axes receive specific errors. All targets share the same helix phase and axial interval. Gaps remain empty, and bodies outside a shortened interval are left unchanged. Partial cylinders, mold slots, and oblique ends are supported. The thread has a common axis and phase across the cut. Joined ribs are trimmed against an expanded copy of the selected part so planar cut boundaries stay empty; all resulting fragments are retained. Drafted parts use a straight reference thread at the largest outside diameter or smallest bore diameter, and excessive draft for the section size is rejected. This creates a straight mating thread, not a tapered fastener.

Select all faces, then enable **Solid Preview (Beta)** to inspect a shaded result with visible solid edges and without Fusion's blue selection overlay. Disable it to change the selection. It creates a cached snapshot on demand. Editing settings clears the old snapshot without rebuilding geometry; click **Refresh Solid Preview** when ready. Refresh still uses Fusion’s main-thread kernel and can pause briefly on complex geometry. Thread tools are shared across targets, meshes are cached, and edges are batched. The preview uses a kernel sweep and solid booleans; native normal-clearance finishing and optional edge chamfers can differ slightly. Cancel restores visibility and removes temporary features. Part previews preserve Part design intent. Apply promotes Part to Hybrid on OK for editable native construction. Reverse axis chooses the opposite axial bound. Each selected body participates in its own Combine; split results are preserved, and a failed native batch rolls back all its targets. Knobs and entry taper are disabled. Repeated occurrences share the native body. Compatible local thread phases are applied once; if selected shared instances require different local geometry, make them independent with Paste New first.

Create, Apply, and Fit Test can insert features at the current timeline marker, including in the middle of the history. Apply uses the selected cylinder as it exists at that point; later features recompute through Fusion. Opening or cancelling the dialog does not move the marker.

**Edit Printable Thread** loads the recipe from one selected owned body. It generates and validates the replacement before updating its base feature. This command is deliberately limited to the latest creation operation, with no additional component features or assembly joints. This command preserves editing of legacy owned bodies. New circular threads are edited through **Modify → Change Parameters**, using their `PT1_…`, `PT2_…` parameter sets, or through the individual native features inside their timeline group. Applied circular threads use these same native controls. Moving the timeline marker back is not an edit workaround.

**Printable Thread Fit Test** makes a short screw and four female coupons with physical dot marks on the top rim. Their clearances follow the main tolerance input; at the default 0.2 mm they are:

| Dots | Radial clearance per side | Diameter increase |
|---|---:|---:|
| 1 | 0.10 mm | 0.20 mm |
| 2 | 0.20 mm | 0.40 mm |
| 3 | 0.30 mm | 0.60 mm |
| 4 | 0.45 mm | 0.90 mm |

Axial clearance is independently applied to each flank. This regenerates a wider/larger cutter with unchanged lead; it is not a uniform scale or a surface-normal offset. Coupon component names include their clearance. Coupon sets are not individually editable through Edit.

**Live Preview** is available and enabled in every tool. It uses display-only Custom Graphics meshes, so changes to diameter, pitch, thread size, length, handedness, starts, output, and fit appear immediately without creating timeline features. The preview is deliberately approximate and translucent; **OK** creates the exact native Coil construction for circular Create/Apply, or the original guided-sweep solid for legacy commands. Turn Live Preview off for exceptionally large assemblies. Cancel or closing the dialog removes the preview.

Each tool remembers its last valid settings, including changes made before Cancel, across reopening and Fusion restarts. Updates and reinstalls preserve them. Saved dimensions are numeric values; references to document-specific user parameters are not carried into other documents. Edit loads the selected body’s saved recipe.

Settings are stored in `~/Library/Application Support/PrintableThreads/settings.json` on macOS and `%APPDATA%\PrintableThreads\settings.json` on Windows.

### Printing and dimensions

Pitch means adjacent-ridge spacing. Lead = starts × pitch. For example, three starts at 2 mm pitch gives 6 mm/revolution. A 12 mm working interval contains two revolutions of each start.

Print with the thread axis vertical as an initial calibration choice. Rounded profiles do not guarantee support-free printing. Check underside slopes and the blind cap orientation in your slicer. Record material, nozzle, layer height and slicer compensation using [the calibration sheet](docs/PRINT-CALIBRATION.md). No physical fit result is claimed yet.

Circular Create and Apply generate native **Coil, Extrude, Offset Faces, Move, Mirror, Circular Pattern, Loft, and Combine** features, grouped as one operation. Edit `PT1_pitch`, `PT1_section`, `PT1_length`, `PT1_engagement`, `PT1_tolerance`, `PT1_starts`, or `PT1_phase` in **Modify → Change Parameters** to recompute the corresponding geometry. Each subsequent operation gets its own numbered parameter set. Knob thickness and blind floor use a parametric Move to keep their flat base on the print plane. Output, handedness, knob type, cap presence, and whether an entry taper exists are structural choices selected at creation; changing those choices requires a new operation or manual feature edits.

Fusion rejects zero-distance Offset Faces. A thread created with zero tolerance has no offset feature; recreate it to add a positive tolerance. Keep a positive offset when editing an existing tolerance feature.

Existing operations remain unchanged. Balanced/Custom, Fit Test, and legacy Edit retain static base geometry with stored recipes and regeneration; they are not fully associative native thread features.

### Fusion release scope

This is a **0.5.6 release**, not a standardized fastener or commercial bottle-thread library. Implemented: circular On Center, rounded trapezoid (radius zero gives sharp trapezoid), axial/radial fit controls, end trimming, standalone entry easing, lobed/cylindrical knobs, independent engagement, caps, multistart, handedness, responsive Custom Graphics preview, basic owned regeneration and cylindrical application.

Deferred from the outline: triangle profile families, separate crest/root radius controls, native conversion of the advanced trapezoidal profiles, shoulder relief/runout, knob edge fillets, hex blanks, standalone face/center placement, manipulators, turns-driven UI, advanced external cut-groove mode, associative legacy regeneration, an add-in dialog for editing native thread groups and custom timeline features. Unsupported selections fail with an explanation. See [validation evidence and outstanding checks](docs/TEST-RESULTS.md).

### Fusion development

Run `python3 -m unittest discover -s tests -v` for pure mathematical tests. Run `diagnostics/ThreadGeometryProbe` through Fusion's Scripts dialog for geometry and integration tests. It opens a new document, writes `docs/probe-result.json`, and on success exports an F3D and PNG. It never uses the current user document for test geometry.

The legacy backend uses two exact `TemporaryBRepManager.createHelixWire` rails and a native guided sweep, then kernel boolean clipping and joining. It constructs tangent sketch arcs before sweeping; it does not fillet long helical edges or use a faceted mesh approximation. API details and observed failures are in [API notes](docs/API-NOTES.md).

### Fusion native validation

The installed 0.5.2 Create and Apply dialogs were exercised in Fusion, including regular external/internal cylinders and timeline insertion before a later feature. Circular clearance checks use actual solid containment on both straight and curved mating faces. Native parameter recomputation, option combinations, and rotated component placement are checked through the user-enabled [local Fusion MCP](http://127.0.0.1:27182/mcp). See [native circular results](docs/native-circular-regression-probe.json) and [installed command evidence](docs/installed-create-False-False-probe.json).

A minimal original F3D template supplies the native editable Coil because [Fusion’s CoilFeatures API](https://help.autodesk.com/cloudhelp/ENU/Fusion-360-API/files/fusion_CoilFeatures.htm) has no creation method. [Archive import](https://help.autodesk.com/cloudhelp/ENU/Fusion-360-API/files/core_ImportManager_importToTarget2.htm) cannot run inside command events, so OK captures inputs and queues construction on the main thread after the dialog closes. Imported placements are captured in native timeline snapshots before Coil recomputation.

0.5.1 adds native circular thread-land chamfers, main-input Starts, and +Y placement from ZX. See [print-finish validation](docs/PRINT-FINISH-0.5.1.md).

0.5.2 consolidates the lobed knob into one sketch and one joining extrusion, simplifies nut blanks and the entry taper, and removes redundant cutting-tool trims. The default native pair falls from 73 to 34 timeline entries; 12-lobe pairs fall from 97 to 34. See [optimization evidence](docs/OPTIMIZATION-0.5.2.md).


0.5.3 fixes section-size validation on short threads, reports axis/pitch/draft limits explicitly, adds multiple-face interrupted/drafted Apply, and adds solid inspection previews. The 3.65 mm regression uses a 4 mm cylinder, 5 mm pitch and 3 mm circular section. A 4 mm section on that cylinder reaches the axis and is rejected with that explanation. See [Fusion geometry regression](docs/short-interrupted-probe.json), [real command commit](docs/solid-preview-command.json), and [solid preview](docs/solid-preview.png).


0.5.4 extends Apply and Solid Preview across separate bodies and assembly occurrences. Automatically measured diameter and thread length display at most three significant figures while exact geometry and parameter values are retained. See [cross-body tests](docs/multi-body-probe.json) and [gap/shared-instance tests](docs/multi-body-edge-probe.json).

0.5.5 marks Solid Preview as beta and makes it an on-demand cached snapshot. Parameter edits perform no kernel preview work; Refresh builds a shared tool once for all targets. Automatic heads scale with the thread diameter, custom heads retain their dimensions, and generated bodies retain complete recipes. See [preview and head validation](docs/RELEASE-0.5.5.md).

## SolidCraft plugin

A [SolidCraft](https://solidcraft.io/) plugin with the same thread logic, written in Rust and
compiled to a sandboxed WebAssembly component: no Python, no installer, no file or network
access. Everything it builds is ordinary SolidCraft history (Coil, patterns and booleans in one
timeline folder per thread) driven by `PTn_*` user parameters. Source: [`solidcraft/`](solidcraft);
full guide: [solidcraft/README.md](solidcraft/README.md).

### Install the SolidCraft plugin

1. [Download](#download) `PrintableThreads-SolidCraft.zip` (SolidCraft 0.50 or later) or
   `PrintableThreads-SolidCraft-0.47.zip` (0.47–0.49, without the panel).
2. In SolidCraft open **File › Plugins…**, choose **Install**, pick the zip and confirm. The
   plugin asks for no folders and no command groups.
3. Restart SolidCraft. The **Model** tab's **Plugins** group shows **Create Thread**,
   **Apply Thread**, **Edit Thread** and **Thread List**.

Tested in SolidCraft 0.50 and 0.51.1.

### SolidCraft commands

- **Create Thread**: a knob screw, a nut or cap, or a matched pair. Presets cover knob screws of
  8–30 mm and 40/70 mm containers with lids. Choose grooved-screw or ribbed-screw pairing,
  circular or rounded-trapezoid section, starts, hand, print tolerance, edge chamfer, knob and
  entry taper. SolidCraft previews the result while the form is open.
- **Apply Thread**: select shafts or bores (detected automatically). Coaxial faces share one
  helix, and the thread ends flush at each face's ends. Long threads are swept in segments: a
  30 x 100 mm rod takes about 10 s.
- **Edit Thread**: select a threaded body to reopen its form, filled in, and rebuild it in place.
- **Change Parameters**: every size is a `PTn_*` parameter that reshapes the thread live.

### Thread List panel

**Thread List** opens a small panel docked on the left, below the Browser (it can also dock on
the right). It never docks at the bottom, so the History bar keeps its space. It lists each
thread's prefix, part, diameter, pitch, section size and tolerance; double-click a row to edit it,
and press **Refresh** after changing the design. Collapse it with the arrow in its header.

### Build the SolidCraft plugin

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-tools --locked
./solidcraft/build.sh
```

The script runs the unit tests, builds both components, checks them with `solidcraft-cli plugin
check`, runs the host tests in `solidcraft/package/printable-threads/tests` when `solidcraft-cli`
is installed, and writes both zips to `solidcraft/dist/`.

## Releases

Each program is released on its own version and tag; the workflows build, test and publish
everything, so a release is one tag push.

| Program | Version lives in | Tag | Workflow | Release assets |
|---|---|---|---|---|
| Fusion | `PrintableThreads/PrintableThreads.manifest` | `v<version>`, e.g. `v0.5.6` | [Build installers and release](.github/workflows/release.yml) | `.pkg`, `.exe`, `.zip`, `SHA256SUMS.txt` |
| SolidCraft | `solidcraft/plugin/Cargo.toml` | `solidcraft-v<version>`, e.g. `solidcraft-v0.3.1` | [SolidCraft plugin](.github/workflows/solidcraft-plugin.yml) | two `.zip`, `SHA256SUMS.txt` |

To publish, update the version, add the notes (`docs/RELEASE-<version>.md` for Fusion, the top
section of `solidcraft/CHANGELOG.md` for SolidCraft), commit, then push the tag:

```sh
git tag v0.5.6 && git push origin v0.5.6
```

```sh
git tag solidcraft-v0.3.1 && git push origin solidcraft-v0.3.1
```

The workflow checks that the tag matches the version, builds on its runners (macOS and Windows
for Fusion, Linux for SolidCraft), runs the tests, and publishes a versioned release whose notes
start with direct download links. It then refreshes the rolling `fusion-latest` or
`solidcraft-latest` release with fixed file names, which the [Download](#download) links use.
The Fusion release stays marked as GitHub's Latest; SolidCraft releases are not. Signed Fusion
installers are added to a versioned release afterwards by
[Sign and notarize an existing release](.github/workflows/sign-release.yml) once signing is set
up ([signing setup](docs/SIGNING-SETUP.md)). Pull requests that touch `solidcraft/` build and test
the plugin without publishing.

To point a rolling release at an existing version without rebuilding (for example the first
time, for Fusion v0.5.5), run [Refresh one-click downloads](.github/workflows/latest-downloads.yml)
from the Actions tab with the program and tag.
