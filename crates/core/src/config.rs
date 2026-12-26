//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Lang { Auto, En, Pl, Ru });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Wallpaper,
    Tray,
    /// A user-made folder of shortcuts, identified by its [`Group::id`].
    Group(u16),
}

impl Island {
    pub const ALL: &'static [Island] =
        &[Island::Status, Island::Pill, Island::Apps, Island::Memory, Island::Cpu, Island::Disk, Island::Network, Island::Ai, Island::Github, Island::ScreenTime, Island::Wallpaper, Island::Tray];
    /// The pill and the apps are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
    /// The name it is written by in `config.toml`.
    pub fn name(self) -> &'static str {
        match self {
            Island::Status => "status",
            Island::Pill => "pill",
            Island::Apps => "apps",
            Island::Memory => "memory",
            Island::Cpu => "cpu",
            Island::Disk => "disk",
            Island::Network => "network",
            Island::Ai => "ai",
            Island::Github => "github",
            Island::ScreenTime => "screen-time",
            Island::Wallpaper => "wallpaper",
            Island::Tray => "tray",
            Island::Group(_) => "group",
        }
    }
    /// The group this island stands for, if it is one.
    pub fn group(self) -> Option<u16> {
        match self {
            Island::Group(id) => Some(id),
            _ => None,
        }
    }
}

impl Serialize for Island {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Island::Group(id) => s.serialize_str(&format!("group:{id}")),
            other => s.serialize_str(other.name()),
        }
    }
}
impl<'de> Deserialize<'de> for Island {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        if let Some(id) = s.strip_prefix("group:") {
            return id.parse().map(Island::Group).map_err(serde::de::Error::custom);
        }
        Island::ALL.iter().copied().find(|i| i.name() == s).ok_or_else(|| serde::de::Error::custom(format!("unknown island: {s}")))
    }
}

/// A folder of shortcuts that sits on the bar as its own island: compact at rest, it opens into a
/// container of the shortcuts it holds.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Group {
    /// Stable identity, referred to by `Island::Group(id)` in the bar's order.
    pub id: u16,
    pub name: String,
    pub items: Vec<GroupItem>,
}

/// One shortcut in a group: an app, a file or folder, or an address.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GroupItem {
    /// An app id, a file/folder path, or a URL.
    pub target: String,
    /// A name of one's own; empty shows the app's or file's name.
    pub label: String,
}

impl Config {
    pub fn group_list(&self, s: GroupSet) -> &Vec<Group> {
        match s {
            GroupSet::Bar => &self.bar.groups,
            GroupSet::Start => &self.search.groups,
        }
    }
    pub fn group_list_mut(&mut self, s: GroupSet) -> &mut Vec<Group> {
        match s {
            GroupSet::Bar => &mut self.bar.groups,
            GroupSet::Start => &mut self.search.groups,
        }
    }
    pub fn find_group(&self, s: GroupSet, id: u16) -> Option<&Group> {
        self.group_list(s).iter().find(|g| g.id == id)
    }
    pub fn find_group_mut(&mut self, s: GroupSet, id: u16) -> Option<&mut Group> {
        self.group_list_mut(s).iter_mut().find(|g| g.id == id)
    }
    pub fn free_group_id(&self, s: GroupSet) -> u16 {
        let list = self.group_list(s);
        (0..).find(|id| !list.iter().any(|g| g.id == *id)).unwrap_or(0)
    }
    /// Add a group to the set; on the bar it also takes a place in the order. Returns its id.
    pub fn new_group(&mut self, s: GroupSet, name: String) -> u16 {
        match s {
            GroupSet::Bar => self.bar.add_group(name),
            GroupSet::Start => {
                let id = self.free_group_id(s);
                self.search.groups.push(Group { id, name, items: vec![] });
                id
            }
        }
    }
    pub fn delete_group(&mut self, s: GroupSet, id: u16) {
        match s {
            GroupSet::Bar => self.bar.remove_group(id),
            GroupSet::Start => self.search.groups.retain(|g| g.id != id),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    pub language: Lang,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub album_colour: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    pub order: Vec<Island>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub disk: DiskShows,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
    /// User-made folders of shortcuts, each shown as its own island. At most [`Bar::GROUPS_MAX`].
    pub groups: Vec<Group>,
    /// How long the pointer rests on a group before its folder rises, in milliseconds.
    pub group_delay_ms: u32,
}

impl Bar {
    /// How many shortcut groups the bar can hold.
    pub const GROUPS_MAX: usize = 9;
    /// The longest hover delay worth offering.
    pub const GROUP_DELAY_MAX: u32 = 2000;

    pub fn group(&self, id: u16) -> Option<&Group> {
        self.groups.iter().find(|g| g.id == id)
    }
    pub fn group_mut(&mut self, id: u16) -> Option<&mut Group> {
        self.groups.iter_mut().find(|g| g.id == id)
    }
    /// An id no group is using yet.
    pub fn next_group_id(&self) -> u16 {
        (0..).find(|id| !self.groups.iter().any(|g| g.id == *id)).unwrap_or(0)
    }
    /// Add a group and give it a place on the bar, just after the pill. Returns its id.
    pub fn add_group(&mut self, name: String) -> u16 {
        let id = self.next_group_id();
        self.groups.push(Group { id, name, items: vec![] });
        let at = self.order.iter().position(|i| *i == Island::Pill).map_or(self.order.len(), |p| p + 1);
        self.order.insert(at.min(self.order.len()), Island::Group(id));
        id
    }
    pub fn remove_group(&mut self, id: u16) {
        self.groups.retain(|g| g.id != id);
        self.order.retain(|i| *i != Island::Group(id));
    }
}

impl Bar {
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            if !self.order.contains(&Island::Tray) {
                let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
                self.order.insert(at, Island::Tray);
            }
        }
    }
}

