//! The settings page.

use crate::i18n::tr;
use std::borrow::Cow;

use egui::{Align, CornerRadius, Frame, Layout, Margin, Rect, Sense, Stroke, Vec2, pos2, vec2};

use crate::app::App;
use crate::calls::DeviceKind;
use crate::i18n::Locale;
use crate::model::{Action, Dialog, Page};
use crate::privacy::{PrivacyChoice, PrivacyKind};
use crate::settings::{Settings, ThemeChoice, WallpaperColor};
use crate::theme::{self, Icon, Palette};
use crate::wallpaper;

use super::widgets;

/// The settings search field, which Ctrl+F focuses on this page.
pub const SEARCH_ID: &str = "settings-search";

/// A settings string with its English source, so the search finds a
/// translated setting by either wording.
#[derive(Clone, Debug, Default)]
struct Text {
    shown: Cow<'static, str>,
    source: Cow<'static, str>,
}

impl From<&'static str> for Text {
    fn from(text: &'static str) -> Self {
        Self {
            shown: text.into(),
            source: text.into(),
        }
    }
}

impl From<String> for Text {
    fn from(text: String) -> Self {
        Self {
            source: text.clone().into(),
            shown: text.into(),
        }
    }
}

/// Translates a settings string and keeps its English source for the search.
fn translated(locale: Locale, source: &'static str) -> Text {
    Text {
        shown: crate::i18n::gettext(locale, source),
        source: source.into(),
    }
}

/// How the last check for a newer release went, in a sentence.
fn update_status(app: &App) -> Text {
    use crate::updates::CheckState;
    let locale = app.locale;
    let filled = |source, value: &str| {
        let text = translated(locale, source);
        Text {
            shown: text
                .shown
                .replace("{version}", value)
                .replace("{error}", value)
                .into(),
            source: text
                .source
                .replace("{version}", value)
                .replace("{error}", value)
                .into(),
        }
    };
    match (&app.update_check, &app.update) {
        (CheckState::Checking, _) => translated(locale, "Checking…"),
        (CheckState::Failed(error), _) => filled("Could not check: {error}", error),
        (_, Some(release)) => filled("ZapFast {version} is available", &release.version),
        (CheckState::Checked, None) => filled(
            "ZapFast {version} is the newest version",
            env!("CARGO_PKG_VERSION"),
        ),
        (CheckState::Unchecked, None) => {
            filled("You have ZapFast {version}", env!("CARGO_PKG_VERSION"))
        }
    }
}

/// The words a settings row is found by: its title and description, and for
/// rows that draw themselves, the labels of what they contain.
#[derive(Debug, Default)]
struct Row {
    title: Text,
    description: Text,
    keywords: Vec<Text>,
    /// Drawn a little to the right, under the row it depends on.
    indent: bool,
}

/// The settings search, folded like chat search so case and accents do not
/// matter.
struct Filter {
    needle: String,
}

impl Filter {
    fn new(query: &str) -> Self {
        Self {
            needle: crate::util::search_key(query.trim()),
        }
    }

    fn is_empty(&self) -> bool {
        self.needle.is_empty()
    }

    fn finds(&self, text: &Text) -> bool {
        crate::util::search_key(&text.shown).contains(&self.needle)
            || crate::util::search_key(&text.source).contains(&self.needle)
    }

    /// Whether a row shows. A match on the section title keeps the whole
    /// section, as a match on the row keeps the row.
    fn shows(&self, section: &Text, row: &Row) -> bool {
        self.is_empty()
            || self.finds(section)
            || self.finds(&row.title)
            || self.finds(&row.description)
            || row.keywords.iter().any(|keyword| self.finds(keyword))
    }
}

type Draw = Box<dyn FnOnce(&mut egui::Ui, &mut App)>;

enum Control {
    /// The control beside a titled row.
    Row(Draw, f32),
    /// A switch bound to a setting.
    Toggle(
        fn(&mut Settings) -> &mut bool,
        Option<fn(&Settings) -> bool>,
    ),
    /// A switch bound to the active WhatsApp account.
    AccountToggle(fn(&mut crate::settings::AccountSettings) -> &mut bool),
    /// Something that lays itself out, like the account card.
    Block(Draw),
    /// A switch shown off and disabled until what it needs is installed,
    /// keeping the saved choice for then.
    Unavailable,
}

/// A titled card of settings, drawn only when the search leaves a row in it.
struct Section {
    title: Text,
    entries: Vec<(Row, Control)>,
}

impl Section {
    fn new(title: Text) -> Self {
        Self {
            title,
            entries: Vec::new(),
        }
    }

    fn row(
        &mut self,
        title: impl Into<Text>,
        description: impl Into<Text>,
        control: impl FnOnce(&mut egui::Ui, &mut App) + 'static,
    ) {
        self.row_with_width(title, description, 260.0, control);
    }

    fn row_with_width(
        &mut self,
        title: impl Into<Text>,
        description: impl Into<Text>,
        control_width: f32,
        control: impl FnOnce(&mut egui::Ui, &mut App) + 'static,
    ) {
        let row = Row {
            title: title.into(),
            description: description.into(),
            keywords: Vec::new(),
            indent: false,
        };
        self.entries
            .push((row, Control::Row(Box::new(control), control_width)));
    }

    fn toggle(
        &mut self,
        title: impl Into<Text>,
        description: impl Into<Text>,
        field: fn(&mut Settings) -> &mut bool,
    ) {
        let row = Row {
            title: title.into(),
            description: description.into(),
            keywords: Vec::new(),
            indent: false,
        };
        self.entries.push((row, Control::Toggle(field, None)));
    }

    fn toggle_when(
        &mut self,
        title: impl Into<Text>,
        description: impl Into<Text>,
        field: fn(&mut Settings) -> &mut bool,
        enabled: fn(&Settings) -> bool,
    ) {
        let row = Row {
            title: title.into(),
            description: description.into(),
            keywords: Vec::new(),
            indent: false,
        };
        self.entries
            .push((row, Control::Toggle(field, Some(enabled))));
    }

    fn unavailable(&mut self, title: impl Into<Text>, description: impl Into<Text>) {
        let row = Row {
            title: title.into(),
            description: description.into(),
            keywords: Vec::new(),
            indent: false,
        };
        self.entries.push((row, Control::Unavailable));
    }

    /// Moves the row just added under the one before it, as its sub-option.
    fn indent_last(&mut self) {
        if let Some((row, _)) = self.entries.last_mut() {
            row.indent = true;
        }
    }

    fn account_toggle(
        &mut self,
        title: impl Into<Text>,
        description: impl Into<Text>,
        field: fn(&mut crate::settings::AccountSettings) -> &mut bool,
    ) {
        let row = Row {
            title: title.into(),
            description: description.into(),
            keywords: Vec::new(),
            indent: false,
        };
        self.entries.push((row, Control::AccountToggle(field)));
    }

    fn block(&mut self, keywords: Vec<Text>, draw: impl FnOnce(&mut egui::Ui, &mut App) + 'static) {
        let row = Row {
            keywords,
            ..Row::default()
        };
        self.entries.push((row, Control::Block(Box::new(draw))));
    }

    /// The rows the search leaves, in order.
    fn visible(self, filter: &Filter) -> (Text, Vec<(Row, Control)>) {
        let entries = self
            .entries
            .into_iter()
            .filter(|(row, _)| filter.shows(&self.title, row))
            .collect();
        (self.title, entries)
    }

    /// Draws the section, returning whether anything in it matched.
    fn show(self, ui: &mut egui::Ui, app: &mut App, filter: &Filter) -> bool {
        let (title, entries) = self.visible(filter);
        if entries.is_empty() {
            return false;
        }
        let palette = app.palette;
        section(ui, &palette, &title.shown, |ui| {
            for (row, control) in entries {
                if row.indent {
                    ui.horizontal(|ui| {
                        ui.add_space(SUB_OPTION_INDENT);
                        ui.vertical(|ui| draw_entry(ui, app, &palette, &row, control));
                    });
                } else {
                    draw_entry(ui, app, &palette, &row, control);
                }
            }
        });
        true
    }
}

/// How far a sub-option's row starts to the right of its parent's.
const SUB_OPTION_INDENT: f32 = 28.0;

fn draw_entry(ui: &mut egui::Ui, app: &mut App, palette: &Palette, row: &Row, control: Control) {
    match control {
        Control::Row(control, control_width) => widgets::setting_row(
            ui,
            palette,
            &row.title.shown,
            &row.description.shown,
            control_width,
            |ui| control(ui, app),
        ),
        Control::Toggle(field, enabled) => {
            ui.add_enabled_ui(enabled.is_none_or(|test| test(&app.settings)), |ui| {
                toggle(ui, app, &row.title.shown, &row.description.shown, field);
            });
        }
        Control::AccountToggle(field) => {
            account_toggle(ui, app, &row.title.shown, &row.description.shown, field);
        }
        Control::Block(draw) => draw(ui, app),
        Control::Unavailable => {
            ui.add_enabled_ui(false, |ui| {
                switch_row(
                    ui,
                    app,
                    &row.title.shown,
                    &row.description.shown,
                    &mut false,
                );
            });
        }
    }
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    if theme::chrome_in_headers(ui.ctx()) {
        super::banner(app, ui);
    }
    let palette = app.palette;
    let locale = app.locale;
    // The caption buttons ZapFast draws, beside the column's title row when
    // it reaches the top-right corner, or above it when the window is narrow.
    // Measured where the row stands unscrolled, so scrolling moves it away.
    let page = ui.max_rect();
    let column_width = (page.width() - 2.0 * SIDE_MARGIN).clamp(0.0, COLUMN_WIDTH);
    let room = super::caption_room(
        ui.ctx(),
        Rect::from_min_size(
            pos2(
                page.center().x - column_width / 2.0,
                page.top() + TOP_MARGIN,
            ),
            vec2(column_width, 32.0),
        ),
        TITLE_MIN_CONTENT,
    );
    egui::ScrollArea::vertical()
        .id_salt("settings")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // The column keeps a readable width and sits in the middle of a
            // wide window instead of leaving the space on its right empty.
            let full = ui.available_width();
            let width = (full - 2.0 * SIDE_MARGIN).clamp(0.0, COLUMN_WIDTH);
            let column = Rect::from_min_size(
                ui.cursor().min + vec2((full - width) / 2.0, TOP_MARGIN),
                vec2(width, ui.available_height()),
            );
            ui.ctx()
                .data_mut(|data| data.insert_temp(column_id(), column.x_range()));
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(column)
                    .layout(Layout::top_down(Align::Min)),
                |ui| {
                    ui.set_width(width);
                    ui.add_space(room.top);
                    ui.horizontal(|ui| {
                        ui.add_space(room.left);
                        if theme::icon_button(
                            ui,
                            Icon::ArrowLeft,
                            20.0,
                            palette.secondary,
                            palette.text,
                            tr("Back (Esc)"),
                        )
                        .clicked()
                        {
                            app.actions.push(Action::Open(Page::Chats));
                        }
                        theme::text(
                            ui,
                            crate::i18n::gettext(locale, "Settings"),
                            theme::bold(24.0),
                            palette.text,
                        );
                    });
                    ui.add_space(14.0);
                    search(app, ui);
                    ui.add_space(6.0);
                    let filter = Filter::new(&app.settings_search);
                    let mut found = false;
                    for section in sections(app) {
                        found |= section.show(ui, app, &filter);
                    }
                    if !found {
                        ui.add_space(24.0);
                        theme::paragraph(
                            ui,
                            crate::i18n::gettext(locale, "No settings match “{query}”.")
                                .replace("{query}", app.settings_search.trim()),
                            theme::regular(14.0),
                            palette.secondary,
                        );
                    }
                },
            );
            ui.add_space(TOP_MARGIN);
        });
}

/// Widest the settings column grows.
const COLUMN_WIDTH: f32 = 640.0;
/// Least space beside the settings column.
const SIDE_MARGIN: f32 = 32.0;
/// Space above and below the settings column.
const TOP_MARGIN: f32 = 24.0;
/// What the title row needs beside the caption buttons ZapFast draws: Back
/// and the title.
const TITLE_MIN_CONTENT: f32 = 220.0;

/// Where the settings column was laid out, for layout tests.
pub fn column_id() -> egui::Id {
    egui::Id::unique("settings-column")
}

/// The search field above the settings. Ctrl+F focuses it.
fn search(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let mut text = app.settings_search.clone();
    let response = widgets::search_field(
        ui,
        &palette,
        egui::Id::unique(SEARCH_ID),
        &mut text,
        &crate::i18n::gettext(app.locale, "Search settings"),
        ui.available_width().min(360.0),
    );
    if text != app.settings_search {
        app.actions.push(Action::SearchSettings(text));
    }
    if app.focus_settings_search {
        app.focus_settings_search = false;
        response.request_focus();
        response.scroll_to_me(Some(Align::Min));
    }
}

