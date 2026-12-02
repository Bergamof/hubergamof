use std::time::Duration;

use hubergamof_module_api::testing::TestContext;
use hubergamof_module_api::{ContextDial, TaskScope};
use serde_json::json;
use tokio::sync::mpsc::UnboundedReceiver;

use super::*;

const IDLE: Duration = Duration::from_secs(1);

fn dial() -> DialFunctionId {
    AMBIENT_FUNCTION.into()
}

fn ambient(mode: Mode, level: u8) -> Ambient {
    Ambient {
        mode,
        level,
        focus_on_voice: false,
    }
}

fn headset(link: Link, ambient: Option<Ambient>) -> Headset {
    Headset {
        link,
        ambient,
        battery: None,
        equalizer: None,
    }
}

struct Harness {
    module: Box<dyn Module>,
    events: UnboundedReceiver<ModuleEvent>,
    headset: Arc<SimulatedHeadset>,
    _scope: TaskScope,
}

impl Harness {
    async fn on(headset: SimulatedHeadset) -> Self {
        let headset = Arc::new(headset);
        let factory =
            DevicesFactory::new(Arc::clone(&headset) as _, Arc::new(SimulatedMice::demo()));
        let TestContext { ctx, events, scope } = TestContext::new(DEVICES_KIND);
        let mut harness = Self {
            module: factory.create(ctx, &json!({})).unwrap(),
            events,
            headset,
            _scope: scope,
        };
        harness.settle().await;
        harness
    }

    async fn start() -> Self {
        Self::on(SimulatedHeadset::demo()).await
    }

    /// Hands the events to the instance until none comes for [`IDLE`].
    async fn settle(&mut self) {
        while let Ok(Some(event)) = tokio::time::timeout(IDLE, self.events.recv()).await {
            self.module.on_event(event).await;
        }
    }

    /// What the module says of the ambient sound, `Casque` when it knows none.
    fn label(&self) -> String {
        self.module
            .radial_status()
            .unwrap_or_else(|| "Casque".to_owned())
    }
}

#[tokio::test(start_paused = true)]
async fn the_status_names_the_mode_the_headphones_are_in() {
    let mut harness = Harness::start().await;
    assert_eq!(harness.label(), "Réduction de bruit");
    harness
        .headset
        .say(headset(Link::Connected, Some(ambient(Mode::Off, 3))));
    harness.settle().await;
    assert_eq!(harness.label(), "Normal");
}

#[tokio::test(start_paused = true)]
async fn the_status_is_empty_while_nothing_is_known() {
    let harness = Harness::on(SimulatedHeadset::with(None::<Headset>)).await;
    assert_eq!(harness.label(), "Casque");
}

