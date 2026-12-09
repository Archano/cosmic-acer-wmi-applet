// SPDX-License-Identifier: GPL-3.0-only

use std::time::Duration;

use cosmic::iced::platform_specific::shell::wayland::commands::popup::{destroy_popup, get_popup};
use cosmic::iced::{Limits, Subscription, window::Id};
use cosmic::prelude::*;
use cosmic::widget;

const HEALTH_MODE: &str = "/sys/bus/wmi/drivers/acer-wmi-battery/health_mode";
/// Optional files exposed by the out-of-tree driver; absent on some builds.
const TEMPERATURE: &str = "/sys/bus/wmi/drivers/acer-wmi-battery/temperature";
const CALIBRATION_MODE: &str = "/sys/bus/wmi/drivers/acer-wmi-battery/calibration_mode";
const POLL_INTERVAL: Duration = Duration::from_secs(5);

/// Reads the current mode. `None` means the driver/file isn't available.
fn read_mode() -> Option<bool> {
    std::fs::read_to_string(HEALTH_MODE)
        .ok()
        .map(|s| s.trim() == "1")
}

const POWER_SUPPLY: &str = "/sys/class/power_supply";

#[derive(Default, Clone)]
struct BatteryInfo {
    capacity: Option<u8>,
    status: Option<String>,
    cycles: Option<u32>,
    /// charge_full / charge_full_design, in percent.
    health: Option<f32>,
    /// Instantaneous power in watts (always positive; `status` tells the direction).
    watts: Option<f32>,
    /// Battery temperature in °C, if the driver exposes it.
    temp_c: Option<f32>,
    /// Calibration mode suspends the charge limit while it runs.
    calibrating: bool,
}

fn read_str(dir: &std::path::Path, name: &str) -> Option<String> {
    std::fs::read_to_string(dir.join(name))
        .ok()
        .map(|s| s.trim().to_string())
}

fn read_num<T: std::str::FromStr>(dir: &std::path::Path, name: &str) -> Option<T> {
    read_str(dir, name)?.parse().ok()
}

/// Finds the system battery (skips peripheral batteries such as mice).
fn battery_dir() -> Option<std::path::PathBuf> {
    std::fs::read_dir(POWER_SUPPLY)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            read_str(p, "type").as_deref() == Some("Battery")
                && read_str(p, "scope").as_deref() != Some("Device")
        })
}

fn read_battery() -> BatteryInfo {
    let Some(dir) = battery_dir() else {
        return BatteryInfo::default();
    };
    let full: Option<f32> = read_num(&dir, "charge_full");
    let design: Option<f32> = read_num(&dir, "charge_full_design");
    let current: Option<f32> = read_num(&dir, "current_now"); // µA
    let voltage: Option<f32> = read_num(&dir, "voltage_now"); // µV

    BatteryInfo {
        capacity: read_num(&dir, "capacity"),
        status: read_str(&dir, "status"),
        cycles: read_num(&dir, "cycle_count"),
        health: match (full, design) {
            (Some(f), Some(d)) if d > 0.0 => Some(f / d * 100.0),
            _ => None,
        },
        watts: match (current, voltage) {
            (Some(i), Some(v)) => Some(i.abs() * v / 1e12),
            _ => None,
        },
        temp_c: std::fs::read_to_string(TEMPERATURE)
            .ok()
            .and_then(|s| s.trim().parse::<f32>().ok())
            .map(|milli| milli / 1000.0),
        calibrating: std::fs::read_to_string(CALIBRATION_MODE)
            .map(|s| s.trim() == "1")
            .unwrap_or(false),
    }
}