/// What the Theme row says: the themes' status or the Omarchy line, then,
/// with several accounts linked, that each keeps its own theme.
fn theme_detail(
    locale: Locale,
    status: Option<fastframe_theme::Status>,
    omarchy: bool,
    accounts: usize,
) -> Text {
    let detail = if let Some(status) = status {
        translated(locale, theme::theme_status(status))
    } else if omarchy {
        translated(locale, "Follow system uses your Omarchy colours.")
    } else {
        Text::default()
    };
    if accounts < 2 {
        return detail;
    }
    // Said after whatever else the row says, never instead of it.
    let note = translated(locale, "Each account keeps its own theme.");
    let join = |first: &str, note: &str| {
        if first.is_empty() {
            note.to_owned()
        } else {
            format!("{first} {note}")
        }
    };
    Text {
        shown: join(&detail.shown, &note.shown).into(),
        source: join(&detail.source, &note.source).into(),
    }
}

/// Every settings section, in page order, with the rows this setup offers.
fn sections(app: &App) -> Vec<Section> {
    let locale = app.locale;
    let palette = app.palette;

    let mut appearance = Section::new(translated(locale, "Appearance"));
    let status = app
        .custom_themes
        .status(app.settings.custom_theme.as_deref());
    let detail = theme_detail(
        locale,
        status,
        app.custom_themes.follows_omarchy(),
        app.accounts.len(),
    );
    // The menu's two buttons sit side by side, so the control is as wide as
    // they are in this language.
    let title = translated(locale, "Theme");
    appearance.block(vec![title.clone(), detail.clone()], move |ui, app| {
        let width = theme_buttons_width(ui, &theme_button_labels(app.locale)).max(220.0);
        widgets::setting_row(ui, &palette, &title.shown, &detail.shown, width, |ui| {
            theme_picker(ui, app);
        });
    });
    appearance.row_with_width(
        translated(locale, "Font"),
        translated(
            locale,
            "Inter looks the same on every computer. The others are installed on this one.",
        ),
        220.0,
        font_picker,
    );
    appearance.row_with_width(
        translated(locale, "Wallpaper"),
        Text::default(),
        180.0,
        move |ui, app| {
            let label = if app.account().settings.wallpaper_image.is_some() {
                crate::i18n::gettext(app.locale, "Image").into_owned()
            } else {
                wallpaper_label(app.locale, app.settings.wallpaper_color_for(palette.dark))
            };
            if theme::soft_button(ui, &palette, Some(Icon::ChevronRight), &label, false).clicked() {
                app.actions.push(Action::Open(Page::Wallpaper));
            }
        },
    );
    appearance.row_with_width(
        translated(locale, "Zoom"),
        keyed(translated(
            locale,
            "Ctrl+Plus and Ctrl+Minus work anywhere, and Ctrl+0 resets it.",
        )),
        110.0,
        move |ui, app| {
            if theme::icon_button(
                ui,
                Icon::Plus,
                16.0,
                palette.secondary,
                palette.text,
                &crate::i18n::gettext(app.locale, "Larger"),
            )
            .clicked()
            {
                app.actions.push(Action::ZoomBy(0.1));
            }
            theme::text(
                ui,
                format!("{:.0}%", app.settings.zoom * 100.0),
                theme::medium(13.5),
                palette.text,
            );
            if theme::icon_button(
                ui,
                Icon::Minus,
                16.0,
                palette.secondary,
                palette.text,
                &crate::i18n::gettext(app.locale, "Smaller"),
            )
            .clicked()
            {
                app.actions.push(Action::ZoomBy(-0.1));
            }
        },
    );
    appearance.row_with_width(translated(locale, "Language"), "", 220.0, language_picker);
    // macOS keeps its own traffic lights over ZapFast's headers.
    if cfg!(any(windows, target_os = "linux")) {
        appearance.row(
            translated(locale, "Custom title bar"),
            translated(
                locale,
                "Draw ZapFast's own title bar and window buttons instead of the desktop's.",
            ),
            custom_titlebar_switch,
        );
    }
    appearance.toggle(
        translated(locale, "Hide the chat filters"),
        translated(
            locale,
            "The row with All, Unread, Private and the other filters under the search field.",
        ),
        |settings| &mut settings.hide_chat_filters,
    );
    appearance.toggle(
        translated(locale, "Navigation sidebar"),
        translated(
            locale,
            "Put Chats, Calls, Starred, Archived and Settings in a bar beside the list. A right click on your picture switches it too.",
        ),
        |settings| &mut settings.rail_layout,
    );
    if crate::emoji::whatsapp_font_file(&app.dirs.emoji_font_dir()).is_some() {
        appearance.toggle(
            translated(locale, "WhatsApp emoji"),
            translated(
                locale,
                "Draw emoji with the WhatsApp emoji font installed on this computer.",
            ),
            |settings| &mut settings.whatsapp_emoji,
        );
    } else {
        // WhatsApp's artwork is not ZapFast's to ship: the switch waits for
        // a font the user installs.
        appearance.toggle_when(
            translated(locale, "WhatsApp emoji"),
            translated(
                locale,
                "Needs WhatsAppEmoji.ttf, which ZapFast cannot include. Put it in the emoji fonts folder, or install the ttf-whatsapp-emoji package.",
            ),
            |settings| &mut settings.whatsapp_emoji,
            |_| false,
        );
        appearance.row_with_width(
            translated(locale, "Emoji fonts folder"),
            Text::default(),
            160.0,
            move |ui, app| {
                let label = crate::i18n::gettext(app.locale, "Open folder");
                if theme::soft_button(ui, &palette, Some(Icon::ExternalLink), &label, false)
                    .clicked()
                {
                    app.actions.push(Action::OpenEmojiFontFolder);
                }
            },
        );
    }

    let mut chats = Section::new(translated(locale, "Chats"));
    chats.toggle(
        translated(locale, "Enter sends"),
        keyed(translated(locale, "When off, Ctrl+Enter sends.")),
        |settings| &mut settings.enter_sends,
    );
    chats.toggle(
        translated(locale, "Replace text with emoji"),
        translated(
            locale,
            "Typing : and a name suggests emoji; Enter or Tab puts the emoji in place of the text.",
        ),
        |settings| &mut settings.emoji_shortcuts,
    );
    chats.toggle(
        translated(locale, "Check spelling"),
        translated(
            locale,
            "Underlines misspelled words as you type, in Brazilian Portuguese. Right-click a word for corrections.",
        ),
        |settings| &mut settings.spell_check,
    );
    let (source, shown) = match app.spelling.status() {
        crate::spell::Status::Off => {
            let source = crate::i18n::n_("Spell checking is off.");
            (source, crate::i18n::gettext(locale, source).into_owned())
        }
        crate::spell::Status::Loading => {
            let source = crate::i18n::n_("Loading the dictionary…");
            (source, crate::i18n::gettext(locale, source).into_owned())
        }
        crate::spell::Status::Ready(path) => {
            let source = crate::i18n::n_("Using {path}.");
            (
                source,
                crate::i18n::gettext(locale, source).replace("{path}", &path.display().to_string()),
            )
        }
        crate::spell::Status::Missing => {
            let source = crate::i18n::n_(
                "No dictionary found, so spell checking is off. Put pt_BR.aff and pt_BR.dic in this folder, or install the system's Hunspell dictionary for Brazilian Portuguese, then turn spell checking off and on.",
            );
            (source, crate::i18n::gettext(locale, source).into_owned())
        }
        crate::spell::Status::Failed(error) => {
            let source = crate::i18n::n_("Could not read the dictionary: {error}");
            (
                source,
                crate::i18n::gettext(locale, source).replace("{error}", &error),
            )
        }
    };
    chats.row_with_width(
        translated(locale, "Dictionaries folder"),
        Text {
            shown: shown.into(),
            source: source.into(),
        },
        160.0,
        move |ui, app| {
            let label = crate::i18n::gettext(app.locale, "Open folder");
            if theme::soft_button(ui, &palette, Some(Icon::ExternalLink), &label, false).clicked() {
                app.actions.push(Action::OpenDictionaryFolder);
            }
        },
    );
    if cfg!(target_os = "linux") {
        ffmpeg_row(&mut chats, locale);
    }
    #[cfg(windows)]
    windows_video_row(&mut chats, locale);
    chats.toggle(
        translated(locale, "Extend the maximum voice message speed"),
        translated(
            locale,
            "On, voice messages and audio can play at up to 3.0x, with 1.25x, 1.75x and 2.5x as well. Off, only WhatsApp's speeds: 1.0x, 1.5x and 2.0x.",
        ),
        |settings| &mut settings.extended_voice_speeds,
    );
    chats.toggle(
        translated(locale, "Download audio automatically"),
        translated(locale, "Includes voice messages."),
        |settings| &mut settings.auto_download_audio,
    );
    chats.toggle(
        translated(locale, "Download videos automatically"),
        translated(locale, "Includes GIFs and round videos."),
        |settings| &mut settings.auto_download_video,
    );
    chats.toggle(
        translated(locale, "Download images automatically"),
        translated(
            locale,
            "Includes static stickers and images in interactive cards.",
        ),
        |settings| &mut settings.auto_download_image,
    );
    chats.toggle(
        translated(locale, "Download animated stickers automatically"),
        translated(locale, "Static stickers follow the images option."),
        |settings| &mut settings.auto_download_animated_sticker,
    );
    chats.toggle(
        translated(locale, "Download documents automatically"),
        translated(
            locale,
            "PDFs, spreadsheets, archives, and any file sent as a document, including photos and videos.",
        ),
        |settings| &mut settings.auto_download_document,
    );
    chats.row(
        translated(locale, "Download size limit"),
        translated(
            locale,
            "Maximum size for automatic downloads. Manual downloads are limited to 64 MiB.",
        ),
        |ui, app| {
            let mut value = app.settings.attachment_limit_mib.clamp(1, 64);
            if ui
                .add_sized(
                    [200.0, 24.0],
                    egui::Slider::new(&mut value, 1..=64).suffix(" MiB"),
                )
                .changed()
            {
                app.settings.attachment_limit_mib = value;
                app.actions.push(Action::SettingsChanged);
            }
        },
    );
    chats.account_toggle(
        translated(locale, "Fetch older history"),
        translated(
            locale,
            "Asks your phone in the background for older messages in the open, pinned and ten most recent chats.",
        ),
        |settings| &mut settings.history_prefetch,
    );
    // macOS has no public API to pause other apps' media.
    if crate::media_pause::SUPPORTED {
        chats.toggle(
            translated(locale, "Pause other media while recording or playing"),
            translated(locale, "Music and videos in other apps resume afterwards."),
            |settings| &mut settings.pause_other_media,
        );
    }
    chats.row(
        translated(locale, "Keep chats archived"),
        translated(
            locale,
            "When off, a new message brings an archived chat back to the list.",
        ),
        move |ui, app| {
            let mut keep = app.settings.keep_chats_archived;
            let response = widgets::switch(ui, &palette, &mut keep);
            theme::reveal_focus(&response);
            let label = crate::i18n::gettext(app.locale, "Keep chats archived");
            response.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::Role::CheckBox,
                    ui.is_enabled(),
                    keep,
                    label.as_ref(),
                )
            });
            if response.changed() {
                app.actions.push(Action::SetKeepChatsArchived(keep));
            }
        },
    );
    chats.row(
        translated(locale, "Locked chats code"),
        translated(
            locale,
            "Opens the Locked tab on this computer. It hides chats, it does not encrypt them.",
        ),
        move |ui, app| {
            // The buffer lives in egui memory: the hash is the only
            // stored form, so there is nothing to read it back from.
            let code_id = egui::Id::unique("settings-chat-lock-code");
            let mut code: String = ui.data_mut(|data| data.get_temp(code_id).unwrap_or_default());
            let response = ui.add(
                widgets::one_line(&mut code)
                    .font(theme::regular(13.0))
                    .text_color(palette.text)
                    .desired_width(220.0)
                    .hint_text(crate::i18n::gettext(app.locale, "Secret code"))
                    .password(true),
            );
            if response.changed() {
                let trimmed = code.trim().to_owned();
                app.actions.push(Action::SetChatLockCode(Some(trimmed)));
            }
            if app.settings.chat_lock_code_hash.is_some()
                && ui
                    .small_button(crate::i18n::gettext(app.locale, "Clear"))
                    .clicked()
            {
                code.clear();
                app.actions.push(Action::SetChatLockCode(None));
            }
            ui.data_mut(|data| data.insert_temp(code_id, code));
        },
    );

    let mut transcription = Section::new(translated(locale, "Voice message transcription"));
    transcription.toggle(
        translated(locale, "Transcribe automatically"),
        translated(
            locale,
            "Received voice messages are transcribed as they show up in a chat.",
        ),
        |settings| &mut settings.transcribe_automatically,
    );
    transcription.toggle(
        translated(locale, "Show the transcription button"),
        translated(
            locale,
            "On each voice message. The message menu offers it either way.",
        ),
        |settings| &mut settings.show_transcribe_button,
    );
    transcription.row(
        translated(locale, "Model"),
        translated(
            locale,
            "Transcription runs on this computer, with Whisper. The audio never leaves it; only the model is downloaded, once.",
        ),
        move |ui, app| {
            let label = |model: crate::transcribe::Model| {
                let name = format!("{} · {}", model.name(), crate::util::bytes(model.size()));
                if model == crate::transcribe::Model::default() {
                    format!("{name} ({})", crate::i18n::gettext(app.locale, "recommended"))
                } else {
                    name
                }
            };
            let selected = app.settings.transcription_model;
            let mut chosen = None;
            let response = egui::ComboBox::from_id_salt("transcription_model")
                .selected_text(label(selected))
                .width(240.0_f32.min(ui.available_width()))
                .show_ui(ui, |ui| {
                    for model in crate::transcribe::Model::ALL {
                        if theme_option(ui, &palette, &label(model), model == selected) {
                            chosen = Some(model);
                        }
                    }
                });
            theme::reveal_focus(&response.response);
            if let Some(model) = chosen.filter(|model| *model != selected) {
                app.settings.transcription_model = model;
                app.actions.push(Action::SettingsChanged);
            }
        },
    );
    transcription.row(
        translated(locale, "Language"),
        translated(locale, "The language voice messages are in."),
        move |ui, app| {
            let name = |code: Option<&str>| match code {
                Some(code) => crate::transcribe::language_name(code),
                None => crate::i18n::gettext(app.locale, "Detect automatically").into_owned(),
            };
            let selected = app.settings.transcription_language.clone();
            let mut chosen = None;
            let response = egui::ComboBox::from_id_salt("transcription_language")
                .selected_text(name(selected.as_deref()))
                .width(240.0_f32.min(ui.available_width()))
                .show_ui(ui, |ui| {
                    if theme_option(ui, &palette, &name(None), selected.is_none()) {
                        chosen = Some(None);
                    }
                    for code in crate::transcribe::LANGUAGES {
                        if theme_option(
                            ui,
                            &palette,
                            &name(Some(code)),
                            selected.as_deref() == Some(code),
                        ) {
                            chosen = Some(Some(code.to_owned()));
                        }
                    }
                });
            theme::reveal_focus(&response.response);
            if let Some(language) = chosen.filter(|language| *language != selected) {
                app.settings.transcription_language = language;
                app.actions.push(Action::SettingsChanged);
            }
        },
    );
    transcription.row(
        translated(locale, "Downloaded models"),
        translated(locale, "Downloaded again when needed."),
        move |ui, app| {
            let size = app.transcriber.downloaded_size();
            if size == 0 {
                theme::text(
                    ui,
                    crate::i18n::gettext(app.locale, "None"),
                    theme::regular(13.0),
                    palette.secondary,
                );
                return;
            }
            theme::text(
                ui,
                crate::util::bytes(size),
                theme::regular(13.0),
                palette.secondary,
            );
            let label = crate::i18n::gettext(app.locale, "Delete models");
            if theme::soft_button(ui, &palette, Some(Icon::Trash), &label, false).clicked() {
                app.actions.push(Action::DeleteTranscriptionModels);
            }
        },
    );

    let mut notifications = Section::new(translated(locale, "Notifications"));
    notifications.account_toggle(
        translated(locale, "Desktop notifications"),
        translated(
            locale,
            "For chats you are not looking at. Muted chats stay quiet.",
        ),
        |settings| &mut settings.notifications,
    );
    if app.account().settings.notifications {
        let (title, description) = sound_text(locale, false);
        notifications.toggle(
            translated(locale, "Show message content in notifications"),
            translated(locale, "When off, they say only “New message”."),
            |settings| &mut settings.notification_content,
        );
        notifications.row(title, description, |ui, app| sound_control(ui, app, false));
        notifications.row(
            translated(locale, "Limit repeat notifications"),
            translated(
                locale,
                "After one notification, a chat stays quiet for 10 minutes. Opening the chat resets this. In groups, mentions and replies to you still notify.",
            ),
            |ui, app| {
                let palette = app.palette;
                let locale = app.locale;
                let selected = app.account().settings.limit_notifications;
                let response = egui::ComboBox::from_id_salt("limit_notifications")
                    .selected_text(selected.label(locale))
                    .width(200.0_f32.min(ui.available_width()))
                    .show_ui(ui, |ui| {
                        for limit in crate::settings::NotificationLimit::ALL {
                            if theme_option(
                                ui,
                                &palette,
                                limit.label(locale).as_ref(),
                                limit == selected,
                            ) {
                                app.account_mut().settings.limit_notifications = limit;
                                app.account_mut().mark_settings_dirty();
                            }
                        }
                    });
                theme::reveal_focus(&response.response);
            },
        );
        notifications.toggle(
            translated(locale, "Play sounds for group messages"),
            translated(
                locale,
                "When off, only mentions and replies to you make a sound.",
            ),
            |settings| &mut settings.group_sounds,
        );
        let (title, description) = sound_text(locale, true);
        notifications.row(title, description, |ui, app| sound_control(ui, app, true));
    }

    let mut devices = Section::new(translated(locale, "Audio and video"));
    devices.row(
        translated(locale, "Microphone"),
        translated(locale, "For voice messages and calls."),
        |ui, app| device_picker(ui, app, DeviceKind::Microphone),
    );
    devices.row(
        translated(locale, "Speaker"),
        translated(
            locale,
            "For voice messages, videos, sounds and calls. A sound already playing finishes where it started.",
        ),
        |ui, app| device_picker(ui, app, DeviceKind::Speaker),
    );
    devices.row(
        translated(locale, "Camera"),
        translated(locale, "For video calls."),
        |ui, app| device_picker(ui, app, DeviceKind::Camera),
    );

    let mut privacy = Section::new(translated(locale, "Privacy"));
    let receipts_note = if app.account_receipts_off {
        translated(
            locale,
            "Off for your account, so contacts do not see them; groups always get them, as on the phone.",
        )
    } else {
        translated(
            locale,
            "Lets contacts see when you read their messages; groups always get them, as on the phone.",
        )
    };
    privacy.account_toggle(
        translated(locale, "Send read receipts"),
        receipts_note,
        |settings| &mut settings.send_read_receipts,
    );
    privacy.account_toggle(
        translated(locale, "Show when you are typing"),
        "",
        |settings| &mut settings.send_typing,
    );
    privacy.toggle(
        translated(locale, "Link previews"),
        translated(
            locale,
            "Fetches the title and picture of a link you type, to send them with the message as the phone does. The linked site sees your IP address.",
        ),
        |settings| &mut settings.link_previews,
    );
    app_lock_rows(app, &mut privacy);
    // Before linking there is no account to block contacts on, name or
    // unlink; the linking screen itself switches and removes accounts.
    let linked = app.is_linked();
    // The account values live on the phone: they are shown once fetched and
    // edited only while connected with a fresh snapshot.
    let editable = app.is_connected() && app.account_privacy.editable();
    let note = if !linked {
        None
    } else if app.account_privacy.fetch_failed {
        Some(crate::i18n::gettext(
            locale,
            "Could not load your account privacy. Trying again when ZapFast reconnects.",
        ))
    } else if !app.is_connected() {
        Some(crate::i18n::gettext(
            locale,
            "Connect to WhatsApp to change your account privacy.",
        ))
    } else if !app.account_privacy.loaded {
        Some(crate::i18n::gettext(
            locale,
            "Loading your account privacy…",
        ))
    } else {
        None
    };
    if let Some(note) = note {
        privacy.block(Vec::new(), move |ui, _app| {
            widgets::rich_text(ui, &note, theme::regular(12.5), palette.secondary);
            ui.add_space(10.0);
        });
    }
    for kind in PrivacyKind::ALL {
        let Some(current) = app.account_privacy.get(kind) else {
            continue;
        };
        let title = Text {
            shown: kind.label(locale),
            source: kind.label(Locale::English),
        };
        let mut description = Text {
            shown: kind.hint(locale),
            source: kind.hint(Locale::English),
        };
        // The people an Except list leaves out are chosen on the phone.
        if current == PrivacyChoice::Except {
            let note = translated(locale, "Change who is excluded on your phone.");
            let join = |hint: &str, note: &str| {
                if hint.is_empty() {
                    note.to_owned()
                } else {
                    format!("{hint} {note}")
                }
            };
            description = Text {
                shown: join(&description.shown, &note.shown).into(),
                source: join(&description.source, &note.source).into(),
            };
        }
        privacy.row(title, description, move |ui, app| {
            ui.add_enabled_ui(editable, |ui| privacy_control(ui, app, kind));
        });
    }
    if linked {
        blocked_contacts(app, &mut privacy);
    }
    if app.settings_more {
        privacy.toggle(
            translated(locale, "Keep deleted messages"),
            "",
            |settings| &mut settings.keep_deleted_messages,
        );
        privacy.account_toggle(
            translated(locale, "Anonymous mode"),
            translated(
                locale,
                "This account is only read: nothing is sent, not even read receipts, typing or online status, and calls cannot be answered. Messages read in this mode never get a read receipt. Put your phone in airplane mode.",
            ),
            |settings| &mut settings.anonymous,
        );
    }

    let mut system = Section::new(translated(locale, "System"));
    // A closed Mac app stays in the Dock, which brings its window back, so
    // on macOS the same setting decides only the menu-bar item.
    if cfg!(target_os = "macos") {
        system.toggle(
            translated(locale, "Show in the menu bar"),
            keyed(translated(
                locale,
                "Closing the window keeps ZapFast in the Dock. Quit with Ctrl+Q.",
            )),
            |settings| &mut settings.keep_running_in_background,
        );
    } else {
        system.toggle(
            translated(locale, "Keep running when the window closes"),
            keyed(translated(locale, "Quit from the tray or with Ctrl+Q.")),
            |settings| &mut settings.keep_running_in_background,
        );
        // The macOS menu bar already draws its icon black or white to match.
        system.row(
            translated(locale, "Tray icon"),
            translated(locale, "White or black can match your panel or taskbar."),
            tray_icon_choice,
        );
    }
    if app.start_with_system.is_some() {
        // Only a switch, so the text keeps the width the other switches leave it.
        system.row_with_width(
            translated(locale, "Start at login"),
            translated(locale, "Opens ZapFast when you log in to the computer."),
            56.0,
            move |ui, app| {
                let Some(mut enabled) = app.start_with_system else {
                    return;
                };
                let response = widgets::switch(ui, &palette, &mut enabled);
                theme::reveal_focus(&response);
                let label = crate::i18n::gettext(app.locale, "Start at login");
                response.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::Role::CheckBox,
                        ui.is_enabled(),
                        enabled,
                        label.as_ref(),
                    )
                });
                if response.changed() {
                    app.actions.push(Action::SetStartWithSystem(enabled));
                }
            },
        );
        let title = translated(locale, "Start minimized");
        let description = translated(locale, "Only the tray icon appears at login.");
        system.block(vec![title.clone(), description.clone()], move |ui, app| {
            ui.add_enabled_ui(app.start_with_system == Some(true), |ui| {
                // Rewrites the login entry, so it is not a plain setting.
                let mut minimized = app.settings.start_minimized;
                if switch_row(ui, app, &title.shown, &description.shown, &mut minimized) {
                    app.actions.push(Action::SetStartMinimized(minimized));
                }
            });
        });
        system.indent_last();
    }
    if app.whatsapp_links.is_some() {
        // Registers with the desktop, so it is not a plain setting.
        system.row_with_width(
            translated(locale, "Open WhatsApp links"),
            translated(
                locale,
                "wa.me and api.whatsapp.com links open their chat in ZapFast.",
            ),
            56.0,
            move |ui, app| {
                let Some(mut enabled) = app.whatsapp_links else {
                    return;
                };
                let response = widgets::switch(ui, &palette, &mut enabled);
                theme::reveal_focus(&response);
                let label = crate::i18n::gettext(app.locale, "Open WhatsApp links");
                response.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::Role::CheckBox,
                        ui.is_enabled(),
                        enabled,
                        label.as_ref(),
                    )
                });
                if response.changed() {
                    app.actions.push(Action::SetWhatsAppLinks(enabled));
                }
            },
        );
    }
    system.toggle(
        translated(locale, "Check for updates"),
        translated(
            locale,
            "Asks GitHub once a day, sending only the ZapFast version.",
        ),
        |settings| &mut settings.check_for_updates,
    );
    system.row(
        translated(locale, "Check for updates now"),
        update_status(app),
        move |ui, app| {
            let checking = app.update_check == crate::updates::CheckState::Checking;
            let label = crate::i18n::gettext(locale, "Check now");
            let clicked = ui
                .add_enabled_ui(!checking, |ui| {
                    theme::pill_button(ui, &app.palette, &label, false).clicked()
                })
                .inner;
            if clicked {
                app.actions.push(Action::CheckForUpdates);
            }
        },
    );
    system.toggle(
        translated(locale, "Download updates automatically"),
        translated(
            locale,
            "You still choose when to restart. Package managers and Flatpak update ZapFast themselves.",
        ),
        |settings| &mut settings.download_updates_automatically,
    );
    let environment = app
        .settings
        .proxy
        .is_empty()
        .then(crate::proxy::for_whatsapp)
        .flatten();
    let description = if crate::proxy::downloads_blocked() {
        translated(
            locale,
            "This proxy address can't be used for downloads, so they are blocked. Check the user name and password.",
        )
    } else if let Some(proxy) = environment {
        let redacted = proxy.redacted();
        let text = translated(locale, "Using {proxy} from the environment.");
        Text {
            shown: text.shown.replace("{proxy}", &redacted).into(),
            source: text.source.replace("{proxy}", &redacted).into(),
        }
    } else {
        translated(
            locale,
            "For WhatsApp, media, and updates. Empty uses ALL_PROXY or HTTPS_PROXY.",
        )
    };
    system.row(translated(locale, "Proxy"), description, move |ui, app| {
        let id = egui::Id::unique("settings-proxy-draft");
        let mut draft = ui
            .data(|data| data.get_temp::<String>(id))
            .unwrap_or_else(|| app.settings.proxy.clone());
        let response = ui.add(
            widgets::one_line(&mut draft)
                .hint_text("socks5h://127.0.0.1:9050")
                .font(theme::regular(13.0))
                .text_color(palette.text)
                .desired_width(220.0),
        );
        if response.lost_focus() {
            app.actions.push(Action::SetProxy(draft.clone()));
            ui.data_mut(|data| data.remove::<String>(id));
        } else if response.has_focus() {
            ui.data_mut(|data| data.insert_temp(id, draft));
        }
    });
    system.row(
        translated(locale, "GIPHY API key"),
        if crate::settings::BUILT_IN_GIPHY_KEY.is_some() {
            translated(
                locale,
                "For GIF search. Replaces the key this build includes.",
            )
        } else {
            translated(
                locale,
                "For GIF search. Get a free key at developers.giphy.com.",
            )
        },
        move |ui, app| {
            let response = ui.add(
                widgets::one_line(&mut app.settings.giphy_key)
                    .font(theme::regular(13.0))
                    .text_color(palette.text)
                    .desired_width(220.0),
            );
            if response.changed() {
                app.actions.push(Action::SettingsChanged);
            }
        },
    );

    let mut account_section = Section::new(translated(locale, "Account"));
    if linked {
        account_section.block(
            vec![
                translated(locale, "Your name"),
                Text {
                    shown: crate::i18n::pgettext(locale, "profile", "About"),
                    source: "About".into(),
                },
                translated(locale, "Change profile picture"),
                translated(locale, "Unlink this computer"),
                translated(locale, "Add account"),
                translated(locale, "Remove this account"),
            ],
            |ui, app| account(app, ui),
        );
    }

    let mut files = Section::new(translated(locale, "Files"));
    // The account on screen: each number keeps its own archive and media.
    let state = app.account().dirs.state.clone();
    let open_folder = crate::i18n::gettext(locale, "Open folder");
    files.row_with_width(
        translated(locale, "Message archive"),
        app.account().dirs.archive_db().display().to_string(),
        160.0,
        {
            let open_folder = open_folder.clone();
            move |ui, app| {
                if theme::soft_button(ui, &palette, Some(Icon::ExternalLink), &open_folder, false)
                    .clicked()
                {
                    app.actions.push(Action::OpenFolder(state));
                }
            }
        },
    );
    let custom = app.settings.download_folder.clone();
    let media = custom
        .clone()
        .unwrap_or_else(|| app.account().dirs.media_cache_dir());
    files.row(
        translated(locale, "Downloads"),
        media.display().to_string(),
        move |ui, app| {
            if theme::soft_button(ui, &palette, Some(Icon::ExternalLink), &open_folder, false)
                .clicked()
            {
                let _ = std::fs::create_dir_all(&media);
                app.actions.push(Action::OpenFolder(media.clone()));
            }
            if theme::soft_button(
                ui,
                &palette,
                None,
                &crate::i18n::gettext(app.locale, "Change…"),
                false,
            )
            .clicked()
            {
                app.actions.push(Action::PickDownloadFolder);
            }
            if custom.is_some()
                && theme::soft_button(
                    ui,
                    &palette,
                    None,
                    &crate::i18n::gettext(app.locale, "Use default"),
                    false,
                )
                .clicked()
            {
                app.actions.push(Action::SetDownloadFolder(None));
            }
        },
    );
    files.row_with_width(
        translated(locale, "Organize downloads by account and chat"),
        translated(
            locale,
            "Only in the chosen downloads folder. Existing files stay where they are.",
        ),
        56.0,
        move |ui, app| {
            let mut value = app.settings.organize_downloads;
            let response = widgets::switch(ui, &palette, &mut value);
            theme::reveal_focus(&response);
            response.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::Role::CheckBox,
                    true,
                    value,
                    crate::i18n::gettext(app.locale, "Organize downloads by account and chat"),
                )
            });
            if response.changed() {
                app.actions.push(Action::SetOrganizeDownloads(value));
            }
        },
    );
    files.block(
        vec![
            translated(locale, "Storage used"),
            translated(locale, "Media cache"),
            translated(locale, "Images"),
            translated(locale, "Videos and GIFs"),
            translated(locale, "Stickers"),
            translated(locale, "Other"),
            translated(locale, "Clear…"),
        ],
        storage_usage,
    );
    let log = app.dirs.log_file();
    files.row_with_width(
        translated(locale, "Log"),
        log.display().to_string(),
        100.0,
        move |ui, app| {
            if theme::soft_button(
                ui,
                &palette,
                Some(Icon::FileText),
                &crate::i18n::gettext(app.locale, "Open"),
                false,
            )
            .clicked()
            {
                app.actions.push(Action::OpenLog(log));
            }
        },
    );

    let mut about_section = Section::new(translated(locale, "About"));
    about_section.block(
        vec![
            "ZapFast".into(),
            translated(locale, "Keyboard shortcuts"),
            translated(locale, "Source code"),
        ],
        |ui, app| about(app, ui),
    );

    vec![
        appearance,
        chats,
        transcription,
        notifications,
        devices,
        privacy,
        system,
        account_section,
        files,
        about_section,
    ]
}

