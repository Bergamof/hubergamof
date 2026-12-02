//! The [`Module`] and [`ModuleFactory`] traits.

use std::time::Duration;

use async_trait::async_trait;
use serde::de::DeserializeOwned;
use serde_json::Value;
use thiserror::Error;

use crate::{
    Command, DialFunctionId, DialHint, HapticEventDescriptor, ImageData, ItemId, KeyContent,
    ModuleContext, ModuleDescriptor, ModuleEvent, NotificationId, PageContent, PageId,
    RadialActionDescriptor, RadialItem, StripPopup, StripWidget,
};

/// Longest time the host lets a handler run (see [`Module`]) before
/// dropping it and showing an alert.
pub const HANDLER_BUDGET: Duration = Duration::from_millis(500);

/// Failure of a module operation.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ModuleError {
    /// The settings do not match what the module expects.
    #[error("invalid settings: {0}")]
    InvalidSettings(String),
    /// Any other failure.
    #[error(transparent)]
    Other(#[from] Box<dyn std::error::Error + Send + Sync>),
}

/// Deserializes a settings object into the typed settings of a module,
/// without checking the bounds declared in its descriptor: modules with
/// bounded settings use [`ModuleDescriptor::parse_settings`], which does both.
///
/// Missing fields take their `#[serde(default)]` values, so a module stays
/// usable with settings written by an older version.
///
/// # Errors
///
/// [`ModuleError::InvalidSettings`] when `settings` does not match `T`.
pub fn parse_settings<T: DeserializeOwned>(settings: &Value) -> Result<T, ModuleError> {
    T::deserialize(settings).map_err(|error| ModuleError::InvalidSettings(error.to_string()))
}

/// How long the instances of a module live.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum ModuleLifetime {
    /// Instances belong to the configuration of a device and live with the
    /// engine of that device: nothing runs without it.
    #[default]
    Device,
    /// The application holds an instance that works whether or not a device
    /// is connected; devices, mice and the interface only show and drive it.
    ///
    /// Such an instance shares its pages (see [`Module::page_ids`]; a module
    /// that does not list its pages offers none to the devices). Nothing of a
    /// device reaches it: no unread notifications,
    /// no image library, no redraw to request. The commands it returns that
    /// have no surface to show on are dropped (haptic events still reach the
    /// mice).
    Application,
}

/// Creates instances of one module kind and describes it in the catalog.
pub trait ModuleFactory: Send + Sync {
    /// Kind, name, capabilities and settings of the module.
    fn descriptor(&self) -> ModuleDescriptor;

    /// Image standing for the module in the configuration interface, on the
    /// keys and dials it is placed on: PNG, JPEG or SVG (see [`ImageData`]),
    /// drawn by the host like a key (square, on a dark background, about
    /// 144 px). `None` (the default), or an image the host cannot read
    /// (logged as a warning): the interface shows the module name instead.
    fn icon(&self) -> Option<ImageData> {
        None
    }

    /// Icon the interface shows for the items of the list setting `key` that
    /// have none of their own (the compose projects without a chosen image),
    /// drawn like [`ModuleFactory::icon`]. `None` (the default): the module icon.
    fn setting_item_icon(&self, _key: &str) -> Option<ImageData> {
        None
    }

    /// What the radial menu of the mice can run on this module, the first
    /// action being the one a click on its petal does until the user picks
    /// another. Nothing by default: the module has no petal.
    fn radial_actions(&self) -> Vec<RadialActionDescriptor> {
        Vec::new()
    }

    /// Where the instances of the module live. On a device only by default.
    fn lifetime(&self) -> ModuleLifetime {
        ModuleLifetime::Device
    }

    /// The events of the module that haptic mice can signal. Nothing by
    /// default.
    fn haptic_events(&self) -> Vec<HapticEventDescriptor> {
        Vec::new()
    }

    /// Settings of a new instance. Defaults to the default value of every
    /// setting of [`ModuleFactory::descriptor`].
    fn default_settings(&self) -> Value {
        self.descriptor().default_settings()
    }

    /// Checks settings before the host saves them, so that an invalid
    /// configuration is refused instead of being stored and then ignored by
    /// the instance. Defaults to [`ModuleDescriptor::validate_settings`]
    /// (types, bounds, choices); override it for checks the descriptor
    /// cannot express.
    ///
    /// # Errors
    ///
    /// [`ModuleError::InvalidSettings`] explaining what is wrong.
    fn validate_settings(&self, settings: &Value) -> Result<(), ModuleError> {
        self.descriptor().validate_settings(settings)
    }

