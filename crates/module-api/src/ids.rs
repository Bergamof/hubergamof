//! String identifiers.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Identifier of a module instance, unique within a device configuration.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ModuleInstanceId(pub String);

/// Kind of module an instance is built from (`"clock"`, `"audio"`, `"docker"`…).
///
/// Kept as an open string rather than an enum so that future external modules
/// can be configured without changing the contract.
///
/// A kind that was renamed is read under its new name, so that what earlier
/// versions stored (a key on a deck, a place in the radial menu, a mouse
/// button) keeps working: see `RENAMED_KINDS`. This is an assumed exception to the open string: the
/// built-in module that was renamed lives in this workspace, and a kind
/// stored by earlier versions has to keep working in every document that
/// holds one.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, type = "string"))]
pub struct ModuleKind(pub String);

/// The kinds earlier versions stored, with the kind that replaced them: the
/// headphones module became the devices module.
const RENAMED_KINDS: [(&str, &str); 1] = [("headphones", "devices")];

impl<'de> Deserialize<'de> for ModuleKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let kind = String::deserialize(deserializer)?;
        let renamed = RENAMED_KINDS
            .iter()
            .find(|(old, _)| *old == kind)
            .map(|(_, new)| (*new).to_owned());
        Ok(Self(renamed.unwrap_or(kind)))
    }
}

/// Identifier of a dial function of a module (`"volume"`, `"control"`…),
/// unique within the module kind and chosen by the module.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DialFunctionId(pub String);

/// Identifier of a page of a module, chosen by the module.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PageId(pub String);

/// Identifier of an item of a module page, chosen by the module.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemId(pub String);

macro_rules! string_id {
    ($($name:ident),+) => {$(
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl From<&str> for $name {
            fn from(value: &str) -> Self {
                Self(value.to_owned())
            }
        }

        impl From<String> for $name {
            fn from(value: String) -> Self {
                Self(value)
            }
        }
    )+};
}

string_id!(ModuleInstanceId, ModuleKind, DialFunctionId, PageId, ItemId);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_renamed_kind_is_read_under_its_new_name() {
        let kind: ModuleKind = serde_json::from_str("\"headphones\"").unwrap();
        assert_eq!(kind, ModuleKind("devices".into()));
        assert_eq!(serde_json::to_string(&kind).unwrap(), "\"devices\"");
    }

    #[test]
    fn other_kinds_are_read_as_they_are() {
        for name in ["audio", "devices", "unknown-module"] {
            let kind: ModuleKind = serde_json::from_str(&format!("\"{name}\"")).unwrap();
            assert_eq!(kind, ModuleKind(name.into()));
        }
    }

    #[test]
    fn no_renamed_kind_is_also_a_new_name() {
        for (old, _) in RENAMED_KINDS {
            assert!(RENAMED_KINDS.iter().all(|(_, new)| *new != old));
        }
    }
}