/// The app lock: a password, how long ZapFast may go unused, and the form
/// that sets, changes, or removes the password.
fn app_lock_rows(app: &App, privacy: &mut Section) {
    use crate::app_lock::FormMode;
    let locale = app.locale;
    let palette = app.palette;
    let enabled = app.settings.app_lock_hash.is_some();
    privacy.row(
        translated(locale, "App lock"),
        translated(
            locale,
            "Asks for a password at start and after a while unused. It keeps people using this computer out of your chats and encrypts nothing more. A forgotten password means unlinking.",
        ),
        move |ui, app| {
            use crate::i18n::gettext;
            // Stacked, and centred against the row's text on the left.
            let modes = if enabled {
                vec![
                    (FormMode::Change, gettext(app.locale, "Change password…")),
                    (FormMode::TurnOff, gettext(app.locale, "Turn off…")),
                ]
            } else {
                vec![(FormMode::Set, gettext(app.locale, "Set password…"))]
            };
            let button = ui.fonts_mut(|fonts| fonts.row_height(&theme::medium(13.0))) + 14.0;
            let gap = ui.spacing().item_spacing.y + 6.0;
            let stack = button * modes.len() as f32 + gap * (modes.len() - 1) as f32;
            let text = ui
                .data(|data| data.get_temp::<f32>(widgets::setting_row_text_height()))
                .unwrap_or(stack);
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), text.max(stack)),
                egui::Layout::top_down(egui::Align::Max),
                |ui| {
                    ui.spacing_mut().item_spacing.y = gap;
                    ui.add_space((text - stack).max(0.0) / 2.0);
                    for (mode, label) in modes {
                        if theme::soft_button(ui, &palette, None, &label, false).clicked() {
                            app.actions.push(Action::AppLockForm(Some(mode)));
                        }
                    }
                },
            );
        },
    );
    if app.app_lock.form.is_some() {
        // Found by the same words as its row, so a search keeps them together.
        privacy.block(
            vec![
                translated(locale, "App lock"),
                translated(locale, "Lock after"),
            ],
            app_lock_form,
        );
    }
    if enabled {
        privacy.row(
            translated(locale, "Lock after"),
            keyed(translated(
                locale,
                "Time without using ZapFast, also counted while it is in the tray. Ctrl+Shift+L locks it at once.",
            )),
            move |ui, app| {
                let selected = app.settings.app_lock_after;
                let response = egui::ComboBox::from_id_salt("app_lock_after")
                    .selected_text(selected.label(app.locale))
                    .width(200.0_f32.min(ui.available_width()))
                    .show_ui(ui, |ui| {
                        for after in crate::settings::AutoLock::ALL {
                            if theme_option(
                                ui,
                                &palette,
                                after.label(app.locale).as_ref(),
                                after == selected,
                            ) {
                                app.actions.push(Action::SetAutoLock(after));
                            }
                        }
                    });
                theme::reveal_focus(&response.response);
            },
        );
    }
}

