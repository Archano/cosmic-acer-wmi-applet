# Acer Battery Health – COSMIC applet

A panel applet for the [COSMIC desktop](https://system76.com/cosmic) that toggles the **battery health mode** on supported Acer laptops. With health mode on, the laptop stops charging at 80%.

> **Not affiliated with Acer or System76.** This applet writes a firmware setting through a kernel driver. Use it at your own risk.

## How it works

Acer exposes battery health control through a WMI interface, the same one the Acer Center uses on Windows. A Linux kernel driver, **`acer-wmi-battery`**, wraps that interface and publishes a sysfs file:

```
/sys/bus/wmi/drivers/acer-wmi-battery/health_mode     # 0 = off, 1 = on
```

The applet reads that file and writes `0` or `1` to it. It has no other control path. If the file doesn't exist on your system, the applet can't do anything useful.

Health mode is a fixed toggle implemented by the firmware. The limit (80%) cannot be changed from software.

## The `acer-wmi-battery` driver



- The primary source is the out-of-tree driver by Frederik Harwath: <https://github.com/frederik-h/acer-wmi-battery>. It provides `health_mode`and other info. This applet was developed against. It's available as `acer-wmi-battery-dkms` in the Arch User Repository, and in some distribution kernels.

> **Compatibility note:** this applet needs the `health_mode` file at the path above. The mainline driver's userspace interface may differ from the out-of-tree one. That has **not** been tested here.

Load the module and keep it loaded at boot:

```bash
sudo modprobe acer_wmi_battery
echo acer_wmi_battery | sudo tee /etc/modules-load.d/acer-wmi-battery.conf
```

Check that it works:

```bash
cat /sys/bus/wmi/drivers/acer-wmi-battery/health_mode   # should print 0 or 1
```

## Supported laptops

The interface **doesn't exist on every Acer laptop**. Whether it works depends on the firmware. The driver author maintains a community-reported list in [`MODELS.md`](https://github.com/frederik-h/acer-wmi-battery/blob/main/MODELS.md). A copy of the reports at the time of writing (these were reported for the driver, not tested with this applet):

**Reported working**

| Family | Models |
|---|---|
| Aspire 3 | A315-24PT, A315-44P, A315-59, A315-510P |
| Aspire 5 | AN515-44, A515-45 (incl. -R6BL, -R74N), A515-46-R14K |
| Aspire 7 | A715-42G |
| Aspire Go | AG15-42P |
| Aspire Vero | AV15-53P |
| Enduro | N3 Urban (EUN314A-51W) |
| Nitro 5 | AN515-57, AN515-58, AN517-54 |
| Nitro V 15 | ANV15-51 |
| Nitro 16 / V 16 | AN16-43-R7N7, ANV16-42 |
| Predator | Helios Neo 16 (PHN16-71), Triton 300 SE |
| Swift | 3 SF314-34, 3 SF314-43, Edge SFE16-44-R48X, Go 14 SFG14-63-R6PU, Go SFG16-72, X SFX14-71G, X 16 SFX16-61G |

**Reported *not* working:** Aspire E15, Aspire E17, TravelMate P259-62-M, Nitro 5 AN515-47-R1N8, Aspire 3 A315-56.

## Requirements

- COSMIC desktop (the applet uses [libcosmic](https://github.com/pop-os/libcosmic))
- An Acer laptop with the `acer-wmi-battery` driver loaded and a working `health_mode` file
- To build: Rust 1.85 or newer (edition 2024), [`just`](https://github.com/casey/just), `git`, and the usual libcosmic build libraries

Arch build dependencies:

```bash
sudo pacman -S --needed just git base-devel pkgconf libxkbcommon wayland mesa libinput fontconfig freetype2 expat polkit
```

## Install

```bash
git clone https://github.com/YOUR_USER/cosmic-ext-applet-acer-battery-health
cd cosmic-ext-applet-acer-battery-health
just build-release
sudo just install          # installs to /usr/local; override with: sudo just prefix=/usr install
pkill cosmic-panel         # the panel restarts and picks up the new applet
```

Then open **Settings → Desktop → Panel (or Dock) → Configure panel applets** and add **Acer Battery Health**.

Uninstall with `sudo just uninstall`.

## Permissions

`health_mode` is writable only by root. The applet first tries to write directly. If that's denied it falls back to `pkexec`, which shows a polkit password prompt on each change.

To avoid the prompt, make the file writable for the `wheel` group at boot with the optional unit in [`contrib/acer-battery-health-access.service`](contrib/acer-battery-health-access.service):

```bash
sudo install -Dm644 contrib/acer-battery-health-access.service /etc/systemd/system/acer-battery-health-access.service
sudo systemctl enable --now acer-battery-health-access.service
```

The same unit contains a commented-out line to force a default mode at every boot. Some laptops reset the setting on reboot.

## License

[GPL-3.0-only](LICENSE).

## Credits

- [`acer-wmi-battery`](https://github.com/frederik-h/acer-wmi-battery) by Frederik Harwath and the mainline version by Jelle van der Waa.
- [libcosmic](https://github.com/pop-os/libcosmic) and the [COSMIC applet template](https://github.com/pop-os/cosmic-applet-template) by System76.

## AI Disclosure
Parts of the code were made with assistance from Claude.