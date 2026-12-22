# Katasymbol

Rust software for the Katasymbol (Supvan) **E16** label printer over Bluetooth Low Energy.
Targets: Linux, macOS, iOS and Web. The web app also prints on the **Brother
P-touch PT-P710BT** (CUBE Plus) over Bluetooth Classic — see below.

## Platforms

| Platform | How to run | Build |
|---|---|---|
| **Linux** (x86_64, glibc ≥ 2.30) | unpack, run `katasymbol-app` (or `./install-linux.sh` for a menu entry) — no packages needed | `scripts/package-linux.sh` |
| **macOS** 11+ (Apple Silicon + Intel) | `Katasymbol.app` (zip or dmg), allow Bluetooth on first start | `scripts/package-macos.sh` (on a Mac) |
| **Web** (Chrome/Edge desktop + Android; iPhone/iPad via the Bluefy browser) | open the hosted page — nothing to install | `scripts/package-web.sh` |
| **iOS native** | not yet — use the web app in Bluefy | — |
| Windows | the btleplug link supports it; not packaged yet | — |

All platforms run the same app (`katasymbol-app`, egui) over the same core; only
the Bluetooth link differs: raw LE L2CAP socket on Linux (`katasymbol-linux`),
CoreBluetooth via btleplug on macOS (`katasymbol-btle`), Web Bluetooth in the
browser (`katasymbol-web`, started by `katasymbol-webapp`).

### Web app on Linux (Chromium/Chrome)

The E16 is dual-mode (classic Bluetooth and Bluetooth LE). When a browser asks
BlueZ to connect, BlueZ usually picks classic Bluetooth, where the printer has no
print service, and fails with `org.bluez.Error.BREDR.ProfileUnavailable`. The
Linux app avoids BlueZ's choice (raw LE socket) and is the recommended way on
Linux. To use the web app anyway, tell BlueZ to reach this printer over LE
(needs root; `PreferredBearer` is an experimental BlueZ feature, 5.7x+):

```sh
sudo sed -i 's/^#\?Experimental = .*/Experimental = true/' /etc/bluetooth/main.conf
sudo systemctl restart bluetooth
bluetoothctl --timeout 8 scan le            # printer on
bluetoothctl trust A4:93:40:3E:7B:0C        # your printer's address; keeps the setting
busctl set-property org.bluez /org/bluez/hci0/dev_A4_93_40_3E_7B_0C org.bluez.Device1 PreferredBearer s le
```

Without any classic Bluetooth devices, `ControllerMode = le` in the same file does
it too (for all devices).

### Brother PT-P710BT (web app, Chrome/Edge on a computer)

The PT-P710BT talks Bluetooth Classic (serial port profile), not Bluetooth LE.
Browsers reach it through Web Serial (Chrome/Edge 117+ on the desktop); Safari,
Firefox and iOS cannot (on iPhones the printer needs Apple's MFi licence).

1. Pair the printer in the computer's Bluetooth settings once (Linux:
   `bluetoothctl`, then `scan on`, `pair <address>`, `trust <address>`).
2. In the app: **Verbinden → Brother PT-P710BT**, pick the printer's serial port.
3. The app reads the tape cassette (width, colours) and lays the label out for
   its print area: 180 dpi, 24–128 dots across depending on the tape (3.5–24 mm).

The cutter sits about 24 mm before the print head, so every job that feeds its
label out leaves that much blank tape, cut off at the start of the next job.
Copies go out as one job (one blank piece for all of them). *Band sparen* turns on
chain printing: no blank piece at all, but the last label stays in the printer
until the next one pushes it out, or *Ausgeben* (which costs one blank piece).

The Brother raster protocol lives in `katasymbol-core::brother`, the Web Serial
link in `katasymbol-web::serial`.

`.github/workflows/build.yml` builds Linux, macOS and web on GitHub (manually or on a
`v*` tag), attaches them to a release and publishes the web app on GitHub Pages.

### Crates

| Crate | Purpose |
|------|-------|
| `katasymbol-core` | protocol, page bitmap, LZMA, label layout (text, pictograms, 45 frames), print flow — platform independent, builds for WASM and iOS; `brother`: Brother PT raster protocol |
| `katasymbol-linux` | BLE link via a raw LE L2CAP ATT socket |
| `katasymbol-btle` | BLE link via btleplug (macOS, Windows) |
| `katasymbol-web` | BLE link via Web Bluetooth; Brother link via Web Serial (Bluetooth RFCOMM) |
| `katasymbol-app` | the app (desktop binary + library for the web build) |
| `katasymbol-webapp` | WebAssembly entry point |
| `katasymbol-cli` | `katasymbol probe | test | image` (Linux) |