/// The password form under the app lock row. Its fields belong to the view;
/// the passwords leave them only for the checking thread.
fn app_lock_form(ui: &mut egui::Ui, app: &mut App) {
    use crate::app_lock::{FormError, FormMode, MIN_PASSWORD_CHARS};
    use crate::i18n::gettext;
    let palette = app.palette;
    let locale = app.locale;
    let Some(form) = app.app_lock.form.as_mut() else {
        return;
    };
    let mode = form.mode;
    let busy = form.busy;
    let mut submit = false;
    ui.add_space(4.0);
    theme::text(
        ui,
        match mode {
            FormMode::Set => gettext(locale, "Set an app lock password"),
            FormMode::Change => gettext(locale, "Change the app lock password"),
            FormMode::TurnOff => gettext(locale, "Turn off the app lock"),
        },
        theme::semibold(14.0),
        palette.text,
    );
    let count = MIN_PASSWORD_CHARS.to_string();
    let mut fields: Vec<(&mut String, String, &'static str)> = Vec::new();
    if mode != FormMode::Set {
        fields.push((
            &mut form.current,
            gettext(locale, "Current password").into_owned(),
            "app-lock-current",
        ));
    }
    if mode != FormMode::TurnOff {
        fields.push((
            &mut form.new,
            gettext(locale, "New password, at least {count} characters").replace("{count}", &count),
            "app-lock-new",
        ));
        fields.push((
            &mut form.confirm,
            gettext(locale, "Type the new password again").into_owned(),
            "app-lock-confirm",
        ));
    }
    let focus_first = ui.memory(|memory| memory.focused().is_none());
    for (index, (text, hint, id)) in fields.into_iter().enumerate() {
        let id = egui::Id::unique(id);
        // TextEdit surrenders focus on Enter; take the key before drawing it.
        submit |= ui.memory(|memory| memory.has_focus(id))
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
        let response = ui.add_enabled(
            !busy,
            widgets::one_line(text)
                .id(id)
                .password(true)
                .hint_text(hint)
                .font(theme::regular(13.0))
                .desired_width(320.0_f32.min(ui.available_width())),
        );
        if index == 0 && focus_first && !busy {
            response.request_focus();
        }
    }
    let error = form.error.map(|error| match error {
        FormError::TooShort => gettext(locale, "The password needs at least {count} characters.")
            .replace("{count}", &count),
        FormError::Mismatch => gettext(locale, "The two new passwords are different.").into_owned(),
        FormError::WrongCurrent => gettext(locale, "Wrong password. Try again.").into_owned(),
    });
    if let Some(error) = error {
        widgets::rich_text(ui, &error, theme::regular(12.5), palette.danger);
    }
    ui.horizontal(|ui| {
        let confirm = match mode {
            FormMode::Set => gettext(locale, "Turn on"),
            FormMode::Change => gettext(locale, "Change password"),
            FormMode::TurnOff => gettext(locale, "Turn off"),
        };
        submit |= ui
            .add_enabled_ui(!busy, |ui| theme::pill_button(ui, &palette, &confirm, true))
            .inner
            .clicked();
        if busy {
            theme::spinner(ui, 16.0, palette.accent);
        } else if theme::pill_button(ui, &palette, &gettext(locale, "Cancel"), false).clicked() {
            app.actions.push(Action::AppLockForm(None));
        }
    });
    ui.add_space(10.0);
    if submit && !busy {
        app.actions.push(Action::SubmitAppLockForm);
    }
}

/// A translated description that names keys, with Cmd and Option on macOS.
/// The search still finds it by its English source.
/// The contacts the account blocked, as the server last said, each with a
/// way to unblock it. The list opens on request: it can be long.
fn blocked_contacts(app: &App, privacy: &mut Section) {
    let locale = app.locale;
    let palette = app.palette;
    let title = translated(locale, "Blocked contacts");
    let count = app.blocklist.as_ref().map(Vec::len);
    let description = match count {
        None if !app.is_connected() => translated(
            locale,
            "Connect to WhatsApp to see the contacts you blocked.",
        ),
        None => translated(locale, "Loading…"),
        Some(0) => translated(
            locale,
            "Nobody. Block a contact from its chat menu or its info.",
        ),
        Some(count) => {
            let source =
                crate::i18n::n_("Blocked: {count}. They cannot call you or send you messages.");
            Text {
                shown: crate::i18n::gettext(locale, source)
                    .replace("{count}", &count.to_string())
                    .into(),
                source: source.into(),
            }
        }
    };
    let listed = count.unwrap_or(0) > 0;
    privacy.row_with_width(title.clone(), description, 120.0, move |ui, app| {
        if !listed {
            return;
        }
        let label = if app.blocked_list_open {
            crate::i18n::gettext(app.locale, "Hide")
        } else {
            crate::i18n::gettext(app.locale, "Show")
        };
        if theme::pill_button(ui, &palette, label.as_ref(), false).clicked() {
            app.blocked_list_open = !app.blocked_list_open;
        }
    });
    if !listed || !app.blocked_list_open {
        return;
    }
    let mut people: Vec<(String, String, Option<String>)> = app
        .blocklist
        .iter()
        .flatten()
        .map(|id| {
            let name = app
                .chat(id)
                .map_or_else(|| app.display_name(id), |chat| app.chat_title(chat));
            let phone = id
                .strip_suffix("@s.whatsapp.net")
                .map(|digits| format!("+{digits}"))
                .filter(|phone| *phone != name);
            (id.clone(), name, phone)
        })
        .collect();
    people.sort_by_key(|(_, name, _)| crate::util::search_key(name));
    privacy.block(vec![title], move |ui, app| {
        for (id, name, phone) in people {
            ui.horizontal(|ui| {
                ui.set_min_height(34.0);
                ui.add_space(SUB_OPTION_INDENT);
                ui.vertical(|ui| {
                    widgets::rich_text(ui, &name, theme::medium(13.5), palette.text);
                    if let Some(phone) = &phone {
                        widgets::rich_text(ui, phone, theme::regular(12.0), palette.secondary);
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let enabled = app.is_connected() && !app.blocking.contains(&id);
                    let label = crate::i18n::gettext(app.locale, "Unblock");
                    if ui
                        .add_enabled_ui(enabled, |ui| {
                            theme::pill_button(ui, &palette, label.as_ref(), false)
                        })
                        .inner
                        .clicked()
                    {
                        app.actions.push(Action::SetBlocked(id.clone(), false));
                    }
                });
            });
        }
        ui.add_space(6.0);
    });
}

fn keyed(text: Text) -> Text {
    Text {
        shown: super::keys::label(&text.shown).into(),
        source: text.source,
    }
}

/// The theme menu, with the buttons that open the themes folder and the
/// theme guide side by side under it.
fn theme_picker(ui: &mut egui::Ui, app: &mut App) {
    let palette = app.palette;
    ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
        let selected = app
            .settings
            .custom_theme
            .as_deref()
            .map(fastframe_theme::display_name)
            .unwrap_or_else(|| tr(app.settings.theme.label()));
        let response = egui::ComboBox::from_id_salt("appearance_theme")
            .selected_text(" ")
            .width(200.0_f32.min(ui.available_width()))
            .height(320.0)
            .show_ui(ui, |ui| {
                for choice in ThemeChoice::ALL {
                    if theme_option(
                        ui,
                        &palette,
                        tr(choice.label()),
                        app.settings.custom_theme.is_none() && app.settings.theme == choice,
                    ) {
                        app.actions.push(Action::SetTheme(choice));
                    }
                }
                for custom in app.custom_themes.picker_themes() {
                    if theme_option(
                        ui,
                        &palette,
                        fastframe_theme::display_name(&custom.filename),
                        app.settings.custom_theme.as_deref() == Some(custom.filename.as_str()),
                    ) {
                        app.actions
                            .push(Action::SetCustomTheme(custom.filename.clone()));
                    }
                }
            });
        theme::reveal_focus(&response.response);
        let rect = response.response.rect;
        let text = widgets::line(
            ui,
            selected,
            theme::regular(14.0),
            palette.text,
            rect.width() - 36.0,
            1,
        );
        text.paint(
            ui,
            egui::pos2(rect.left() + 8.0, rect.center().y - text.size().y / 2.0),
            palette.text,
        );
        response.response.widget_info(|| {
            let mut info =
                egui::WidgetInfo::labeled(egui::Role::ComboBox, ui.is_enabled(), tr("Theme"));
            info.current_text_value = Some(selected.to_owned());
            info
        });
        let labels = theme_button_labels(app.locale);
        let width = theme_buttons_width(ui, &labels);
        let [folder, guide] = labels;
        ui.allocate_ui_with_layout(
            vec2(width, 32.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                if theme::soft_button(ui, &palette, Some(Icon::ExternalLink), &folder, false)
                    .clicked()
                {
                    app.actions.push(Action::OpenThemesFolder);
                }
                if theme::soft_button(ui, &palette, Some(Icon::ExternalLink), &guide, false)
                    .clicked()
                {
                    app.actions.push(Action::OpenUrl(THEMES_GUIDE.to_owned()));
                }
            },
        );
    });
}

