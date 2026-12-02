//! Upgrade of configurations written by earlier versions.
//!
//! Version 1 assigned a module instance to each dial and had a clock and a
//! navigation module. Version 2 assigns functions, offered by modules or by
//! the manager, and shows time and navigation on the touch strip itself.
//! Version 3 moves the theme from the touch strip to the whole device.

use hubergamof_modules::audio::{AUDIO_KIND, VOLUME_FUNCTION};
use hubergamof_modules::pomodoro::{CONTROL_FUNCTION, POMODORO_KIND};
use std::collections::{HashMap, HashSet};

use hubergamof_protocol::{
    CURRENT_SCHEMA_VERSION, DeviceConfig, DialAssignment, MAX_DIALS, MAX_HOME_KEYS, MAX_MODULES,
};
use serde::de::Error as _;
use serde_json::{Map, Value, json};

/// Kind of the clock module of version 1, now part of the touch strip.
const LEGACY_CLOCK_KIND: &str = "clock";
/// Kind of the navigation module of version 1, now a dial function.
const LEGACY_NAVIGATION_KIND: &str = "navigation";

/// Version of the first configurations.
const FIRST_SCHEMA_VERSION: u64 = 1;
/// Version whose theme belongs to the touch strip.
const STRIP_THEME_SCHEMA_VERSION: u64 = 2;

/// Parses a stored or imported configuration, upgrading it to the current
/// schema version first when it is an older one.
///
/// # Errors
///
/// The JSON is invalid, or does not describe a [`DeviceConfig`].
pub(super) fn parse_config(bytes: &[u8]) -> Result<DeviceConfig, serde_json::Error> {
    let mut value: Value = serde_json::from_slice(bytes)?;
    if schema_version(&value) == Some(FIRST_SCHEMA_VERSION) {
        // Before anything walks them: validation comes after the upgrade.
        check_sizes(&value)?;
        upgrade_from_first(&mut value);
    }
    if schema_version(&value) == Some(STRIP_THEME_SCHEMA_VERSION) {
        upgrade_from_second(&mut value);
    }
    serde_json::from_value(value)
}

/// Refuses a configuration of the first version whose lists are longer than
/// a configuration may hold: the upgrade would walk them for nothing.
fn check_sizes(config: &Value) -> Result<(), serde_json::Error> {
    for (key, max) in [
        ("modules", MAX_MODULES),
        ("home", MAX_HOME_KEYS),
        ("dials", MAX_DIALS),
    ] {
        let length = config
            .get(key)
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        if length > max {
            return Err(serde_json::Error::custom(format!(
                "too many `{key}`: {length} (at most {max})"
            )));
        }
    }
    Ok(())
}

fn schema_version(config: &Value) -> Option<u64> {
    config.get("schemaVersion").and_then(Value::as_u64)
}

fn upgrade_from_first(config: &mut Value) {
    let Some(config) = config.as_object_mut() else {
        return;
    };
    let kinds = instance_kinds(config);
    let dials = config.get("dials").and_then(Value::as_array).map(|dials| {
        dials
            .iter()
            .map(|dial| upgraded_dial(dial, &kinds))
            .collect()
    });
    drop_legacy_instances(config);
    if let Some(dials) = dials {
        config.insert("dials".into(), Value::Array(dials));
    }
    config.insert("schemaVersion".into(), json!(STRIP_THEME_SCHEMA_VERSION));
}

/// The theme of the strip becomes the theme of the device.
fn upgrade_from_second(config: &mut Value) {
    let Some(config) = config.as_object_mut() else {
        return;
    };
    let theme = config
        .get_mut("strip")
        .and_then(Value::as_object_mut)
        .and_then(|strip| strip.remove("theme"));
    if let Some(theme) = theme {
        config.insert("theme".into(), theme);
    }
    config.insert("schemaVersion".into(), json!(CURRENT_SCHEMA_VERSION));
}

/// Kind of every module instance, by id.
fn instance_kinds(config: &Map<String, Value>) -> HashMap<String, String> {
    let text =
        |instance: &Value, key: &str| instance.get(key).and_then(Value::as_str).map(str::to_owned);
    config
        .get("modules")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|instance| Some((text(instance, "id")?, text(instance, "kind")?)))
        .collect()
}

/// What a dial of version 1 (a module instance id, or `null`) does now.
fn upgraded_dial(dial: &Value, kinds: &HashMap<String, String>) -> Value {
    let assignment = dial.as_str().and_then(|id| kinds.get_key_value(id)).map_or(
        DialAssignment::None,
        |(id, kind)| match kind.as_str() {
            AUDIO_KIND => module_function(id, VOLUME_FUNCTION),
            POMODORO_KIND => module_function(id, CONTROL_FUNCTION),
            LEGACY_NAVIGATION_KIND => DialAssignment::Navigation,
            _ => DialAssignment::None,
        },
    );
    serde_json::to_value(assignment).unwrap_or(Value::Null)
}