impl Bar {
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
    /// The All apps section is present but folded down to its heading.
    pub all_apps_collapsed: bool,
    /// Folders of shortcuts shown in Start, separate from the bar's groups.
    pub groups: Vec<Group>,
    /// How many group cells sit side by side in Start.
    pub group_columns: u32,
}

impl SearchCfg {
    /// The most group columns worth offering in Start.
    pub const GROUP_COLUMNS_MAX: u32 = 4;
}

/// Which set of shortcut groups is meant: the bar's islands or the Start menu's grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupSet {
    Bar,
    Start,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    pub codex: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: Lang::Auto,
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: false,
            updates: true,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            accent: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            marquee: true,
            album_colour: true,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            order: vec![Disk, Memory, Cpu, Status, Pill, Apps, Ai],
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            hide: Hide::Never,
            reserve_space: true,
            icon_size: 26.0,
            magnify: true,
            middle_click_closes: false,
            labels: true,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
            groups: vec![],
            group_delay_ms: 100,
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true, all_apps_collapsed: false, groups: vec![], group_columns: 2 }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self { t3: true, codex: true, sources: vec![], number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: true, accounts: BTreeMap::new() }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
        };
        c.repair();
        c
    }
    pub fn repair(&mut self) {
        // Groups: unique ids, no more than the limit, no empty shortcuts.
        let mut ids = std::collections::HashSet::new();
        self.bar.groups.retain(|g| ids.insert(g.id));
        self.bar.groups.truncate(Bar::GROUPS_MAX);
        for g in &mut self.bar.groups {
            g.items.retain(|i| !i.target.trim().is_empty());
        }
        // Start groups: the same care, and a sane number of columns.
        let mut sids = std::collections::HashSet::new();
        self.search.groups.retain(|g| sids.insert(g.id));
        self.search.groups.truncate(Bar::GROUPS_MAX);
        for g in &mut self.search.groups {
            g.items.retain(|i| !i.target.trim().is_empty());
        }
        self.search.group_columns = self.search.group_columns.clamp(1, SearchCfg::GROUP_COLUMNS_MAX);
        let live: std::collections::HashSet<u16> = self.bar.groups.iter().map(|g| g.id).collect();
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        // An island whose group is gone goes with it.
        self.bar.order.retain(|i| i.group().is_none_or(|id| live.contains(&id)));
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        // Every group keeps a place on the bar, just after the pill.
        let missing: Vec<u16> = live.into_iter().filter(|id| !self.bar.order.contains(&Island::Group(*id))).collect();
        for id in missing {
            let at = self.bar.order.iter().position(|i| *i == Island::Pill).map_or(self.bar.order.len(), |p| p + 1);
            self.bar.order.insert(at.min(self.bar.order.len()), Island::Group(id));
        }
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        self.bar.group_delay_ms = self.bar.group_delay_ms.min(Bar::GROUP_DELAY_MAX);
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
    #[test]
    fn groups_round_trip_and_keep_their_place() {
        let mut c = Config::default();
        let id = c.bar.add_group("Work".into());
        c.bar.group_mut(id).unwrap().items.push(GroupItem { target: "app:1".into(), label: String::new() });
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert_eq!(saved, c);
        assert!(saved.bar.order.contains(&Island::Group(id)));
        assert_eq!(saved.bar.group(id).unwrap().name, "Work");
    }
    #[test]
    fn groups_are_capped_and_their_islands_follow() {
        let mut c = Config::default();
        for i in 0..12 {
            c.bar.add_group(format!("G{i}"));
        }
        c.repair();
        assert_eq!(c.bar.groups.len(), Bar::GROUPS_MAX);
        for g in &c.bar.groups {
            assert!(c.bar.order.contains(&Island::Group(g.id)));
        }
        assert_eq!(c.bar.order.iter().filter(|i| i.group().is_some()).count(), c.bar.groups.len());
        let id = c.bar.groups[0].id;
        c.bar.remove_group(id);
        c.repair();
        assert!(!c.bar.order.contains(&Island::Group(id)));
    }
    #[test]
    fn a_group_island_without_a_group_is_dropped() {
        let c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\", \"group:7\"]");
        assert!(!c.bar.order.iter().any(|i| i.group().is_some()));
    }
    #[test]
    fn the_group_hover_delay_defaults_short_and_is_clamped() {
        assert_eq!(Config::default().bar.group_delay_ms, 100);
        assert_eq!(Config::parse("[bar]\ngroup_delay_ms = 99999").bar.group_delay_ms, Bar::GROUP_DELAY_MAX);
        let mut c = Config::default();
        c.bar.group_delay_ms = 250;
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()).bar.group_delay_ms, 250);
    }
    #[test]
    fn start_groups_are_separate_and_columns_clamp() {
        let mut c = Config::default();
        assert_eq!(c.search.group_columns, 2);
        let id = c.new_group(GroupSet::Start, "Work".into());
        c.find_group_mut(GroupSet::Start, id).unwrap().items.push(GroupItem { target: "x".into(), label: String::new() });
        c.search.group_columns = 99;
        c.repair();
        assert_eq!(c.search.group_columns, SearchCfg::GROUP_COLUMNS_MAX);
        // A Start group never becomes a bar island.
        assert!(c.bar.order.iter().all(|i| i.group().is_none()));
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert_eq!(saved, c);
        assert_eq!(saved.search.groups.len(), 1);
    }
}