/// "Open themes folder" and "How to make a theme", in the interface language.
fn theme_button_labels(locale: Locale) -> [String; 2] {
    [
        tr("Open themes folder").to_owned(),
        crate::i18n::gettext(locale, "How to make a theme").into_owned(),
    ]
}

/// The width of the theme buttons on one line.
fn theme_buttons_width(ui: &egui::Ui, labels: &[String; 2]) -> f32 {
    labels
        .iter()
        .map(|label| theme::soft_button_width(ui, label, true))
        .sum::<f32>()
        + ui.spacing().item_spacing.x
}

/// Playing videos through the system's FFmpeg: on by default when it is
/// installed, and otherwise disabled with how to install it here.
fn ffmpeg_row(chats: &mut Section, locale: Locale) {
    let title = translated(locale, "Play videos with FFmpeg");
    let gpu = translated(locale, "Decode on the graphics card");
    if let Some(tools) = crate::ffmpeg::tools() {
        chats.toggle(
            title,
            translated(
                locale,
                "Plays HEVC, AV1, VP9 and 10-bit H.264 videos, and HE-AAC, Opus or AC-3 sound, inside the chat with the FFmpeg installed on this computer. Videos it cannot read use the built-in player.",
            ),
            |settings| &mut settings.ffmpeg_video,
        );
        match crate::ffmpeg::accel(&tools) {
            Some(accel) => {
                const USES: &str = crate::i18n::n_(
                    "Decodes videos with {method} when it can, and on the processor otherwise. Lighter on high-resolution HEVC and AV1.",
                );
                chats.toggle_when(
                    gpu,
                    Text {
                        shown: crate::i18n::gettext(locale, USES)
                            .replace("{method}", accel.name())
                            .into(),
                        source: USES.replace("{method}", accel.name()).into(),
                    },
                    |settings| &mut settings.ffmpeg_gpu,
                    |settings| settings.ffmpeg_video,
                );
            }
            None => chats.unavailable(
                gpu,
                translated(
                    locale,
                    "No graphics-card decoding (NVDEC, VAAPI or Vulkan) was found for FFmpeg on this computer, so videos decode on the processor.",
                ),
            ),
        }
        chats.indent_last();
        return;
    }
    let description = if crate::ffmpeg::sandboxed() {
        translated(
            locale,
            "The Flatpak version cannot use the FFmpeg installed on the computer. Videos the built-in player cannot read open in the system player.",
        )
    } else {
        const MISSING: &str = crate::i18n::n_(
            "FFmpeg was not found. With it, HEVC, AV1, VP9 and 10-bit H.264 videos, and HE-AAC, Opus or AC-3 sound, play inside the chat instead of in the system player. Install it and this option turns on:",
        );
        const FEDORA: &str =
            crate::i18n::n_("Enable RPM Fusion first: Fedora's own ffmpeg-free leaves codecs out.");
        const OTHER: &str = crate::i18n::n_("install the ffmpeg package of your distribution.");
        let install = crate::ffmpeg::install();
        let command = install.map_or_else(
            || crate::i18n::gettext(locale, OTHER).into_owned(),
            |install| install.command().to_owned(),
        );
        let mut shown = format!("{} {command}", crate::i18n::gettext(locale, MISSING));
        let mut source = format!("{MISSING} {command}");
        if install == Some(crate::ffmpeg::Install::Dnf) {
            shown = format!("{shown}\n{}", crate::i18n::gettext(locale, FEDORA));
            source = format!("{source} {FEDORA}");
        }
        Text {
            shown: shown.into(),
            source: source.into(),
        }
    };
    chats.unavailable(title, description);
    chats.unavailable(gpu, translated(locale, "Needs FFmpeg."));
    chats.indent_last();
}

/// Playing videos through Windows' own decoders: on by default, and naming
/// the free Microsoft Store extensions this computer still lacks.
#[cfg(windows)]
fn windows_video_row(chats: &mut Section, locale: Locale) {
    let title = translated(locale, "Play videos with the Windows decoders");
    if !crate::media_foundation::available() {
        chats.unavailable(
            title,
            translated(
                locale,
                "Windows' media components are missing. On N editions of Windows, add the Media Feature Pack under Settings › Apps › Optional features. Videos the built-in player cannot read open in the system player.",
            ),
        );
        return;
    }
    const PLAYS: &str = crate::i18n::n_(
        "Plays H.264 videos of every profile, and HE-AAC or AC-3 sound, inside the chat with the decoders built into Windows. Videos they cannot read use the built-in player.",
    );
    const MORE: &str =
        crate::i18n::n_("For HEVC, VP9 or AV1 videos, install from the Microsoft Store:");
    let codecs = crate::media_foundation::codecs();
    let missing: Vec<&'static str> = [
        (!codecs.hevc).then_some(crate::i18n::n_(
            "HEVC Video Extensions from Device Manufacturer",
        )),
        (!codecs.vp9).then_some(crate::i18n::n_("VP9 Video Extensions")),
        (!codecs.av1).then_some(crate::i18n::n_("AV1 Video Extension")),
    ]
    .into_iter()
    .flatten()
    .collect();
    let mut shown = crate::i18n::gettext(locale, PLAYS).into_owned();
    let mut source = PLAYS.to_owned();
    if !missing.is_empty() {
        let names: Vec<String> = missing
            .iter()
            .map(|name| crate::i18n::gettext(locale, name).into_owned())
            .collect();
        shown = format!(
            "{shown}\n{} {}.",
            crate::i18n::gettext(locale, MORE),
            names.join(", ")
        );
        source = format!("{source} {MORE} {}.", missing.join(", "));
    }
    chats.toggle(
        title,
        Text {
            shown: shown.into(),
            source: source.into(),
        },
        |settings| &mut settings.ffmpeg_video,
    );
}

/// The website's page on writing a theme.
const THEMES_GUIDE: &str = "https://zapfast.rocks/themes/";

