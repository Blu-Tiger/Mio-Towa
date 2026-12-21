<div align="center">
  <img src="docs/images/logo.png" width="96" alt="Mio Towa logo">
  <h1>Mio Towa</h1>
  A cross-PC persistence fork of <a href="https://github.com/heyngra/Mio">Mio</a> — portable OS Anime Player<br>
  Plug your USB into any computer and pick up right where you left off!
</div>

> [!NOTE]
> **Slowly maintained port:** Mio Towa is a personal, slowly maintained fork/port of upstream [Mio](https://github.com/heyngra/Mio). Upstream changes are pulled in occasionally on a best-effort basis, so releases may lag behind upstream Mio. All fork modifications are kept as separate patches in [`patches/`](patches/) (`sh patches/apply.sh`) if you want to rebase onto a newer upstream commit yourself.

## About

**Mio Towa** is a cross-PC persistence fork of [Mio](https://github.com/heyngra/Mio) (GPL-3.0), an anime player wrapped in a lightweight live-boot Linux distribution. While upstream Mio isolates saved data per PC by hardware ID, Mio Towa shares a single portable profile across every PC you boot the stick on.

### What's different in Mio Towa
- **Cross-PC persistence:** All saved data (watch history, settings, accounts, Wi-Fi/NAS credentials, and library folders) uses a single portable encrypted profile on the USB stick (`machines/portable` + `credentials/portable`) with automatic migration from existing per-PC Mio profiles.
- **Cross-PC Bluetooth (optional, default off):** Opt-in setting under *Sound → Bluetooth* and *Input & gamepad → Bluetooth input* that shares a deterministic spoofed adapter MAC and pairing keys across PCs so paired headphones and controllers auto-connect everywhere.
- **Automatic largest-screen selection:** On multi-monitor PCs, Cage automatically selects the largest connected display (by physical size, then resolution, then refresh rate) and handles hotplug/unplug seamlessly.
- **Broader hardware & Ventoy compatibility:** Improved Ventoy NTFS/filesystem mounting (`ntfs3` + `ntfs-3g` fallback) and NVIDIA Vulkan (`mesa-vulkan-drivers`) with automatic software renderer fallback.
- **Patch stack for easy upstream syncing:** Customizations are maintained as separate patches in [`patches/`](patches/) with `patches/apply.sh`.

> Based on upstream [Mio](https://github.com/heyngra/Mio) (GPL-3.0-only). Original copyright and notices are preserved; see [LICENSE](LICENSE).

<table>
  <tr>
    <td><img src="docs/images/library.webp" alt="Library"></td>
    <td><img src="docs/images/schedule.webp" alt="Weekly schedule"></td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/images/player.webp" alt="The player with its controls open"></td>
  </tr>
</table>

## Features

- **Files from the machine you boot**: Mio Towa finds the drives inside the computer and mounts them read-only.
- **Network shares**: Mio Towa supports SMB, NFS, FTP, WebDAV and SFTP.
- **Torrent streaming**: episodes play while they download, straight into RAM. Nothing is written to any disk, and it's gone when you shut down.
- **Extension system**: Mio Towa comes with no pre-installed sources (except your local files), but its capabilities can be further increased with community made extensions.
- **AniList and MyAnimeList**: Mio Towa offers synchronization with AniList and MyAnimeList, both library and watch state wise.
- **Player**: A lightweight player that supports subtitle styling, audio and subtitle language picks, skips opening and ending (via AniSkip or chapters), episode picker, and a sleep timer to name a few.
- **Touch, and gamepad support**
- **Bluetooth device support** - including auto-correction of delay for Bluetooth headphones and optional Cross-PC Bluetooth pairing sync.
- **Sound and network**: Bluetooth headphones and speakers, Wi-Fi, and WireGuard.

## Installation

To install Mio Towa you'll need a USB stick of 2 GB or more and an x86-64 PC or laptop with UEFI.

1. Download the latest Mio Towa `.img.xz` image from Releases (or build it yourself with `image/build.sh`).
2. Write it to a USB stick with [Rufus](https://rufus.ie) (DD image mode), [balenaEtcher](https://etcher.balena.io), `dd`, or drop the `.img` directly onto a Ventoy USB stick (exFAT, NTFS, FAT32, ext4, XFS, UDF, or Btrfs).
3. Restart the computer with the stick plugged in and pick it in the boot menu (usually F12, F10, F9 or Esc right after power on).

## Development

Mio Towa is written in Rust. The UI is [Slint](https://slint.dev), playback is [libmpv](https://mpv.io), torrents are [librqbit](https://github.com/ikatson/rqbit), and the system is Debian 13 built with [mkosi](https://github.com/systemd/mkosi), running a fork of the [cage](https://github.com/cage-kiosk/cage) Wayland kiosk.

See [CONTRIBUTING.md](CONTRIBUTING.md) to build it and run it in a VM.

Mio Towa is forked from [Mio](https://github.com/heyngra/Mio). Some ideas come from [Shiru](https://github.com/RockinChaos/Shiru) and Hayase. BitLocker support uses a patched [dislocker](https://github.com/Aorimn/dislocker).

## Disclaimer

> [!IMPORTANT]
> Mio Towa is a player. It does not host, ship or link to any media, and it comes with no torrent sources. What you play, and where it comes from, is up to you. Do NOT use Mio Towa in order to break laws in your country of residence.

Mio Towa is not affiliated with AniList, MyAnimeList, AniSkip or any of the projects listed above.

## License

GPL-3.0. See [LICENSE](LICENSE).