#[tokio::test(start_paused = true)]
async fn pressing_the_dial_goes_through_the_modes_and_around() {
    let mut harness = Harness::start().await;
    let mut seen = Vec::new();
    for _ in 0..4 {
        assert_eq!(harness.module.on_dial_press(&dial()).await, Vec::new());
        harness.settle().await;
        seen.push(harness.label());
    }
    assert_eq!(
        seen,
        [
            "Son ambiant 10",
            "Normal",
            "Réduction de bruit",
            "Son ambiant 10"
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn turning_the_dial_sets_the_level_and_makes_the_outside_heard() {
    let mut harness = Harness::start().await;
    assert_eq!(harness.module.on_dial_rotate(&dial(), 3).await, Vec::new());
    assert_eq!(harness.headset.requests(), [ambient(Mode::Ambient, 13)]);
}

#[tokio::test(start_paused = true)]
async fn turns_before_the_answer_add_up_and_stay_within_the_levels() {
    let mut harness = Harness::start().await;
    for _ in 0..3 {
        harness.module.on_dial_rotate(&dial(), 4).await;
    }
    assert_eq!(
        harness.headset.requests().last(),
        Some(&ambient(Mode::Ambient, MAX_LEVEL))
    );
    harness.settle().await;
    harness.module.on_dial_rotate(&dial(), -100).await;
    assert_eq!(
        harness.headset.requests().last(),
        Some(&ambient(Mode::Ambient, 0))
    );
}

#[tokio::test(start_paused = true)]
async fn turning_the_dial_leaves_the_wind_reduction_for_the_ambient_sound() {
    let mut harness = Harness::on(SimulatedHeadset::with(headset(
        Link::Connected,
        Some(ambient(Mode::WindReduction, 4)),
    )))
    .await;
    harness.module.on_dial_rotate(&dial(), 1).await;
    assert_eq!(harness.headset.requests(), [ambient(Mode::Ambient, 5)]);
}

#[tokio::test(start_paused = true)]
async fn a_turn_that_changes_nothing_asks_nothing() {
    let mut harness = Harness::on(SimulatedHeadset::with(headset(
        Link::Connected,
        Some(ambient(Mode::Ambient, MAX_LEVEL)),
    )))
    .await;
    assert_eq!(harness.module.on_dial_rotate(&dial(), 2).await, Vec::new());
    assert_eq!(harness.headset.requests(), Vec::new());
}

#[tokio::test(start_paused = true)]
async fn pressing_the_dial_changes_the_mode_and_other_functions_do_nothing() {
    let mut harness = Harness::start().await;
    harness.module.on_dial_press(&dial()).await;
    assert_eq!(harness.headset.requests(), [ambient(Mode::Ambient, 10)]);
    let other = DialFunctionId::from("other");
    assert_eq!(harness.module.on_dial_press(&other).await, Vec::new());
    assert_eq!(harness.module.on_dial_rotate(&other, 1).await, Vec::new());
    assert_eq!(harness.headset.requests().len(), 1);
    assert_eq!(
        harness.module.dial_hint(&dial()),
        DialHint::none()
            .rotating("Niveau ambiant")
            .pressing("Mode suivant")
    );
    assert_eq!(harness.module.dial_hint(&other), DialHint::none());
}

#[tokio::test(start_paused = true)]
async fn an_unopened_link_is_opened_once_and_the_press_is_reported_failed() {
    let mut harness = Harness::on(SimulatedHeadset::with(headset(
        Link::Idle,
        Some(ambient(Mode::Off, 0)),
    )))
    .await;
    assert_eq!(
        harness.module.on_dial_press(&dial()).await,
        Command::alert()
    );
    assert_eq!(harness.headset.opened(), 1);
    assert_eq!(harness.headset.requests(), Vec::new());
}

#[tokio::test(start_paused = true)]
async fn nothing_is_known_when_no_headphones_are_connected() {
    let mut harness = Harness::on(SimulatedHeadset::with(None::<Headset>)).await;
    assert_eq!(
        harness.module.on_dial_press(&dial()).await,
        Command::alert()
    );
    assert_eq!(harness.headset.opened(), 1);
    assert_eq!(harness.module.radial_items(), Vec::new());
    assert_eq!(harness.module.radial_status(), None);
}

#[tokio::test(start_paused = true)]
async fn the_petal_offers_the_other_modes_and_says_where_it_is() {
    let mut harness = Harness::start().await;
    let ids = |harness: &Harness| {
        harness
            .module
            .radial_items()
            .into_iter()
            .map(|item| item.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&harness), ["ambient", "off"]);
    assert_eq!(
        harness.module.radial_status().as_deref(),
        Some("Réduction de bruit")
    );
    harness.module.on_radial_action("ambient").await;
    harness.settle().await;
    assert_eq!(ids(&harness), ["noise-cancelling", "off"]);
    assert_eq!(
        harness.module.radial_status().as_deref(),
        Some("Son ambiant 10")
    );
    let off = harness
        .module
        .radial_items()
        .into_iter()
        .find(|item| item.id == "off")
        .unwrap();
    assert_eq!(off.state, RadialItemState::Off);
}

#[tokio::test(start_paused = true)]
async fn a_petal_action_vibrates_unless_it_failed_and_unknown_ones_do_nothing() {
    let mut harness = Harness::start().await;
    assert_eq!(
        harness.module.on_radial_action("next-mode").await,
        vec![Command::haptic("mode-changed")]
    );
    assert_eq!(harness.module.on_radial_action("nothing").await, Vec::new());

    let mut idle = Harness::on(SimulatedHeadset::with(headset(
        Link::Cut,
        Some(ambient(Mode::Ambient, 0)),
    )))
    .await;
    assert_eq!(idle.module.on_radial_action("off").await, Command::alert());
    assert_eq!(
        idle.module.on_radial_action("noise-cancelling").await,
        Command::alert()
    );
}

#[tokio::test(start_paused = true)]
async fn the_module_only_asks_to_open_a_cut_link_the_hub_decides() {
    let mut harness = Harness::on(SimulatedHeadset::with(headset(
        Link::Cut,
        Some(ambient(Mode::Off, 0)),
    )))
    .await;
    assert_eq!(
        harness.module.on_dial_press(&dial()).await,
        Command::alert()
    );
    assert_eq!(harness.headset.opened(), 1);
}

/// Headphones linked that take no request.
#[derive(Debug)]
struct Refusing {
    state: tokio::sync::watch::Sender<Option<Headset>>,
    opened: std::sync::atomic::AtomicU32,
    asked: std::sync::atomic::AtomicU32,
}

impl HeadsetControl for Refusing {
    fn watch(&self) -> tokio::sync::watch::Receiver<Option<Headset>> {
        self.state.subscribe()
    }

    fn set_ambient(&self, _: Ambient) -> Result<(), HeadsetFault> {
        self.asked
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Err(HeadsetFault::Refused)
    }

    fn set_equalizer(&self, _: Preset) -> Result<(), HeadsetFault> {
        Err(HeadsetFault::Refused)
    }

    fn open(&self) {
        self.opened
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    fn resume(&self) {}
}

#[tokio::test(start_paused = true)]
async fn a_request_the_headphones_refuse_is_reported_and_not_remembered() {
    let control = Arc::new(Refusing {
        state: tokio::sync::watch::channel(Some(headset(
            Link::Connected,
            Some(ambient(Mode::Off, 0)),
        )))
        .0,
        opened: 0.into(),
        asked: 0.into(),
    });
    let factory = DevicesFactory::new(Arc::clone(&control) as _, Arc::new(NoMice::default()));
    let TestContext { ctx, scope, .. } = TestContext::new(DEVICES_KIND);
    let _scope = scope;
    let mut module = factory.create(ctx, &json!({})).unwrap();
    assert_eq!(module.on_dial_press(&dial()).await, Command::alert());
    // A refusal is not a closed link, and the next press starts from what the
    // headphones said.
    assert_eq!(module.on_dial_press(&dial()).await, Command::alert());
    assert_eq!(module.on_radial_action("ambient").await, Command::alert());
    assert_eq!(control.opened.load(std::sync::atomic::Ordering::Relaxed), 0);
    assert_eq!(control.asked.load(std::sync::atomic::Ordering::Relaxed), 3);
}

#[tokio::test(start_paused = true)]
async fn what_the_headphones_say_ends_what_was_asked_of_them() {
    let mut harness = Harness::start().await;
    harness.module.on_dial_rotate(&dial(), 3).await;
    // The headphones end up elsewhere (a button, another app): the next turn
    // starts from there, not from what was asked.
    harness
        .headset
        .say(headset(Link::Connected, Some(ambient(Mode::Off, 3))));
    harness.settle().await;
    harness.module.on_dial_rotate(&dial(), 1).await;
    assert_eq!(
        harness.headset.requests().last(),
        Some(&ambient(Mode::Ambient, 4))
    );
}

#[tokio::test(start_paused = true)]
async fn losing_the_headphones_forgets_everything() {
    let mut harness = Harness::start().await;
    harness.module.on_dial_rotate(&dial(), 1).await;
    harness.headset.say(None::<Headset>);
    harness.settle().await;
    assert_eq!(harness.label(), "Casque");
    assert_eq!(harness.module.radial_items(), Vec::new());
    assert_eq!(harness.module.radial_status(), None);
    assert_eq!(
        harness.module.on_dial_rotate(&dial(), 1).await,
        Command::alert()
    );
    assert_eq!(harness.headset.opened(), 1);
}

#[tokio::test(start_paused = true)]
async fn nothing_is_shown_or_set_until_the_link_is_open() {
    for link in [Link::Idle, Link::Connecting, Link::Released, Link::Cut] {
        let mut harness = Harness::on(SimulatedHeadset::with(headset(
            link,
            Some(ambient(Mode::Ambient, 5)),
        )))
        .await;
        assert_eq!(harness.label(), "Casque", "{link:?}");
        assert_eq!(harness.module.radial_items(), Vec::new(), "{link:?}");
        assert_eq!(
            harness.module.on_dial_press(&dial()).await,
            Command::alert(),
            "{link:?}"
        );
        assert_eq!(harness.headset.requests(), Vec::new(), "{link:?}");
    }
}

#[tokio::test(start_paused = true)]
async fn the_dial_never_overflows_and_ignores_no_ticks() {
    let mut harness = Harness::start().await;
    assert_eq!(harness.module.on_dial_rotate(&dial(), 0).await, Vec::new());
    assert_eq!(harness.headset.requests(), Vec::new());
    harness.module.on_dial_rotate(&dial(), i32::MAX).await;
    harness.settle().await;
    harness.module.on_dial_rotate(&dial(), i32::MIN).await;
    assert_eq!(
        harness.headset.requests(),
        [ambient(Mode::Ambient, MAX_LEVEL), ambient(Mode::Ambient, 0)]
    );
}

#[tokio::test(start_paused = true)]
async fn turning_down_at_the_bottom_of_ambient_asks_nothing_but_wakes_other_modes() {
    let mut ambient_mode = Harness::on(SimulatedHeadset::with(headset(
        Link::Connected,
        Some(ambient(Mode::Ambient, 0)),
    )))
    .await;
    ambient_mode.module.on_dial_rotate(&dial(), -1).await;
    assert_eq!(ambient_mode.headset.requests(), Vec::new());

    let mut off = Harness::on(SimulatedHeadset::with(headset(
        Link::Connected,
        Some(ambient(Mode::Off, 0)),
    )))
    .await;
    off.module.on_dial_rotate(&dial(), -1).await;
    assert_eq!(off.headset.requests(), [ambient(Mode::Ambient, 0)]);
}

#[tokio::test(start_paused = true)]
async fn the_wind_reduction_in_use_is_shown_and_left_by_the_next_mode() {
    let mut harness = Harness::on(SimulatedHeadset::with(Headset {
        ..headset(Link::Connected, Some(ambient(Mode::WindReduction, 7)))
    }))
    .await;
    assert_eq!(
        harness.module.radial_status().as_deref(),
        Some("Réduction du vent")
    );
    assert_eq!(harness.module.radial_items().len(), 3);
    harness.module.on_dial_press(&dial()).await;
    assert_eq!(harness.headset.requests(), [ambient(Mode::Off, 7)]);
}

#[tokio::test(start_paused = true)]
async fn a_petal_action_that_changes_nothing_does_not_vibrate() {
    let mut harness = Harness::start().await;
    assert_eq!(
        harness.module.on_radial_action("noise-cancelling").await,
        Vec::new()
    );
    assert_eq!(harness.headset.requests(), Vec::new());
}

#[test]
fn the_catalog_describes_the_module() {
    let factory = DevicesFactory::new(Arc::new(NoHeadset::default()), Arc::new(NoMice::default()));
    let descriptor = factory.descriptor();
    assert_eq!(descriptor.kind, DEVICES_KIND.into());
    assert!(descriptor.capabilities.key);
    assert_eq!(descriptor.dial_functions[0].id, AMBIENT_FUNCTION.into());
    assert_eq!(factory.lifetime(), ModuleLifetime::Application);
    assert!(factory.icon().is_some());
    assert_eq!(factory.radial_actions().len(), 4);
    assert_eq!(factory.haptic_events()[0].id, "mode-changed");
}

#[tokio::test(start_paused = true)]
async fn the_module_has_no_settings_to_change() {
    let mut harness = Harness::start().await;
    assert!(harness.module.update_settings(&json!({})).is_ok());
}

// --- Pages -----------------------------------------------------------------

fn mouse(serial: &str, haptics: bool, percent: Option<u8>) -> Mouse {
    Mouse {
        serial: serial.into(),
        name: format!("Souris {serial}"),
        battery: percent.map(|percent| Battery {
            percent,
            charging: false,
        }),
        haptics,
    }
}

fn page(id: &str) -> PageId {
    PageId(id.into())
}

fn item(id: &str) -> ItemId {
    ItemId(id.into())
}

struct Pages {
    module: Box<dyn Module>,
    headset: Arc<SimulatedHeadset>,
    mice: Arc<SimulatedMice>,
    events: UnboundedReceiver<ModuleEvent>,
    _scope: TaskScope,
}

impl Pages {
    async fn new(headset: SimulatedHeadset, mice: SimulatedMice) -> Self {
        let headset = Arc::new(headset);
        let mice = Arc::new(mice);
        let factory = DevicesFactory::new(Arc::clone(&headset) as _, Arc::clone(&mice) as _);
        let TestContext { ctx, events, scope } = TestContext::new(DEVICES_KIND);
        let mut pages = Self {
            module: factory.create(ctx, &json!({})).unwrap(),
            headset,
            mice,
            events,
            _scope: scope,
        };
        pages.settle().await;
        pages
    }

    async fn demo() -> Self {
        Self::new(SimulatedHeadset::demo(), SimulatedMice::demo()).await
    }

    async fn settle(&mut self) {
        while let Ok(Some(event)) = tokio::time::timeout(IDLE, self.events.recv()).await {
            self.module.on_event(event).await;
        }
    }

    fn content(&self, id: &str) -> PageContent {
        self.module.page(&page(id)).unwrap()
    }

    async fn press(&mut self, on: &str, key: &str) -> Vec<Command> {
        self.module.on_item_press(&page(on), &item(key)).await
    }
}

fn keys(content: &PageContent) -> Vec<(String, Option<String>, Option<String>)> {
    content
        .items
        .iter()
        .map(|item| {
            (
                item.id.0.clone(),
                item.key.label.clone(),
                item.key.caption.clone(),
            )
        })
        .collect()
}

#[tokio::test(start_paused = true)]
async fn the_key_opens_the_list_of_devices() {
    let mut pages = Pages::demo().await;
    assert_eq!(pages.module.key().label.as_deref(), Some("Périphériques"));
    assert_eq!(
        pages.module.on_key_press().await,
        vec![Command::OpenPage(page("devices"))]
    );
}

#[tokio::test(start_paused = true)]
async fn the_list_shows_each_device_with_its_battery_as_a_badge() {
    let mut pages = Pages::demo().await;
    pages.mice.say(vec![
        mouse("a", true, Some(72)),
        Mouse {
            battery: Some(Battery {
                percent: 15,
                charging: true,
            }),
            ..mouse("b", false, None)
        },
        mouse("c", false, None),
    ]);
    pages.headset.say(Headset {
        battery: Some(Battery {
            percent: 64,
            charging: false,
        }),
        ..headset(Link::Connected, None)
    });
    pages.settle().await;
    let content = pages.content("devices");
    // The battery is drawn on the icon, not written as a caption.
    assert!(content.items.iter().all(|item| item.key.caption.is_none()));
    let badge = |index: usize| {
        let image = content.items[index].key.image.clone().unwrap();
        String::from_utf8(image.bytes.to_vec()).unwrap()
    };
    // Mouse a: 72 % (green). Mouse b: low (red) and charging (bolt). Mouse c:
    // no battery known, so the plain icon. Headphones: 64 %.
    assert!(badge(0).contains("#34D399") && !badge(0).contains("<polygon"));
    assert!(badge(1).contains("#F87171") && badge(1).contains("<polygon"));
    assert_eq!(badge(2).as_bytes(), icons::MOUSE.bytes.as_ref());
    assert!(badge(3).contains("#34D399"));
    let labels: Vec<_> = keys(&content)
        .into_iter()
        .map(|(id, label, _)| (id, label))
        .collect();
    assert_eq!(
        labels,
        [
            ("mouse:a".into(), Some("Souris a".into())),
            ("mouse:b".into(), Some("Souris b".into())),
            ("mouse:c".into(), Some("Souris c".into())),
            ("headset".into(), Some("Casque".into())),
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn the_list_says_so_when_there_is_no_device() {
    let pages = Pages::new(
        SimulatedHeadset::with(None::<Headset>),
        SimulatedMice::with(vec![]),
    )
    .await;
    assert_eq!(
        keys(&pages.content("devices")),
        [("nothing".into(), Some("Aucun périphérique".into()), None)]
    );
}

#[tokio::test(start_paused = true)]
async fn pressing_a_device_does_nothing_unless_it_has_something_to_offer() {
    let mut pages = Pages::demo().await;
    assert_eq!(
        pages.press("devices", "mouse:demo-anywhere").await,
        Vec::new()
    );
    assert_eq!(pages.press("devices", "nothing").await, Vec::new());
    assert_eq!(pages.press("devices", "mouse:gone").await, Vec::new());
    assert_eq!(
        pages.press("devices", "mouse:demo-master").await,
        vec![Command::OpenPage(page("haptics:demo-master"))]
    );
}

#[tokio::test(start_paused = true)]
async fn the_haptic_page_lists_every_waveform_and_plays_the_one_pressed() {
    let mut pages = Pages::demo().await;
    let content = pages.content("haptics:demo-master");
    assert_eq!(content.items.len(), HapticWaveform::ALL.len());
    assert!(content.items.iter().all(|item| item.key.image.is_some()));
    assert_eq!(
        pages
            .press("haptics:demo-master", "wave:sharpCollision")
            .await,
        Vec::new()
    );
    assert_eq!(
        pages.mice.played(),
        [("demo-master".into(), HapticWaveform::SharpCollision)]
    );
    assert_eq!(
        pages.press("haptics:demo-master", "wave:unknown").await,
        Vec::new()
    );
    assert_eq!(
        pages.press("haptics:demo-master", "other").await,
        Vec::new()
    );
}

#[tokio::test(start_paused = true)]
async fn only_a_mouse_that_vibrates_has_a_haptic_page() {
    let mut pages = Pages::demo().await;
    assert!(pages.module.page(&page("haptics:demo-anywhere")).is_none());
    assert!(pages.module.page(&page("haptics:unknown")).is_none());
    let ids: Vec<_> = pages.module.page_ids().into_iter().map(|id| id.0).collect();
    assert!(ids.contains(&"haptics:demo-master".to_owned()));
    assert!(!ids.contains(&"haptics:demo-anywhere".to_owned()));
    pages.mice.say(Vec::new());
    pages.settle().await;
    assert!(pages.module.page(&page("haptics:demo-master")).is_none());
    assert_eq!(
        pages.press("haptics:demo-master", "wave:knock").await,
        Command::alert()
    );
}

#[tokio::test(start_paused = true)]
async fn pressing_the_headphones_opens_their_page_and_their_link() {
    let mut idle = Pages::new(
        SimulatedHeadset::with(headset(Link::Idle, None)),
        SimulatedMice::with(vec![]),
    )
    .await;
    assert_eq!(
        idle.press("devices", "headset").await,
        vec![Command::OpenPage(page("headset"))]
    );
    assert_eq!((idle.headset.opened(), idle.headset.resumed()), (1, 0));

    let mut cut = Pages::new(
        SimulatedHeadset::with(headset(Link::Cut, None)),
        SimulatedMice::with(vec![]),
    )
    .await;
    cut.press("devices", "headset").await;
    assert_eq!((cut.headset.opened(), cut.headset.resumed()), (0, 1));

    let mut linked = Pages::demo().await;
    linked.press("devices", "headset").await;
    assert_eq!((linked.headset.opened(), linked.headset.resumed()), (0, 0));
}

#[tokio::test(start_paused = true)]
async fn the_headphones_page_leads_to_the_noise_cancelling_and_the_equalizer() {
    let mut pages = Pages::demo().await;
    let content = pages.content("headset");
    assert_eq!(
        keys(&content),
        [
            ("anc".into(), Some("Réduction de bruit".into()), None),
            ("equalizer".into(), Some("Égaliseur".into()), None),
        ]
    );
    assert_eq!(
        pages.press("headset", "anc").await,
        vec![Command::OpenPage(page("anc"))]
    );
    assert_eq!(
        pages.press("headset", "equalizer").await,
        vec![Command::OpenPage(page("equalizer"))]
    );
    assert_eq!(pages.press("headset", "other").await, Vec::new());
    pages.headset.say(None::<Headset>);
    pages.settle().await;
    for id in ["headset", "anc", "equalizer"] {
        assert!(pages.module.page(&page(id)).is_none(), "{id}");
    }
}

fn checked(content: &PageContent) -> Vec<String> {
    content
        .items
        .iter()
        .filter(|item| item.key.checked)
        .map(|item| item.id.0.clone())
        .collect()
}

#[tokio::test(start_paused = true)]
async fn the_anc_page_chooses_the_mode_and_shows_the_one_in_use() {
    let mut pages = Pages::demo().await;
    let content = pages.content("anc");
    let ids: Vec<_> = content
        .items
        .iter()
        .map(|item| item.id.0.as_str())
        .collect();
    assert_eq!(ids, ["mode:off", "mode:noise-cancelling", "mode:ambient"]);
    assert_eq!(checked(&content), ["mode:noise-cancelling"]);
    assert_eq!(content.context_dial, ContextDial::none());

    assert_eq!(pages.press("anc", "mode:off").await, Vec::new());
    pages.settle().await;
    assert_eq!(checked(&pages.content("anc")), ["mode:off"]);
    // The wind reduction is not chosen here: headphones found in it show no
    // mode as chosen, and the page refuses to set it.
    pages.headset.say(headset(
        Link::Connected,
        Some(ambient(Mode::WindReduction, 3)),
    ));
    pages.settle().await;
    assert_eq!(checked(&pages.content("anc")), Vec::<String>::new());
    assert_eq!(pages.press("anc", "mode:wind-reduction").await, Vec::new());
    assert_eq!(pages.headset.requests().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn in_ambient_mode_a_key_shows_the_level_and_the_dial_sets_it() {
    let mut pages = Pages::demo().await;
    pages.press("anc", "mode:ambient").await;
    pages.settle().await;
    let content = pages.content("anc");
    let level = content.items.last().unwrap();
    assert_eq!(level.id.0, "voice");
    assert_eq!(level.key.caption.as_deref(), Some("10"));
    // No frame around the key: the dial hint says what the dial does.
    assert!(!level.key.focused && !level.key.checked);
    assert_eq!(
        content.context_dial,
        ContextDial::none()
            .rotating("Niveau ambiant")
            .pressing("Mode Voix")
    );

    assert_eq!(
        pages.module.on_context_rotate(&page("anc"), 3, &[]).await,
        Vec::new()
    );
    pages.settle().await;
    assert_eq!(
        pages
            .content("anc")
            .items
            .last()
            .unwrap()
            .key
            .caption
            .as_deref(),
        Some("13")
    );
    assert_eq!(
        pages.headset.requests().last(),
        Some(&ambient(Mode::Ambient, 13))
    );
}

#[tokio::test(start_paused = true)]
async fn pressing_the_level_key_or_the_dial_toggles_the_voice_mode() {
    let mut pages = Pages::demo().await;
    pages.press("anc", "mode:ambient").await;
    pages.settle().await;
    pages.press("anc", "voice").await;
    pages.settle().await;
    assert_eq!(checked(&pages.content("anc")), ["mode:ambient", "voice"]);
    assert_eq!(
        pages.module.on_context_press(&page("anc")).await,
        Vec::new()
    );
    pages.settle().await;
    assert_eq!(checked(&pages.content("anc")), ["mode:ambient"]);
}

#[tokio::test(start_paused = true)]
async fn the_contextual_dial_does_nothing_outside_the_ambient_mode_or_the_anc_page() {
    let mut pages = Pages::demo().await;
    assert_eq!(
        pages.module.on_context_rotate(&page("anc"), 2, &[]).await,
        Vec::new()
    );
    assert_eq!(
        pages.module.on_context_press(&page("anc")).await,
        Vec::new()
    );
    pages.press("anc", "mode:ambient").await;
    pages.settle().await;
    let asked = pages.headset.requests().len();
    pages
        .module
        .on_context_rotate(&page("headset"), 2, &[])
        .await;
    pages.module.on_context_press(&page("devices")).await;
    assert_eq!(pages.headset.requests().len(), asked);
}

#[tokio::test(start_paused = true)]
async fn the_equalizer_page_offers_the_presets_and_selects_the_one_in_use() {
    let mut pages = Pages::demo().await;
    let content = pages.content("equalizer");
    assert_eq!(content.items.len(), Preset::ALL.len());
    assert_eq!(checked(&content), ["preset:off"]);
    assert_eq!(pages.press("equalizer", "preset:relaxed").await, Vec::new());
    pages.settle().await;
    assert_eq!(pages.headset.presets(), [Preset::Relaxed]);
    assert_eq!(checked(&pages.content("equalizer")), ["preset:relaxed"]);
    // The preset in use again, an unknown one: nothing is asked.
    assert_eq!(pages.press("equalizer", "preset:relaxed").await, Vec::new());
    assert_eq!(pages.press("equalizer", "preset:unknown").await, Vec::new());
    assert_eq!(pages.headset.presets().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn nothing_is_selected_when_the_equalizer_is_set_by_hand() {
    let mut pages = Pages::demo().await;
    pages.headset.say(Headset {
        equalizer: Some(Equalizer::Other),
        ..headset(Link::Connected, Some(ambient(Mode::Off, 0)))
    });
    pages.settle().await;
    assert_eq!(checked(&pages.content("equalizer")), Vec::<String>::new());
}

#[tokio::test(start_paused = true)]
async fn the_headphones_settings_report_a_link_that_is_not_open() {
    let mut pages = Pages::new(
        SimulatedHeadset::with(headset(Link::Cut, Some(ambient(Mode::Off, 0)))),
        SimulatedMice::with(vec![]),
    )
    .await;
    assert_eq!(
        pages.press("equalizer", "preset:bright").await,
        Command::alert()
    );
    assert_eq!(pages.press("anc", "mode:ambient").await, Command::alert());
    assert_eq!(pages.headset.presets(), Vec::new());
    assert_eq!(pages.headset.opened(), 2);
}

#[tokio::test(start_paused = true)]
async fn a_link_being_opened_or_closed_on_purpose_is_handled_by_the_press() {
    for (link, opened, resumed) in [
        (Link::Connecting, 0, 0),
        (Link::Released, 0, 1),
        (Link::Idle, 1, 0),
    ] {
        let mut pages = Pages::new(
            SimulatedHeadset::with(headset(link, None)),
            SimulatedMice::with(vec![]),
        )
        .await;
        pages.press("devices", "headset").await;
        assert_eq!(
            (pages.headset.opened(), pages.headset.resumed()),
            (opened, resumed),
            "{link:?}"
        );
    }
}

#[tokio::test(start_paused = true)]
async fn the_keys_of_a_page_have_distinct_stable_ids() {
    let pages = Pages::demo().await;
    for id in ["haptics:demo-master", "equalizer"] {
        let content = pages.content(id);
        let mut ids: Vec<_> = content.items.iter().map(|item| item.id.0.clone()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), content.items.len(), "{id}");
    }
}

#[tokio::test(start_paused = true)]
async fn the_headphones_leaving_and_coming_back_during_a_page_is_followed() {
    let mut pages = Pages::demo().await;
    pages.headset.say(None::<Headset>);
    pages.settle().await;
    assert!(pages.module.page(&page("anc")).is_none());
    assert_eq!(pages.press("anc", "mode:off").await, Command::alert());
    pages.headset.say(headset(
        Link::Connected,
        Some(ambient(Mode::NoiseCancelling, 4)),
    ));
    pages.settle().await;
    assert_eq!(checked(&pages.content("anc")), ["mode:noise-cancelling"]);
    pages.mice.say(vec![mouse("new", true, None)]);
    pages.settle().await;
    assert!(
        keys(&pages.content("devices"))
            .iter()
            .any(|(id, ..)| id == "mouse:new")
    );
}