/// The interface font menu: Inter, then the families installed here.
fn font_picker(ui: &mut egui::Ui, app: &mut App) {
    use crate::settings::FontChoice;
    let palette = app.palette;
    let selected = app.settings.font.clone();
    let response = egui::ComboBox::from_id_salt("interface_font")
        .selected_text(selected.label())
        .width(200.0_f32.min(ui.available_width()))
        .show_ui(ui, |ui| {
            let choices = std::iter::once(FontChoice::Inter).chain(
                crate::fonts::installed()
                    .iter()
                    .map(|family| FontChoice::for_family(family)),
            );
            for choice in choices {
                if theme_option(ui, &palette, &choice.label(), selected == choice) {
                    app.actions.push(Action::SetFont(choice));
                }
            }
        });
    theme::reveal_focus(&response.response);
}

/// The interface language menu.
fn language_picker(ui: &mut egui::Ui, app: &mut App) {
    let palette = app.palette;
    let selected = app.settings.interface_language;
    let label = match selected {
        Some(locale) => locale.label().to_owned(),
        None => crate::i18n::gettext(app.locale, "Auto").into_owned(),
    };
    let response = egui::ComboBox::from_id_salt("interface_language")
        .selected_text(label)
        .width(200.0_f32.min(ui.available_width()))
        .show_ui(ui, |ui| {
            if theme_option(
                ui,
                &palette,
                crate::i18n::gettext(app.locale, "Auto").as_ref(),
                selected.is_none(),
            ) {
                app.actions.push(Action::SetInterfaceLanguage(None));
            }
            for locale in Locale::ALL {
                if theme_option(ui, &palette, locale.label(), selected == Some(locale)) {
                    app.actions.push(Action::SetInterfaceLanguage(Some(locale)));
                }
            }
        });
    theme::reveal_focus(&response.response);
}

/// Wallpaper colour picker and live preview.
pub fn wallpaper_show(app: &mut App, ui: &mut egui::Ui) {
    if theme::chrome_in_headers(ui.ctx()) {
        super::banner(app, ui);
    }
    let palette = app.palette;
    let body_height = ui.available_height().max(0.0);
    ui.with_layout(
        Layout::left_to_right(Align::Min).with_main_align(Align::Min),
        |ui| {
            const HEADER_HEIGHT: f32 = 52.0;
            const MIN_PREVIEW_WIDTH: f32 = 180.0;
            let total_width = ui.available_width();
            let left_width = (total_width * 0.42)
                .clamp(220.0, 520.0)
                .min((total_width - MIN_PREVIEW_WIDTH).max(0.0));
            let palette_width = (left_width - 40.0).max(0.0);
            let preview_width = (total_width - left_width).max(0.0);
            ui.allocate_ui_with_layout(
                vec2(left_width, body_height),
                Layout::top_down(Align::Min).with_main_align(Align::Min),
                |ui| {
                    let section = ui.max_rect();
                    let header = Rect::from_min_size(
                        section.left_top(),
                        vec2(left_width, HEADER_HEIGHT),
                    );
                    ui.painter().rect_filled(header, 0.0, palette.panel);
                    ui.scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(header)
                            .layout(
                                Layout::left_to_right(Align::Center)
                                    .with_main_align(Align::Min),
                            ),
                        |ui| {
                            ui.add_space(24.0);
                            if theme::icon_button(
                                ui,
                                Icon::ArrowLeft,
                                20.0,
                                palette.secondary,
                                palette.text,
                                tr("Back to settings"),
                            )
                            .clicked()
                            {
                                app.actions.push(Action::Open(Page::Settings));
                            }
                            theme::text(ui, tr("Set chat wallpaper"), theme::bold(18.0), palette.text);
                        },
                    );

                    let palette_rect = Rect::from_min_size(
                        pos2(section.left() + 20.0, header.bottom() + 20.0),
                        vec2(palette_width, (body_height - HEADER_HEIGHT - 20.0).max(0.0)),
                    );
                    ui.scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(palette_rect)
                            .layout(Layout::top_down(Align::Min).with_main_align(Align::Min)),
                        |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("wallpaper-palette")
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.allocate_ui_with_layout(
                                        vec2(palette_width, 28.0),
                                        Layout::top_down(Align::Center),
                                        |ui| {
                                            let mut doodles = app.settings.show_wallpaper;
                                            let checkbox = ui.checkbox(
                                                &mut doodles,
                                                crate::i18n::gettext(app.locale, "Add doodles"),
                                            );
                                            checkbox.on_hover_text(crate::i18n::gettext(
                                                app.locale,
                                                "Show the default doodles over the selected colour.",
                                            ));
                                            if doodles != app.settings.show_wallpaper {
                                                app.actions.push(Action::SetWallpaperDoodles(doodles));
                                            }
                                        },
                                    );
                                    ui.add_space(12.0);
                                    image_buttons(app, ui, palette_width);
                                    ui.add_space(18.0);
                                    let button_width = 80.0;
                                    let item_spacing = ui.spacing().item_spacing.x;
                                    let columns = ((palette_width + item_spacing)
                                        / (button_width + item_spacing))
                                        .floor()
                                        .max(1.0)
                                        as usize;
                                    let grid_width = button_width * columns as f32
                                        + item_spacing * columns.saturating_sub(1) as f32;
                                    ui.horizontal(|ui| {
                                        ui.add_space((palette_width - grid_width).max(0.0) / 2.0);
                                        ui.horizontal_wrapped(|ui| {
                                            let selected =
                                                app.settings.wallpaper_color_for(palette.dark);
                                            for color in WallpaperColor::choices(palette.dark) {
                                                if wallpaper_color_button(
                                                    ui,
                                                    &palette,
                                                    app.locale,
                                                    *color,
                                                    selected,
                                                ) {
                                                    app.actions.push(Action::SetWallpaperColor(*color));
                                                }
                                            }
                                        });
                                    });
                                });
                        },
                    );
                },
            );
            let divider_x = ui.cursor().left();
            let divider_top = ui.cursor().top();
            ui.allocate_ui_with_layout(
                vec2(preview_width, body_height),
                Layout::top_down(Align::Min).with_main_align(Align::Min),
                |ui| {
                    let section = ui.max_rect();
                    let header = Rect::from_min_size(
                        section.left_top(),
                        vec2(preview_width, HEADER_HEIGHT),
                    );
                    ui.painter().rect_filled(header, 0.0, palette.panel);
                    ui.painter().text(
                        header.center(),
                        egui::Align2::CENTER_CENTER,
                        tr("Wallpaper preview"),
                        theme::bold(18.0),
                        palette.text,
                    );
                    let preview = Rect::from_min_size(
                        header.left_bottom(),
                        vec2(preview_width, (body_height - HEADER_HEIGHT).max(0.0)),
                    );
                    // The same look the chat draws, image and theme colour included.
                    wallpaper::paint_rect(ui, preview, &app.wallpaper());
                },
            );
            ui.painter().line_segment(
                [
                    pos2(divider_x, divider_top),
                    pos2(divider_x, divider_top + body_height),
                ],
                Stroke::new(1.0, palette.outline),
            );
        },
    );
}

/// "Choose image…", and "Remove image" while one is set, centred over the
/// colours. An image replaces the colour and doodles in the chat.
fn image_buttons(app: &mut App, ui: &mut egui::Ui, width: f32) {
    let palette = app.palette;
    let choose = crate::i18n::gettext(app.locale, "Choose image…");
    let remove = crate::i18n::gettext(app.locale, "Remove image");
    let has_image = app.account().settings.wallpaper_image.is_some();
    let spacing = ui.spacing().item_spacing.x;
    let mut row_width = theme::soft_button_width(ui, &choose, true);
    if has_image {
        row_width += spacing + theme::soft_button_width(ui, &remove, true);
    }
    ui.allocate_ui_with_layout(
        vec2(width, 32.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add_space(((width - row_width) / 2.0).max(0.0));
            if theme::soft_button(ui, &palette, Some(Icon::Image), &choose, false).clicked() {
                app.actions.push(Action::PickWallpaperImage);
            }
            if has_image
                && theme::soft_button(ui, &palette, Some(Icon::Trash), &remove, false).clicked()
            {
                app.actions.push(Action::RemoveWallpaperImage);
            }
        },
    );
}

/// A wallpaper colour's name in the interface language.
fn wallpaper_label(locale: Locale, color: WallpaperColor) -> String {
    match color {
        WallpaperColor::Theme => {
            crate::i18n::pgettext(locale, "wallpaper colour", "Theme").into_owned()
        }
        color => tr(color.label()).to_owned(),
    }
}

fn wallpaper_color_button(
    ui: &mut egui::Ui,
    palette: &Palette,
    locale: Locale,
    color: WallpaperColor,
    selected: WallpaperColor,
) -> bool {
    let fill = color.color32(palette);
    let label = wallpaper_label(locale, color);
    // Theme follows the palette, so its swatch names itself.
    let text = if color == WallpaperColor::Theme {
        egui::RichText::new(label.as_str())
            .font(theme::medium(13.0))
            .color(palette.text)
    } else {
        egui::RichText::new(" ")
    };
    let button = egui::Button::new(text)
        .min_size(Vec2::splat(80.0))
        .fill(fill)
        .stroke(if color == selected {
            Stroke::new(4.0, fill.gamma_multiply(0.5))
        } else if color == WallpaperColor::Theme {
            // Otherwise the swatch vanishes into a panel of the same colour.
            Stroke::new(1.0, palette.outline)
        } else {
            Stroke::NONE
        })
        .corner_radius(CornerRadius::ZERO);
    let response = ui.add(button).on_hover_text(label.as_str());
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Button,
            ui.is_enabled(),
            color == selected,
            label.as_str(),
        )
    });
    response.clicked()
}

/// The space this account's media cache takes, split by kind, with the
/// button that empties it.
fn storage_usage(ui: &mut egui::Ui, app: &mut App) {
    let palette = app.palette;
    let locale = app.locale;
    let stats = app.storage_stats.unwrap_or_default();
    let measured = app.storage_stats.is_some();
    let total = stats.bytes_total();
    ui.horizontal(|ui| {
        theme::text(
            ui,
            crate::i18n::gettext(locale, "Storage used"),
            theme::medium(14.0),
            palette.text,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let clearing = app.storage_clearing;
            let label = crate::i18n::gettext(locale, "Clear…");
            let clear = ui
                .add_enabled_ui(measured && total > 0 && !clearing, |ui| {
                    theme::soft_button(ui, &palette, Some(Icon::Trash), &label, false)
                })
                .inner;
            if clear.clicked() {
                let id = app.account().id.clone();
                app.actions
                    .push(Action::ShowDialog(Dialog::ConfirmClearMediaCache(id)));
            }
            // A reading that never arrived shows no size rather than zero.
            if measured {
                theme::text(
                    ui,
                    crate::util::bytes(total),
                    theme::semibold(14.0),
                    palette.text,
                );
            }
        });
    });
    ui.add_space(2.0);
    // Each number has a cache of its own: say whose this is.
    let account = app.account().display_label(locale);
    let hint = widgets::line(
        ui,
        &crate::i18n::gettext(
            locale,
            "Photos, videos, stickers and files {account} downloaded to this computer. Clearing them keeps your messages; attachments download again when you open them.",
        )
        .replace("{account}", &account),
        theme::regular(12.5),
        palette.secondary,
        ui.available_width(),
        usize::MAX,
    );
    let (rect, _) = ui.allocate_exact_size(hint.size(), Sense::hover());
    if ui.is_rect_visible(rect) {
        hint.paint(ui, rect.min, palette.secondary);
    }
    if !measured {
        return;
    }
    ui.add_space(10.0);
    // Other only shows when there is something in it.
    for (label, count, bytes, always) in [
        (
            crate::i18n::gettext(locale, "Images"),
            stats.images,
            stats.image_bytes,
            true,
        ),
        (
            crate::i18n::gettext(locale, "Videos and GIFs"),
            stats.videos,
            stats.video_bytes,
            true,
        ),
        (
            crate::i18n::gettext(locale, "Stickers"),
            stats.stickers,
            stats.sticker_bytes,
            true,
        ),
        (
            crate::i18n::gettext(locale, "Other"),
            stats.other,
            stats.other_bytes,
            false,
        ),
    ] {
        if always || count > 0 {
            storage_bar_row(ui, &palette, &label, count, bytes, total);
        }
    }
}

/// One labelled bar: the kind, how many files and how much they weigh, and
/// the share of the total they take.
fn storage_bar_row(
    ui: &mut egui::Ui,
    palette: &Palette,
    label: &str,
    count: u64,
    bytes: u64,
    total: u64,
) {
    ui.horizontal(|ui| {
        theme::text(ui, label, theme::medium(14.0), palette.text);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            theme::text(
                ui,
                format!("{count} · {}", crate::util::bytes(bytes)),
                theme::regular(12.5),
                palette.secondary,
            );
        });
    });
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter()
            .rect_filled(rect, rect.height() / 2.0, palette.outline);
        let width = crate::model::StorageStats::bar_width(bytes, total, rect.width());
        if width > 0.5 {
            ui.painter().rect_filled(
                Rect::from_min_size(rect.min, vec2(width, rect.height())),
                rect.height() / 2.0,
                palette.accent,
            );
        }
    }
    ui.add_space(8.0);
}

