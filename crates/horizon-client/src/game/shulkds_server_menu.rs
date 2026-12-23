//! Top-screen Legacy4J-styled server menu for `shulk.sensh.in`.
//!
//! Uses the same 9-slice Legacy4J panel (`legacy/tiles/panel`,
//! `legacy/tiles/panel_recess`) and official Minecraft widget sprites
//! (`gui/sprites/widget/button*`, `gui/sprites/widget/text_field*`) as the rest
//! of ShulkDS, tinted in Shulk purple with the `shulkds/server_logo` wordmark.
//!
//! Full controller navigation:
//! - `LB` / `RB`: switch tabs (`Homes`, `TPA`, `Commands`)
//! - `D-Pad Up/Down`: move between rows and `+ Set Home Here`
//! - `D-Pad Left/Right`: switch between primary/secondary controls on the row
//!   (`Teleport` <-> `Del`, `Accept` <-> `Deny`, `Save Home` <-> `Cancel`)
//! - `A` (`South`): activate focused button
//! - `X` (`West`): quick Delete selected home / Deny selected TPA request
//! - `Y` (`North`): refresh live snapshot from `ShulkCore`
//! - `B` (`East`) / `Start`: close menu (or cancel Set Home)

use super::{Game, Screen};
use horizon_client::gamepad::Button;
use horizon_client::hud::HudBatch;
use horizon_client::ui;
use serde::Deserialize;

pub(super) const HELLO_CHANNEL: &str = "shulkds:hello";
pub(super) const SERVER_MENU_CHANNEL: &str = "shulkds:server_menu";
pub(super) const SHULK_SERVER_ADDR: &str = "shulk.sensh.in";

const VISIBLE_HOME_ROWS: usize = 4;
const VISIBLE_TPA_ROWS: usize = 5;
const VISIBLE_ENCHANT_ROWS: usize = 3;
const VISIBLE_COMMAND_ROWS: usize = 4;
const LOGO_ASPECT: f32 = 1024.0 / 259.0;

const fn rgba(r: u8, g: u8, b: u8, a: u8) -> u32 {
    u32::from_le_bytes([r, g, b, a])
}

// Purple-tinted Legacy4J palette with strong foreground/background contrast.
const BACKDROP_DIM: u32 = rgba(10, 6, 16, 175);
const PANEL_TINT: u32 = rgba(224, 204, 246, 255);
const RECESS_TINT: u32 = rgba(206, 184, 232, 255);

// Stronger saturated button tints so crisp white/yellow shadowed text pops.
const BTN_TINT_DEFAULT: u32 = rgba(164, 134, 198, 255);
const BTN_TINT_FOCUS: u32 = rgba(186, 146, 232, 255);
const BTN_TINT_PRIMARY: u32 = rgba(146, 98, 202, 255);
const BTN_TINT_PRIMARY_FOCUS: u32 = rgba(168, 114, 232, 255);
const BTN_TINT_DANGER: u32 = rgba(196, 86, 92, 255);
const BTN_TINT_DANGER_FOCUS: u32 = rgba(228, 96, 102, 255);
const BTN_TINT_SUCCESS: u32 = rgba(76, 162, 102, 255);
const BTN_TINT_SUCCESS_FOCUS: u32 = rgba(88, 192, 118, 255);

const HEADER_BAR: u32 = rgba(58, 30, 88, 235);
const HEADER_LINE: u32 = rgba(196, 146, 255, 255);
const TAB_UNDERLINE: u32 = rgba(232, 190, 255, 255);

// High-contrast text colors.
const TEXT_WHITE: u32 = rgba(255, 255, 255, 255);
const TEXT_FOCUS: u32 = rgba(255, 255, 85, 255);
const TEXT_SUB: u32 = rgba(242, 236, 248, 255);
const TEXT_DARK: u32 = rgba(32, 16, 46, 255);
const TEXT_DARK_MUTED: u32 = rgba(64, 42, 84, 255);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum ServerMenuTab {
    #[default]
    Homes,
    Tpa,
    Enchants,
    Commands,
}

