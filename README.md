PilotMaterial is part of DeskPilot Studio. It is a modified version of MaterialCraft by the ArtCraft team
(https://github.com/storytold/materialcraft), used under the MIT OR Apache-2.0 licence. The ArtCraft name and
logos have been removed; nothing here is made, sponsored or endorsed by the ArtCraft Team.

<p align="center">
  <a href="https://github.com/storytold">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/brand/deskpilot-logo-white.svg">
      <img alt="DeskPilot" src="docs/brand/deskpilot-logo.svg" width="200">
    </picture>
  </a>
</p>

<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/com.deskpilot.pilotmaterial.png" width="128" height="128" alt="PilotMaterial icon: an engraved rhino on a teal tile">
</p>

<h1 align="center">PilotMaterial</h1>

<p align="center">
  <b>Procedural materials; an open-source, node-based material designer, built in pure Rust.</b>
</p>

<p align="center">
  Build procedural materials from primitives and functions in a node graph, watch them
  update live in 2D and on a 3D model, and export the maps for any engine. It runs natively on
  macOS, Windows, Linux and FreeBSD, and in the browser via WebAssembly. Built by the upstream authors.
</p>

<p align="center">
  <img alt="Status: in active development" src="https://img.shields.io/badge/status-in%20active%20development-178a9c?style=flat-square">
  <img alt="Written in pure Rust" src="https://img.shields.io/badge/pure-Rust-b83a24?style=flat-square&logo=rust&logoColor=white">
  <img alt="Runs on macOS, Windows, Linux, FreeBSD and the web" src="https://img.shields.io/badge/runs%20on-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux%20%C2%B7%20FreeBSD%20%C2%B7%20Web-555555?style=flat-square">
  <img alt="MCP server for agents" src="https://img.shields.io/badge/agents-MCP%20server-555555?style=flat-square">
  <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-555555?style=flat-square">
  <br>
  <a href="https://sonarcloud.io/project/overview?id=storytold_pilotmaterial"><img alt="Scanned by SonarCloud" src="https://img.shields.io/badge/Scanned_by-SonarCloud-4b9fd5?style=flat-square&logo=sonarqubecloud&logoColor=white"></a>
  <a href="https://coderabbit.ai"><img alt="Reviewed by CodeRabbit" src="https://img.shields.io/coderabbit/prs/github/storytold/pilotmaterial?style=flat-square&label=Reviewed%20by%20CodeRabbit&logo=coderabbit"></a>
</p>

<p align="center">
  <a href="https://github.com/storytold"><img alt="Join the DeskPilot community on Discord" src="https://img.shields.io/badge/Join%20us%20on%20Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" height="40"></a>
</p>

<p align="center">
  <a href="https://github.com/storytold/materialcraft"><b>PilotMaterial on github.com/storytold</b></a> ·
  <a href="https://github.com/storytold">DeskPilot</a> ·
  <a href="https://github.com/storytold">All DeskPilot apps</a>
</p>

<br>

<p align="center">
  <img src="docs/images/pilotmaterial-workspace.png" alt="The PilotMaterial workspace: the explorer and node library on the left; a brick wall material as a node graph with live thumbnails in the middle, over a 3D view of a rounded cube in red brick and a 2D view of the base color; the brick generator's parameters on the right" width="100%">
  <br><sub><b>The workspace</b>: explorer, library, node graph, 3D view, 2D view and properties</sub>
</p>

> [!NOTE]
> **DeskPilot is a community of artists from all walks of life.** Painters, sculptors, game
> artists, material and texture artists, photographers, filmmakers, illustrators, designers,
> hobbyists, and people who picked up a stylus last week. If you make things, you belong here.
> **[Come say hi on Discord](https://github.com/storytold).**

<p align="center">
  <a href="#a-look-around">A look around</a> ·
  <a href="#made-in-pilotmaterial">Made in PilotMaterial</a> ·
  <a href="#why-pilotmaterial">Why PilotMaterial</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#status">Status</a> ·
  <a href="#downloads">Downloads</a> ·
  <a href="#the-crafting-apps">The DeskPilot apps</a> ·
  <a href="#license-and-credits">License</a>
</p>

## A look around

These screenshots show the earlier procedural library. The current build uses the primitive
catalog described in [the primitive workflow](docs/atomic-workflow.md).

<table>
<tr>
<td width="50%" valign="top">
  <img src="docs/images/pilotmaterial-wood.png" alt="A wood planks graph: anisotropic noise warped by Perlin noise and multiplied over a plank pattern, shown on the rounded cube and in the 2D view" width="100%">
  <p align="center"><sub><b>Wood planks</b>: anisotropic grain, warped and laid over planks</sub></p>
</td>
<td width="50%" valign="top">
  <img src="docs/images/pilotmaterial-lava.png" alt="A lava rock graph: Voronoi plates with cracks and glowing seams, as dark rock with orange emissive cracks on the rounded cube" width="100%">
  <p align="center"><sub><b>Lava rock</b>: cracked plates over glowing emissive seams</sub></p>
</td>
</tr>
<tr>
<td width="50%" valign="top">
  <img src="docs/images/pilotmaterial-new-graph.png" alt="The New graph dialog: template spheres for empty, PBR, brick wall, stone tiles, wood planks, painted metal plates, rusty metal, lava rock, polished marble, wicker weave, woven fabric and mossy ground, with the graph name and size" width="100%">
  <p align="center"><sub><b>New graph</b>: start from a PBR template or a sample material</sub></p>
</td>
<td width="50%" valign="top">
  <img src="docs/images/pilotmaterial-ground.png" alt="A mossy ground graph: stones height-blended with dirt and moss grown in the crevices, on the rounded cube and in the 2D view" width="100%">
  <p align="center"><sub><b>Mossy ground</b>: stones and dirt height-blended, with moss in the gaps</sub></p>
</td>
</tr>
</table>

## Made in PilotMaterial

These historical renders used the former Rust library and are no longer bundled as templates.
They were built from
its own procedural nodes (no photos, scans or textures from anywhere else) and rendered by
`pilotmaterial-cli render --scene sphere --full --hq` (the height output displaces the mesh, with
ray-traced ambient occlusion and a shadowed key light).

<p align="center">
  <img src="docs/images/pilotmaterial-materials.png" alt="Eight material spheres: red brick, lava rock with glowing cracks, blue painted metal plates with rivets, wood planks, wicker weave, mossy ground, cracked stone tiles and polished white marble" width="100%">
</p>
<p align="center"><sub>Brick wall · Lava rock · Painted metal plates · Wood planks<br>Wicker weave · Mossy ground · Stone tiles · Polished marble</sub></p>

## Why PilotMaterial

- **Familiar.** The layout, panels, menus and gestures material artists already know: a package
  explorer, a library of nodes with previews, the node graph with live thumbnails, a 3D view, a 2D
  view and a properties panel with base and specific parameters (Levels is edited over a
  histogram of its input, see [docs/levels-editor.md](docs/levels-editor.md)). Space opens the
  node search.
- **Fast.** Every node cooks on every CPU core, and a content-addressed cache means an edit
  re-cooks only what lies downstream.
  Cooking runs on a worker thread, so the UI never waits.
- **Tileable by design.** Noises and patterns live on whole-number lattices, so everything tiles
  seamlessly at any resolution, from 16 px to 8K.
- **Robust.** No panics in shipped code, every command tested with hostile input, every node cooked
  with odd inputs in tests, undo from snapshots, and native SBS project files. Save `.sbs` with an
  adjacent `resources/` folder, or a self-contained `.mcraft` ZIP with `package.sbs` and `resources/`.
- **Open.** Export base color, normal, roughness, metallic, height and ambient occlusion as PNG,
  JPEG, TGA, BMP, WEBP, EXR or HDR at 8, 16 or 32 bits, with your own file name pattern.
- **Works with PilotTexture.** **File ▸ Send to PilotTexture** puts a material on PilotTexture's
  shelf as a portable `.mcmat`; painted onto a mesh there, its graph inputs stay live sliders and
  colors, re-cooked by PilotMaterial at the texture set's resolution with the mesh's baked maps
  feeding the graph's input nodes.
- **Agent-native.** Every menu item and edit is a command you can drive from the CLI, a JSON
  control channel (including synthetic mouse and keyboard input) or an **MCP server**, so Claude
  and other agents can build materials the way a person does.
- **Everywhere.** One codebase for the desktop apps and the same UI in the browser.

## Quick start

```sh
git clone https://github.com/storytold/materialcraft
cd pilotmaterial

cargo run --release -p pilotmaterial                          # desktop app
cargo run --release -p pilotmaterial -- package.sbs           # open an SBS package
cargo run --release -p pilotmaterial -- --control 7878        # + JSON control channel
cargo run --release -p pilotmaterial-cli -- mcp               # MCP server (stdio)
cargo run --release -p pilotmaterial-cli -- new pbr surface.sbs --name Surface
cargo run --release -p pilotmaterial-cli -- render surface.sbs surface.png --scene sphere --full --hq
cargo run --release -p pilotmaterial-cli -- export surface.sbs textures --format png --depth 16
cargo run --release -p pilotmaterial-cli -- export my.sbs out --set wear=0.7    # with a graph input "wear" set first
cargo run --release -p pilotmaterial-cli -- publish surface.sbs surface.mcmat --graph Surface
cargo run --release -p pilotmaterial-cli -- export surface.mcmat build/surface --profile materialx --size 512
cd apps/pilotmaterial-web && trunk serve                      # web build
cargo xtask ci                                                # fmt, clippy, tests, layering, wasm
```

You need Rust 1.95 or newer. The app opens with an empty graph in a new package; **File ▸ New ▸ Graph...**
starts from a PBR template or one of the sample materials.

### Use it from Claude Code and other agents

Register the MCP server with Claude Code, giving it the folders it may read and write:

```sh
claude mcp add pilotmaterial -- /path/to/pilotmaterial-cli mcp --read-root /work/materials --write-root /work/materials
```

To drive the running app instead, start it with `--control 7878` and bridge to it:

```sh
claude mcp add pilotmaterial-app -- /path/to/pilotmaterial-cli mcp --bridge 7878
```

The details are in [`docs/control-protocol.md`](docs/control-protocol.md).

## Status

PilotMaterial is under active development. [**ROADMAP.md**](ROADMAP.md) has the parity estimate by
area, the remaining work and what's next.

**Current focus (2026-11-16):** node behavior, regression coverage and SBS save/load. The old Rust
procedural library has been removed. The replacement includes 29 main-graph entries, 85 function
operations and four pattern node kinds. Start with **File → New → Atomic sample**.

See [the primitive workflow](docs/atomic-workflow.md) for usage, validation scope and limitations.
The [catalog status](docs/node-catalog-parity.md) records implemented behavior and remaining work.
Full numerical compatibility and arbitrary SBS interoperability remain unestablished.

**Workspace:** `crates/{core, geom, nodes, eval, formats, engine, render, automation, ui-egui}`
and `apps/{pilotmaterial, pilotmaterial-cli, pilotmaterial-web}`. The egui frontend is its own
crate, so the UI can be swapped without touching the engine; [`docs/architecture.md`](docs/architecture.md)
explains how it fits together.

Agent and contributor rules (clean room, the asset policy, no panics in shipped code, quality gates)
are in [`AGENTS.md`](AGENTS.md). Every bundled asset is listed with its licence in
[`ATTRIBUTION.md`](ATTRIBUTION.md).

## Downloads

**New to PilotMaterial?** Download it from the [PilotMaterial page on github.com/storytold](https://github.com/storytold/materialcraft). That's the easiest way to install it.

**Want a specific build or format?** On GitHub, the [latest release](https://github.com/storytold/materialcraft/releases/latest) has every build listed below, and [all releases](https://github.com/storytold/materialcraft/releases) has earlier versions and their notes. `<ver>` in the file names is the version number, and `SHA256SUMS.txt` lists a checksum for every file.

### Windows

| Build | Installer | Portable |
|---|---|---|
| x64 (64-bit Intel/AMD) | `pilotmaterial-<ver>-windows-x64.msi` | `pilotmaterial-<ver>-windows-x64-portable.zip` |
| arm64 (Snapdragon and other ARM PCs) | `pilotmaterial-<ver>-windows-arm64.msi` | `pilotmaterial-<ver>-windows-arm64-portable.zip` |
| x86 (32-bit) | `pilotmaterial-<ver>-windows-x86.msi` | `pilotmaterial-<ver>-windows-x86-portable.zip` |

### macOS

| Build | File | Notes |
|---|---|---|
| App, universal (Apple silicon + Intel) | `pilotmaterial-<ver>-macos-universal.dmg` | Signed and notarized |
| Command-line tool, universal | `pilotmaterial-cli-<ver>-macos-universal.zip` | Signed and notarized |

### Linux

| Format | x86_64 | aarch64 (ARM64) | Notes |
|---|---|---|---|
| AppImage | `pilotmaterial-<ver>-linux-x86_64.AppImage` | `pilotmaterial-<ver>-linux-aarch64.AppImage` | Runs anywhere; updates itself with [AppImageUpdate](https://github.com/AppImageCommunity/AppImageUpdate) (`.zsync` files) |
| Flatpak | `pilotmaterial-<ver>-linux-x86_64.flatpak` | `pilotmaterial-<ver>-linux-aarch64.flatpak` | Sandboxed; `flatpak install --user <file>` |
| Debian/Ubuntu | `pilotmaterial-<ver>-linux-x86_64.deb` | `pilotmaterial-<ver>-linux-aarch64.deb` | |
| Fedora/RHEL/openSUSE | `pilotmaterial-<ver>-linux-x86_64.rpm` | `pilotmaterial-<ver>-linux-aarch64.rpm` | |
| Tarball | `pilotmaterial-<ver>-linux-x86_64.tar.gz` | `pilotmaterial-<ver>-linux-aarch64.tar.gz` | Unpack anywhere |

### FreeBSD

| Build | File |
|---|---|
| x86_64 | `pilotmaterial-<ver>-freebsd-x86_64.tar.gz` |

### Web (WebAssembly)

| Build | File | Notes |
|---|---|---|
| Static site | `pilotmaterial-web-<ver>.zip` | Runs in a modern browser; host it on any static server |

## The DeskPilot apps

PilotMaterial is one of the **DeskPilot apps**: free, open-source creative tools from the
[DeskPilot](https://github.com/storytold) team, each written from scratch in Rust and each able to
stand on its own.

| | App | What it's for | Code | Learn more |
|:-:|---|---|---|---|
| <img src="https://raw.githubusercontent.com/storytold/pilotphoto/main/assets/app-icon/hicolor/64x64/apps/com.deskpilot.pilotphoto.png" alt="" width="32" height="32"> | **PilotPhoto** | Image editing: layers, masks, type and real PSD files | [GitHub](https://github.com/storytold/photocraft) | [Website](https://github.com/storytold/photocraft) |
| <img src="https://raw.githubusercontent.com/storytold/pilotvector/main/assets/app-icon/hicolor/64x64/apps/com.deskpilot.pilotvector.png" alt="" width="32" height="32"> | **PilotVector** | Vector illustration | [GitHub](https://github.com/storytold/vectorcraft) | [Website](https://github.com/storytold/vectorcraft) |
| <img src="https://raw.githubusercontent.com/storytold/pilottexture/main/assets/app-icon/hicolor/64x64/apps/com.deskpilot.pilottexture.png" alt="" width="32" height="32"> | **PilotTexture** | 3D texture painting | [GitHub](https://github.com/storytold/texturecraft) | [Website](https://github.com/storytold/texturecraft) |
| <img src="https://raw.githubusercontent.com/storytold/pilotmaterial/main/assets/app-icon/hicolor/64x64/apps/com.deskpilot.pilotmaterial.png" alt="" width="32" height="32"> | **PilotMaterial** | **Procedural materials with node graphs · you are here** | [GitHub](https://github.com/storytold/materialcraft) | [Website](https://github.com/storytold/materialcraft) |
| <img src="https://raw.githubusercontent.com/storytold/pilotfilm/main/assets/app-icon/hicolor/64x64/apps/com.deskpilot.pilotfilm.png" alt="" width="32" height="32"> | **PilotFilm** | Video editing, color and sound | [GitHub](https://github.com/storytold/filmcraft) | [Website](https://github.com/storytold/filmcraft) |
| <img src="https://raw.githubusercontent.com/storytold/pilotlight/main/assets/app-icon/hicolor/64x64/apps/com.deskpilot.pilotlight.png" alt="" width="32" height="32"> | **PilotLight** | Photo library and raw development | [GitHub](https://github.com/storytold/lightcraft) | [Website](https://github.com/storytold/lightcraft) |
| <img src="https://raw.githubusercontent.com/storytold/pilotpdf/main/assets/app-icon/hicolor/64x64/apps/com.deskpilot.pilotpdf.png" alt="" width="32" height="32"> | **PilotPDF** | Reading, organizing and protecting PDFs | [GitHub](https://github.com/storytold/pdfcraft) | [Website](https://github.com/storytold/pdfcraft) |
| <img src="https://raw.githubusercontent.com/storytold/pilotfx/main/assets/app-icon/hicolor/64x64/apps/com.deskpilot.pilotfx.png" alt="" width="32" height="32"> | **PilotFX** | Motion graphics and visual effects | [GitHub](https://github.com/storytold/effectcraft) | [Website](https://github.com/storytold/effectcraft) |
| <img src="https://raw.githubusercontent.com/storytold/pilotdesign/main/assets/app-icon/hicolor/64x64/apps/com.deskpilot.pilotdesign.png" alt="" width="32" height="32"> | **PilotDesign** | Page layout and publishing | [GitHub](https://github.com/storytold/designcraft) | [Website](https://github.com/storytold/designcraft) |
| <img src="https://raw.githubusercontent.com/storytold/pilotgrid/main/assets/app-icon/hicolor/64x64/apps/com.deskpilot.pilotgrid.png" alt="" width="32" height="32"> | **PilotGrid** | Spreadsheets and data | [GitHub](https://github.com/storytold/gridcraft) | [Website](https://github.com/storytold/gridcraft) |

And [**DeskPilot**](https://github.com/storytold) itself, our AI image and video studio for artists who want real control.

<br>

<p align="center">
  <a href="https://github.com/storytold"><img alt="Join the DeskPilot community on Discord" src="https://img.shields.io/badge/Join%20us%20on%20Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" height="40"></a>
</p>

<h3 align="center">Come make things with us</h3>

<p align="center">
  Our Discord is where artists of every kind hang out: people who paint, sculpt, model, build
  materials, shoot, draw, cut film, set type, and people still figuring out what they like to make.
  Share what you're working on, ask for help, tell us what's broken, or tell us what you wish these
  tools could do. Whatever your medium and however long you've been at it, you're welcome here.
</p>

<p align="center">
  <a href="https://github.com/storytold"><b>discord.gg/deskpilot</b></a> ·
  <a href="https://github.com/storytold">github.com/storytold</a> ·
  <a href="https://github.com/storytold">The DeskPilot apps</a> ·
  <a href="https://github.com/storytold/materialcraft">PilotMaterial</a>
</p>

## Star history

[![Star History Chart](https://api.star-history.com/svg?repos=storytold/pilotmaterial&type=Date&legend=top-left)](https://www.star-history.com/?repos=storytold%2Fpilotmaterial&type=date&legend=top-left)

## License and credits

PilotMaterial is dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
Copyright (c) 2026 ArtCraft Team and the MaterialCraft contributors. Required notices are in [NOTICE](NOTICE).

Bundled icons, images and other assets keep their own open licenses; each one is listed with its
author, source and license in [ATTRIBUTION.md](ATTRIBUTION.md).

Every material, noise, pattern, environment, library preview and mesh shown is generated
procedurally by PilotMaterial itself; no third-party textures, scans or models appear in the
screenshots. PilotMaterial is an independent, clean-room implementation of a node-based procedural
material workflow and is not affiliated with any other software vendor.

The app icon (an engraved rhino on PilotMaterial teal `#178a9c`) is original artwork made for this
project by its owner; its files and notes are in [`assets/app-icon/`](assets/app-icon/).

The DeskPilot name, wordmark and logos in [`docs/brand/`](docs/brand/) are trademarks of the
upstream authors and are not covered by this license. They may be used only unmodified, and only as
part of this repository and PilotMaterial, under [`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt).
Forks and modified versions must remove them.

<p align="center">
  <a href="https://github.com/storytold"><img alt="Join the DeskPilot community on Discord" src="https://img.shields.io/badge/Join%20us%20on%20Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" height="40"></a>
</p>

<p align="center">
  <a href="https://github.com/storytold"><img alt="DeskPilot" src="docs/brand/deskpilot-mark.svg" width="28"></a><br>
  <sub>Made by the <a href="https://github.com/storytold">DeskPilot</a> team and community.</sub>
</p>