/// Writes the mode directly if we have permission, otherwise falls back to pkexec.
/// Returns the mode read back from sysfs after the write.
async fn write_mode(on: bool) -> Result<bool, String> {
    use tokio::io::AsyncWriteExt;

    let value = if on { "1" } else { "0" };

    let direct = async {
        let mut f = tokio::fs::OpenOptions::new()
            .write(true)
            .open(HEALTH_MODE)
            .await?;
        f.write_all(value.as_bytes()).await?;
        f.flush().await
    }
    .await;

    match direct {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            let out = tokio::process::Command::new("pkexec")
                .args(["sh", "-c", r#"printf %s "$1" > "$2""#, "sh", value, HEALTH_MODE])
                .output()
                .await
                .map_err(|e| format!("failed to run pkexec: {e}"))?;
            if !out.status.success() {
                let msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
                return Err(if msg.is_empty() {
                    "authorization cancelled or denied".into()
                } else {
                    msg
                });
            }
        }
        Err(e) => return Err(e.to_string()),
    }

    read_mode().ok_or_else(|| "health_mode disappeared after write".to_string())
}

#[derive(Default)]
pub struct AppModel {
    core: cosmic::Core,
    popup: Option<Id>,
    /// `None` = driver not available.
    enabled: Option<bool>,
    busy: bool,
    error: Option<String>,
    info: BatteryInfo,
}

#[derive(Debug, Clone)]
pub enum Message {
    TogglePopup,
    PopupClosed(Id),
    Refresh,
    Set(bool),
    Applied(Result<bool, String>),
}

impl cosmic::Application for AppModel {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "io.github.Archano.CosmicExtAppletAcerBatteryHealth";

    fn core(&self) -> &cosmic::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::Core {
        &mut self.core
    }

    fn init(
        core: cosmic::Core,
        _flags: Self::Flags,
    ) -> (Self, Task<cosmic::Action<Self::Message>>) {
        let app = AppModel {
            core,
            enabled: read_mode(),
            info: read_battery(),
            ..Default::default()
        };
        (app, Task::none())
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let icon = match self.enabled {
            Some(true) => "acer-battery-health-protected-symbolic",
            Some(false) => "acer-battery-health-full-symbolic",
            None => "battery-missing-symbolic",
        };
        self.core
            .applet
            .icon_button(icon)
            .on_press(Message::TogglePopup)
            .into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Self::Message> {
        let mut list = widget::list_column();

        match self.enabled {
            Some(on) => {
                let mut toggler = widget::toggler(on);
                if !self.busy {
                    toggler = toggler.on_toggle(Message::Set);
                }
                list = list.add(widget::settings::item("Acer battery health mode", toggler));
                list = list.add(widget::text::caption(if on {
                    "Charging is capped to preserve battery lifespan."
                } else {
                    "Battery charges to 100%."
                }));
            }
            None => {
                list = list.add(widget::text::body(
                    "Acer health_mode not found. Is the acer_wmi_battery driver loaded?",
                ));
            }
        }

        let info = &self.info;
        if let Some(cap) = info.capacity {
            let value = match &info.status {
                Some(st) => format!("{cap}% ({st})"),
                None => format!("{cap}%"),
            };
            list = list.add(widget::settings::item("Charge", widget::text::body(value)));
        }
        if let Some(w) = info.watts.filter(|w| *w >= 0.05) {
            list = list.add(widget::settings::item(
                "Power",
                widget::text::body(format!("{w:.1} W")),
            ));
        }
        if let Some(h) = info.health {
            list = list.add(widget::settings::item(
                "Battery health",
                widget::text::body(format!("{h:.0}%")),
            ));
        }
        if let Some(t) = info.temp_c.filter(|t| *t > 0.0) {
            list = list.add(widget::settings::item(
                "Temperature",
                widget::text::body(format!("{t:.1} °C")),
            ));
        }
        if let Some(c) = info.cycles {
            list = list.add(widget::settings::item(
                "Charge cycles",
                widget::text::body(c.to_string()),
            ));
        }

        if info.calibrating {
            list = list.add(widget::text::caption(
                "Calibration mode is active; the charge limit is suspended until it finishes.",
            ));
        }

        if let Some(err) = &self.error {
            list = list.add(widget::text::caption(format!("Error: {err}")));
        }

        self.core.applet.popup_container(list).into()
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        // Keep the icon in sync if the value is changed elsewhere (scripts, other tools).
        cosmic::iced::time::every(POLL_INTERVAL).map(|_| Message::Refresh)
    }

    fn update(&mut self, message: Self::Message) -> Task<cosmic::Action<Self::Message>> {
        match message {
            Message::Refresh => {
                self.info = read_battery();
                if !self.busy {
                    self.enabled = read_mode();
                }
            }
            Message::Set(on) => {
                self.busy = true;
                self.error = None;
                return cosmic::task::future(async move { Message::Applied(write_mode(on).await) });
            }
            Message::Applied(result) => {
                self.busy = false;
                match result {
                    Ok(state) => self.enabled = Some(state),
                    Err(e) => {
                        self.error = Some(e);
                        self.enabled = read_mode();
                    }
                }
            }
            Message::TogglePopup => {
                return if let Some(p) = self.popup.take() {
                    destroy_popup(p)
                } else {
                    self.enabled = read_mode();
                    self.info = read_battery();
                    self.error = None;
                    let new_id = Id::unique();
                    self.popup.replace(new_id);
                    let mut settings = self.core.applet.get_popup_settings(
                        self.core.main_window_id().unwrap(),
                        new_id,
                        None,
                        None,
                        None,
                    );
                    settings.positioner.size_limits = Limits::NONE
                        .max_width(372.0)
                        .min_width(300.0)
                        .min_height(100.0)
                        .max_height(600.0);
                    get_popup(settings)
                };
            }
            Message::PopupClosed(id) => {
                if self.popup.as_ref() == Some(&id) {
                    self.popup = None;
                }
            }
        }
        Task::none()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}