impl ServerMenuTab {
    pub(super) const ALL: [Self; 4] = [Self::Homes, Self::Tpa, Self::Enchants, Self::Commands];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Homes => "Homes",
            Self::Tpa => "TPA",
            Self::Enchants => "Enchants",
            Self::Commands => "Commands",
        }
    }

    pub(super) fn next(self) -> Self {
        match self {
            Self::Homes => Self::Tpa,
            Self::Tpa => Self::Enchants,
            Self::Enchants => Self::Commands,
            Self::Commands => Self::Homes,
        }
    }

    pub(super) fn prev(self) -> Self {
        match self {
            Self::Homes => Self::Commands,
            Self::Tpa => Self::Homes,
            Self::Enchants => Self::Tpa,
            Self::Commands => Self::Enchants,
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub(super) struct ServerHomeEntry {
    pub(super) name: String,
    #[serde(default)]
    pub(super) world: String,
    #[serde(default)]
    pub(super) x: i32,
    #[serde(default)]
    pub(super) y: i32,
    #[serde(default)]
    pub(super) z: i32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub(super) struct ServerTpaRequest {
    pub(super) name: String,
    #[serde(default, rename = "expiresIn")]
    pub(super) expires_in: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub(super) struct ServerPlayerEntry {
    pub(super) name: String,
    #[serde(default)]
    pub(super) prefix: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub(super) struct ServerEnchantEntry {
    #[serde(default)]
    pub(super) id: String,
    #[serde(default)]
    pub(super) name: String,
    #[serde(default)]
    pub(super) item: String,
    #[serde(default, rename = "maxLevel")]
    pub(super) max_level: u32,
    #[serde(default)]
    pub(super) curse: bool,
    #[serde(default)]
    pub(super) summary: String,
    #[serde(default)]
    pub(super) obtain: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CommandMode {
    Run,
    Suggest,
    Url,
}

fn default_command_mode() -> String {
    "run".to_string()
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub(super) struct ServerCommandEntry {
    #[serde(default)]
    pub(super) cmd: String,
    #[serde(default)]
    pub(super) label: String,
    #[serde(default)]
    pub(super) desc: String,
    #[serde(default = "default_command_mode")]
    pub(super) mode: String,
}

impl ServerCommandEntry {
    fn command_mode(&self) -> CommandMode {
        match self.mode.trim().to_ascii_lowercase().as_str() {
            "suggest" => CommandMode::Suggest,
            "url" => CommandMode::Url,
            _ => CommandMode::Run,
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub(super) struct ServerBadgeEntry {
    #[serde(default)]
    pub(super) label: String,
    #[serde(default)]
    pub(super) value: String,
    #[serde(default)]
    pub(super) color: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct ServerMenuSnapshot {
    #[serde(default)]
    server: String,
    #[serde(default, rename = "combatSeconds")]
    combat_seconds: u32,
    #[serde(default, rename = "maxHomes")]
    max_homes: i32,
    #[serde(default, rename = "unlimitedHomes")]
    unlimited_homes: bool,
    #[serde(default)]
    homes: Vec<ServerHomeEntry>,
    #[serde(default, rename = "tpaRequests")]
    tpa_requests: Vec<ServerTpaRequest>,
    #[serde(default)]
    players: Vec<ServerPlayerEntry>,
    #[serde(default)]
    enchants: Vec<ServerEnchantEntry>,
    #[serde(default)]
    commands: Vec<ServerCommandEntry>,
    #[serde(default)]
    banner: String,
    #[serde(default)]
    badges: Vec<ServerBadgeEntry>,
}

#[derive(Clone, Debug)]
struct HitRect {
    rect: [f32; 4],
    action: MenuAction,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum MenuAction {
    Tab(ServerMenuTab),
    Refresh,
    TpHome(String),
    DelHome(String),
    StartSetHome,
    SubmitSetHome,
    CancelSetHome,
    FocusHomeInput,
    AcceptTpa(String),
    DenyTpa(String),
    SendTpa(String),
    RunCommand(String),
    SuggestCommand(String),
    OpenUrl(String),
}

struct QuickCommand {
    title: &'static str,
    subtitle: &'static str,
    badge: &'static str,
    command: &'static str,
    sync_only: bool,
}

const QUICK_COMMANDS: &[QuickCommand] = &[
    QuickCommand {
        title: "Spawn Hub",
        subtitle: "Return to the sky-island sanctuary (5s)",
        badge: "/spawn",
        command: "/spawn",
        sync_only: false,
    },
    QuickCommand {
        title: "Homes List",
        subtitle: "Print all saved homes in chat",
        badge: "/homes",
        command: "/homes",
        sync_only: false,
    },
    QuickCommand {
        title: "Server Rules",
        subtitle: "Display Shulk Server rules in chat",
        badge: "/rules",
        command: "/rules",
        sync_only: false,
    },
    QuickCommand {
        title: "Sync Server Data",
        subtitle: "Refresh live homes, TPA & players",
        badge: "SYNC",
        command: "",
        sync_only: true,
    },
];

#[derive(Clone, Debug, Default)]
pub(super) struct ServerMenuState {
    pub(super) tab: ServerMenuTab,
    pub(super) selected: usize,
    focus_col: usize,
    scroll: usize,
    pub(super) server_name: String,
    pub(super) combat_seconds: u32,
    pub(super) max_homes: i32,
    pub(super) unlimited_homes: bool,
    pub(super) homes: Vec<ServerHomeEntry>,
    pub(super) tpa_requests: Vec<ServerTpaRequest>,
    pub(super) players: Vec<ServerPlayerEntry>,
    pub(super) enchants: Vec<ServerEnchantEntry>,
    pub(super) commands: Vec<ServerCommandEntry>,
    pub(super) banner: String,
    pub(super) badges: Vec<ServerBadgeEntry>,
    pub(super) loaded: bool,
    pub(super) setting_home: bool,
    pub(super) home_name_input: String,
    hits: Vec<HitRect>,
}

impl ServerMenuState {
    pub(super) fn apply_payload(&mut self, bytes: &[u8]) -> bool {
        let Ok(snap) = serde_json::from_slice::<ServerMenuSnapshot>(bytes) else {
            return false;
        };
        if !snap.server.is_empty() {
            self.server_name = snap.server;
        }
        self.combat_seconds = snap.combat_seconds;
        self.max_homes = snap.max_homes;
        self.unlimited_homes = snap.unlimited_homes;
        self.homes = snap.homes;
        self.tpa_requests = snap.tpa_requests;
        self.players = snap.players;
        self.enchants = snap.enchants;
        self.commands = snap.commands;
        self.banner = snap.banner;
        self.badges = snap.badges;
        self.loaded = true;
        self.clamp_selection();
        true
    }

    pub(super) fn command_count(&self) -> usize {
        if self.commands.is_empty() {
            QUICK_COMMANDS.len()
        } else {
            self.commands.len()
        }
    }

    pub(super) fn reset_for_disconnect(&mut self) {
        *self = Self::default();
    }

    pub(super) fn item_count(&self) -> usize {
        match self.tab {
            ServerMenuTab::Homes => {
                if self.setting_home {
                    1
                } else {
                    self.homes.len() + 1
                }
            }
            ServerMenuTab::Tpa => self.tpa_requests.len() + self.players.len(),
            ServerMenuTab::Enchants => self.enchants.len(),
            ServerMenuTab::Commands => self.command_count(),
        }
    }

    fn row_col_count(&self, row: usize) -> usize {
        match self.tab {
            ServerMenuTab::Homes => {
                if self.setting_home || row < self.homes.len() {
                    2
                } else {
                    1
                }
            }
            ServerMenuTab::Tpa => {
                if row < self.tpa_requests.len() {
                    2
                } else {
                    1
                }
            }
            ServerMenuTab::Enchants | ServerMenuTab::Commands => 1,
        }
    }

    fn ensure_visible(&mut self) {
        match self.tab {
            ServerMenuTab::Homes if !self.setting_home => {
                let home_count = self.homes.len();
                if self.selected < home_count {
                    if self.selected < self.scroll {
                        self.scroll = self.selected;
                    } else if self.selected >= self.scroll + VISIBLE_HOME_ROWS {
                        self.scroll = self.selected + 1 - VISIBLE_HOME_ROWS;
                    }
                }
                let max_scroll = home_count.saturating_sub(VISIBLE_HOME_ROWS);
                self.scroll = self.scroll.min(max_scroll);
            }
            ServerMenuTab::Tpa => {
                let total = self.item_count();
                if self.selected < self.scroll {
                    self.scroll = self.selected;
                } else if self.selected >= self.scroll + VISIBLE_TPA_ROWS {
                    self.scroll = self.selected + 1 - VISIBLE_TPA_ROWS;
                }
                let max_scroll = total.saturating_sub(VISIBLE_TPA_ROWS);
                self.scroll = self.scroll.min(max_scroll);
            }
            ServerMenuTab::Enchants => {
                let total = self.enchants.len();
                if self.selected < self.scroll {
                    self.scroll = self.selected;
                } else if self.selected >= self.scroll + VISIBLE_ENCHANT_ROWS {
                    self.scroll = self.selected + 1 - VISIBLE_ENCHANT_ROWS;
                }
                let max_scroll = total.saturating_sub(VISIBLE_ENCHANT_ROWS);
                self.scroll = self.scroll.min(max_scroll);
            }
            ServerMenuTab::Commands => {
                let total = self.command_count();
                if self.selected < self.scroll {
                    self.scroll = self.selected;
                } else if self.selected >= self.scroll + VISIBLE_COMMAND_ROWS {
                    self.scroll = self.selected + 1 - VISIBLE_COMMAND_ROWS;
                }
                let max_scroll = total.saturating_sub(VISIBLE_COMMAND_ROWS);
                self.scroll = self.scroll.min(max_scroll);
            }
            _ => {
                self.scroll = 0;
            }
        }
    }

    fn clamp_selection(&mut self) {
        let count = self.item_count();
        if count == 0 {
            self.selected = 0;
            self.focus_col = 0;
            self.scroll = 0;
            return;
        }
        if self.selected >= count {
            self.selected = count - 1;
        }
        let cols = self.row_col_count(self.selected);
        if self.focus_col >= cols {
            self.focus_col = cols - 1;
        }
        self.ensure_visible();
    }
}

pub(super) fn is_shulk_server_address(addr: &str) -> bool {
    let trimmed = addr.trim();
    let host = trimmed
        .split(':')
        .next()
        .unwrap_or(trimmed)
        .trim_end_matches('.');
    host.eq_ignore_ascii_case(SHULK_SERVER_ADDR)
        || host.eq_ignore_ascii_case(&format!("mc.{SHULK_SERVER_ADDR}"))
}

fn wrap_text_lines(
    atlas: &horizon_client::hud::HudAtlas,
    text: &str,
    max_w: f32,
    scale: f32,
    max_lines: usize,
) -> Vec<String> {
    if max_lines == 0 || text.trim().is_empty() {
        return Vec::new();
    }
    let limit = (max_w / scale.max(0.1)).max(16.0);
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let candidate = if current.is_empty() {
            word.to_string()
        } else {
            format!("{current} {word}")
        };
        if HudBatch::text_width(atlas, &candidate) <= limit || current.is_empty() {
            current = candidate;
        } else {
            lines.push(current);
            if lines.len() >= max_lines {
                if let Some(last) = lines.last_mut() {
                    while !last.is_empty()
                        && HudBatch::text_width(atlas, &format!("{last}...")) > limit
                    {
                        last.pop();
                    }
                    last.push_str("...");
                }
                return lines;
            }
            current = word.to_string();
        }
    }
    if !current.is_empty() && lines.len() < max_lines {
        lines.push(current);
    }
    lines
}

fn badge_bg_color(color: &str) -> u32 {
    match color.trim().to_ascii_lowercase().as_str() {
        "red" | "dark_red" | "crimson" | "danger" => rgba(138, 34, 34, 245),
        "green" | "dark_green" | "lime" | "success" => rgba(34, 98, 54, 245),
        "yellow" | "gold" | "amber" | "orange" | "warn" | "warning" => rgba(148, 98, 22, 245),
        "blue" | "dark_blue" | "aqua" | "cyan" | "info" => rgba(34, 78, 128, 245),
        "purple" | "dark_purple" | "light_purple" | "magenta" | "pink" => rgba(92, 42, 134, 245),
        _ => rgba(88, 82, 96, 245),
    }
}

fn command_action(entry: &ServerCommandEntry) -> Option<MenuAction> {
    match entry.command_mode() {
        CommandMode::Run => {
            let trimmed = entry.cmd.trim();
            (!trimmed.is_empty()).then(|| MenuAction::RunCommand(trimmed.to_string()))
        }
        CommandMode::Suggest => {
            let kept = entry.cmd.trim_start();
            (!kept.trim().is_empty()).then(|| MenuAction::SuggestCommand(kept.to_string()))
        }
        CommandMode::Url => {
            let trimmed = entry.cmd.trim();
            (!trimmed.is_empty()).then(|| MenuAction::OpenUrl(trimmed.to_string()))
        }
    }
}

fn world_badge(world: &str) -> (&'static str, u32) {
    let w = world.to_ascii_lowercase();
    if w.contains("nether") {
        ("Nether", rgba(138, 34, 34, 245))
    } else if w.contains("end") {
        ("End", rgba(92, 42, 134, 245))
    } else {
        ("Overworld", rgba(34, 98, 54, 245))
    }
}

fn sanitize_home_name(raw: &str) -> String {
    raw.trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(16)
        .collect::<String>()
        .to_ascii_lowercase()
}

fn panel_rect(w: f32, h: f32) -> [f32; 4] {
    let pw = 344.0_f32.min((w - 20.0).max(240.0));
    let ph = 216.0_f32.min((h - 18.0).max(168.0));
    let px = ((w - pw) * 0.5).round();
    let py = ((h - ph) * 0.5).round();
    [px, py, pw, ph]
}

fn draw_legacy_panel_tinted(
    batch: &mut HudBatch,
    atlas: &horizon_client::hud::HudAtlas,
    [x, y, w, h]: [f32; 4],
    recessed: bool,
    tint: u32,
) {
    let sprite = if recessed {
        "legacy/tiles/panel_recess"
    } else {
        "legacy/tiles/panel"
    };
    if atlas.sprites.contains_key(sprite) {
        ui::nine_slice(batch, atlas, sprite, x, y, w, h, tint);
    } else {
        let (border, fill) = if recessed {
            (rgba(28, 18, 38, 255), rgba(142, 118, 168, 245))
        } else {
            (rgba(20, 12, 30, 255), rgba(186, 162, 212, 255))
        };
        batch.fill(atlas, x, y, w, h, border);
        batch.fill(
            atlas,
            x + 1.0,
            y + 1.0,
            (w - 2.0).max(0.0),
            (h - 2.0).max(0.0),
            fill,
        );
    }
}

fn draw_official_btn(
    batch: &mut HudBatch,
    atlas: &horizon_client::hud::HudAtlas,
    [x, y, w, h]: [f32; 4],
    highlighted: bool,
    tint: u32,
) {
    let sprite = if highlighted {
        "gui/sprites/widget/button_highlighted"
    } else {
        "gui/sprites/widget/button"
    };
    if atlas.sprites.contains_key(sprite) {
        ui::nine_slice(batch, atlas, sprite, x, y, w, h, tint);
    } else {
        batch.fill(atlas, x, y, w, h, rgba(24, 16, 34, 255));
        let bg = if highlighted {
            rgba(118, 78, 162, 255)
        } else {
            rgba(86, 62, 114, 255)
        };
        batch.fill(
            atlas,
            x + 1.0,
            y + 1.0,
            (w - 2.0).max(0.0),
            (h - 2.0).max(0.0),
            bg,
        );
    }
}

fn draw_official_btn_centered(
    batch: &mut HudBatch,
    atlas: &horizon_client::hud::HudAtlas,
    rect: [f32; 4],
    label: &str,
    highlighted: bool,
    tint: u32,
    fg: u32,
) {
    draw_official_btn(batch, atlas, rect, highlighted, tint);
    let lw = HudBatch::text_width(atlas, label);
    let fit_w = (rect[2] - 6.0).max(4.0) / lw.max(1.0);
    let fit_h = (rect[3] - 4.0).max(4.0) / 8.0;
    let scale = fit_w.min(fit_h).min(1.0).clamp(0.5, 1.0);
    let lx = rect[0] + ((rect[2] - lw * scale) * 0.5).max(2.0);
    let ly = rect[1] + (rect[3] - 8.0 * scale) * 0.5;
    batch.text_scaled(atlas, label, lx, ly, scale, fg, true);
}

fn draw_text_field(
    batch: &mut HudBatch,
    atlas: &horizon_client::hud::HudAtlas,
    [x, y, w, h]: [f32; 4],
    focused: bool,
) {
    let sprite = if focused {
        "gui/sprites/widget/text_field_highlighted"
    } else {
        "gui/sprites/widget/text_field"
    };
    if atlas.sprites.contains_key(sprite) {
        ui::nine_slice(batch, atlas, sprite, x, y, w, h, rgba(236, 220, 255, 255));
    } else {
        batch.fill(atlas, x, y, w, h, rgba(210, 170, 255, 255));
        batch.fill(
            atlas,
            x + 1.0,
            y + 1.0,
            (w - 2.0).max(0.0),
            (h - 2.0).max(0.0),
            rgba(18, 12, 26, 255),
        );
    }
}

fn draw_pill(
    batch: &mut HudBatch,
    atlas: &horizon_client::hud::HudAtlas,
    x: f32,
    y: f32,
    h: f32,
    label: &str,
    bg: u32,
    fg: u32,
) -> f32 {
    let tw = HudBatch::text_width(atlas, label);
    let w = tw + 8.0;
    batch.fill(atlas, x, y, w, h, bg);
    batch.text(atlas, label, x + 4.0, y + (h - 8.0) * 0.5 + 0.5, fg, true);
    w
}

impl Game<'_> {
    pub(super) fn is_on_shulk_server(&self) -> bool {
        self.remote.is_some()
            && self
                .server_address()
                .is_some_and(is_shulk_server_address)
    }

    pub(super) fn send_shulkds_hello(&mut self) {
        if self.remote.is_none() {
            return;
        }
        let version = {
            #[cfg(target_os = "android")]
            {
                crate::android::app_version().map_or_else(
                    || {
                        option_env!("HORIZON_VERSION")
                            .unwrap_or(env!("CARGO_PKG_VERSION"))
                            .to_owned()
                    },
                    |(v, _)| v,
                )
            }
            #[cfg(not(target_os = "android"))]
            {
                option_env!("HORIZON_VERSION")
                    .unwrap_or(env!("CARGO_PKG_VERSION"))
                    .to_owned()
            }
        };
        let dev = {
            #[cfg(target_os = "android")]
            {
                crate::android::package_id().is_some_and(|id| id.ends_with(".dev"))
                    || version.contains("-dev")
            }
            #[cfg(not(target_os = "android"))]
            {
                version.contains("-dev")
            }
        };
        let data = serde_json::json!({
            "client": "shulkds",
            "version": version,
            "dev": dev,
        })
        .to_string()
        .into_bytes();
        self.send(horizon_protocol::packets::play::Serverbound::CustomPayload(
            horizon_protocol::packets::configuration::CustomPayload {
                channel: HELLO_CHANNEL.to_string(),
                data,
            },
        ));
    }

    pub(super) fn request_shulkds_server_menu(&mut self) {
        if self.remote.is_none() {
            return;
        }
        self.send(horizon_protocol::packets::play::Serverbound::CustomPayload(
            horizon_protocol::packets::configuration::CustomPayload {
                channel: SERVER_MENU_CHANNEL.to_string(),
                data: b"request".to_vec(),
            },
        ));
    }

    pub(super) fn remote_shulkds_server_menu(&mut self, data: &[u8]) {
        if !self.shulkds_server_menu.apply_payload(data) {
            log::warn!(
                "ShulkDS: failed to parse {SERVER_MENU_CHANNEL} payload ({} bytes)",
                data.len()
            );
        }
    }

    pub(super) fn open_shulkds_server_menu(&mut self) {
        self.shulkds_server_menu.focus_col = 0;
        self.shulkds_server_menu.setting_home = false;
        self.shulkds_server_menu.home_name_input.clear();
        self.shulkds_server_menu.clamp_selection();
        self.screen = Screen::ServerMenu;
        self.capture(false);
        self.release_use_for_keybind_screen();
        self.audio.play_button_click();
        self.request_shulkds_server_menu();
    }

    pub(super) fn open_shulkds_home_keyboard(&mut self) {
        if self.shulkds.config.enabled {
            self.pad.menu.osk_dismissed = false;
            if self.pad.menu.osk.is_none() {
                self.pad.menu.osk = Some(horizon_client::osk::Keyboard::default());
            }
        }
    }

    pub(super) fn shulkds_server_menu_osk(
        &mut self,
        key: Option<winit::keyboard::KeyCode>,
        text: Option<&str>,
        backspace: bool,
    ) {
        if backspace {
            self.shulkds_server_menu.home_name_input.pop();
        } else if key == Some(winit::keyboard::KeyCode::Enter) {
            self.execute_server_menu_action(MenuAction::SubmitSetHome);
        } else if let Some(t) = text {
            for ch in t.chars() {
                self.shulkds_server_menu_char(ch);
            }
        }
    }

    pub(super) fn close_shulkds_server_menu(&mut self) {
        self.shulkds_server_menu.setting_home = false;
        self.pad.menu.close_osk();
        self.screen = Screen::Playing;
        self.audio.play_ui_back();
        if self.focused {
            self.capture(true);
        }
    }

    fn execute_server_menu_action(&mut self, action: MenuAction) {
        match action {
            MenuAction::Tab(tab) => {
                self.shulkds_server_menu.tab = tab;
                self.shulkds_server_menu.setting_home = false;
                self.pad.menu.close_osk();
                self.shulkds_server_menu.selected = 0;
                self.shulkds_server_menu.focus_col = 0;
                self.shulkds_server_menu.scroll = 0;
                self.shulkds_server_menu.clamp_selection();
                self.audio.play_ui_focus();
            }
            MenuAction::Refresh => {
                self.audio.play_button_click();
                self.request_shulkds_server_menu();
            }
            MenuAction::TpHome(name) => {
                self.audio.play_button_click();
                let cmd = format!("/home {name}");
                self.shulkds_server_menu.setting_home = false;
                self.screen = Screen::Playing;
                if self.focused {
                    self.capture(true);
                }
                self.send_chat(&cmd);
            }
            MenuAction::DelHome(name) => {
                self.audio.play_button_click();
                let cmd = format!("/delhome {name}");
                self.send_chat(&cmd);
                self.request_shulkds_server_menu();
            }
            MenuAction::StartSetHome => {
                self.audio.play_button_click();
                self.shulkds_server_menu.setting_home = true;
                self.shulkds_server_menu.home_name_input = "home".to_string();
                self.shulkds_server_menu.selected = 0;
                self.shulkds_server_menu.focus_col = 0;
                self.open_shulkds_home_keyboard();
            }
            MenuAction::FocusHomeInput => {
                self.audio.play_button_click();
                self.open_shulkds_home_keyboard();
            }
            MenuAction::SubmitSetHome => {
                self.audio.play_button_click();
                self.pad.menu.close_osk();
                let name = sanitize_home_name(&self.shulkds_server_menu.home_name_input);
                let final_name = if name.is_empty() {
                    "home".to_string()
                } else {
                    name
                };
                self.shulkds_server_menu.setting_home = false;
                self.shulkds_server_menu.home_name_input.clear();
                self.shulkds_server_menu.focus_col = 0;
                self.send_chat(&format!("/sethome {final_name}"));
                self.request_shulkds_server_menu();
            }
            MenuAction::CancelSetHome => {
                self.audio.play_ui_back();
                self.pad.menu.close_osk();
                self.shulkds_server_menu.setting_home = false;
                self.shulkds_server_menu.home_name_input.clear();
                self.shulkds_server_menu.focus_col = 0;
                self.shulkds_server_menu.clamp_selection();
            }
            MenuAction::AcceptTpa(name) => {
                self.audio.play_button_click();
                let cmd = format!("/tpaccept {name}");
                self.shulkds_server_menu.setting_home = false;
                self.screen = Screen::Playing;
                if self.focused {
                    self.capture(true);
                }
                self.send_chat(&cmd);
            }
            MenuAction::DenyTpa(name) => {
                self.audio.play_button_click();
                self.send_chat(&format!("/tpdeny {name}"));
                self.request_shulkds_server_menu();
            }
            MenuAction::SendTpa(name) => {
                self.audio.play_button_click();
                let cmd = format!("/tpa {name}");
                self.shulkds_server_menu.setting_home = false;
                self.screen = Screen::Playing;
                if self.focused {
                    self.capture(true);
                }
                self.send_chat(&cmd);
            }
            MenuAction::RunCommand(cmd) => {
                self.audio.play_button_click();
                self.shulkds_server_menu.setting_home = false;
                self.screen = Screen::Playing;
                if self.focused {
                    self.capture(true);
                }
                self.send_chat(&cmd);
            }
            MenuAction::SuggestCommand(cmd) => {
                self.audio.play_button_click();
                self.shulkds_server_menu.setting_home = false;
                self.pad.menu.close_osk();
                self.screen = Screen::Playing;
                self.open_chat(&cmd);
            }
            MenuAction::OpenUrl(url) => {
                self.audio.play_button_click();
                let trimmed = url.trim();
                let is_web_url = trimmed.starts_with("https://") || trimmed.starts_with("http://");
                if is_web_url {
                    super::packs::open_uri(trimmed);
                } else {
                    use horizon_client::clipboard::Clipboard;
                    self.clipboard.set(trimmed);
                    self.shulkds_server_menu.setting_home = false;
                    self.pad.menu.close_osk();
                    self.screen = Screen::Playing;
                    if self.focused {
                        self.capture(true);
                    }
                    self.chat_line(
                        horizon_client::text::Text::literal(format!("Copied: {trimmed}")),
                        horizon_client::chat::ChatSource::Client,
                    );
                }
            }
        }
    }

    pub(super) fn shulkds_server_menu_char(&mut self, ch: char) -> bool {
        if self.screen != Screen::ServerMenu || !self.shulkds_server_menu.setting_home {
            return false;
        }
        if (ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
            && self.shulkds_server_menu.home_name_input.len() < 16
        {
            self.shulkds_server_menu
                .home_name_input
                .push(ch.to_ascii_lowercase());
            return true;
        }
        false
    }

    pub(super) fn shulkds_server_menu_key(&mut self, key: winit::keyboard::KeyCode) -> bool {
        use winit::keyboard::KeyCode as K;
        if self.screen != Screen::ServerMenu {
            return false;
        }
        if self.shulkds_server_menu.setting_home {
            match key {
                K::Backspace => {
                    self.shulkds_server_menu.home_name_input.pop();
                    return true;
                }
                K::ArrowLeft => {
                    self.shulkds_server_menu_move_x(-1);
                    return true;
                }
                K::ArrowRight => {
                    self.shulkds_server_menu_move_x(1);
                    return true;
                }
                K::Enter | K::NumpadEnter => {
                    self.shulkds_server_menu_activate();
                    return true;
                }
                K::Escape => {
                    self.execute_server_menu_action(MenuAction::CancelSetHome);
                    return true;
                }
                _ => return false,
            }
        }
        match key {
            K::Escape => {
                self.close_shulkds_server_menu();
                true
            }
            K::ArrowUp | K::KeyW => {
                self.shulkds_server_menu_move_y(-1);
                true
            }
            K::ArrowDown | K::KeyS => {
                self.shulkds_server_menu_move_y(1);
                true
            }
            K::ArrowLeft | K::KeyA => {
                self.shulkds_server_menu_move_x(-1);
                true
            }
            K::ArrowRight | K::KeyD => {
                self.shulkds_server_menu_move_x(1);
                true
            }
            K::Tab => {
                self.execute_server_menu_action(MenuAction::Tab(
                    self.shulkds_server_menu.tab.next(),
                ));
                true
            }
            K::Enter | K::NumpadEnter => {
                self.shulkds_server_menu_activate();
                true
            }
            K::KeyR => {
                self.execute_server_menu_action(MenuAction::Refresh);
                true
            }
            _ => false,
        }
    }

    pub(super) fn shulkds_server_menu_pad_button(&mut self, button: Button) -> bool {
        if self.screen != Screen::ServerMenu {
            return false;
        }
        match button {
            Button::East | Button::Start => {
                if self.shulkds_server_menu.setting_home {
                    self.execute_server_menu_action(MenuAction::CancelSetHome);
                } else {
                    self.close_shulkds_server_menu();
                }
                true
            }
            Button::LeftBumper => {
                if !self.shulkds_server_menu.setting_home {
                    self.execute_server_menu_action(MenuAction::Tab(
                        self.shulkds_server_menu.tab.prev(),
                    ));
                }
                true
            }
            Button::RightBumper => {
                if !self.shulkds_server_menu.setting_home {
                    self.execute_server_menu_action(MenuAction::Tab(
                        self.shulkds_server_menu.tab.next(),
                    ));
                }
                true
            }
            Button::DPadUp => {
                self.shulkds_server_menu_move_y(-1);
                true
            }
            Button::DPadDown => {
                self.shulkds_server_menu_move_y(1);
                true
            }
            Button::DPadLeft => {
                self.shulkds_server_menu_move_x(-1);
                true
            }
            Button::DPadRight => {
                self.shulkds_server_menu_move_x(1);
                true
            }
            Button::South => {
                self.shulkds_server_menu_activate();
                true
            }
            Button::West => {
                if !self.shulkds_server_menu.setting_home {
                    match self.shulkds_server_menu.tab {
                        ServerMenuTab::Homes => {
                            if let Some(home) = self
                                .shulkds_server_menu
                                .homes
                                .get(self.shulkds_server_menu.selected)
                                .cloned()
                            {
                                self.execute_server_menu_action(MenuAction::DelHome(home.name));
                            }
                        }
                        ServerMenuTab::Tpa => {
                            if let Some(req) = self
                                .shulkds_server_menu
                                .tpa_requests
                                .get(self.shulkds_server_menu.selected)
                                .cloned()
                            {
                                self.execute_server_menu_action(MenuAction::DenyTpa(req.name));
                            }
                        }
                        ServerMenuTab::Enchants | ServerMenuTab::Commands => {}
                    }
                }
                true
            }
            Button::North => {
                self.execute_server_menu_action(MenuAction::Refresh);
                true
            }
            _ => true,
        }
    }

    fn shulkds_server_menu_move_y(&mut self, delta: isize) {
        let count = self.shulkds_server_menu.item_count();
        if count == 0 {
            return;
        }
        let next = (self.shulkds_server_menu.selected as isize + delta)
            .rem_euclid(count as isize) as usize;
        if next != self.shulkds_server_menu.selected {
            self.shulkds_server_menu.selected = next;
            let cols = self.shulkds_server_menu.row_col_count(next);
            if self.shulkds_server_menu.focus_col >= cols {
                self.shulkds_server_menu.focus_col = cols - 1;
            }
            self.shulkds_server_menu.ensure_visible();
            self.audio.play_ui_focus();
        }
    }

    fn shulkds_server_menu_move_x(&mut self, delta: isize) {
        let cols = self
            .shulkds_server_menu
            .row_col_count(self.shulkds_server_menu.selected);
        if cols <= 1 {
            return;
        }
        let next = (self.shulkds_server_menu.focus_col as isize + delta)
            .clamp(0, cols.saturating_sub(1) as isize) as usize;
        if next != self.shulkds_server_menu.focus_col {
            self.shulkds_server_menu.focus_col = next;
            self.audio.play_ui_focus();
        }
    }

    fn shulkds_server_menu_activate(&mut self) {
        let idx = self.shulkds_server_menu.selected;
        let col = self.shulkds_server_menu.focus_col;
        match self.shulkds_server_menu.tab {
            ServerMenuTab::Homes => {
                if self.shulkds_server_menu.setting_home {
                    let act = if col == 0 {
                        MenuAction::SubmitSetHome
                    } else {
                        MenuAction::CancelSetHome
                    };
                    self.execute_server_menu_action(act);
                } else if let Some(home) = self.shulkds_server_menu.homes.get(idx).cloned() {
                    if col == 1 {
                        self.execute_server_menu_action(MenuAction::DelHome(home.name));
                    } else {
                        self.execute_server_menu_action(MenuAction::TpHome(home.name));
                    }
                } else {
                    self.execute_server_menu_action(MenuAction::StartSetHome);
                }
            }
            ServerMenuTab::Tpa => {
                let req_len = self.shulkds_server_menu.tpa_requests.len();
                if idx < req_len {
                    if let Some(req) = self.shulkds_server_menu.tpa_requests.get(idx).cloned() {
                        if col == 1 {
                            self.execute_server_menu_action(MenuAction::DenyTpa(req.name));
                        } else {
                            self.execute_server_menu_action(MenuAction::AcceptTpa(req.name));
                        }
                    }
                } else if let Some(p) = self
                    .shulkds_server_menu
                    .players
                    .get(idx - req_len)
                    .cloned()
                {
                    self.execute_server_menu_action(MenuAction::SendTpa(p.name));
                }
            }
            ServerMenuTab::Enchants => {
                self.request_shulkds_server_menu();
            }
            ServerMenuTab::Commands => {
                if !self.shulkds_server_menu.commands.is_empty() {
                    if let Some(action) = self
                        .shulkds_server_menu
                        .commands
                        .get(idx)
                        .and_then(command_action)
                    {
                        self.execute_server_menu_action(action);
                    }
                } else if let Some(cmd) = QUICK_COMMANDS.get(idx) {
                    if cmd.sync_only {
                        self.execute_server_menu_action(MenuAction::Refresh);
                    } else {
                        self.execute_server_menu_action(MenuAction::RunCommand(
                            cmd.command.to_string(),
                        ));
                    }
                }
            }
        }
    }

    pub(super) fn shulkds_server_menu_click(&mut self, x: f32, y: f32) -> bool {
        if self.screen != Screen::ServerMenu {
            return false;
        }
        let hit = self
            .shulkds_server_menu
            .hits
            .iter()
            .rev()
            .find(|h| {
                x >= h.rect[0]
                    && x <= h.rect[0] + h.rect[2]
                    && y >= h.rect[1]
                    && y <= h.rect[1] + h.rect[3]
            })
            .map(|h| h.action.clone());
        if let Some(action) = hit {
            self.execute_server_menu_action(action);
            true
        } else {
            false
        }
    }

    pub(super) fn draw_shulkds_server_menu(&mut self, batch: &mut HudBatch) {
        let (tpa_skins, player_skins) = if self.shulkds_server_menu.tab == ServerMenuTab::Tpa {
            self.flush_skin_slots();
            self.update_remote_skins();
            let req_names: Vec<String> = self
                .shulkds_server_menu
                .tpa_requests
                .iter()
                .map(|r| r.name.clone())
                .collect();
            let player_names: Vec<String> = self
                .shulkds_server_menu
                .players
                .iter()
                .map(|p| p.name.clone())
                .collect();
            let t_skins: Vec<(String, bool)> = req_names
                .iter()
                .map(|n| self.resolve_server_menu_skin(n))
                .collect();
            let p_skins: Vec<(String, bool)> = player_names
                .iter()
                .map(|n| self.resolve_server_menu_skin(n))
                .collect();
            (t_skins, p_skins)
        } else {
            (Vec::new(), Vec::new())
        };

        let a = &self.gui.atlas;
        let (w, h) = (batch.width, batch.height);
        self.shulkds_server_menu.hits.clear();

        batch.fill(a, 0.0, 0.0, w, h, BACKDROP_DIM);

        let [px, py, pw, ph] = panel_rect(w, h);
        batch.fill(a, px + 2.0, py + 3.0, pw, ph, rgba(0, 0, 0, 110));
        draw_legacy_panel_tinted(batch, a, [px, py, pw, ph], false, PANEL_TINT);

        // Clean purple header strip with ONLY the uploaded SHULK logo on the left.
        let hdr_h = 22.0;
        batch.fill(a, px + 3.0, py + 3.0, pw - 6.0, hdr_h, HEADER_BAR);
        batch.fill(a, px + 3.0, py + 3.0 + hdr_h, pw - 6.0, 1.0, HEADER_LINE);

        let logo_h = 13.0;
        let logo_w = logo_h * LOGO_ASPECT;
        let logo_x = px + 9.0;
        let logo_y = py + 3.0 + (hdr_h - logo_h) * 0.5;
        if a.sprites.contains_key("shulkds/server_logo") {
            batch.sprite_scaled(a, "shulkds/server_logo", logo_x, logo_y, logo_w, logo_h, u32::MAX);
        } else {
            batch.text(a, "SHULK", logo_x, logo_y + 2.5, TEXT_WHITE, true);
        }

        // Optional status badges right-aligned inside the purple header bar.
        if !self.shulkds_server_menu.badges.is_empty() {
            let min_x = logo_x + logo_w + 8.0;
            let mut right_x = px + pw - 9.0;
            let pill_h = 11.0;
            let pill_y = py + 3.0 + (hdr_h - pill_h) * 0.5;
            let badge_scale = 0.72;
            for badge in self.shulkds_server_menu.badges.iter().rev() {
                let lbl = badge.label.trim();
                let val = badge.value.trim();
                let text = match (lbl.is_empty(), val.is_empty()) {
                    (true, true) => continue,
                    (false, true) => lbl.to_string(),
                    (true, false) => val.to_string(),
                    (false, false) => format!("{lbl}: {val}"),
                };
                let tw = HudBatch::text_width(a, &text) * badge_scale;
                let bw = tw + 6.0;
                let bx = right_x - bw;
                if bx < min_x {
                    break;
                }
                batch.fill(a, bx, pill_y, bw, pill_h, badge_bg_color(&badge.color));
                batch.text_scaled(
                    a,
                    &text,
                    bx + 3.0,
                    pill_y + (pill_h - 8.0 * badge_scale) * 0.5 + 0.5,
                    badge_scale,
                    TEXT_WHITE,
                    true,
                );
                right_x = bx - 3.0;
            }
        }

        // Official 9-slice tabs with LB/RB pills.
        let tab_y = py + 30.0;
        let lb_w = draw_pill(batch, a, px + 8.0, tab_y + 2.0, 12.0, "LB", rgba(58, 30, 88, 240), TEXT_WHITE);
        let rb_w = HudBatch::text_width(a, "RB") + 8.0;
        draw_pill(batch, a, px + pw - 8.0 - rb_w, tab_y + 2.0, 12.0, "RB", rgba(58, 30, 88, 240), TEXT_WHITE);

        let tabs_x = px + 8.0 + lb_w + 4.0;
        let tabs_total_w = pw - 16.0 - lb_w - rb_w - 8.0;
        let tab_count = ServerMenuTab::ALL.len() as f32;
        let tab_gap = 3.0;
        let tab_w = (tabs_total_w - tab_gap * (tab_count - 1.0)) / tab_count;
        for (i, tab) in ServerMenuTab::ALL.iter().enumerate() {
            let tx = tabs_x + i as f32 * (tab_w + tab_gap);
            let active = self.shulkds_server_menu.tab == *tab;
            let rect = [tx, tab_y, tab_w, 16.0];
            let label = match tab {
                ServerMenuTab::Tpa if !self.shulkds_server_menu.tpa_requests.is_empty() => {
                    format!("TPA ({})", self.shulkds_server_menu.tpa_requests.len())
                }
                _ => tab.label().to_string(),
            };
            draw_official_btn_centered(
                batch,
                a,
                rect,
                &label,
                active,
                if active { BTN_TINT_PRIMARY_FOCUS } else { BTN_TINT_DEFAULT },
                if active { TEXT_FOCUS } else { TEXT_WHITE },
            );
            if active {
                batch.fill(a, tx + 2.0, tab_y + 14.5, (tab_w - 4.0).max(0.0), 1.5, TAB_UNDERLINE);
            }
            self.shulkds_server_menu.hits.push(HitRect {
                rect,
                action: MenuAction::Tab(*tab),
            });
        }

        // Optional compact notice banner between tabs and recessed panel.
        let banner_trimmed = self.shulkds_server_menu.banner.trim();
        let has_banner = !banner_trimmed.is_empty();
        let mut cy = py + 50.0;
        let mut ch = ph - 69.0;
        let cx = px + 8.0;
        let cw = pw - 16.0;
        if has_banner {
            let bh = 12.0;
            batch.fill(a, cx, cy - 1.0, cw, bh, rgba(72, 38, 108, 240));
            batch.fill(a, cx, cy + bh - 2.0, cw, 1.0, HEADER_LINE);
            let b_lines = wrap_text_lines(a, banner_trimmed, cw - 12.0, 0.72, 1);
            if let Some(line) = b_lines.first() {
                let lw = HudBatch::text_width(a, line) * 0.72;
                let lx = cx + ((cw - lw) * 0.5).max(4.0);
                batch.text_scaled(a, line, lx, cy + 2.0, 0.72, TEXT_FOCUS, true);
            }
            cy += bh + 2.0;
            ch -= bh + 2.0;
        }
        // Recessed content panel.
        draw_legacy_panel_tinted(batch, a, [cx, cy, cw, ch], true, RECESS_TINT);

        let ix = cx + 6.0;
        let iy = cy + 6.0;
        let iw = cw - 12.0;

        let dark = horizon_client::hud::shulkds_dark_mode();
        let panel_ink = if dark { rgba(244, 236, 255, 255) } else { TEXT_DARK };
        let panel_muted = if dark { rgba(204, 188, 224, 255) } else { TEXT_DARK_MUTED };
        let panel_shadow = dark;

        match self.shulkds_server_menu.tab {
            ServerMenuTab::Homes => {
                if self.shulkds_server_menu.setting_home {
                    batch.text(a, "Set New Home", ix, iy + 3.0, panel_ink, panel_shadow);
                    batch.text(
                        a,
                        "Allowed: a-z, 0-9, '-' and '_' (max 16 chars)",
                        ix,
                        iy + 15.0,
                        panel_muted,
                        panel_shadow,
                    );

                    let box_y = iy + 29.0;
                    let field_rect = [ix, box_y, iw, 21.0];
                    draw_text_field(batch, a, field_rect, true);
                    let shown = format!("{}_", self.shulkds_server_menu.home_name_input);
                    batch.text(a, &shown, ix + 6.0, box_y + 6.5, TEXT_WHITE, true);
                    let count_str = format!("{}/16", self.shulkds_server_menu.home_name_input.len());
                    let csw = HudBatch::text_width(a, &count_str);
                    batch.text(a, &count_str, ix + iw - csw - 6.0, box_y + 6.5, TEXT_SUB, true);
                    self.shulkds_server_menu.hits.push(HitRect {
                        rect: field_rect,
                        action: MenuAction::FocusHomeInput,
                    });

                    let bw = (iw - 8.0) * 0.5;
                    let save_rect = [ix, box_y + 30.0, bw, 20.0];
                    let cancel_rect = [ix + bw + 8.0, box_y + 30.0, bw, 20.0];
                    let save_focus = self.shulkds_server_menu.focus_col == 0;
                    let cancel_focus = self.shulkds_server_menu.focus_col == 1;

                    draw_official_btn_centered(
                        batch,
                        a,
                        save_rect,
                        "Save Home",
                        save_focus,
                        if save_focus { BTN_TINT_SUCCESS_FOCUS } else { BTN_TINT_SUCCESS },
                        if save_focus { TEXT_FOCUS } else { TEXT_WHITE },
                    );
                    draw_official_btn_centered(
                        batch,
                        a,
                        cancel_rect,
                        "Cancel",
                        cancel_focus,
                        if cancel_focus { BTN_TINT_DANGER_FOCUS } else { BTN_TINT_DANGER },
                        if cancel_focus { TEXT_FOCUS } else { TEXT_WHITE },
                    );
                    self.shulkds_server_menu.hits.push(HitRect {
                        rect: save_rect,
                        action: MenuAction::SubmitSetHome,
                    });
                    self.shulkds_server_menu.hits.push(HitRect {
                        rect: cancel_rect,
                        action: MenuAction::CancelSetHome,
                    });
                } else {
                    let limit = if self.shulkds_server_menu.unlimited_homes {
                        "unlimited".to_string()
                    } else if self.shulkds_server_menu.max_homes > 0 {
                        self.shulkds_server_menu.max_homes.to_string()
                    } else {
                        "?".to_string()
                    };
                    batch.text(a, "Saved Homes", ix, iy + 1.0, panel_ink, panel_shadow);
                    let count_badge = if self.shulkds_server_menu.loaded {
                        format!("{} / {limit}", self.shulkds_server_menu.homes.len())
                    } else {
                        "Loading...".to_string()
                    };
                    let cbw = HudBatch::text_width(a, &count_badge) + 8.0;
                    draw_pill(
                        batch,
                        a,
                        ix + iw - cbw,
                        iy - 1.0,
                        11.0,
                        &count_badge,
                        rgba(58, 30, 88, 240),
                        TEXT_WHITE,
                    );

                    let homes = self.shulkds_server_menu.homes.clone();
                    let list_y = iy + if has_banner { 13.0 } else { 14.0 };
                    let row_h = if has_banner { 20.0 } else { 23.0 };
                    let row_gap = if has_banner { 2.0 } else { 3.0 };

                    if homes.is_empty() {
                        let msg = if self.shulkds_server_menu.loaded {
                            "No homes saved yet. Select '+ Set Home Here' below!"
                        } else {
                            "Waiting for ShulkCore response..."
                        };
                        let mw = HudBatch::text_width(a, msg);
                        batch.text(
                            a,
                            msg,
                            ix + ((iw - mw) * 0.5).max(0.0),
                            list_y + 34.0,
                            panel_muted,
                            panel_shadow,
                        );
                    } else {
                        let end = (self.shulkds_server_menu.scroll + VISIBLE_HOME_ROWS).min(homes.len());
                        for (slot, i) in (self.shulkds_server_menu.scroll..end).enumerate() {
                            let home = &homes[i];
                            let ry = list_y + slot as f32 * (row_h + row_gap);
                            let row_sel = self.shulkds_server_menu.selected == i;
                            let tp_focus = row_sel && self.shulkds_server_menu.focus_col == 0;
                            let del_focus = row_sel && self.shulkds_server_menu.focus_col == 1;

                            let del_w = 34.0;
                            let tp_rect = [ix, ry, iw - del_w - 4.0, row_h];
                            let del_rect = [ix + iw - del_w, ry, del_w, row_h];

                            draw_official_btn(
                                batch,
                                a,
                                tp_rect,
                                tp_focus,
                                if tp_focus { BTN_TINT_FOCUS } else { BTN_TINT_DEFAULT },
                            );
                            batch.text(
                                a,
                                &home.name,
                                tp_rect[0] + 7.0,
                                ry + 4.0,
                                if tp_focus { TEXT_FOCUS } else { TEXT_WHITE },
                                true,
                            );
                            let coords = format!("X:{}  Y:{}  Z:{}", home.x, home.y, home.z);
                            batch.text(a, &coords, tp_rect[0] + 7.0, ry + 13.0, TEXT_SUB, true);

                            let (wlabel, wbg) = world_badge(&home.world);
                            let ww = HudBatch::text_width(a, wlabel) + 8.0;
                            draw_pill(
                                batch,
                                a,
                                tp_rect[0] + tp_rect[2] - ww - 5.0,
                                ry + 5.5,
                                12.0,
                                wlabel,
                                wbg,
                                TEXT_WHITE,
                            );

                            draw_official_btn_centered(
                                batch,
                                a,
                                del_rect,
                                "Del",
                                del_focus,
                                if del_focus { BTN_TINT_DANGER_FOCUS } else { BTN_TINT_DANGER },
                                if del_focus { TEXT_FOCUS } else { TEXT_WHITE },
                            );

                            self.shulkds_server_menu.hits.push(HitRect {
                                rect: tp_rect,
                                action: MenuAction::TpHome(home.name.clone()),
                            });
                            self.shulkds_server_menu.hits.push(HitRect {
                                rect: del_rect,
                                action: MenuAction::DelHome(home.name.clone()),
                            });
                        }
                    }

                    let add_idx = homes.len();
                    let add_focus = self.shulkds_server_menu.selected == add_idx;
                    let add_rect = [ix, cy + ch - 24.0, iw, 19.0];
                    draw_official_btn_centered(
                        batch,
                        a,
                        add_rect,
                        "+ Set Home Here",
                        add_focus,
                        if add_focus { BTN_TINT_PRIMARY_FOCUS } else { BTN_TINT_PRIMARY },
                        if add_focus { TEXT_FOCUS } else { TEXT_WHITE },
                    );
                    self.shulkds_server_menu.hits.push(HitRect {
                        rect: add_rect,
                        action: MenuAction::StartSetHome,
                    });
                }
            }
            ServerMenuTab::Tpa => {
                let reqs = self.shulkds_server_menu.tpa_requests.clone();
                let players = self.shulkds_server_menu.players.clone();
                let total = reqs.len() + players.len();
                let row_h = if has_banner { 19.0 } else { 21.0 };
                let row_gap = if has_banner { 2.0 } else { 3.0 };

                if total == 0 {
                    let msg = if self.shulkds_server_menu.loaded {
                        "No pending requests or other players online."
                    } else {
                        "Waiting for ShulkCore response..."
                    };
                    let mw = HudBatch::text_width(a, msg);
                    batch.text(
                        a,
                        msg,
                        ix + ((iw - mw) * 0.5).max(0.0),
                        iy + 52.0,
                        panel_muted,
                        panel_shadow,
                    );
                } else {
                    let mut faces = Vec::new();
                    let end = (self.shulkds_server_menu.scroll + VISIBLE_TPA_ROWS).min(total);
                    for (slot, row_idx) in (self.shulkds_server_menu.scroll..end).enumerate() {
                        let ry = iy + slot as f32 * (row_h + row_gap);
                        let row_sel = self.shulkds_server_menu.selected == row_idx;
                        if row_idx < reqs.len() {
                            let req = &reqs[row_idx];
                            let (skin, show_hat) = tpa_skins
                                .get(row_idx)
                                .map(|(s, h)| (s.as_str(), *h))
                                .unwrap_or(("entity/player/wide/steve", true));
                            let acc_focus = row_sel && self.shulkds_server_menu.focus_col == 0;
                            let deny_focus = row_sel && self.shulkds_server_menu.focus_col == 1;
                            let deny_w = 40.0;
                            let acc_rect = [ix, ry, iw - deny_w - 4.0, row_h];
                            let deny_rect = [ix + iw - deny_w, ry, deny_w, row_h];

                            draw_official_btn(
                                batch,
                                a,
                                acc_rect,
                                acc_focus,
                                if acc_focus { BTN_TINT_SUCCESS_FOCUS } else { BTN_TINT_SUCCESS },
                            );
                            let face_x = acc_rect[0] + 6.0;
                            let face_y = ry + (row_h - 12.0) * 0.5;
                            batch.fill(
                                a,
                                face_x - 1.0,
                                face_y - 1.0,
                                14.0,
                                14.0,
                                rgba(22, 16, 30, 255),
                            );
                            horizon_client::tab_list::face(
                                &mut faces,
                                skin,
                                face_x.round() as i32,
                                face_y.round() as i32,
                                12,
                                show_hat,
                                false,
                                u32::MAX,
                            );
                            batch.text(
                                a,
                                &format!("Accept {}", req.name),
                                face_x + 17.0,
                                ry + 6.5,
                                if acc_focus { TEXT_FOCUS } else { TEXT_WHITE },
                                true,
                            );
                            let exp = format!("{}s", req.expires_in);
                            let ew = HudBatch::text_width(a, &exp) + 8.0;
                            draw_pill(
                                batch,
                                a,
                                acc_rect[0] + acc_rect[2] - ew - 5.0,
                                ry + 4.5,
                                12.0,
                                &exp,
                                rgba(28, 78, 42, 240),
                                TEXT_WHITE,
                            );

                            draw_official_btn_centered(
                                batch,
                                a,
                                deny_rect,
                                "Deny",
                                deny_focus,
                                if deny_focus { BTN_TINT_DANGER_FOCUS } else { BTN_TINT_DANGER },
                                if deny_focus { TEXT_FOCUS } else { TEXT_WHITE },
                            );

                            self.shulkds_server_menu.hits.push(HitRect {
                                rect: acc_rect,
                                action: MenuAction::AcceptTpa(req.name.clone()),
                            });
                            self.shulkds_server_menu.hits.push(HitRect {
                                rect: deny_rect,
                                action: MenuAction::DenyTpa(req.name.clone()),
                            });
                        } else {
                            let p_idx = row_idx - reqs.len();
                            let p = &players[p_idx];
                            let (skin, show_hat) = player_skins
                                .get(p_idx)
                                .map(|(s, h)| (s.as_str(), *h))
                                .unwrap_or(("entity/player/wide/steve", true));
                            let rect = [ix, ry, iw, row_h];
                            draw_official_btn(
                                batch,
                                a,
                                rect,
                                row_sel,
                                if row_sel { BTN_TINT_FOCUS } else { BTN_TINT_DEFAULT },
                            );
                            let face_x = ix + 6.0;
                            let face_y = ry + (row_h - 12.0) * 0.5;
                            batch.fill(
                                a,
                                face_x - 1.0,
                                face_y - 1.0,
                                14.0,
                                14.0,
                                rgba(22, 16, 30, 255),
                            );
                            horizon_client::tab_list::face(
                                &mut faces,
                                skin,
                                face_x.round() as i32,
                                face_y.round() as i32,
                                12,
                                show_hat,
                                false,
                                u32::MAX,
                            );
                            let mut tx = face_x + 17.0;
                            let trimmed_prefix = p.prefix.trim();
                            if !trimmed_prefix.is_empty() {
                                let pw_pill = draw_pill(
                                    batch,
                                    a,
                                    tx,
                                    ry + 4.5,
                                    12.0,
                                    trimmed_prefix,
                                    rgba(58, 30, 88, 240),
                                    TEXT_WHITE,
                                );
                                tx += pw_pill + 5.0;
                            }
                            batch.text(
                                a,
                                &p.name,
                                tx,
                                ry + 6.5,
                                if row_sel { TEXT_FOCUS } else { TEXT_WHITE },
                                true,
                            );
                            let bw = HudBatch::text_width(a, "/tpa") + 8.0;
                            draw_pill(
                                batch,
                                a,
                                ix + iw - bw - 5.0,
                                ry + 4.5,
                                12.0,
                                "/tpa",
                                rgba(58, 30, 88, 240),
                                TEXT_WHITE,
                            );
                            self.shulkds_server_menu.hits.push(HitRect {
                                rect,
                                action: MenuAction::SendTpa(p.name.clone()),
                            });
                        }
                    }
                    horizon_client::hud_layout::paint(batch, a, &faces);
                }
            }
            ServerMenuTab::Enchants => {
                let enchants = self.shulkds_server_menu.enchants.clone();
                if enchants.is_empty() {
                    let msg = if self.shulkds_server_menu.loaded {
                        "No custom enchantments available on this server."
                    } else {
                        "Waiting for ShulkCore response..."
                    };
                    let mw = HudBatch::text_width(a, msg);
                    batch.text(
                        a,
                        msg,
                        ix + ((iw - mw) * 0.5).max(0.0),
                        iy + 52.0,
                        panel_muted,
                        panel_shadow,
                    );
                } else {
                    let card_h = if has_banner { 37.0 } else { 41.0 };
                    let gap = 3.0;
                    let end = (self.shulkds_server_menu.scroll + VISIBLE_ENCHANT_ROWS)
                        .min(enchants.len());
                    for (slot, i) in (self.shulkds_server_menu.scroll..end).enumerate() {
                        let e = &enchants[i];
                        let ry = iy + slot as f32 * (card_h + gap);
                        let focused = self.shulkds_server_menu.selected == i;
                        let rect = [ix, ry, iw, card_h];
                        draw_official_btn(
                            batch,
                            a,
                            rect,
                            focused,
                            if focused {
                                BTN_TINT_PRIMARY_FOCUS
                            } else {
                                BTN_TINT_DEFAULT
                            },
                        );

                        let title_color = if e.curse {
                            rgba(255, 85, 85, 255)
                        } else if focused {
                            TEXT_FOCUS
                        } else {
                            TEXT_WHITE
                        };
                        let name_text = if e.name.trim().is_empty() {
                            e.id.as_str()
                        } else {
                            e.name.as_str()
                        };
                        batch.text_scaled(a, name_text, ix + 6.0, ry + 3.5, 0.85, title_color, true);
                        let mut badge_x = ix + 6.0 + HudBatch::text_width(a, name_text) * 0.85 + 5.0;
                        if e.max_level > 1 {
                            let tier = format!(
                                "I-{}",
                                horizon_client::enchant::level_name(e.max_level)
                            );
                            let tw = HudBatch::text_width(a, &tier) * 0.72 + 6.0;
                            batch.fill(a, badge_x, ry + 3.0, tw, 9.5, rgba(58, 30, 88, 240));
                            batch.text_scaled(
                                a,
                                &tier,
                                badge_x + 3.0,
                                ry + 4.8,
                                0.72,
                                TEXT_WHITE,
                                true,
                            );
                            badge_x += tw + 4.0;
                        }
                        if !e.item.trim().is_empty() {
                            let item_scale = 0.72;
                            let iw_pill = HudBatch::text_width(a, &e.item) * item_scale + 6.0;
                            let px_pill = (ix + iw - iw_pill - 5.0).max(badge_x);
                            batch.fill(a, px_pill, ry + 3.0, iw_pill, 9.5, rgba(42, 24, 64, 230));
                            batch.text_scaled(
                                a,
                                &e.item,
                                px_pill + 3.0,
                                ry + 4.8,
                                item_scale,
                                TEXT_SUB,
                                true,
                            );
                        }

                        let sum_lines = wrap_text_lines(a, &e.summary, iw - 12.0, 0.7, 2);
                        let mut sy = ry + 14.5;
                        for line in &sum_lines {
                            batch.text_scaled(a, line, ix + 6.0, sy, 0.7, TEXT_SUB, true);
                            sy += 7.5;
                        }
                        if !e.obtain.trim().is_empty() {
                            let obtain_str = format!("Obtain: {}", e.obtain.trim());
                            let ob_lines = wrap_text_lines(a, &obtain_str, iw - 12.0, 0.65, 1);
                            if let Some(ob) = ob_lines.first() {
                                batch.text_scaled(
                                    a,
                                    ob,
                                    ix + 6.0,
                                    ry + card_h - 9.0,
                                    0.65,
                                    rgba(232, 206, 255, 255),
                                    true,
                                );
                            }
                        }
                    }
                    if enchants.len() > VISIBLE_ENCHANT_ROWS {
                        let page_txt = format!(
                            "{}/{}",
                            self.shulkds_server_menu.selected + 1,
                            enchants.len()
                        );
                        let ptw = HudBatch::text_width(a, &page_txt) * 0.68;
                        batch.text_scaled(
                            a,
                            &page_txt,
                            ix + iw - ptw - 2.0,
                            cy + ch - 10.5,
                            0.68,
                            panel_muted,
                            panel_shadow,
                        );
                    }
                }
            }
            ServerMenuTab::Commands => {
                let card_h = if has_banner { 25.0 } else { 28.0 };
                let gap = if has_banner { 3.0 } else { 4.0 };
                let use_server = !self.shulkds_server_menu.commands.is_empty();
                let server_cmds = if use_server {
                    self.shulkds_server_menu.commands.clone()
                } else {
                    Vec::new()
                };
                let total = if use_server {
                    server_cmds.len()
                } else {
                    QUICK_COMMANDS.len()
                };
                let end = (self.shulkds_server_menu.scroll + VISIBLE_COMMAND_ROWS).min(total);
                for (slot, i) in (self.shulkds_server_menu.scroll..end).enumerate() {
                    let ry = iy + 1.0 + slot as f32 * (card_h + gap);
                    let focused = self.shulkds_server_menu.selected == i;
                    let rect = [ix, ry, iw, card_h];
                    draw_official_btn(
                        batch,
                        a,
                        rect,
                        focused,
                        if focused { BTN_TINT_PRIMARY_FOCUS } else { BTN_TINT_DEFAULT },
                    );

                    let (title, subtitle, badge, badge_bg, action) = if use_server {
                        let entry = &server_cmds[i];
                        let cmd = entry.cmd.trim();
                        let label = if entry.label.trim().is_empty() {
                            cmd
                        } else {
                            entry.label.trim()
                        };
                        let desc = entry.desc.trim();
                        let mode = entry.command_mode();
                        let (badge_txt, bg) = match mode {
                            CommandMode::Run => (cmd, rgba(58, 30, 88, 240)),
                            CommandMode::Suggest => (cmd, rgba(34, 78, 128, 240)),
                            CommandMode::Url => ("OPEN LINK", rgba(34, 98, 54, 240)),
                        };
                        let act = command_action(entry)
                            .unwrap_or_else(|| MenuAction::RunCommand(cmd.to_string()));
                        (label, desc, badge_txt, bg, act)
                    } else {
                        let entry = &QUICK_COMMANDS[i];
                        let action = if entry.sync_only {
                            MenuAction::Refresh
                        } else {
                            MenuAction::RunCommand(entry.command.to_string())
                        };
                        (entry.title, entry.subtitle, entry.badge, rgba(58, 30, 88, 240), action)
                    };

                    let bw = HudBatch::text_width(a, badge) + 10.0;
                    let text_max_w = (iw - bw - 20.0).max(72.0);
                    let title_lines = wrap_text_lines(a, title, text_max_w, 1.0, 1);
                    let shown_title = title_lines.first().map(String::as_str).unwrap_or(title);
                    batch.text(
                        a,
                        shown_title,
                        ix + 8.0,
                        ry + if has_banner { 3.5 } else { 5.0 },
                        if focused { TEXT_FOCUS } else { TEXT_WHITE },
                        true,
                    );
                    if !subtitle.is_empty() {
                        let desc_lines = wrap_text_lines(a, subtitle, text_max_w, 0.85, 1);
                        let shown_desc = desc_lines.first().map(String::as_str).unwrap_or(subtitle);
                        batch.text_scaled(
                            a,
                            shown_desc,
                            ix + 8.0,
                            ry + if has_banner { 14.0 } else { 16.5 },
                            0.85,
                            TEXT_SUB,
                            true,
                        );
                    }

                    draw_pill(
                        batch,
                        a,
                        ix + iw - bw - 6.0,
                        ry + (card_h - 12.0) * 0.5,
                        12.0,
                        badge,
                        badge_bg,
                        if focused { TEXT_FOCUS } else { TEXT_WHITE },
                    );
                    self.shulkds_server_menu.hits.push(HitRect { rect, action });
                }
                if total > VISIBLE_COMMAND_ROWS {
                    let page_txt = format!(
                        "{}/{}",
                        self.shulkds_server_menu.selected + 1,
                        total
                    );
                    let ptw = HudBatch::text_width(a, &page_txt) * 0.68;
                    batch.text_scaled(
                        a,
                        &page_txt,
                        ix + iw - ptw - 2.0,
                        cy + ch - 10.5,
                        0.68,
                        panel_muted,
                        panel_shadow,
                    );
                }
            }
        }

        // Auto-fitted controller legend guaranteed to stay inside the panel edges.
        let hint = if self.shulkds_server_menu.setting_home {
            "L/R Save or Cancel  |  A Confirm  |  B Back"
        } else {
            "LB/RB Tabs  |  D-Pad Move  |  A Select  |  X Del  |  Y Sync  |  B Close"
        };
        let hw = HudBatch::text_width(a, hint);
        let max_hint_w = (pw - 24.0).max(100.0);
        let hint_scale = (max_hint_w / hw.max(1.0)).min(0.85).clamp(0.5, 0.85);
        let hx = px + (pw - hw * hint_scale) * 0.5;
        // Vertically centered inside the footer strip between `cy + ch` and `py + ph - 3.0`.
        let footer_top = cy + ch;
        let footer_h = (py + ph - 3.0) - footer_top;
        let hy = footer_top + (footer_h - 8.0 * hint_scale) * 0.5;
        batch.text_scaled(a, hint, hx, hy, hint_scale, panel_muted, panel_shadow);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_shulk_server_addresses() {
        assert!(is_shulk_server_address("shulk.sensh.in"));
        assert!(is_shulk_server_address("SHULK.SENSH.IN:25565"));
        assert!(is_shulk_server_address("mc.shulk.sensh.in:9005"));
        assert!(!is_shulk_server_address("play.example.com"));
    }

    #[test]
    fn parses_server_menu_snapshot_json() {
        let mut state = ServerMenuState::default();
        let json = br#"{"server":"Shulk Server","combatSeconds":12,"maxHomes":2,"unlimitedHomes":false,"homes":[{"name":"base","world":"world","x":10,"y":64,"z":-20}],"tpaRequests":[{"name":"Alex","expiresIn":41}],"players":[{"name":"Alex","prefix":"[Member] "}]}"#;
        assert!(state.apply_payload(json));
        assert!(state.loaded);
        assert_eq!(state.combat_seconds, 12);
        assert_eq!(state.max_homes, 2);
        assert_eq!(state.homes.len(), 1);
        assert_eq!(state.homes[0].name, "base");
        assert_eq!(state.tpa_requests.len(), 1);
        assert_eq!(state.players[0].prefix, "[Member] ");
    }

    #[test]
    fn sanitizes_home_names_to_shulkcore_rules() {
        assert_eq!(sanitize_home_name(" My Base_1! "), "mybase_1");
        assert_eq!(sanitize_home_name("abcdefghijklmnopqrst"), "abcdefghijklmnop");
    }

    #[test]
    fn parses_server_menu_enchants_array() {
        let mut state = ServerMenuState::default();
        let json = br#"{"server":"Shulk Server","enchants":[{"id":"shulk:vein_miner","name":"Vein Miner","item":"Pickaxes","maxLevel":3,"curse":false,"summary":"Breaks connected matching ores.","obtain":"Enchanting Table"},{"id":"shulk:fragility_curse","name":"Curse of Fragility","item":"Gear","maxLevel":1,"curse":true,"summary":"Takes extra durability damage.","obtain":"Loot chests"}]}"#;
        assert!(state.apply_payload(json));
        assert_eq!(state.enchants.len(), 2);
        assert_eq!(state.enchants[0].name, "Vein Miner");
        assert_eq!(state.enchants[0].max_level, 3);
        assert!(!state.enchants[0].curse);
        assert_eq!(state.enchants[1].name, "Curse of Fragility");
        assert_eq!(state.enchants[1].max_level, 1);
        assert!(state.enchants[1].curse);
    }

    #[test]
    fn parses_server_menu_commands_and_falls_back_when_missing_or_empty() {
        let mut state = ServerMenuState::default();
        state.tab = ServerMenuTab::Commands;

        // Missing commands -> fallback to QUICK_COMMANDS.
        let missing = br#"{"server":"Shulk Server"}"#;
        assert!(state.apply_payload(missing));
        assert!(state.commands.is_empty());
        assert_eq!(state.item_count(), QUICK_COMMANDS.len());

        // Populated commands -> preserves server order and scrolls.
        let full = br#"{"server":"Shulk Server","commands":[{"cmd":"/spawn","label":"Spawn","desc":"Teleport back to Spawn (5s countdown)"},{"cmd":"/clearlag time","label":"ClearLag Time","desc":"Check time until next entity clear"},{"cmd":"/trade","label":"Trade","desc":"Trade with a nearby player"},{"cmd":"/homes","label":"Homes","desc":"List saved homes"},{"cmd":"/rules","label":"Rules","desc":"Show server rules"}]}"#;
        assert!(state.apply_payload(full));
        assert_eq!(state.commands.len(), 5);
        assert_eq!(state.item_count(), 5);
        assert_eq!(state.commands[0].cmd, "/spawn");
        assert_eq!(state.commands[1].label, "ClearLag Time");
        assert_eq!(state.commands[2].desc, "Trade with a nearby player");

        // Scrolling down to the last entry updates scroll offset.
        state.selected = 4;
        state.ensure_visible();
        assert_eq!(state.scroll, 1);

        // Live reload with fewer entries clamps selection and scroll immediately.
        let shorter = br#"{"server":"Shulk Server","commands":[{"cmd":"/spawn","label":"Spawn","desc":"Back to spawn"},{"cmd":"/trade","label":"Trade","desc":"Open trade"}]}"#;
        assert!(state.apply_payload(shorter));
        assert_eq!(state.commands.len(), 2);
        assert_eq!(state.selected, 1);
        assert_eq!(state.scroll, 0);

        // Empty commands array -> falls back to QUICK_COMMANDS.
        let empty = br#"{"server":"Shulk Server","commands":[]}"#;
        assert!(state.apply_payload(empty));
        assert!(state.commands.is_empty());
        assert_eq!(state.item_count(), QUICK_COMMANDS.len());
    }

    #[test]
    fn parses_command_modes_banner_and_badges() {
        let mut state = ServerMenuState::default();
        let json = br#"{
            "server": "Shulk Server",
            "banner": "Event tonight at 8pm!",
            "badges": [
                {"label": "End", "value": "Closed", "color": "red"},
                {"label": "TPS", "value": "20", "color": "unknown_color"}
            ],
            "commands": [
                {"cmd": "/spawn", "label": "Spawn", "desc": "Go to spawn"},
                {"cmd": "/trade ", "label": "Trade", "desc": "Trade with player", "mode": "suggest"},
                {"cmd": "https://shulk.sensh.in", "label": "Website", "desc": "Open site", "mode": "url"}
            ]
        }"#;
        assert!(state.apply_payload(json));
        assert_eq!(state.banner, "Event tonight at 8pm!");
        assert_eq!(state.badges.len(), 2);
        assert_eq!(state.badges[0].label, "End");
        assert_eq!(badge_bg_color(&state.badges[0].color), rgba(138, 34, 34, 245));
        assert_eq!(badge_bg_color(&state.badges[1].color), rgba(88, 82, 96, 245));

        assert_eq!(state.commands[0].command_mode(), CommandMode::Run);
        assert_eq!(
            command_action(&state.commands[0]),
            Some(MenuAction::RunCommand("/spawn".to_string()))
        );
        assert_eq!(state.commands[1].command_mode(), CommandMode::Suggest);
        assert_eq!(
            command_action(&state.commands[1]),
            Some(MenuAction::SuggestCommand("/trade ".to_string()))
        );
        assert_eq!(state.commands[2].command_mode(), CommandMode::Url);
        assert_eq!(
            command_action(&state.commands[2]),
            Some(MenuAction::OpenUrl("https://shulk.sensh.in".to_string()))
        );
    }

    #[test]
    fn home_and_tpa_rows_expose_two_horizontal_controls() {
        let mut state = ServerMenuState::default();
        state.homes.push(ServerHomeEntry {
            name: "base".into(),
            world: "world".into(),
            x: 0,
            y: 64,
            z: 0,
        });
        assert_eq!(state.row_col_count(0), 2);
        assert_eq!(state.row_col_count(1), 1);

        state.tab = ServerMenuTab::Tpa;
        state.tpa_requests.push(ServerTpaRequest {
            name: "Alex".into(),
            expires_in: 30,
        });
        state.players.push(ServerPlayerEntry {
            name: "Steve".into(),
            prefix: "[Member] ".into(),
        });
        assert_eq!(state.row_col_count(0), 2);
        assert_eq!(state.row_col_count(1), 1);
    }
}