## Usage (CLI, Linux)

```sh
cargo build --release
export KATASYMBOL_ADDR=A4:93:40:3E:7B:0C
./target/release/katasymbol probe
./target/release/katasymbol test --length 30
./target/release/katasymbol image label.png --threshold 128
```

No root and no pairing are needed. Turn off Bluetooth on phones that may hold the
printer's connection; the E16 accepts one connection at a time and powers off
after a few idle minutes.

## App

```sh
cargo run --release -p katasymbol-app
```

Click *Suchen* (desktop) or *Verbinden* (web) to find the printer; the app
connects on demand and reconnects after the printer has powered off. Labels are
text (any system font plus 19 bundled ones: condensed, rounded, slab, typewriter,
stencil, script; the web app fetches those on first use) or a picture, with up to
two pictograms (beside the text, or in a row under or over it; each can be turned and mirrored) and one of 66 frame styles in seven categories (classic,
decorative, work, birthday, Christmas, storage, nature). Pictograms: ~370 Font
Awesome icons, hand-drawn screws, threads, drives, nuts and fixings, and the
user's own pictures. Pictures opened (or dragged in) go to *Eigene Bilder*, are
kept with the settings (in the browser too) and print thresholded (drawings) or
dithered (photos). Length: −/+, presets, the loaded label's length,
*Automatisch* (fits the content), or drag the handle on the label's end; a blank
*Schnittrand* (default 2 mm) keeps the print away from the cut edges.
Design, printer, density and copies are remembered. Narrow windows (phones) get
a single-column layout.

`cargo run -p katasymbol-core --example sheet -- DIR` writes contact sheets of all
frames and pictograms. `KATASYMBOL_SCREENSHOT=out.png` renders a demo design, saves
a screenshot and quits (use the X11 backend, e.g. `env -u WAYLAND_DISPLAY`, when the
window is hidden).

## Protocol summary (E16 / T16)

- BLE service `0000e0ff-3c17-d293-8e48-14fe2e4da212`; write `ffe9` with **Write Command**
  (no response) in 128-byte chunks, ~12 ms apart; responses are notifications on `ffe1`.
- Command frames `7E 5A 0C 00 10 01 AA <cmd> <chk> 00 01 <p1> <p2>`; see `protocol.rs`.
- Print flow: density `0xC9` → `CHECK_DEVICE` → wait idle → `START_PRINT 0` →
  `PAPER_BACK n` → per buffer: wait `BufSta == 0`, `NEXT_ZIPPEDBULK(512, frames)`,
  data frames (each acked with `0xBB`), `BUF_FULL 0` → wait until idle.
- Page: 96-dot head (12 bytes per column, 8 dots/mm); 4000-byte buffers of ≤ 332 columns,
  each LZMA-compressed alone (`0x5D`, dict 8192, exact size, no end marker).

Linux note: BlueZ's D-Bus `Connect()` links the dual-mode E16 over BR/EDR, so its
GATT services never show up; hence the raw L2CAP socket instead of `bluer`/`btleplug`.

## Sources and credits

- Pictograms: Font Awesome 4.7 by Dave Gandy (SIL OFL 1.1), bundled in
  `crates/katasymbol-core/assets/`.
- Web fonts: DejaVu Sans (Bitstream Vera license) and Liberation (SIL OFL 1.1), bundled
  in `crates/katasymbol-app/assets/fonts/` (see `LICENSES.txt`).
- Extra fonts from [google/fonts](https://github.com/google/fonts) (SIL OFL 1.1 or
  Apache 2.0), in `crates/katasymbol-app/assets/fonts/extra/` with their licences.

- Shared Supvan framing and command set: [heeen/supvan-cups](https://github.com/heeen/supvan-cups)
  (MIT, © 2026 Florian Hänel).
- E16 print flow: `T16Print` in the Katasymbol Android app (v1.4.31), analysed for
  interoperability.
- BLE transport details: Apple PacketLogger capture of the official iOS app printing on an E16.
