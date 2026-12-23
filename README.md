<p align="center">
  <a href="https://github.com/NaiSenshin/ShulkDS/releases/latest"><img src="packaging/badges/release.svg" alt="ShulkDS latest release"></a>
  <a href="https://github.com/NaiSenshin/ShulkDS/releases"><img src="packaging/badges/downloads.svg" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/Minecraft-Java%2026.3-5D9C3F" alt="Minecraft Java 26.3">
  <img src="https://img.shields.io/badge/Rust-stable-B7410E?logo=rust&logoColor=white" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-LGPL--3.0%20%2F%20MIT-3B2F7E" alt="LGPL-3.0 / MIT license"></a>
</p>

<p align="center">
  <a href="https://shulk.sensh.in/discord"><img src="packaging/badges/discord_button.svg" height="36" alt="Join ShulkDS Discord"></a>
  &nbsp;&nbsp;
  <a href="https://ko-fi.com/itssenshin"><img src="https://ko-fi.com/img/githubbutton_sm.svg" height="36" alt="Support me on Ko-fi"></a>
</p>

---

<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="packaging/badges/shulk_logo_light.png">
    <img src="packaging/badges/shulk_logo.png" alt="ShulkDS" width="300">
  </picture>
</h1>

ShulkDS is a dual-screen Android fork of [Horizon](https://github.com/horizon-rust/horizon) and [Starling](https://github.com/starling-client/starling), a Rust rewrite of *Minecraft: Java Edition 26.3*. It is built for dual-screen Android handhelds like the **Retroid Pocket Duo** and (somewhat) **AYN Thor**, inspired by the 3DS and Wii U editions of Minecraft.

> **Disclaimer:** Not an official Minecraft product, and not approved by or associated with Mojang or Microsoft. ShulkDS does not include any Minecraft `.jar` files, assets, or game data. On first launch, sign in with a Microsoft account that owns *Minecraft: Java Edition* and the app will download and set up 26.3 on your device.

<p align="center">
  <img src="packaging/screenshots/main_menu.png" alt="ShulkDS dual-screen main menu" width="400">
  &nbsp;&nbsp;
  <img src="packaging/screenshots/gameplay_map.png" alt="ShulkDS gameplay and live minimap" width="400">
</p>

## Highlights

- **Dual-screen gameplay:** Clean 3D view on the top screen while your map, inventory, and settings stay open on the bottom touchscreen.
- **Bottom screen dashboard:** Framed live minimap with clock, compass, coordinates, live biome detection, dimension icons, and FPS alongside a touch inventory and quick options.
- **Split-screen settings with previews:** Live comparison previews on the top screen while browsing themed settings tabs in light or dark mode below.
- **Clamshell sleep mode:** Automatically pauses, saves, and drops to 0 Hz when closing the lid on dual-screen devices, with Pause, Instant Resume, and Off options.
- **Console Edition & Classic menus:** Use controller-friendly Legacy4J layouts across inventory, crafting, statistics, advancements, and world options with a virtual mouse cursor.
- **Fast crafting & smart sorting:** Hold to craft or trade rapidly, with craftable recipes and affordable villager trades sorted to the far left.
- **Customizable hotbar & handheld scaling:** Place the hotbar at the bottom, top of the lower screen, or classic top screen, with clean scaling on Retroid Pocket Duo and AYN Thor.
- **Automatic in-game updates:** Checks GitHub Releases for new ShulkDS versions and installs updates directly on your handheld.
- **Optional Distant Horizons & upscaling:** Built-in LOD distant terrain (off by default in Options > Mods) alongside FSR upscaling and 2x frame generation.

## Known Issues & Planned Features

Known issues and planned features have moved to the [ShulkDS Discord](https://shulk.sensh.in/discord).

## Install

1. Download **`shulkds-1.1.0-arm64-v8a.apk`** from [Releases](https://github.com/NaiSenshin/ShulkDS/releases/latest).
   - Updating from `v1.0.x`: install the new APK right over your current install, or accept the in-game update prompt.
   - Updating from an older `0.8.0` test build: uninstall `0.8.0` first. Your worlds and settings in `/sdcard/ShulkDS` will stay intact.
2. Open ShulkDS, allow storage access if prompted, and sign in with a Microsoft account that owns *Minecraft: Java Edition* so it can download your game files.

## Build from Source

Requires Rust 1.90+ with the `aarch64-linux-android` target, [`cargo-ndk`](https://github.com/bbqsrc/cargo-ndk), Android SDK 36, Build-Tools 35.0.0, NDK 28.2.13676358, JDK 25, and Python 3.10+.

```sh
git clone https://github.com/NaiSenshin/ShulkDS.git
cd ShulkDS
python3 packaging/android/build_apk.py --profile fast
```

The built APK outputs to `target/android/shulkds-1.1.0-arm64-v8a.apk`. No Minecraft `.jar` files, assets, or prepared resources are committed or packaged.

## License & Attribution

Built on [Horizon](https://github.com/horizon-rust/horizon) by Ludovic Marie and contributors, and [Starling](https://github.com/starling-client/starling) by JuanLuci and Vasysik, both under the MIT License, along with LGPL-3.0 code and UI assets from **Distant Horizons**, **Legacy4J**, and **Controlify**.

Original Horizon, Starling, and ShulkDS code stays MIT-licensed, while the combined project is distributed under **LGPL-3.0**. See [LICENSE](LICENSE), [LGPL-3.0](licenses/LGPL-3.0.txt), [GPL-3.0](licenses/GPL-3.0.txt), and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for full credits and license texts.

## Community & Support

Join the [ShulkDS Discord](https://shulk.sensh.in/discord) for updates, handheld tips, and bug reports. If you enjoy ShulkDS on your handheld and want to support ongoing dual-screen updates and fixes, you can also buy me a coffee on [Ko-fi](https://ko-fi.com/itssenshin). ShulkDS will always stay free and open-source.