/// A titled group of settings on a rounded card.
fn section(
    ui: &mut egui::Ui,
    palette: &Palette,
    title: &str,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    ui.add_space(12.0);
    theme::text(ui, title, theme::bold(18.0), palette.text);
    ui.add_space(8.0);
    Frame::new()
        .fill(theme::blend(palette.panel, palette.surface, 0.5))
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(CornerRadius::same(theme::RADIUS + 2))
        // Every row ends with its own gap, so the bottom margin is smaller.
        .inner_margin(Margin {
            left: 20,
            right: 20,
            top: 16,
            bottom: 6,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
    ui.add_space(8.0);
}

/// Our WhatsApp profile, which can be edited in place, and unlinking.
fn account(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let name = app.me_name.clone().unwrap_or_default();
    let me = app.me.clone().unwrap_or_default();
    let phone = crate::model::phone_of(&me)
        .map(crate::util::phone)
        .unwrap_or_else(|| me.clone());
    // The name and About being edited; `None` while not editing.
    let draft_id = ui.scope_id().with("profile_draft");
    let mut draft: Option<(String, String)> = ui.data_mut(|data| data.get_temp(draft_id));
    let mut submitted = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 14.0;
        let picture = app.avatar_full(&me).or_else(|| app.avatar(&me));
        let change_picture = crate::i18n::gettext(app.locale, "Change profile picture");
        if widgets::clickable_avatar(
            ui,
            &palette,
            &name,
            &me,
            56.0,
            picture.as_deref(),
            &change_picture,
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(change_picture.as_ref())
        .clicked()
        {
            app.actions.push(Action::PickProfilePicture);
        }
        ui.vertical(|ui| {
            ui.set_width((ui.available_width() - 290.0).max(160.0));
            if let Some((draft_name, draft_about)) = &mut draft {
                submitted |= profile_field(
                    ui,
                    &palette,
                    draft_name,
                    &crate::i18n::gettext(app.locale, "Your name"),
                    25,
                );
                ui.add_space(6.0);
                submitted |= profile_field(
                    ui,
                    &palette,
                    draft_about,
                    &crate::i18n::pgettext(app.locale, "profile", "About"),
                    139,
                );
                return;
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let shown = if name.is_empty() {
                    crate::i18n::gettext(app.locale, "Linked device")
                } else {
                    name.clone().into()
                };
                theme::text(ui, shown, theme::semibold(16.0), palette.text);
                if theme::icon_button(
                    ui,
                    Icon::Pencil,
                    15.0,
                    palette.secondary,
                    palette.text,
                    &crate::i18n::gettext(app.locale, "Edit your name and About"),
                )
                .clicked()
                {
                    draft = Some((name.clone(), app.me_about.clone().unwrap_or_default()));
                }
            });
            theme::text(ui, &phone, theme::regular(13.0), palette.secondary);
            if let Some(about) = &app.me_about {
                theme::paragraph(ui, about, theme::regular(13.0), palette.secondary);
            }
        });
        // Stacked at the card's right edge: adding on top, unlinking below.
        ui.with_layout(Layout::top_down(Align::Max), |ui| {
            if theme::soft_button(
                ui,
                &palette,
                Some(Icon::Plus),
                &crate::i18n::gettext(app.locale, "Add account"),
                false,
            )
            .clicked()
            {
                app.actions.push(Action::AddAccount);
            }
            // With other numbers here, unlinking this one also takes it off
            // the switcher; the last one stays, waiting to be linked again.
            if app.has_several_accounts() {
                if theme::soft_button(
                    ui,
                    &palette,
                    Some(Icon::LogOut),
                    &crate::i18n::gettext(app.locale, "Remove this account"),
                    false,
                )
                .clicked()
                {
                    let id = app.account().id.clone();
                    app.actions
                        .push(Action::ShowDialog(Dialog::ConfirmRemoveAccount(id)));
                }
            } else if theme::soft_button(
                ui,
                &palette,
                Some(Icon::LogOut),
                &crate::i18n::gettext(app.locale, "Unlink this computer"),
                false,
            )
            .clicked()
            {
                app.actions.push(Action::ShowDialog(Dialog::ConfirmUnlink));
            }
        });
    });
    if let Some((draft_name, draft_about)) = &draft {
        ui.add_space(10.0);
        let mut done = false;
        ui.horizontal(|ui| {
            ui.add_space(56.0 + 14.0);
            let name = draft_name.trim();
            let about = draft_about.trim();
            let changed_name =
                (!name.is_empty() && app.me_name.as_deref() != Some(name)).then(|| name.to_owned());
            let changed_about =
                (app.me_about.as_deref().unwrap_or_default() != about).then(|| about.to_owned());
            let save = crate::i18n::gettext(app.locale, "Save");
            if theme::pill_button(ui, &palette, &save, true).clicked() || submitted {
                if changed_name.is_some() || changed_about.is_some() {
                    app.actions.push(Action::SetProfile {
                        name: changed_name,
                        about: changed_about,
                    });
                }
                done = true;
            }
            let cancel = crate::i18n::gettext(app.locale, "Cancel");
            if theme::pill_button(ui, &palette, &cancel, false).clicked() {
                done = true;
            }
        });
        if done {
            draft = None;
        }
    }
    ui.add_space(10.0);
    ui.data_mut(|data| {
        if let Some(draft) = draft {
            data.insert_temp(draft_id, draft);
        } else {
            data.remove::<(String, String)>(draft_id);
        }
    });
}

/// A single-line profile text field with its caption above it. Returns
/// whether Enter submitted it.
fn profile_field(
    ui: &mut egui::Ui,
    palette: &Palette,
    value: &mut String,
    label: &str,
    limit: usize,
) -> bool {
    theme::text(ui, label, theme::medium(12.5), palette.secondary);
    let response = ui.add(
        widgets::one_line(value)
            .font(theme::regular(14.0))
            .text_color(palette.text)
            .char_limit(limit)
            .desired_width(ui.available_width()),
    );
    response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter))
}

/// The version, links to more about ZapFast, and who made it.
fn about(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 14.0;
        let (logo, _) = ui.allocate_exact_size(Vec2::splat(44.0), egui::Sense::hover());
        theme::mark(ui, logo.center(), 44.0);
        ui.vertical(|ui| {
            theme::text(
                ui,
                format!("ZapFast {}", env!("CARGO_PKG_VERSION")),
                theme::semibold(16.0),
                palette.text,
            );
            theme::paragraph(
                ui,
                crate::i18n::gettext(
                    app.locale,
                    "A native WhatsApp client built with Rust, egui, and whatsapp-rust.",
                ),
                theme::regular(13.0),
                palette.secondary,
            );
        });
    });
    ui.add_space(12.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        if let Some(update) = &app.update {
            let label = crate::i18n::gettext(app.locale, "Update to {version}")
                .replace("{version}", &update.version);
            if theme::soft_button(ui, &palette, Some(Icon::Download), &label, false).clicked() {
                app.actions.push(Action::ShowUpdate);
            }
        }
        if theme::soft_button(
            ui,
            &palette,
            Some(Icon::Keyboard),
            &crate::i18n::gettext(app.locale, "Keyboard shortcuts"),
            false,
        )
        .clicked()
        {
            app.actions.push(Action::ShowDialog(Dialog::Shortcuts));
        }
        if theme::soft_button(
            ui,
            &palette,
            Some(Icon::Info),
            &crate::i18n::gettext(app.locale, "About"),
            false,
        )
        .clicked()
        {
            app.actions.push(Action::ShowDialog(Dialog::About));
        }
        if theme::soft_button(
            ui,
            &palette,
            Some(Icon::ExternalLink),
            &crate::i18n::gettext(app.locale, "Source code"),
            false,
        )
        .clicked()
        {
            app.actions
                .push(Action::OpenUrl(env!("CARGO_PKG_REPOSITORY").to_owned()));
        }
    });
    ui.add_space(14.0);
    if let Some(url) = widgets::credit(ui, &palette, app.locale) {
        app.actions.push(Action::OpenUrl(url.to_owned()));
    }
}

/// The Custom title bar switch. Turning it over replaces the window, so it
/// goes through its action rather than straight into the settings.
fn custom_titlebar_switch(ui: &mut egui::Ui, app: &mut App) {
    let palette = app.palette;
    let label = crate::i18n::gettext(app.locale, "Custom title bar");
    let mut value = app.settings.custom_titlebar;
    let response = widgets::switch(ui, &palette, &mut value);
    theme::reveal_focus(&response);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), value, &label)
    });
    if response.changed() {
        app.actions.push(Action::SetCustomTitlebar(value));
    }
}

/// The Tray icon setting's three buttons, side by side where they fit and
/// one under another where long labels leave no room.
fn tray_icon_choice(ui: &mut egui::Ui, app: &mut App) {
    use crate::settings::TrayIcon;
    const GAP: f32 = 6.0;
    let palette = app.palette;
    let locale = app.locale;
    let choices = [
        (
            TrayIcon::Colour,
            crate::i18n::pgettext(locale, "tray icon", "Colour"),
        ),
        (
            TrayIcon::White,
            crate::i18n::pgettext(locale, "tray icon", "White"),
        ),
        (
            TrayIcon::Black,
            crate::i18n::pgettext(locale, "tray icon", "Black"),
        ),
    ];
    let width = choices
        .iter()
        .map(|(_, label)| theme::soft_button_width(ui, label, false))
        .sum::<f32>()
        + GAP * (choices.len() - 1) as f32;
    let mut choose = |ui: &mut egui::Ui, icon: TrayIcon, label: &str| {
        let chosen = app.settings.tray_icon == icon;
        if theme::soft_button(ui, &palette, None, label, chosen).clicked() && !chosen {
            app.settings.tray_icon = icon;
            app.actions.push(Action::SettingsChanged);
        }
    };
    if ui.available_width() >= width {
        ui.spacing_mut().item_spacing.x = GAP;
        // The row is laid out right to left, so the last choice goes first.
        for (icon, label) in choices.iter().rev() {
            choose(ui, *icon, label);
        }
    } else {
        ui.with_layout(Layout::top_down(Align::Max), |ui| {
            ui.spacing_mut().item_spacing.y = GAP;
            for (icon, label) in &choices {
                choose(ui, *icon, label);
            }
        });
    }
}

fn toggle(
    ui: &mut egui::Ui,
    app: &mut App,
    label: &str,
    description: &str,
    field: impl Fn(&mut crate::settings::Settings) -> &mut bool,
) {
    let mut value = *field(&mut app.settings);
    if switch_row(ui, app, label, description, &mut value) {
        *field(&mut app.settings) = value;
        app.actions.push(Action::SettingsChanged);
    }
}

/// A titled switch, dimmed when the row is disabled. Returns whether it was
/// flipped.
fn switch_row(
    ui: &mut egui::Ui,
    app: &App,
    label: &str,
    description: &str,
    value: &mut bool,
) -> bool {
    let mut palette = app.palette;
    if !ui.is_enabled() {
        palette.text = palette.dim;
        palette.secondary = palette.dim;
        palette.accent = palette.dim;
        palette.surface_active = palette.surface;
    }
    let mut changed = false;
    widgets::setting_row(ui, &palette, label, description, 56.0, |ui| {
        let response = widgets::switch(ui, &palette, value);
        theme::reveal_focus(&response);
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), *value, label)
        });
        changed = response.changed();
    });
    changed
}

fn account_toggle(
    ui: &mut egui::Ui,
    app: &mut App,
    label: &str,
    description: &str,
    field: impl Fn(&mut crate::settings::AccountSettings) -> &mut bool,
) {
    let mut value = *field(&mut app.account_mut().settings);
    if switch_row(ui, app, label, description, &mut value) {
        *field(&mut app.account_mut().settings) = value;
        app.account_mut().mark_settings_dirty();
    }
}

/// Title and description of the sound for new messages or for mentions and
/// replies to us, as Pidgin plays one sound for messages and alerts when a
/// chat says your name.
fn sound_text(locale: Locale, mention: bool) -> (Text, Text) {
    if mention {
        (
            translated(locale, "Mention sound"),
            translated(locale, "When a group mentions you or replies to you."),
        )
    } else {
        (translated(locale, "Message sound"), Text::default())
    }
}