fn module_function(instance: &str, function: &str) -> DialAssignment {
    DialAssignment::Module {
        instance: instance.into(),
        function: function.into(),
    }
}

/// Removes the instances of the clock and navigation modules, and their keys.
fn drop_legacy_instances(config: &mut Map<String, Value>) {
    let legacy: HashSet<String> = instance_kinds(config)
        .into_iter()
        .filter(|(_, kind)| kind == LEGACY_CLOCK_KIND || kind == LEGACY_NAVIGATION_KIND)
        .map(|(id, _)| id)
        .collect();
    if let Some(modules) = config.get_mut("modules").and_then(Value::as_array_mut) {
        modules.retain(|instance| {
            let id = instance.get("id").and_then(Value::as_str);
            !id.is_some_and(|id| legacy.contains(id))
        });
    }
    if let Some(home) = config.get_mut("home").and_then(Value::as_array_mut) {
        home.retain(|id| {
            !id.as_str()
                .is_some_and(|id| legacy.iter().any(|legacy| legacy == id))
        });
    }
}

#[cfg(test)]
mod tests {
    use hubergamof_protocol::{DeviceTheme, StripConfig};

    use super::*;

    const FIRST_CONFIG: &str = r#"{
        "schemaVersion": 1,
        "serial": "ABC",
        "model": "plus",
        "brightness": 50,
        "home": ["pomodoro", "clock", "docker"],
        "modules": [
            { "id": "clock", "kind": "clock", "label": null, "image": null, "settings": {} },
            { "id": "pomodoro", "kind": "pomodoro", "label": null, "image": null, "settings": {} },
            { "id": "docker", "kind": "docker", "label": null, "image": null, "settings": {} },
            { "id": "volume", "kind": "audio", "label": "Volume", "image": null, "settings": {} },
            { "id": "nav", "kind": "navigation", "label": null, "image": null, "settings": {} }
        ],
        "dials": ["volume", "pomodoro", "clock", "nav"],
        "revision": 9
    }"#;

    fn upgraded() -> DeviceConfig {
        parse_config(FIRST_CONFIG.as_bytes()).unwrap()
    }

    #[test]
    fn dials_become_the_functions_of_their_modules() {
        assert_eq!(
            upgraded().dials,
            [
                module_function("volume", VOLUME_FUNCTION),
                module_function("pomodoro", CONTROL_FUNCTION),
                DialAssignment::None,
                DialAssignment::Navigation,
            ]
        );
    }

    #[test]
    fn the_clock_and_navigation_modules_are_dropped_with_their_keys() {
        let config = upgraded();
        let ids: Vec<_> = config
            .modules
            .iter()
            .map(|module| module.id.0.as_str())
            .collect();
        assert_eq!(ids, ["pomodoro", "docker", "volume"]);
        let home: Vec<_> = config.home.iter().map(|id| id.0.as_str()).collect();
        assert_eq!(home, ["pomodoro", "docker"]);
    }

    #[test]
    fn the_rest_is_kept_and_the_strip_takes_its_defaults() {
        let config = upgraded();
        assert_eq!(config.schema_version, CURRENT_SCHEMA_VERSION);
        assert_eq!(
            (config.serial.as_str(), config.brightness, config.revision),
            ("ABC", 50, 9)
        );
        assert_eq!(config.strip, StripConfig::default());
        assert_eq!(config.validate(), Ok(()));
    }

    #[test]
    fn a_current_configuration_is_read_as_it_is() {
        let current = upgraded();
        let bytes = serde_json::to_vec(&current).unwrap();
        assert_eq!(parse_config(&bytes).unwrap(), current);
    }

    #[test]
    fn the_headphones_module_a_deck_placed_is_the_devices_module() {
        let stored = serde_json::to_string(&upgraded())
            .unwrap()
            .replace(r#""kind":"audio""#, r#""kind":"headphones""#);
        assert!(stored.contains(r#""kind":"headphones""#));
        let config = parse_config(stored.as_bytes()).unwrap();
        assert!(
            config
                .modules
                .iter()
                .any(|module| module.kind == "devices".into())
        );
        assert!(
            config
                .modules
                .iter()
                .all(|module| module.kind != "headphones".into())
        );
    }

    /// What a document holding `value` stored before the rename says, read
    /// again: the headphones kind comes back as the devices kind, and what is
    /// written afterwards no longer has the old name.
    fn read_as_stored_before<T>(value: &T) -> T
    where
        T: serde::Serialize + serde::de::DeserializeOwned,
    {
        let stored = serde_json::to_string(value)
            .unwrap()
            .replace(r#""devices""#, r#""headphones""#);
        assert!(stored.contains(r#""headphones""#));
        let read: T = serde_json::from_str(&stored).unwrap();
        assert!(
            !serde_json::to_string(&read)
                .unwrap()
                .contains(r#""headphones""#)
        );
        read
    }

    #[test]
    fn the_menu_the_buttons_and_the_application_keep_the_headphones_they_placed() {
        use hubergamof_protocol::{
            AppModulesConfig, ButtonAction, ModuleInstance, RadialEntryConfig, RadialPrimary,
        };

        let entry = RadialEntryConfig {
            module: "devices".into(),
            enabled: true,
            primary: RadialPrimary::Close,
        };
        assert_eq!(read_as_stored_before(&entry), entry);

        let action = ButtonAction::Module {
            module: "devices".into(),
            action: "next-mode".into(),
        };
        assert_eq!(read_as_stored_before(&action), action);

        let mut modules = AppModulesConfig::empty();
        modules.modules.push(ModuleInstance {
            id: "app-headphones".into(),
            kind: "devices".into(),
            label: None,
            image: None,
            settings: json!({}),
        });
        let read = read_as_stored_before(&modules);
        assert_eq!(read, modules);
        // The id the instance was stored under stays, only its kind moves.
        assert_eq!(read.modules[0].id, "app-headphones".into());
    }

    #[test]
    fn an_unknown_dial_instance_becomes_nothing() {
        let first = FIRST_CONFIG.replace(r#""dials": ["volume""#, r#""dials": ["ghost""#);
        let config = parse_config(first.as_bytes()).unwrap();
        assert_eq!(config.dials[0], DialAssignment::None);
    }

    #[test]
    fn an_upgraded_configuration_is_read_again_as_it_is() {
        let once = upgraded();
        let twice = parse_config(&serde_json::to_vec(&once).unwrap()).unwrap();
        assert_eq!(twice, once);
    }

    #[test]
    fn other_versions_are_not_upgraded() {
        // A future version is left for validation to refuse; nothing is guessed.
        let future = FIRST_CONFIG.replace(r#""schemaVersion": 1"#, r#""schemaVersion": 4"#);
        assert!(parse_config(future.as_bytes()).is_err());
        let text = FIRST_CONFIG.replace(r#""schemaVersion": 1"#, r#""schemaVersion": "1""#);
        assert!(parse_config(text.as_bytes()).is_err());
    }

    #[test]
    fn the_theme_of_the_strip_becomes_the_theme_of_the_device() {
        let second = r#"{
            "schemaVersion": 2, "serial": "ABC", "model": "plus", "brightness": 50,
            "home": [], "modules": [], "dials": [],
            "strip": { "theme": "dark", "showSeconds": false },
            "revision": 1
        }"#;
        let config = parse_config(second.as_bytes()).unwrap();
        assert_eq!(config.schema_version, CURRENT_SCHEMA_VERSION);
        assert_eq!(config.theme, DeviceTheme::Dark);
        assert!(!config.strip.show_seconds);
    }

    #[test]
    fn a_second_configuration_without_theme_takes_the_default() {
        let second = r#"{
            "schemaVersion": 2, "serial": "ABC", "model": "plus", "brightness": 50,
            "home": [], "modules": [], "dials": [], "revision": 1
        }"#;
        let config = parse_config(second.as_bytes()).unwrap();
        assert_eq!(config.theme, DeviceTheme::default());
    }

    #[test]
    fn an_oversized_configuration_is_refused_before_it_is_walked() {
        let instances: Vec<Value> = (0..=MAX_MODULES)
            .map(|index| json!({ "id": format!("m{index}"), "kind": "clock" }))
            .collect();
        let oversized =
            json!({ "schemaVersion": 1, "modules": instances, "home": [], "dials": [] });
        let error = parse_config(oversized.to_string().as_bytes()).unwrap_err();
        assert!(error.to_string().contains("too many `modules`"), "{error}");
        for (key, max) in [("home", MAX_HOME_KEYS), ("dials", MAX_DIALS)] {
            let list = vec![Value::Null; max + 1];
            let config = json!({ "schemaVersion": 1, "modules": [], key: list });
            assert!(
                parse_config(config.to_string().as_bytes()).is_err(),
                "{key}"
            );
        }
    }

    #[test]
    fn what_is_not_a_configuration_is_refused() {
        assert!(parse_config(b"[]").is_err());
        assert!(parse_config(b"{").is_err());
    }
}