    /// Creates an instance configured with `settings`.
    ///
    /// Called from within the host Tokio runtime, so background tasks can be
    /// spawned right away through [`ModuleContext::tasks`].
    ///
    /// # Errors
    ///
    /// [`ModuleError::InvalidSettings`] when the settings are unusable, or
    /// any failure preventing the instance from working. The host then shows
    /// a placeholder key instead of the module.
    fn create(&self, ctx: ModuleContext, settings: &Value) -> Result<Box<dyn Module>, ModuleError>;
}

/// A configured module instance driving part of a device.
///
/// This is the in-process module API: built-in modules implement it
/// directly, and it is also the target of the adapter that will host future
/// external modules (WASM or sub-process), so that the host only ever drives
/// this trait.
///
/// An instance may appear as a key on the home page, open pages of keys, offer
/// functions to the dials ([`ModuleDescriptor::dial_functions`]) and show a
/// widget on the touch strip. Every method has a default doing nothing, except
/// [`Module::update_settings`]: implement only the surfaces the module uses.
///
/// # Getters
///
/// `key`, `page` (with its contextual dial), `dial_hint`, `strip_widget` and
/// `strip_popup` are called on every redraw and must be cheap and
/// side-effect free: they describe the current state, the host compares the
/// result with what is displayed and only rewrites what changed.
///
/// # Handlers
///
/// Input handlers and [`Module::on_event`] are awaited one at a time by the
/// device task, within [`HANDLER_BUDGET`]: past it, the host drops the
/// future and shows an alert. Handlers must therefore be **cancel-safe**
/// (leave the instance consistent at every `.await`) and quick.
///
/// # Never block
///
/// Neither getters nor handlers may block the thread (blocking I/O, sleeps,
/// waiting on a lock held elsewhere, heavy computation): the budget can only
/// act at the next `.await`, and a blocked thread freezes the device. Long
/// work belongs in a background task spawned through
/// [`ModuleContext::tasks`], which reports back through
/// [`ModuleContext::events`] (state changes) or
/// [`crate::RedrawHandle::request_redraw`].
///
/// # Failures
///
/// An instance that panics, in a getter or a handler, is replaced by a
/// placeholder until the configuration is applied again.
#[async_trait]
pub trait Module: Send {
    /// Key shown on the home page. The device configuration may override its
    /// label and image.
    fn key(&self) -> KeyContent {
        KeyContent::default()
    }

    /// Handles a press of the home page key.
    async fn on_key_press(&mut self) -> Vec<Command> {
        Vec::new()
    }

    /// Content of page `page`, previously opened with
    /// [`Command::OpenPage`]; `None` when the page no longer exists, in which
    /// case the host goes back to a page that does.
    fn page(&self, page: &PageId) -> Option<PageContent> {
        let _ = page;
        None
    }

    /// The pages the module offers now, so that a module living in the
    /// application can share their content: the host reads each of them with
    /// [`Module::page`] whenever the instance changes, and the devices show
    /// what it read. Nothing by default; a module of a device alone needs not
    /// list its pages (the device asks [`Module::page`] itself).
    fn page_ids(&self) -> Vec<PageId> {
        Vec::new()
    }

    /// Handles a press of item `item` of page `page`, as it was displayed
    /// when the key was pressed.
    async fn on_item_press(&mut self, page: &PageId, item: &ItemId) -> Vec<Command> {
        let _ = (page, item);
        Vec::new()
    }

    /// Handles a rotation, by `ticks` steps (positive clockwise), of a dial
    /// assigned the function `function` of this instance.
    async fn on_dial_rotate(&mut self, function: &DialFunctionId, ticks: i32) -> Vec<Command> {
        let _ = (function, ticks);
        Vec::new()
    }

    /// Handles a press of a dial assigned the function `function` of this
    /// instance.
    async fn on_dial_press(&mut self, function: &DialFunctionId) -> Vec<Command> {
        let _ = function;
        Vec::new()
    }

    /// Handles a rotation, by `ticks` steps (positive clockwise), of the
    /// contextual dial while the page `page` of this instance is displayed.
    /// Called only when [`PageContent::context_dial`] of that page, as it was
    /// displayed, declares what the rotation does. `visible` lists the items
    /// of the page shown on the keys at that moment, in key order: a module
    /// whose cursor is off the keys starts again from what the user sees.
    async fn on_context_rotate(
        &mut self,
        page: &PageId,
        ticks: i32,
        visible: &[ItemId],
    ) -> Vec<Command> {
        let _ = (page, ticks, visible);
        Vec::new()
    }