/// The sound menu, with a button that plays the current choice.
fn sound_control(ui: &mut egui::Ui, app: &mut App, mention: bool) {
    use crate::i18n::{gettext, pgettext};
    use crate::settings::NotificationSound;
    let palette = app.palette;
    let locale = app.locale;
    let current = if mention {
        app.settings.mention_sound.clone()
    } else {
        app.settings.message_sound.clone()
    };
    let choices = [
        (NotificationSound::Receive, "Pidgin".into()),
        (NotificationSound::Alert, gettext(locale, "Pidgin alert")),
        (NotificationSound::System, gettext(locale, "System default")),
        // Translators: no notification sound.
        (NotificationSound::None, pgettext(locale, "sound", "None")),
    ];
    let selected = match &current {
        NotificationSound::Custom(path) => path.file_name().map_or_else(
            || tr("Custom").to_owned(),
            |name| name.to_string_lossy().into_owned(),
        ),
        sound => choices
            .iter()
            .find(|(choice, _)| choice == sound)
            .map(|(_, name)| name.to_string())
            .unwrap_or_default(),
    };
    if !matches!(current, NotificationSound::System | NotificationSound::None)
        && theme::icon_button(
            ui,
            Icon::Play,
            16.0,
            palette.secondary,
            palette.text,
            &gettext(locale, "Play"),
        )
        .clicked()
    {
        app.actions.push(Action::PreviewSound(current.clone()));
    }
    let response = egui::ComboBox::from_id_salt(("notification-sound", mention))
        .selected_text(selected)
        .width(170.0_f32.min(ui.available_width()))
        .show_ui(ui, |ui| {
            for (sound, name) in choices {
                if ui.selectable_label(current == sound, name).clicked() {
                    app.actions
                        .push(Action::SetNotificationSound { mention, sound });
                }
            }
            if ui
                .selectable_label(false, gettext(locale, "Choose a file…"))
                .clicked()
            {
                app.actions.push(Action::PickNotificationSound { mention });
            }
        });
    theme::reveal_focus(&response.response);
}

/// One account privacy category's picker: what the phone holds, and the
/// values it takes. While a write is in flight it is disabled, so a second
/// pick cannot race the first.
fn privacy_control(ui: &mut egui::Ui, app: &mut App, kind: PrivacyKind) {
    let palette = app.palette;
    let current = app.account_privacy.get(kind);
    let locale = app.locale;
    let selected = current.map_or(Cow::Borrowed("\u{2014}"), |choice| choice.label(locale));
    let pending = app.account_privacy.pending(kind);
    ui.add_enabled_ui(!pending, |ui| {
        ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
            let salt = format!("privacy_{}", kind.wire_name());
            let response = egui::ComboBox::from_id_salt(salt)
                .selected_text(" ")
                .width(220.0_f32.min(ui.available_width()))
                .show_ui(ui, |ui| {
                    for choice in kind.choices() {
                        if theme_option(
                            ui,
                            &palette,
                            &choice.label(locale),
                            current == Some(*choice),
                        ) {
                            app.actions.push(Action::SetAccountPrivacy {
                                kind,
                                choice: *choice,
                            });
                        }
                    }
                });
            theme::reveal_focus(&response.response);
            let rect = response.response.rect;
            let text = widgets::line(
                ui,
                &selected,
                theme::regular(14.0),
                palette.text,
                rect.width() - 36.0,
                1,
            );
            text.paint(
                ui,
                egui::pos2(rect.left() + 8.0, rect.center().y - text.size().y / 2.0),
                palette.text,
            );
            response.response.widget_info(|| {
                let mut info = egui::WidgetInfo::labeled(
                    egui::Role::ComboBox,
                    ui.is_enabled(),
                    kind.label(locale),
                );
                info.current_text_value = Some(selected.to_string());
                info
            });
        });
    });
}

/// The devices of one kind the machine reports, as `(id, name)`.
fn listed_devices(app: &App, kind: DeviceKind) -> Vec<(String, String)> {
    let list = &app.call_devices;
    match kind {
        DeviceKind::Microphone => list
            .microphones
            .iter()
            .map(|device| (device.id.clone(), device.label.clone()))
            .collect(),
        DeviceKind::Speaker => list
            .speakers
            .iter()
            .map(|device| (device.id.clone(), device.label.clone()))
            .collect(),
        DeviceKind::Camera => list
            .cameras
            .iter()
            .map(|device| (device.id.clone(), device.label.clone()))
            .collect(),
    }
}

/// What a device picker shows for the current choice: the device's name, the
/// default, or, for a device that is not plugged in now, the name saved when
/// it was picked or last seen (its id, for a choice saved before names were)
/// and that it is not connected.
fn device_label(
    locale: Locale,
    devices: &crate::settings::DevicePreferences,
    kind: DeviceKind,
    listed: &[(String, String)],
) -> String {
    let Some(id) = devices.get(kind) else {
        return default_device_label(locale, kind);
    };
    if let Some((_, name)) = listed.iter().find(|(known, _)| known == id) {
        return name.clone();
    }
    let saved = devices.name(kind).unwrap_or(id).to_owned();
    // An empty list means discovery has not answered yet, not that nothing is
    // plugged in.
    if listed.is_empty() {
        return saved;
    }
    format!(
        "{saved} ({})",
        crate::i18n::gettext(locale, "not connected")
    )
}

/// The picker's first entry: the system default for sound, the first camera
/// for video, since a camera has no system default.
fn default_device_label(locale: Locale, kind: DeviceKind) -> String {
    match kind {
        DeviceKind::Camera => crate::i18n::gettext(locale, "First camera").into_owned(),
        DeviceKind::Microphone | DeviceKind::Speaker => {
            crate::i18n::gettext(locale, "System default").into_owned()
        }
    }
}

/// A picker for the microphone, speaker or camera every recording, sound and
/// call uses, from the devices the machine reports.
fn device_picker(ui: &mut egui::Ui, app: &mut App, kind: DeviceKind) {
    let palette = app.palette;
    let listed = listed_devices(app, kind);
    let current = app.settings.devices.get(kind).map(str::to_owned);
    let salt = match kind {
        DeviceKind::Microphone => "settings-microphone",
        DeviceKind::Speaker => "settings-speaker",
        DeviceKind::Camera => "settings-camera",
    };
    let response = egui::ComboBox::from_id_salt(salt)
        .selected_text(device_label(
            app.locale,
            &app.settings.devices,
            kind,
            &listed,
        ))
        .width(240.0_f32.min(ui.available_width()))
        .truncate()
        .show_ui(ui, |ui| {
            let default = default_device_label(app.locale, kind);
            if theme_option(ui, &palette, &default, current.is_none()) {
                app.actions.push(Action::SetPreferredDevice(kind, None));
            }
            for (id, name) in &listed {
                if theme_option(ui, &palette, name, current.as_deref() == Some(id.as_str())) {
                    app.actions
                        .push(Action::SetPreferredDevice(kind, Some(id.clone())));
                }
            }
        });
    theme::reveal_focus(&response.response);
}

/// Theme filenames can contain emoji, so paint them through the shared line renderer.
fn theme_option(ui: &mut egui::Ui, palette: &theme::Palette, text: &str, selected: bool) -> bool {
    let response = ui.add(
        egui::Button::selectable(selected, " ").min_size(egui::vec2(ui.available_width(), 28.0)),
    );
    let rect = response.rect;
    let line = widgets::line(
        ui,
        text,
        theme::regular(14.0),
        palette.text,
        rect.width() - 16.0,
        1,
    );
    if ui.is_rect_visible(rect) {
        line.paint(
            ui,
            egui::pos2(rect.left() + 8.0, rect.center().y - line.size().y / 2.0),
            palette.text,
        );
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, text)
    });
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picked device that is not plugged in shows the name saved for it,
    /// or its id when it was picked before names were saved; one that is
    /// listed shows its name now, and before the list arrives nothing is
    /// called unplugged.
    #[test]
    fn an_unplugged_device_is_shown_by_its_saved_name() {
        let locale = Locale::English;
        let listed = vec![("0".to_owned(), "Integrated Camera".to_owned())];
        let mut devices = crate::settings::DevicePreferences {
            camera: Some("usb-webcam".into()),
            camera_name: Some("USB Webcam".into()),
            ..Default::default()
        };
        assert_eq!(
            device_label(locale, &devices, DeviceKind::Camera, &listed),
            "USB Webcam (not connected)"
        );
        assert_eq!(
            device_label(locale, &devices, DeviceKind::Camera, &[]),
            "USB Webcam"
        );
        devices.camera_name = None;
        assert_eq!(
            device_label(locale, &devices, DeviceKind::Camera, &listed),
            "usb-webcam (not connected)"
        );
        devices.camera = Some("0".into());
        assert_eq!(
            device_label(locale, &devices, DeviceKind::Camera, &listed),
            "Integrated Camera"
        );
    }

    fn titles(section: Section, filter: &Filter) -> Vec<String> {
        let (_, rows) = section.visible(filter);
        rows.into_iter()
            .map(|(row, _)| row.title.shown.into_owned())
            .collect()
    }

    fn window(locale: Locale) -> Section {
        let mut window = Section::new(translated(locale, "Notifications"));
        window.toggle("Check for updates", "Ask GitHub once a day.", |settings| {
            &mut settings.check_for_updates
        });
        let (title, description) = sound_text(locale, false);
        window.row(title, description, |_, _| {});
        window.toggle(
            translated(locale, "Play sounds for group messages"),
            "",
            |settings| &mut settings.group_sounds,
        );
        window
    }

    #[test]
    fn an_empty_search_shows_every_row() {
        let filter = Filter::new("  ");
        assert!(filter.is_empty());
        assert_eq!(window(Locale::English).visible(&filter).1.len(), 3);
    }

    #[test]
    fn the_search_matches_titles_and_descriptions_ignoring_case_and_accents() {
        let rows = |query| titles(window(Locale::English), &Filter::new(query));
        assert_eq!(
            rows("SOUND"),
            ["Message sound", "Play sounds for group messages"]
        );
        assert_eq!(rows("github"), ["Check for updates"]);
        assert!(rows("proxy").is_empty(), "an empty section is left out");
        // German folds its umlauts, so "tone" finds "Töne".
        let german = |query| titles(window(Locale::German), &Filter::new(query));
        assert_eq!(german("tone"), ["Töne für Gruppennachrichten abspielen"]);
    }

    #[test]
    fn a_translated_setting_is_found_in_english_too() {
        let german = |query| titles(window(Locale::German), &Filter::new(query));
        assert_eq!(german("Nachrichtenton"), ["Nachrichtenton"]);
        assert_eq!(german("message sound"), ["Nachrichtenton"]);
    }

    /// With several accounts linked the Theme row says each keeps its own
    /// theme, after the themes' status or the Omarchy line rather than in
    /// their place, and in English too for the search.
    #[test]
    fn the_theme_row_says_each_account_keeps_its_own_theme() {
        use fastframe_theme::Status;
        let note = "Each account keeps its own theme.";
        let loading = "Loading local themes…";
        let omarchy = "Follow system uses your Omarchy colours.";
        let german =
            |source: &'static str| crate::i18n::gettext(Locale::German, source).into_owned();

        let one = theme_detail(Locale::German, None, false, 1);
        assert!(one.shown.is_empty() && one.source.is_empty());
        let one = theme_detail(Locale::German, Some(Status::Loading), false, 1);
        assert_eq!(one.source, loading);

        let two = theme_detail(Locale::German, None, false, 2);
        assert_eq!(two.source, note);
        assert_eq!(two.shown, german(note));

        let two = theme_detail(Locale::German, Some(Status::Loading), false, 2);
        assert_eq!(two.source, format!("{loading} {note}"));
        assert_eq!(two.shown, format!("{} {}", german(loading), german(note)));

        let two = theme_detail(Locale::German, None, true, 2);
        assert_eq!(two.source, format!("{omarchy} {note}"));
        assert_eq!(two.shown, format!("{} {}", german(omarchy), german(note)));
    }

    #[test]
    fn a_matching_section_title_keeps_all_its_rows() {
        let rows = titles(window(Locale::German), &Filter::new("notifications"));
        assert_eq!(rows.len(), 3);
        let rows = titles(window(Locale::German), &Filter::new("benachrichtigungen"));
        assert_eq!(rows.len(), 3);
    }

    #[test]
    fn blocks_are_found_by_their_keywords() {
        let mut account = Section::new(translated(Locale::English, "Account"));
        account.block(
            vec![translated(Locale::English, "Unlink this computer")],
            |_, _| {},
        );
        assert_eq!(account.visible(&Filter::new("unlink")).1.len(), 1);
        let mut account = Section::new(translated(Locale::English, "Account"));
        account.block(Vec::new(), |_, _| {});
        assert!(account.visible(&Filter::new("unlink")).1.is_empty());
    }
}
