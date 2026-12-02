//! The devices module's view of the mice: the connected ones the hub lists,
//! turned into the module's own types, and the vibrations it asks for. The
//! module crate knows nothing of the wire contract.

use std::sync::{Arc, OnceLock};

use hubergamof_modules::devices::{Battery, Mouse, MouseDirectory, MouseFault};
use hubergamof_protocol::{HapticWaveform, MouseInfo};
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::mouse_hub::MouseHub;

fn mouse(info: MouseInfo) -> Mouse {
    Mouse {
        battery: info.battery.map(|battery| Battery {
            percent: battery.percent,
            charging: battery.charging,
        }),
        haptics: info.capabilities.haptics,
        serial: info.serial,
        name: info.display_name,
    }
}

async fn follow(hub: MouseHub, view: watch::Sender<Vec<Mouse>>) {
    let mut list = hub.subscribe_mice();
    loop {
        let mice: Vec<Mouse> = list
            .borrow_and_update()
            .iter()
            .cloned()
            .map(mouse)
            .collect();
        view.send_if_modified(|shown| {
            let changed = *shown != mice;
            *shown = mice;
            changed
        });
        if list.changed().await.is_err() {
            return;
        }
    }
}

/// The mice of a [`MouseHub`], for the devices module. The module is built
/// before the hub exists: the directory lists nothing until
/// [`HubMice::connect`].
pub struct HubMice {
    hub: OnceLock<MouseHub>,
    view: watch::Sender<Vec<Mouse>>,
    follower: OnceLock<JoinHandle<()>>,
}

impl HubMice {
    /// A directory that lists no mouse until it is connected.
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            hub: OnceLock::new(),
            view: watch::channel(Vec::new()).0,
            follower: OnceLock::new(),
        })
    }

    /// Follows `hub` from now on, and plays the vibrations on its mice; needs
    /// a Tokio runtime. Only the first call counts.
    pub fn connect(&self, hub: MouseHub) {
        if self.hub.set(hub.clone()).is_ok() {
            let _ = self
                .follower
                .set(tokio::spawn(follow(hub, self.view.clone())));
        }
    }
}

impl std::fmt::Debug for HubMice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HubMice").finish_non_exhaustive()
    }
}

impl Drop for HubMice {
    fn drop(&mut self) {
        if let Some(follower) = self.follower.get() {
            follower.abort();
        }
    }
}

impl MouseDirectory for HubMice {
    fn watch(&self) -> watch::Receiver<Vec<Mouse>> {
        self.view.subscribe()
    }

    fn play(&self, serial: &str, waveform: HapticWaveform) -> Result<(), MouseFault> {
        self.hub
            .get()
            .ok_or(MouseFault::Unavailable)?
            .try_waveform(serial, waveform)
            .map_err(|_| MouseFault::Unavailable)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use hubergamof_protocol::{MouseBattery, MouseCapabilities, MouseConfig, MouseModel};
    use tokio::time::timeout;

    use super::*;
    use crate::config_store::ConfigStore;
    use crate::testing::builtin_registry;

    const WAIT: Duration = Duration::from_secs(5);

    fn info(serial: &str, haptics: bool, battery: Option<MouseBattery>) -> MouseInfo {
        MouseInfo {
            serial: serial.into(),
            model: MouseModel::MxMaster4,
            display_name: format!("Souris {serial}"),
            capabilities: MouseCapabilities {
                controls: Vec::new(),
                thumb_wheel: false,
                haptics,
            },
            battery,
        }
    }

    fn config(serial: &str) -> MouseConfig {
        MouseConfig::default_for(serial, MouseModel::MxMaster4)
    }

    fn hub() -> (tempfile::TempDir, MouseHub) {
        let dir = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(dir.path(), Arc::new(builtin_registry()));
        (dir, MouseHub::new(store).unwrap())
    }

    #[test]
    fn nothing_is_listed_or_played_before_the_hub_is_connected() {
        let mice = HubMice::new();
        assert!(mice.watch().borrow().is_empty());
        assert_eq!(
            mice.play("a", HapticWaveform::Knock),
            Err(MouseFault::Unavailable)
        );
    }

    #[tokio::test(start_paused = true)]
    async fn it_lists_the_mice_of_the_hub_with_their_battery() {
        let (_dir, hub) = hub();
        let mice = HubMice::new();
        let mut view = mice.watch();
        mice.connect(hub.clone());
        let registration = hub.register(info("a", true, None), config("a"));
        registration
            .status_reporter()
            .report_battery(Some(MouseBattery {
                percent: 40,
                charging: true,
            }));
        let seen = timeout(
            WAIT,
            view.wait_for(|mice| mice.iter().any(|mouse| mouse.battery.is_some())),
        )
        .await
        .unwrap()
        .unwrap()
        .clone();
        assert_eq!(
            seen,
            [Mouse {
                serial: "a".into(),
                name: "Souris a".into(),
                battery: Some(Battery {
                    percent: 40,
                    charging: true
                }),
                haptics: true,
            }]
        );
        drop(registration);
    }

    #[tokio::test(start_paused = true)]
    async fn only_a_connected_mouse_that_vibrates_plays() {
        let (_dir, hub) = hub();
        let mice = HubMice::new();
        mice.connect(hub.clone());
        let _vibrating = hub.register(info("a", true, None), config("a"));
        let _silent = hub.register(info("b", false, None), config("b"));
        assert_eq!(mice.play("a", HapticWaveform::Knock), Ok(()));
        assert_eq!(
            mice.play("b", HapticWaveform::Knock),
            Err(MouseFault::Unavailable)
        );
        assert_eq!(
            mice.play("gone", HapticWaveform::Knock),
            Err(MouseFault::Unavailable)
        );
    }
}