    /// Handles a press of the contextual dial while the page `page` is
    /// displayed. Called only when the page declares what the press does.
    async fn on_context_press(&mut self, page: &PageId) -> Vec<Command> {
        let _ = page;
        Vec::new()
    }

    /// Handles a press held on the contextual dial (the host acts once the
    /// dial has been held long enough, without waiting for its release) while
    /// the page `page` is displayed. Called only when the page declares what the long
    /// press does; when it does, a shorter press is a plain press.
    async fn on_context_long_press(&mut self, page: &PageId) -> Vec<Command> {
        let _ = page;
        Vec::new()
    }

    /// Handles a press of the contextual dial while the notification `id`,
    /// sent by this instance, is shown on the strip. Called only when the
    /// notification declares what the press does; the host then reads the
    /// notification, unless the handler failed.
    async fn on_notification_press(&mut self, id: NotificationId) -> Vec<Command> {
        let _ = id;
        Vec::new()
    }

    /// Runs the action `action` of [`ModuleFactory::radial_actions`], chosen in
    /// the radial menu of a mouse. Nothing happens by default (and for an action
    /// the module does not know).
    async fn on_radial_action(&mut self, action: &str) -> Vec<Command> {
        let _ = action;
        Vec::new()
    }

    /// Called once when the manager stops cleanly, before the instance is
    /// dropped, so that a module can keep what it needs for the next run (a
    /// timer pauses). Not called when a device is unplugged, nor after a
    /// crash. Quick and synchronous: the manager is leaving.
    fn on_shutdown(&mut self) {}

    /// What the module's petal of the radial menu says under its name while
    /// the menu is open: up to two lines, separated by `\n`, short (a petal is
    /// about a hundred pixels wide: a line is cut after 24 characters, without
    /// a mark). Like the other getters it describes the
    /// current state, is cheap and side-effect free; the menu reads it again
    /// while it stays open. Nothing by default: the petal shows the name only.
    fn radial_status(&self) -> Option<String> {
        None
    }

    /// Which of the module's [`radial_actions`](crate::ModuleFactory::radial_actions) make
    /// sense now, by id: the interface offers those (the call controls only exist
    /// during a call). `None`, the default, says every one of them does. Like
    /// the other getters it describes the current state, is cheap and
    /// side-effect free.
    fn radial_available_actions(&self) -> Option<Vec<String>> {
        None
    }

    /// A count drawn as a badge on the icon of the module's petal of the
    /// radial menu (unread messages): `None`, preferably, or zero draws no badge. Like
    /// the other getters it describes the current state, is cheap and
    /// side-effect free; the menu reads it again while it stays open.
    fn radial_badge(&self) -> Option<u32> {
        None
    }

    /// The actions shown around the module's petal while the pointer is on it,
    /// in the order they are drawn (at most [`MAX_RADIAL_ITEMS`](crate::MAX_RADIAL_ITEMS), the rest is
    /// ignored). They describe the current state: the call controls only
    /// exist during a call, a count follows the unread conversations. Like
    /// the other getters it is cheap and side-effect free; the menu reads it
    /// again while it stays open. Nothing by default.
    fn radial_items(&self) -> Vec<RadialItem> {
        Vec::new()
    }

    /// Handles an event sent through [`ModuleContext::events`], usually by a
    /// background task of the instance; downcast it to the type sent.
    async fn on_event(&mut self, event: ModuleEvent) -> Vec<Command> {
        let _ = event;
        Vec::new()
    }

    /// Reminder of what the dials assigned `function` do in the current
    /// state, shown under the touch strip. Nothing by default.
    fn dial_hint(&self, function: &DialFunctionId) -> DialHint {
        let _ = function;
        DialHint::none()
    }

    /// What the instance shows on the touch strip, in the place the host
    /// gives to its kind of widget; `None` shows nothing.
    fn strip_widget(&self) -> Option<StripWidget> {
        None
    }

    /// The menu to show as a card over the touch strip, `None` while none
    /// is open. A notification covers it while it lasts.
    fn strip_popup(&self) -> Option<StripPopup> {
        None
    }

    /// Applies new settings while keeping the running state (a timer in
    /// progress, a connection…). Required, so that no module silently
    /// ignores a settings change; a module without settings returns `Ok(())`.
    ///
    /// Called only when the settings changed, after
    /// [`ModuleFactory::validate_settings`] accepted them: an error here is
    /// exceptional.
    ///
    /// # Errors
    ///
    /// [`ModuleError::InvalidSettings`]; the instance then keeps its previous
    /// settings.
    fn update_settings(&mut self, settings: &Value) -> Result<(), ModuleError>;
}
