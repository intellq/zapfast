//! The left panel: the chat list.

use crate::i18n::tr;
use egui::{Align, Frame, Key, Layout, Margin, Rect, Sense, Vec2, pos2, vec2};

use crate::app::App;
use crate::backend::LinkStatus;
use crate::model::{Action, Chat, ChatFilter, Contact, Dialog, Message, Page};
use crate::theme::{self, Icon, Palette};

use super::conversation;
use super::focus::{Stop, TabStop};
use super::labels;
use super::widgets;

const PANEL: &str = "chats";

/// The edge egui lets the reader drag to resize the list, as egui names it.
/// Since egui 0.37 a panel's id hangs from the `Ui` it is shown in, so
/// [`show`] keeps the one it got for this lookup.
pub fn resize_handle_id(ctx: &egui::Context) -> egui::Id {
    ctx.data(|data| data.get_temp::<egui::Id>(resize_handle_key()))
        .unwrap_or_else(|| egui::Id::unique(PANEL).with("__resize"))
}

fn resize_handle_key() -> egui::Id {
    egui::Id::unique("chat-list-resize-handle")
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    search_keyboard(app, ui);
    let palette = app.palette;
    // Without the rail the macOS traffic lights reach over the list's header.
    let min_width = if !app.settings.rail_layout && theme::macos_chrome(ui.ctx()) {
        (theme::traffic_light_inset(ui.ctx()) + 210.0).max(280.0)
    } else {
        260.0
    };
    let panel = egui::Panel::left(PANEL)
        .resizable(true)
        .default_size(app.settings.sidebar_width)
        .size_range(min_width..=520.0)
        .show_separator_line(false)
        .frame(Frame::new().fill(palette.panel).inner_margin(Margin::ZERO));
    // egui's own naming: the parent's scope, the panel's salt, "__resize".
    let handle = ui
        .scope_id()
        .with_salt(egui::IdSalt::new(PANEL))
        .with("__resize");
    ui.ctx()
        .data_mut(|data| data.insert_temp(resize_handle_key(), handle));
    let response = panel.show(ui, |ui| {
        // With no search under it, the Updates header meets its rows.
        if app.page == Page::Updates {
            ui.spacing_mut().item_spacing.y = 0.0;
        }
        body(app, ui);
    });
    let width = response.response.rect.width();
    if (width - app.settings.sidebar_width).abs() > 1.0 {
        app.settings.sidebar_width = width;
        app.actions.push(Action::SettingsChanged);
    }
    // Separate the panel from the conversation, as the header's line does.
    widgets::paint_edge_beside(ui, &palette, response.response.rect);
}

/// The chat list across the whole window, when the window is too narrow to
/// hold it beside a conversation. Opening a chat replaces it.
pub fn full_show(app: &mut App, ui: &mut egui::Ui) {
    search_keyboard(app, ui);
    let palette = app.palette;
    if app.settings.rail_layout {
        super::rail::show(app, ui, false);
    }
    egui::CentralPanel::default()
        .frame(Frame::new().fill(palette.panel).inner_margin(Margin::ZERO))
        .show(ui, |ui| body(app, ui));
}

/// The header and what the list pane holds under it: the chats, or on the
/// Calls tab the call history or the new-call list.
fn body(app: &mut App, ui: &mut egui::Ui) {
    header(app, ui);
    if app.page == Page::Calls {
        super::calls::list(app, ui);
    } else if app.page == Page::Updates {
        super::updates::list(app, ui);
    } else if app.page == Page::Communities {
        super::communities::list(app, ui);
    } else {
        list(app, ui);
    }
}

/// Walks matching chats while the global search field keeps keyboard focus.
/// Enter leaves search and opens the reached chat ready for typing. A
/// disabled list (beneath a narrow window's sliding chat) leaves the keys
/// to the view coming in.
fn search_keyboard(app: &mut App, ui: &egui::Ui) {
    let field = egui::Id::unique("chat-search");
    if !ui.is_enabled()
        || app.search.trim().is_empty()
        || app.locked_folder_open()
        || app.secret_code_matched()
        || !ui.memory(|memory| memory.has_focus(field))
    {
        return;
    }
    let (down, up, enter) = ui.input_mut(|input| {
        (
            super::keys::take_plain(input, Key::ArrowDown),
            super::keys::take_plain(input, Key::ArrowUp),
            super::keys::take_plain(input, Key::Enter),
        )
    });
    if !down && !up && !enter {
        return;
    }
    // A pasted link heads the results, so Enter opens it unless the arrows
    // have picked a chat below it.
    if enter
        && app.search_selected.is_none()
        && let Some(request) = pasted_link(app)
    {
        ui.memory_mut(|memory| memory.surrender_focus(field));
        app.actions.push(Action::Search(String::new()));
        app.open_wa_link(request);
        return;
    }
    let chats: Vec<_> = app
        .visible_chats()
        .into_iter()
        .map(|chat| chat.id.clone())
        .collect();
    if chats.is_empty() {
        app.search_selected = None;
        return;
    }
    let before = app.search_selected.clone();
    let mut index = before
        .as_ref()
        .and_then(|selected| chats.iter().position(|chat| chat == selected));
    if down {
        index = Some(index.map_or(0, |index| (index + 1).min(chats.len() - 1)));
    }
    if up {
        index = index.map(|index| index.saturating_sub(1));
    }
    app.search_selected = index.map(|index| chats[index].clone());
    if app.search_selected != before {
        let selected = app.search_selected.clone();
        app.scroll_chat_into_view = selected;
    }
    if enter {
        let chat = app
            .search_selected
            .clone()
            .unwrap_or_else(|| chats[0].clone());
        ui.memory_mut(|memory| memory.surrender_focus(field));
        app.actions.push(Action::Search(String::new()));
        app.actions.push(Action::OpenChat(chat));
    }
}

fn header(app: &mut App, ui: &mut egui::Ui) {
    if theme::macos_chrome(ui.ctx()) {
        macos_header(app, ui);
        return;
    }
    let palette = app.palette;
    // The same margins as the conversation header beside it, and a row as
    // tall as its own, so the two titles share a centre line. The right
    // margin matches the left, so the search field and the chips end where
    // the rows' timestamps do.
    Frame::new()
        .inner_margin(Margin {
            left: 14,
            right: 14,
            top: 8,
            bottom: 8,
        })
        .show(ui, |ui| {
            // Where ZapFast draws the title bar, the header's top drags the
            // window and keeps clear of the caption buttons over a corner it
            // reaches: the left one, or both while it fills a narrow window.
            let top = ui.max_rect();
            let room = super::caption_room(ui.ctx(), top, LIST_HEADER_MIN_CONTENT);
            super::caption_drag(
                ui,
                Rect::from_min_size(
                    top.min - vec2(14.0, 8.0),
                    vec2(
                        top.width() + 28.0,
                        8.0 + room.top + super::conversation::HEADER_ROW,
                    ),
                ),
            );
            ui.add_space(room.top);
            let row = ui.allocate_ui_with_layout(
                vec2(ui.available_width(), super::conversation::HEADER_ROW),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.add_space(room.left);
                    let buttons = list_header_buttons(app, ui.ctx());
                    // The title measures its room from the buttons and the
                    // caption buttons' room after them.
                    let buttons_width = header_buttons_width(ui, &buttons) + room.right;
                    if app.page == Page::Calls && app.new_call {
                        new_call_header(app, ui, 20.0, buttons_width);
                    } else if app.page != Page::Calls && app.show_starred {
                        if theme::icon_button(
                            ui,
                            Icon::ArrowLeft,
                            18.0,
                            palette.secondary,
                            palette.text,
                            tr("Back to chats"),
                        )
                        .tab_stop(Stop::Back)
                        .clicked()
                        {
                            app.actions.push(Action::ToggleStarred);
                        }
                        header_title(
                            ui,
                            crate::i18n::gettext(app.locale, "Starred").as_ref(),
                            theme::bold(20.0),
                            palette.text,
                            buttons_width,
                        );
                    } else if app.page == Page::Chats && (app.show_archived || app.locked_folder) {
                        if theme::icon_button(
                            ui,
                            Icon::ArrowLeft,
                            18.0,
                            palette.secondary,
                            palette.text,
                            tr("Back to chats"),
                        )
                        .tab_stop(Stop::Back)
                        .clicked()
                        {
                            app.show_archived = false;
                            if app.locked_folder {
                                app.actions.push(Action::CloseLockedFolder);
                            }
                        }
                        header_title(
                            ui,
                            if app.locked_folder {
                                tr("Locked chats")
                            } else {
                                tr("Archived")
                            },
                            theme::bold(20.0),
                            palette.text,
                            buttons_width,
                        );
                    } else {
                        // With the rail, our avatar and the account switcher
                        // are in it; without, they start the row.
                        if !app.settings.rail_layout {
                            profile_button(app, ui, 34.0, Stop::HeaderProfile);
                            ui.add_space(2.0);
                        }
                        header_title(
                            ui,
                            &crate::i18n::gettext(app.locale, tab_title(&app.page)),
                            theme::bold(20.0),
                            palette.text,
                            buttons_width,
                        );
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(room.right);
                        header_button_row(app, ui, &buttons, false);
                    });
                },
            );
            ui.ctx()
                .data_mut(|data| data.insert_temp(header_row_id(), row.response.rect));

            // Updates has no search: its header ends as the chat header
            // beside it does, and its rows start under it.
            if app.page != Page::Updates {
                ui.add_space(6.0);
                search_and_filters(app, ui);
            }
        });
}

/// Our avatar, which opens the account switcher. A right click flips the
/// layout between the list's own header and the navigation rail.
pub(super) fn profile_button(
    app: &mut App,
    ui: &mut egui::Ui,
    size: f32,
    stop: Stop,
) -> egui::Response {
    let response = super::accounts::avatar_button(app, ui, size).tab_stop(stop);
    if response.secondary_clicked() {
        app.settings.rail_layout = !app.settings.rail_layout;
        app.actions.push(Action::SettingsChanged);
    }
    response
}

/// The header's title beside our avatar: the tab the list shows.
fn tab_title(page: &Page) -> &'static str {
    if *page == Page::Calls {
        "Calls"
    } else if *page == Page::Updates {
        "Updates"
    } else if *page == Page::Communities {
        "Communities"
    } else {
        "Chats"
    }
}

/// The new-call list's header, as WhatsApp's drawer has it: Back and "New
/// call" in place of the avatar and the tab's title.
fn new_call_header(app: &mut App, ui: &mut egui::Ui, title: f32, buttons: f32) {
    let palette = app.palette;
    if theme::icon_button(
        ui,
        Icon::ArrowLeft,
        18.0,
        palette.secondary,
        palette.text,
        crate::i18n::gettext(app.locale, "Back to the calls").as_ref(),
    )
    .tab_stop(Stop::Back)
    .clicked()
    {
        app.actions.push(Action::ShowNewCall(false));
    }
    header_title(
        ui,
        crate::i18n::gettext(app.locale, "New call").as_ref(),
        theme::bold(title),
        palette.text,
        buttons,
    );
}

/// The search field under the header's first row, and the filter chips
/// under it. The Calls tab searches its own list by name or number, and its
/// chips pick every call or the missed ones.
fn search_and_filters(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let width = ui.available_width();
    if app.page == Page::Communities {
        let mut text = app.communities_search.clone();
        let hint = crate::i18n::gettext(app.locale, "Search communities or groups");
        widgets::search_field(
            ui,
            &palette,
            egui::Id::unique("communities-search"),
            &mut text,
            hint.as_ref(),
            width,
        )
        .tab_stop(Stop::Search);
        app.communities_search = text;
        return;
    }
    if app.page == Page::Calls {
        let hint = crate::i18n::gettext(app.locale, "Search name or number");
        let (id, mut text) = if app.new_call {
            ("new-call-search", app.new_call_search.clone())
        } else {
            ("calls-search", app.calls_search.clone())
        };
        let response = widgets::search_field(
            ui,
            &palette,
            egui::Id::unique(id),
            &mut text,
            hint.as_ref(),
            width,
        )
        .tab_stop(Stop::Search);
        if app.new_call {
            // The list opens ready for a name, as New chat does.
            if ui.memory(|memory| memory.focused().is_none()) && ui.is_enabled() {
                response.request_focus();
            }
            app.new_call_search = text;
        } else {
            app.calls_search = text;
            super::calls::filter_chips(app, ui);
        }
        return;
    }
    let mut text = app.search.clone();
    let response = widgets::search_field(
        ui,
        &palette,
        egui::Id::unique("chat-search"),
        &mut text,
        crate::i18n::gettext(app.locale, "Search").as_ref(),
        width,
    )
    .tab_stop(Stop::Search);
    if text != app.search {
        app.actions.push(Action::Search(text));
    }
    // A disabled field cannot take the keyboard; the request waits.
    if app.focus_search && ui.is_enabled() {
        app.focus_search = false;
        response.request_focus();
    }
    filter_chips(app, ui);
}

/// A button on the right of the chat list header's first row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HeaderButton {
    NewChat,
    NewCall,
    ClearCallLog,
    NewStatus,
    RefreshCommunities,
    HideList,
    /// The list's own header, without the rail: Calls, Archived, Settings
    /// and the menu.
    Calls,
    Archived,
    Settings,
    Menu,
    /// The red X that takes the menu's place on the Updates page without the
    /// rail, back to the chats.
    CloseUpdates,
}

/// The gap between the header's buttons when it carries four of them.
const TOP_SPACING: f32 = 2.0;

/// The size of the header buttons' icons.
const HEADER_ICON: f32 = 18.0;

/// What the list header's first row needs beside the caption buttons
/// ZapFast draws: the title and its buttons.
const LIST_HEADER_MIN_CONTENT: f32 = 230.0;

/// The buttons on the right of the chat list header, rightmost first, as
/// `header_button_row` draws them: New chat, and Hide the chat list unless
/// the window is narrow. Calls, Starred and Settings are in the rail beside
/// the list. The title before them measures its room from the same list.
///
/// On the Calls tab, as in WhatsApp's Calls pane, New call takes New chat's
/// place and Hide the chat list leaves: the call history needs the list.
fn header_buttons(ctx: &egui::Context, calls: bool) -> Vec<HeaderButton> {
    if calls {
        return vec![HeaderButton::NewCall];
    }
    let mut buttons = vec![HeaderButton::NewChat];
    if !super::narrow(ctx) {
        buttons.push(HeaderButton::HideList);
    }
    buttons
}

/// The buttons the list header draws for what it shows: none over the
/// new-call list or the starred messages, whose Back leads out of them.
fn list_header_buttons(app: &App, ctx: &egui::Context) -> Vec<HeaderButton> {
    if app.page == Page::Communities {
        return vec![HeaderButton::RefreshCommunities];
    }
    let calls = app.page == Page::Calls;
    if calls && app.new_call {
        return Vec::new();
    }
    if !app.settings.rail_layout {
        // Without the rail the menu leads to Updates, and its page adds
        // the new-status button to the usual ones.
        let mut buttons = top_buttons(app);
        if app.page == Page::Updates {
            buttons.push(HeaderButton::NewStatus);
        }
        return buttons;
    }
    if app.page == Page::Updates {
        return vec![HeaderButton::NewStatus];
    }
    if !calls && app.show_starred {
        return Vec::new();
    }
    let mut buttons = header_buttons(ctx, calls);
    if calls && super::calls::has_visible_calls(app) {
        buttons.push(HeaderButton::ClearCallLog);
    }
    buttons
}

/// The buttons of the header without the rail, rightmost first: the menu,
/// Settings, Archived (while something is archived, and outside the archive,
/// whose Back leads out) and Calls.
fn top_buttons(app: &App) -> Vec<HeaderButton> {
    // On the Updates page the menu gives way to the red X that leads back
    // to the chats, as Settings and the archive close.
    let first = if app.page == Page::Updates {
        HeaderButton::CloseUpdates
    } else {
        HeaderButton::Menu
    };
    let mut buttons = vec![first, HeaderButton::Settings];
    if !app.show_archived && !app.locked_folder && app.archived_count() > 0 {
        buttons.push(HeaderButton::Archived);
    }
    buttons.push(HeaderButton::Calls);
    buttons
}

/// Draws `buttons` in a right-to-left layout, with the macOS shortcuts in
/// their tooltips when `macos`.
fn header_button_row(app: &mut App, ui: &mut egui::Ui, buttons: &[HeaderButton], macos: bool) {
    let palette = app.palette;
    if buttons.contains(&HeaderButton::Menu) || buttons.contains(&HeaderButton::CloseUpdates) {
        ui.spacing_mut().item_spacing.x = TOP_SPACING;
    }
    for button in buttons {
        match button {
            HeaderButton::Calls => {
                let open = app.page == Page::Calls;
                let tooltip = if open {
                    crate::i18n::gettext(app.locale, "Back to the chats").into_owned()
                } else {
                    format!(
                        "{} ({})",
                        crate::i18n::gettext(app.locale, "Calls"),
                        super::keys::label("Ctrl+Shift+2")
                    )
                };
                if theme::icon_button(
                    ui,
                    Icon::Phone,
                    HEADER_ICON,
                    if open {
                        palette.accent
                    } else {
                        palette.secondary
                    },
                    palette.text,
                    &tooltip,
                )
                .tab_stop(Stop::Calls)
                .clicked()
                {
                    let actions = if open {
                        super::rail::Destination::Chats.actions(app)
                    } else {
                        super::rail::Destination::Calls.actions(app)
                    };
                    app.actions.extend(actions);
                }
            }
            HeaderButton::Archived => {
                // No badge: the archive's unread count stays on its chats.
                if theme::icon_button(
                    ui,
                    Icon::Archive,
                    HEADER_ICON,
                    palette.secondary,
                    palette.text,
                    tr("Archived chats"),
                )
                .tab_stop(Stop::Archived)
                .clicked()
                {
                    let actions = super::rail::Destination::Archived.actions(app);
                    app.actions.extend(actions);
                }
            }
            HeaderButton::Settings => {
                let settings_open = app.page == Page::Settings;
                // The archive works as Settings do: the gear is a solid red X
                // while it is open, and the X leaves it.
                let archive_open = app.show_archived && !settings_open;
                let response = if settings_open {
                    // Same as the avatar: the label says what the click does
                    // now, not what it opened.
                    theme::close_button(
                        ui,
                        HEADER_ICON,
                        &super::keys::label(tr("Close settings (Ctrl+,)")),
                    )
                } else if archive_open {
                    theme::close_button(ui, HEADER_ICON, tr("Close archived chats"))
                } else {
                    theme::icon_button(
                        ui,
                        Icon::Settings,
                        HEADER_ICON,
                        settings_button_color(app),
                        palette.text,
                        &super::keys::label(tr("Settings (Ctrl+,)")),
                    )
                };
                if response.tab_stop(Stop::Settings).clicked() {
                    app.actions.push(if archive_open {
                        Action::ShowArchived(false)
                    } else {
                        Action::ToggleSettings
                    });
                }
            }
            HeaderButton::Menu => menu_button(app, ui, macos),
            HeaderButton::CloseUpdates => {
                if theme::close_button(ui, HEADER_ICON, tr("Back to the chats"))
                    .tab_stop(Stop::Menu)
                    .clicked()
                {
                    let actions = super::rail::Destination::Chats.actions(app);
                    app.actions.extend(actions);
                }
            }
            HeaderButton::NewChat => {
                if theme::icon_button(
                    ui,
                    Icon::SquarePen,
                    HEADER_ICON,
                    palette.secondary,
                    palette.text,
                    if macos {
                        tr("New chat (⌘N)")
                    } else {
                        tr("New chat")
                    },
                )
                .tab_stop(Stop::NewChat)
                .clicked()
                {
                    app.actions.push(Action::ShowDialog(Dialog::NewChat));
                }
            }
            HeaderButton::NewCall => {
                if theme::icon_button(
                    ui,
                    Icon::PhonePlus,
                    HEADER_ICON,
                    palette.secondary,
                    palette.text,
                    crate::i18n::gettext(app.locale, "New call").as_ref(),
                )
                .tab_stop(Stop::NewChat)
                .clicked()
                {
                    app.actions.push(Action::ShowNewCall(true));
                }
            }
            HeaderButton::ClearCallLog => {
                if theme::icon_button(
                    ui,
                    Icon::Trash,
                    HEADER_ICON,
                    palette.secondary,
                    palette.text,
                    crate::i18n::gettext(app.locale, "Clear call history").as_ref(),
                )
                .tab_stop(Stop::ClearCallLog)
                .clicked()
                {
                    app.actions
                        .push(Action::ShowDialog(Dialog::ConfirmClearCallLog(
                            app.account().id.clone(),
                        )));
                }
            }
            HeaderButton::NewStatus => {
                if theme::icon_button(
                    ui,
                    Icon::SquarePen,
                    HEADER_ICON,
                    palette.secondary,
                    palette.text,
                    crate::i18n::gettext(app.locale, "New status").as_ref(),
                )
                .tab_stop(Stop::NewChat)
                .clicked()
                {
                    app.actions.push(Action::ComposeStatus);
                }
            }
            HeaderButton::RefreshCommunities => {
                if theme::icon_button(
                    ui,
                    Icon::Refresh,
                    HEADER_ICON,
                    palette.secondary,
                    palette.text,
                    crate::i18n::gettext(app.locale, "Refresh communities").as_ref(),
                )
                .tab_stop(Stop::NewChat)
                .clicked()
                {
                    app.actions.push(Action::RefreshCommunities);
                }
            }
            HeaderButton::HideList => {
                if theme::icon_button(
                    ui,
                    Icon::PanelLeft,
                    HEADER_ICON,
                    palette.secondary,
                    palette.text,
                    if macos {
                        tr("Hide the chat list (⌘B)")
                    } else {
                        tr("Hide the chat list (Ctrl+B)")
                    },
                )
                .tab_stop(Stop::Sidebar)
                .clicked()
                {
                    app.actions.push(Action::ToggleSidebar);
                }
            }
        }
    }
}

/// The gear's colour: the accent while Settings are open, else the
/// header's usual one.
pub(crate) fn settings_button_color(app: &App) -> egui::Color32 {
    if super::rail::Destination::Settings.lit(app) {
        app.palette.accent
    } else {
        app.palette.secondary
    }
}

/// How wide `buttons` are drawn, with the spacing between them.
fn header_buttons_width(ui: &egui::Ui, buttons: &[HeaderButton]) -> f32 {
    row_width(
        buttons.len(),
        HEADER_ICON + theme::ICON_BUTTON_PAD,
        if buttons.contains(&HeaderButton::Menu) || buttons.contains(&HeaderButton::CloseUpdates) {
            TOP_SPACING
        } else {
            ui.spacing().item_spacing.x
        },
    )
}

/// The three-line button that ends the header without the rail, and the
/// menu it opens: the starred messages, hiding the chat list (not on the
/// Calls or Updates tab, whose lists need it, nor in a narrow window), a new
/// chat, Communities and, last, Status (Updates), each of the two leading
/// back to the chats on its own page, with a new call first on the Calls tab.
fn menu_button(app: &mut App, ui: &mut egui::Ui, macos: bool) {
    let palette = app.palette;
    let menu = theme::icon_button(
        ui,
        Icon::Menu,
        HEADER_ICON,
        palette.secondary,
        palette.text,
        tr("Menu"),
    )
    .tab_stop(Stop::Menu);
    let calls = app.page == Page::Calls;
    let locale = app.locale;
    let starred = crate::i18n::gettext(locale, "Starred messages");
    let hide = crate::i18n::gettext(
        locale,
        if macos {
            "Hide the chat list (⌘B)"
        } else {
            "Hide the chat list (Ctrl+B)"
        },
    );
    let new_chat = crate::i18n::gettext(locale, "New chat");
    let new_call = crate::i18n::gettext(locale, "New call");
    // Status comes last; on its page the same row leads back to the chats.
    let on_updates = app.page == Page::Updates;
    let status = if on_updates {
        crate::i18n::gettext(locale, "Back to the chats")
    } else {
        crate::i18n::gettext(locale, "Status")
    };
    let on_communities = app.page == Page::Communities;
    let can_hide = !calls && !on_updates && !on_communities && !super::narrow(ui.ctx());
    let communities = if on_communities {
        crate::i18n::gettext(locale, "Back to the chats")
    } else {
        crate::i18n::gettext(locale, "Communities")
    };
    let mut labels = vec![
        starred.as_ref(),
        new_chat.as_ref(),
        communities.as_ref(),
        status.as_ref(),
    ];
    if can_hide {
        labels.push(hide.as_ref());
    }
    // Clears the list on screen, as the rail's own menu does.
    let mark_read = !calls
        && !on_updates
        && !on_communities
        && !app.locked_folder
        && app.chats_to_mark_read().next().is_some();
    let all_read = crate::i18n::gettext(locale, "Mark all as read");
    if mark_read {
        labels.push(all_read.as_ref());
    }
    let clear_calls = calls && super::calls::has_visible_calls(app);
    let clear = crate::i18n::gettext(locale, "Clear call history");
    if calls {
        labels.push(new_call.as_ref());
    }
    if clear_calls {
        labels.push(clear.as_ref());
    }
    let width = widgets::menu_width(ui, &labels, true);
    egui::Popup::menu(&menu)
        .width(width)
        .frame(widgets::menu_frame(&palette))
        .show(|ui| {
            if calls && widgets::menu_item(ui, &palette, Some(Icon::PhonePlus), new_call.as_ref()) {
                app.actions.push(Action::ShowNewCall(true));
            }
            if clear_calls && widgets::menu_item(ui, &palette, Some(Icon::Trash), clear.as_ref()) {
                app.actions
                    .push(Action::ShowDialog(Dialog::ConfirmClearCallLog(
                        app.account().id.clone(),
                    )));
            }
            if widgets::menu_item(ui, &palette, Some(Icon::Star), starred.as_ref()) {
                let actions = super::rail::Destination::Starred.actions(app);
                app.actions.extend(actions);
            }
            if can_hide && widgets::menu_item(ui, &palette, Some(Icon::PanelLeft), hide.as_ref()) {
                app.actions.push(Action::ToggleSidebar);
            }
            if widgets::menu_item(ui, &palette, Some(Icon::SquarePen), new_chat.as_ref()) {
                app.actions.push(Action::ShowDialog(Dialog::NewChat));
            }
            if mark_read
                && widgets::menu_item(ui, &palette, Some(Icon::CheckCheck), all_read.as_ref())
            {
                app.actions.push(Action::MarkAllRead);
            }
            if widgets::menu_item(ui, &palette, Some(Icon::Users), communities.as_ref()) {
                let destination = if on_communities {
                    super::rail::Destination::Chats
                } else {
                    super::rail::Destination::Communities
                };
                let actions = destination.actions(app);
                app.actions.extend(actions);
            }
            if widgets::menu_item(ui, &palette, Some(Icon::CircleDashed), status.as_ref()) {
                let destination = if on_updates {
                    super::rail::Destination::Chats
                } else {
                    super::rail::Destination::Updates
                };
                let actions = destination.actions(app);
                app.actions.extend(actions);
            }
        });
}

/// How wide `count` items `edge` points wide are with `spacing` between them.
fn row_width(count: usize, edge: f32, spacing: f32) -> f32 {
    if count == 0 {
        return 0.0;
    }
    count as f32 * edge + (count - 1) as f32 * spacing
}

/// Draws the chat list header's title when it fits before the buttons that
/// follow it on the right, `buttons` points wide, and leaves it out
/// otherwise: in a narrow list it ran under them. The avatar or Back before
/// it says where you are.
fn header_title(
    ui: &mut egui::Ui,
    text: &str,
    font: egui::FontId,
    color: egui::Color32,
    buttons: f32,
) {
    let width = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), color)
        .size()
        .x;
    let spacing = ui.spacing().item_spacing.x;
    if title_fits(width, ui.available_width(), buttons, spacing) {
        theme::text(ui, text, font, color);
    }
}

/// Whether a title `width` points wide fits in `available` beside a row of
/// buttons `buttons` points wide, with `spacing` between the two.
fn title_fits(width: f32, available: f32, buttons: f32, spacing: f32) -> bool {
    width + spacing + buttons <= available
}

/// Where the chat list header's first row was laid out, for layout tests.
pub(crate) fn header_row_id() -> egui::Id {
    egui::Id::unique("chat-list-header-row")
}

fn macos_header(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    // The traffic lights sit over the rail and the start of this header.
    let mut drag = ui.max_rect();
    drag.max.y = drag.min.y + 60.0;
    super::titlebar_drag(ui, drag);
    Frame::new()
        .inner_margin(Margin::symmetric(14, 8))
        .show(ui, |ui| {
            let row = ui.horizontal(|ui| {
                ui.set_min_height(super::conversation::HEADER_ROW);
                // The traffic lights reach past the rail over this header.
                ui.add_space(if app.settings.rail_layout {
                    super::rail::lights_overhang(ui.ctx())
                } else {
                    // No rail: the list's own header clears the lights.
                    (theme::traffic_light_inset(ui.ctx()) - 14.0).max(0.0)
                });
                let buttons = list_header_buttons(app, ui.ctx());
                if app.page == Page::Calls && app.new_call {
                    new_call_header(app, ui, 16.0, header_buttons_width(ui, &buttons));
                } else if app.page != Page::Calls && app.show_starred {
                    if theme::icon_button(
                        ui,
                        Icon::ArrowLeft,
                        18.0,
                        palette.secondary,
                        palette.text,
                        tr("Back to chats"),
                    )
                    .tab_stop(Stop::Back)
                    .clicked()
                    {
                        app.actions.push(Action::ToggleStarred);
                    }
                    header_title(
                        ui,
                        crate::i18n::gettext(app.locale, "Starred").as_ref(),
                        theme::bold(16.0),
                        palette.text,
                        header_buttons_width(ui, &buttons),
                    );
                } else if app.page == Page::Chats && (app.show_archived || app.locked_folder) {
                    if theme::icon_button(
                        ui,
                        Icon::ArrowLeft,
                        18.0,
                        palette.secondary,
                        palette.text,
                        tr("Back to chats"),
                    )
                    .tab_stop(Stop::Back)
                    .clicked()
                    {
                        app.show_archived = false;
                        if app.locked_folder {
                            app.actions.push(Action::CloseLockedFolder);
                        }
                    }
                    header_title(
                        ui,
                        if app.locked_folder {
                            tr("Locked chats")
                        } else {
                            tr("Archived")
                        },
                        theme::bold(16.0),
                        palette.text,
                        header_buttons_width(ui, &buttons),
                    );
                } else {
                    // With the rail, our avatar and the account switcher are
                    // in it, under the traffic lights; without, they start
                    // the row.
                    if !app.settings.rail_layout {
                        profile_button(app, ui, 30.0, Stop::HeaderProfile);
                        ui.add_space(2.0);
                    }
                    header_title(
                        ui,
                        &crate::i18n::gettext(app.locale, tab_title(&app.page)),
                        theme::bold(20.0),
                        palette.text,
                        header_buttons_width(ui, &buttons),
                    );
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    header_button_row(app, ui, &buttons, true);
                });
            });
            ui.ctx()
                .data_mut(|data| data.insert_temp(header_row_id(), row.response.rect));
            // Updates has no search: its header ends as the chat header
            // beside it does, and its rows start under it.
            if app.page != Page::Updates {
                ui.add_space(6.0);
                search_and_filters(app, ui);
            }
        });
}

/// Stable main-list row id used by interaction tests.
pub fn chat_row_id(chat: &str) -> egui::Id {
    egui::Id::unique(("chat-row", chat))
}

/// Stable filter-chip id used by interaction tests.
/// Width of the fade over the filter chips' right edge.
const CHIP_FADE: f32 = 16.0;

pub fn filter_chip_id(filter: ChatFilter) -> egui::Id {
    egui::Id::unique(("chat-filter", filter as u8))
}

/// Filter chips under the search field. Search lists every match, so the
/// chips hide there.
fn filter_chips(app: &mut App, ui: &mut egui::Ui) {
    if app.show_starred {
        // The starred panel replaces the chat list, so its filters go with it.
        return;
    }
    if !app.locked_folder_open() && !app.search.trim().is_empty() {
        return;
    }
    let palette = app.palette;
    ui.add_space(8.0);
    if app.settings.hide_chat_filters {
        labels::chip_row(app, ui, &palette);
        return;
    }
    let output = widgets::chip_scroll(ui, "chat-filters", |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 6.0);
            for filter in ChatFilter::EVERY {
                let count = match filter {
                    ChatFilter::All => 0,
                    _ => app.unread_chats(filter),
                };
                let selected = !app.locked_folder_open()
                    && !app.show_archived
                    && app.label_filter.is_none()
                    && app.chat_filter == filter;
                let chip = widgets::filter_chip(
                    ui,
                    &palette,
                    filter.label(app.locale).as_ref(),
                    count,
                    selected,
                )
                .tab_stop(match filter {
                    ChatFilter::All => Stop::All,
                    ChatFilter::Unread => Stop::Unread,
                    ChatFilter::Private => Stop::Private,
                    ChatFilter::Favorites => Stop::Favorites,
                    ChatFilter::Groups => Stop::Groups,
                    ChatFilter::Channels => Stop::Channels,
                });
                // Store the chip rect for interaction tests.
                ui.ctx()
                    .data_mut(|data| data.insert_temp(filter_chip_id(filter), chip.rect));
                let chip = if filter == ChatFilter::Channels {
                    let now = crate::util::now();
                    let all_muted = app
                        .chats
                        .iter()
                        .filter(|chat| chat.is_channel())
                        .all(|chat| chat.muted(now));
                    chip.context_menu(|ui| {
                        let (icon, label) = if all_muted {
                            (Icon::Bell, tr("Unmute all channels"))
                        } else {
                            (Icon::BellOff, tr("Mute all channels"))
                        };
                        if widgets::menu_item(ui, &palette, Some(icon), label) {
                            app.actions.push(Action::MuteAllChannels(!all_muted));
                            ui.close();
                        }
                    });
                    chip
                } else {
                    chip
                };
                if chip.clicked() {
                    // A second click on the active chip returns to every chat.
                    let next = if selected { ChatFilter::All } else { filter };
                    app.actions.push(Action::SetChatFilter(next));
                }
            }
            // With the rail, Locked is one of its destinations; without,
            // it is a chip while chats are locked.
            if !app.settings.rail_layout && (app.locked_count() > 0 || app.locked_folder_open()) {
                let chip = widgets::filter_chip(
                    ui,
                    &palette,
                    crate::i18n::gettext(app.locale, "Locked").as_ref(),
                    0,
                    app.locked_folder_open(),
                )
                .tab_stop(Stop::LockedChip)
                .on_hover_text(tr("Open locked chats with your local code"));
                ui.ctx()
                    .data_mut(|data| data.insert_temp(egui::Id::unique("locked-chip"), chip.rect));
                if chip.clicked() {
                    app.actions.push(Action::OpenLockedFolder);
                }
            } else {
                ui.ctx()
                    .data_mut(|data| data.remove::<egui::Rect>(egui::Id::unique("locked-chip")));
            }
            ui.add_space(4.0);
        })
    });
    // Chips cut off at the edge fade into the panel, which says the row
    // scrolls on.
    let hidden =
        output.content_size.x - output.state.clamped_offset().x - output.inner_rect.width();
    if hidden > 0.5 {
        widgets::fade_right(ui, output.inner_rect, CHIP_FADE, palette.panel);
    }
    labels::chip_row(app, ui, &palette);
}

/// Stable id for a starred row, so its menu can be addressed by the demo,
/// by tests, and by the row that keeps it open.
pub(crate) fn list_row_id(chat: &str, id: &str) -> egui::Id {
    egui::Id::unique(("list-row", chat, id))
}

/// The starred messages, in the place the chat list usually takes. Newest
/// star first, each row naming the chat, the moment, and the message.
fn starred_list(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    if app.starred.is_empty() {
        widgets::empty_state(
            ui,
            &palette,
            Icon::Star,
            crate::i18n::gettext(app.locale, "No starred messages").as_ref(),
            crate::i18n::gettext(
                app.locale,
                "Right-click a message and choose Star to keep it here.",
            )
            .as_ref(),
        );
        return;
    }
    // Rows read the list from the app while they hand their actions back, so
    // the actions are collected here and applied once the list is drawn.
    let mut actions = Vec::new();
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for entry in &app.starred {
                if app
                    .chat(&entry.message.chat)
                    .is_some_and(|chat| chat.locked)
                {
                    continue;
                }
                starred_row(
                    app,
                    ui,
                    &palette,
                    &entry.message,
                    conversation::Marks { starred: true },
                    &mut actions,
                );
            }
        });
    app.actions.append(&mut actions);
}

/// One starred message: where it is, when it was sent, and the message's own
/// words inside a bubble drawn from its side and fill. Clicking opens its chat
/// at the message; right-clicking the bubble opens the chat's own menu.
fn starred_row(
    app: &App,
    ui: &mut egui::Ui,
    palette: &Palette,
    message: &Message,
    marks: conversation::Marks,
    actions: &mut Vec<Action>,
) {
    let width = ui.available_width();
    let clock = widgets::line(
        ui,
        &crate::util::clock(message.timestamp),
        theme::regular(11.0),
        palette.secondary,
        80.0,
        1,
    );
    let body_width = (width - 32.0 - 24.0 - clock.size().x - 10.0).max(60.0);
    // The message's own words with WhatsApp's markup taken off and mentions
    // named, the way the chat list previews one. Color emoji and wrapping go
    // through the same line helper as chat text.
    let summary = message.content.full_summary();
    let words = crate::markup::plain(&app.resolve_mention_tokens(&summary), &[]);
    let body = widgets::line(
        ui,
        &words,
        theme::regular(13.0),
        palette.text,
        body_width,
        12,
    );
    let bubble_height = body.size().y + 12.0;
    let row_id = list_row_id(&message.chat, &message.id);
    let (rect, _) =
        ui.allocate_exact_size(vec2(width, 26.0 + bubble_height + 10.0), Sense::hover());
    let response = ui.interact(rect, row_id, Sense::click());
    theme::reveal_focus(&response);
    // The chat's own title, as the chat list writes it: a group without a
    // subject is named after its members, never "Unknown".
    let name = app.chat_title_of(&message.chat);
    let label = format!("{name}, {words}");
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), &label));
    if !ui.is_rect_visible(rect) {
        return;
    }
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, 6.0, palette.surface_hover.gamma_multiply(0.5));
    }
    // The message's own date, as the phone shows it, not the star's (#882).
    let when = crate::util::moment_stamp(app.locale, message.timestamp);
    let name_line = widgets::line(
        ui,
        &name,
        theme::medium(14.0),
        palette.text,
        width - 140.0,
        1,
    );
    name_line.paint(
        ui,
        pos2(
            rect.left() + 16.0,
            rect.top() + 14.0 - name_line.size().y / 2.0,
        ),
        palette.text,
    );
    ui.painter().text(
        pos2(rect.right() - 16.0, rect.top() + 14.0),
        egui::Align2::RIGHT_CENTER,
        when,
        theme::regular(11.5),
        palette.secondary,
    );
    // The message itself, as the bubble the chat shows: same fill, same side,
    // with the time in its bottom corner.
    let bubble_width = (body.size().x + 20.0 + clock.size().x + 6.0).min(width - 32.0);
    let left = if message.from_me {
        rect.right() - 16.0 - bubble_width
    } else {
        rect.left() + 16.0
    };
    let bubble = Rect::from_min_size(
        pos2(left, rect.top() + 26.0),
        vec2(bubble_width, bubble_height),
    );
    ui.painter().rect_filled(
        bubble,
        10.0,
        if message.from_me {
            palette.bubble_out
        } else {
            palette.bubble_in
        },
    );
    body.paint(
        ui,
        pos2(bubble.left() + 10.0, bubble.top() + 6.0),
        palette.text,
    );
    clock.paint(
        ui,
        pos2(
            bubble.right() - 10.0 - clock.size().x,
            bubble.bottom() - 6.0 - clock.size().y,
        ),
        palette.secondary,
    );
    // The bubble's rect is what the menu is anchored to, and what a test reads
    // to click it.
    ui.ctx()
        .data_mut(|data| data.insert_temp(row_id.with("bubble"), bubble));
    // Right-click is read from the input because the row's own response cannot
    // tell the bubble from the name line above it. The menu opens only over the
    // bubble, and only when no floating layer covers the chat panel.
    let right_clicked = ui.input(|input| {
        input.pointer.secondary_clicked()
            && input
                .pointer
                .interact_pos()
                .is_some_and(|pos| bubble.contains(pos))
    }) && ui
        .input(|input| input.pointer.interact_pos())
        .is_some_and(|pos| {
            ui.ctx()
                .layer_id_at(pos)
                .is_none_or(|layer| layer == response.layer_id)
        });
    #[cfg(any(test, feature = "demo"))]
    let force_menu = app
        .open_list_menu
        .as_ref()
        .is_some_and(|(chat, id)| chat == &message.chat && id == &message.id);
    #[cfg(not(any(test, feature = "demo")))]
    let force_menu = false;
    let open = if right_clicked || force_menu {
        Some(egui::SetOpenCommand::Bool(true))
    } else if response.clicked() {
        Some(egui::SetOpenCommand::Bool(false))
    } else {
        None
    };
    let popup = egui::Popup::menu(&response)
        .open_memory(open)
        .width(conversation::menu_width(
            ui,
            app.locale,
            &app.settings.reaction_emoji,
            message,
        ))
        .frame(widgets::menu_frame(palette));
    let popup = if force_menu {
        popup.at_position(bubble.left_top() + vec2(12.0, 8.0))
    } else {
        popup.at_pointer_fixed()
    };
    popup.show(|ui| {
        let chat = app
            .chat(&message.chat)
            .cloned()
            .unwrap_or_else(|| Chat::new(message.chat.clone(), name.clone()));
        conversation::list_menu(app, ui, &chat, message, marks, actions);
    });
    if response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        actions.push(Action::OpenMessage {
            chat: message.chat.clone(),
            message: message.id.clone(),
        });
    }
}

fn list(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    // Taken here so a send seen while the list is hidden cannot move it later.
    let to_top = std::mem::take(&mut app.scroll_chats_to_top);
    if app.locked_folder_open() {
        locked_list(app, ui);
        return;
    }
    if app.secret_code_matched() {
        // Typing the secret code hides every other result: the folder entry
        // is all the search reveals until it is clicked.
        locked_entry(app, ui);
        return;
    }
    if app.show_starred {
        starred_list(app, ui);
        return;
    }
    if !app.search.trim().is_empty() {
        results(app, ui);
        return;
    }
    // Positions in the account's chats: only the rows on screen are copied,
    // since a row's drawing needs the app mutably.
    let order = app.visible_chat_indices();
    if order.is_empty() {
        // The favorites title is translated, so it is bound here: the tuple
        // below borrows it for this frame, and every other arm stays a literal.
        let favorites_title;
        let (title, body) = if app.show_archived {
            (tr("Nothing archived"), tr("Archived chats appear here."))
        } else if app.chat_filter_in_use() != ChatFilter::All {
            let title = match app.chat_filter_in_use() {
                ChatFilter::Unread => tr("No unread chats"),
                ChatFilter::Private => tr("No private chats"),
                ChatFilter::Channels => tr("No channels"),
                ChatFilter::Favorites => {
                    favorites_title = crate::i18n::gettext(app.locale, "No favorites yet");
                    favorites_title.as_ref()
                }
                _ => tr("No groups"),
            };
            (title, tr("Choose All to see every chat."))
        } else if app.syncing {
            (
                tr("Loading your chats"),
                tr("Receiving history from your phone."),
            )
        } else {
            (
                tr("No chats yet"),
                tr("Use New chat to message a contact or yourself."),
            )
        };
        widgets::empty_state(ui, &palette, Icon::MessageCircle, title, body);
        return;
    }
    // Rows touch: one clickable surface from top to bottom, no gaps or rules.
    ui.spacing_mut().item_spacing.y = 0.0;
    let row_height = theme::ROW_HEIGHT;
    let total = order.len();
    let mut scroll_area = egui::ScrollArea::vertical()
        .id_salt("chat-list")
        .auto_shrink([false, false]);
    let list_id = ui.make_persistent_id(egui::IdSalt::new("chat-list"));
    if let Some(offset) = widgets::take_scroll_offset(ui.ctx(), list_id) {
        scroll_area = scroll_area.vertical_scroll_offset(offset.y);
    }
    if to_top && near_top(ui, "chat-list", row_height) {
        scroll_area = scroll_area.vertical_scroll_offset(0.0);
    }
    let target_row = app.scroll_chat_into_view.as_ref().and_then(|target| {
        order
            .iter()
            .position(|&index| app.chats[index].id == *target)
    });
    // The copies a narrow window's slide draws have widget ids of their own:
    // they show the real list's offset instead of keeping one.
    let copy = ui
        .ctx()
        .data(|data| data.get_temp::<bool>(slide_copy_id()))
        .is_some();
    if copy
        && let Some(offset) = ui
            .ctx()
            .data(|data| data.get_temp::<f32>(shared_offset_id()))
    {
        scroll_area = scroll_area.vertical_scroll_offset(offset);
    }
    // A disabled list leaves the request and any carried scroll to the list
    // drawn for real.
    if let Some(target_row) = target_row.filter(|_| ui.is_enabled()) {
        let current = egui::scroll_area::State::load(ui.ctx(), list_id)
            .unwrap_or_default()
            .clamped_offset()
            .y;
        let offset = row_scroll_offset(
            current,
            ui.available_height(),
            target_row,
            row_height,
            ui.spacing().item_spacing.y,
        );
        scroll_area = scroll_area.vertical_scroll_offset(offset);
        app.scroll_chat_into_view = None;
    }
    // A scroll gesture that began over the list stays with it (#274).
    let carried = if ui.is_enabled() {
        app.scroll_route.take(crate::app::ScrollPane::Chats)
    } else {
        0.0
    };
    let output = scroll_area.show_rows(ui, row_height, total, |ui, range| {
        if carried != 0.0 {
            ui.scroll_with_delta_animation(
                vec2(0.0, carried),
                egui::style::ScrollAnimation::none(),
            );
        }
        for index in range {
            let chat = &app.chats[order[index]].clone();
            // Key by chat so an open menu survives list reordering.
            let response = ui
                .push_id(("chat", &chat.id), |ui| row(app, ui, chat))
                .inner;
            // Store the row rect for interaction tests.
            ui.ctx()
                .data_mut(|data| data.insert_temp(chat_row_id(&chat.id), response.rect));
            #[cfg(test)]
            ui.ctx().data_mut(|data| {
                data.insert_temp(chat_row_id(&chat.id).with("widget"), response.id);
            });
            if response.clicked() && !app.show_archived {
                app.actions.push(Action::KeepUnread(chat.id.clone()));
            }
        }
    });
    if !copy {
        ui.ctx()
            .data_mut(|data| data.insert_temp(shared_offset_id(), output.state.clamped_offset().y));
    }
    app.scroll_route
        .place(crate::app::ScrollPane::Chats, output.inner_rect);
    #[cfg(test)]
    ui.ctx().data_mut(|data| {
        data.insert_temp(list_offset_id(), output.state.clamped_offset().y);
        data.insert_temp(list_offset_id().with("id"), output.id);
    });
}

/// Whether the list scrolled by `salt` is near enough its top to follow a sent
/// message's chat there: at most one row down, so its first row still shows
/// at least in part. A reader further down is working through older chats, and
/// a send there keeps their place instead of throwing them back to the top.
fn near_top(ui: &egui::Ui, salt: &str, row_height: f32) -> bool {
    let id = ui.make_persistent_id(egui::IdSalt::new(salt));
    let offset = egui::scroll_area::State::load(ui.ctx(), id)
        .unwrap_or_default()
        .clamped_offset()
        .y;
    offset <= row_height
}

/// Set while a narrow window's slide draws copies of the list.
pub(crate) fn slide_copy_id() -> egui::Id {
    egui::Id::unique("chat-list-slide-copy")
}

/// The real list's scroll offset, for the copies a slide draws.
fn shared_offset_id() -> egui::Id {
    egui::Id::unique("chat-list-real-offset")
}

/// Where the chat list's scroll offset is kept for tests.
#[cfg(test)]
pub(crate) fn list_offset_id() -> egui::Id {
    egui::Id::unique("chat-list-offset")
}

/// The row the secret code reveals: the only thing the search then shows.
fn locked_entry(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let count = app.locked_count();
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), theme::ROW_HEIGHT),
        Sense::click(),
    );
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            widgets::row_highlight(ui, &palette, rect, palette.surface_hover);
        }
        let icon_rect =
            Rect::from_center_size(pos2(rect.left() + 38.0, rect.center().y), Vec2::splat(22.0));
        Icon::LockOpen
            .image(palette.accent, 22.0)
            .paint_at(ui, icon_rect);
        ui.painter().text(
            pos2(rect.left() + 76.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            tr("Locked chats"),
            theme::medium(14.5),
            palette.text,
        );
        ui.painter().text(
            pos2(rect.right() - 16.0, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            count.to_string(),
            theme::regular(12.5),
            palette.accent,
        );
    }
    if response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        app.actions.push(Action::OpenLockedFolder);
    }
}

/// The authenticated folder, including archived chats and local title search.
fn locked_list(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let chats = app.visible_chats();
    if chats.is_empty() {
        widgets::empty_state(
            ui,
            &palette,
            Icon::LockOpen,
            tr("No locked chats"),
            tr("Lock a chat from its context menu to hide it here."),
        );
        return;
    }
    let chats: Vec<Chat> = chats.into_iter().cloned().collect();
    ui.spacing_mut().item_spacing.y = 0.0;
    let mut scroll_area = egui::ScrollArea::vertical()
        .id_salt("locked-chats")
        .auto_shrink([false, false]);
    let target_row = app
        .scroll_chat_into_view
        .as_ref()
        .and_then(|target| chats.iter().position(|chat| chat.id == *target));
    if let Some(target_row) = target_row {
        let id = ui.make_persistent_id(egui::IdSalt::new("locked-chats"));
        let current = egui::scroll_area::State::load(ui.ctx(), id)
            .unwrap_or_default()
            .clamped_offset()
            .y;
        let offset = row_scroll_offset(
            current,
            ui.available_height(),
            target_row,
            theme::ROW_HEIGHT,
            ui.spacing().item_spacing.y,
        );
        scroll_area = scroll_area.vertical_scroll_offset(offset);
        app.scroll_chat_into_view = None;
    }
    scroll_area.show_rows(ui, theme::ROW_HEIGHT, chats.len(), |ui, range| {
        for chat in &chats[range] {
            ui.push_id(("chat", &chat.id), |ui| row(app, ui, chat));
        }
    });
}

/// Returns the smallest offset that fully reveals a fixed-height row.
fn row_scroll_offset(
    current: f32,
    viewport_height: f32,
    row: usize,
    row_height: f32,
    spacing: f32,
) -> f32 {
    let top = row as f32 * (row_height + spacing);
    let bottom = top + row_height;
    if top < current {
        top
    } else if bottom > current + viewport_height {
        (bottom - viewport_height).max(0.0)
    } else {
        current
    }
}

/// Search results grouped into chats, messages, and contacts.
fn results(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let chat_order = app.visible_chat_indices();
    let hits: Vec<Message> = app.search_hits.clone();
    let contacts: Vec<Contact> = app.matching_contacts().into_iter().cloned().collect();
    let needle = crate::util::search_key(app.search.trim());
    let offer_self = !needle.is_empty()
        && app.offers_self(&needle)
        && !chat_order
            .iter()
            .any(|&index| app.me.as_deref() == Some(app.chats[index].id.as_str()));
    let link = pasted_link(app);
    if link.is_none()
        && chat_order.is_empty()
        && hits.is_empty()
        && contacts.is_empty()
        && !offer_self
    {
        widgets::empty_state(
            ui,
            &palette,
            Icon::Search,
            tr("No results"),
            tr("Try another name, number, or message text."),
        );
        return;
    }
    ui.spacing_mut().item_spacing.y = 0.0;
    egui::ScrollArea::vertical()
        .id_salt("search-results")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if let Some(request) = link
                && link_row(app, ui, &request).clicked()
            {
                app.actions.push(Action::Search(String::new()));
                app.open_wa_link(request);
            }
            if !chat_order.is_empty() {
                section(ui, &palette, tr("Chats"));
                for &index in &chat_order {
                    let id = app.chats[index].id.clone();
                    let reveal = ui.is_enabled()
                        && app.scroll_chat_into_view.as_deref() == Some(id.as_str());
                    // A letter matches most chats. Laying every one of them
                    // out makes the whole window slow while the search is
                    // open, so a row nothing would show keeps its height and
                    // nothing else. The row reached with the arrows is always
                    // laid out, so it can ask to be scrolled to.
                    if !reveal && offscreen(ui, theme::ROW_HEIGHT) {
                        // Out of the layout, like the virtualized chat list,
                        // but still announced: a screen reader keeps reading
                        // the results as it does everywhere else.
                        let title = app
                            .chat_title_without_phone(&app.chats[index])
                            .unwrap_or_else(|| {
                                format!("+{}", app.chats[index].phone().unwrap_or_default())
                            });
                        let announcement = unread_announcement(&title, &app.chats[index]);
                        ui.push_id(("chat", &id), |ui| {
                            let (_, placed) = ui.allocate_exact_size(
                                vec2(ui.available_width(), theme::ROW_HEIGHT),
                                Sense::click(),
                            );
                            placed.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::Role::Button,
                                    ui.is_enabled(),
                                    announcement.as_str(),
                                )
                            });
                            // A screen reader can activate the node: open the
                            // chat as a click on a drawn row does.
                            if placed.clicked() {
                                app.actions.push(Action::OpenChat(id.clone()));
                            }
                        });
                        continue;
                    }
                    let chat = app.chats[index].clone();
                    let response = ui
                        .push_id(("chat", &chat.id), |ui| row(app, ui, &chat))
                        .inner;
                    if reveal {
                        response.scroll_to_me(None);
                        app.scroll_chat_into_view = None;
                    }
                }
            }
            if !hits.is_empty() {
                section(ui, &palette, tr("Messages"));
                for hit in &hits {
                    ui.push_id(("hit", &hit.chat, &hit.id), |ui| hit_row(app, ui, hit));
                }
            }
            if !contacts.is_empty() || offer_self {
                section(ui, &palette, tr("Contacts"));
                if offer_self {
                    ui.push_id("self", |ui| self_row(app, ui));
                }
                for contact in &contacts {
                    ui.push_id(("contact", &contact.id), |ui| {
                        contact_row(app, ui, &contact.id, false)
                    });
                }
            }
            ui.add_space(8.0);
        });
}

/// The chat or invite link pasted into the search field, for its row and for
/// Enter alike. The locked folder's field, open or still closed, takes its
/// secret code and its own chats, never a link.
pub(super) fn pasted_link(app: &App) -> Option<crate::wa_link::WaLink> {
    if app.locked_folder || app.secret_code_matched() {
        return None;
    }
    crate::wa_link::parse(&app.search)
}

/// The row offering the chat or the group a pasted link names.
pub(super) fn link_row(
    app: &mut App,
    ui: &mut egui::Ui,
    link: &crate::wa_link::WaLink,
) -> egui::Response {
    let (icon, label) = match link {
        crate::wa_link::WaLink::Chat { phone, .. } => (
            Icon::MessageCircle,
            tr("Open chat with {number}").replace("{number}", &crate::util::phone(phone)),
        ),
        crate::wa_link::WaLink::Invite(_) => (Icon::Users, tr("Join group").to_owned()),
    };
    action_row(app, ui, icon, &label)
}

/// A row that starts something, drawn like a person's: an icon on the
/// accent colour where the photo would be. New chat's New group and Add
/// contact.
fn action_row(app: &App, ui: &mut egui::Ui, icon: Icon, label: &str) -> egui::Response {
    let palette = app.palette;
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), theme::ROW_HEIGHT),
        Sense::click(),
    );
    theme::reveal_focus(&response);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    if ui.is_rect_visible(rect) {
        if response.hovered() || response.has_focus() {
            widgets::row_highlight(ui, &palette, rect, palette.surface_hover);
        }
        let circle =
            Rect::from_center_size(pos2(rect.left() + 38.0, rect.center().y), Vec2::splat(48.0));
        ui.painter()
            .circle_filled(circle.center(), circle.width() / 2.0, palette.accent);
        theme::paint_icon(ui, icon, circle, 22.0, palette.on_accent);
        let left = rect.left() + 76.0;
        let line = widgets::line(
            ui,
            label,
            theme::medium(14.5),
            palette.text,
            rect.right() - 14.0 - left,
            1,
        );
        line.paint(
            ui,
            pos2(left, rect.center().y - line.size().y / 2.0),
            palette.text,
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Whether a row of `height` about to be laid out at the cursor lies
/// entirely outside the viewport.
fn offscreen(ui: &egui::Ui, height: f32) -> bool {
    let clip = ui.clip_rect();
    let top = ui.cursor().min.y;
    top + height <= clip.top() || top >= clip.bottom()
}

fn section(ui: &mut egui::Ui, palette: &Palette, label: &str) {
    ui.add_space(10.0);
    Frame::new()
        .inner_margin(Margin {
            left: 14,
            right: 14,
            top: 0,
            bottom: 10,
        })
        .show(ui, |ui| {
            theme::text(ui, label, theme::semibold(12.5), palette.accent);
        });
}

/// A message search result. Clicking it opens the chat at that message.
fn hit_row(app: &mut App, ui: &mut egui::Ui, hit: &Message) {
    let palette = app.palette;
    let title = match app.chat(&hit.chat) {
        Some(chat) => app.chat_title(&chat.clone()),
        None => app.display_name_or(&hit.chat, None),
    };
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), theme::ROW_HEIGHT),
        Sense::click(),
    );
    theme::reveal_focus(&response);
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            widgets::row_highlight(ui, &palette, rect, palette.surface_hover);
        }
        let avatar_rect =
            Rect::from_center_size(pos2(rect.left() + 38.0, rect.center().y), Vec2::splat(48.0));
        let picture = app.avatar(&hit.chat);
        widgets::paint_avatar(
            ui,
            &palette,
            avatar_rect,
            &title,
            &hit.chat,
            picture.as_deref(),
        );
        let left = rect.left() + 76.0;
        let right = rect.right() - 14.0;
        let stamp_galley = ui.painter().layout_no_wrap(
            crate::util::chat_stamp(app.locale, hit.timestamp),
            theme::regular(11.5),
            palette.dim,
        );
        let name_top = rect.top() + 14.0;
        ui.painter().galley(
            pos2(right - stamp_galley.size().x, name_top + 1.0),
            stamp_galley.clone(),
            palette.dim,
        );
        let name_width = (right - stamp_galley.size().x - 8.0 - left).max(0.0);
        let name = widgets::name_line(ui, &title, theme::medium(14.5), palette.text, name_width);
        name.paint(ui, pos2(left, name_top), palette.text);
        // Show the sender for group messages.
        let line_y = rect.top() + 38.0;
        let mut x = left;
        if hit.from_me {
            let who = widgets::line(
                ui,
                &format!("{}: ", tr("You")),
                theme::regular(13.0),
                palette.dim,
                (right - x) * 0.5,
                1,
            );
            who.paint(ui, pos2(x, line_y), palette.dim);
            x += who.size().x;
        } else if crate::model::ChatKind::from_id(&hit.chat) == crate::model::ChatKind::Group {
            let sender = app.display_name_or(&hit.sender, hit.sender_name.as_deref());
            let first = app.short_name(&hit.sender, &sender);
            let who = widgets::line(
                ui,
                &sender_prefix(first),
                theme::regular(13.0),
                palette.dim,
                (right - x) * 0.5,
                1,
            );
            who.paint(ui, pos2(x, line_y), palette.dim);
            x += who.size().x;
        }
        let words = widgets::line(
            ui,
            &app.preview_line(&hit.summary(), hit),
            theme::regular(13.0),
            palette.dim,
            (right - x).max(0.0),
            1,
        );
        words.paint(ui, pos2(x, line_y), palette.dim);
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.clicked() {
        app.actions.push(Action::OpenMessage {
            chat: hit.chat.clone(),
            message: hit.id.clone(),
        });
    }
}

/// A contact without a chat. Clicking starts one.
pub(super) fn contact_row(app: &mut App, ui: &mut egui::Ui, id: &str, selected: bool) {
    let name = app.display_name(id);
    let detail = crate::model::phone_of(id).map(crate::util::phone);
    if person_row(app, ui, id, &name, detail.as_deref(), selected).clicked() {
        app.actions.push(Action::StartChat {
            id: id.to_owned(),
            name,
            dismiss_dialog: true,
        });
    }
}

/// Offers the chat with ourselves, as "Name (You)" over "Message yourself".
pub(super) fn self_row(app: &mut App, ui: &mut egui::Ui) {
    let Some(me) = app.me.clone() else {
        return;
    };
    let name = app.self_title();
    let detail = crate::i18n::gettext(app.locale, "Message yourself");
    if person_row(app, ui, &me, &name, Some(detail.as_ref()), false).clicked() {
        app.actions.push(Action::MessageYourself);
    }
}

/// The contact whose row New chat last scrolled into view as its first match.
pub(crate) fn revealed_row_id() -> egui::Id {
    egui::Id::unique("person-row-revealed")
}

pub(super) fn person_row(
    app: &mut App,
    ui: &mut egui::Ui,
    id: &str,
    name: &str,
    detail: Option<&str>,
    selected: bool,
) -> egui::Response {
    let palette = app.palette;
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), theme::ROW_HEIGHT),
        Sense::click(),
    );
    // Read as the name and number painted on it: the row draws its text
    // itself, which a screen reader would not otherwise hear.
    response.widget_info(|| {
        let label = match detail {
            Some(detail) => format!("{name}, {detail}"),
            None => name.to_owned(),
        };
        egui::WidgetInfo::labeled(egui::Role::Button, true, label)
    });
    theme::reveal_focus(&response);
    let revealed = revealed_row_id();
    if selected {
        if ui
            .ctx()
            .data(|data| data.get_temp::<String>(revealed))
            .as_deref()
            != Some(id)
        {
            response.scroll_to_me(Some(egui::Align::Center));
            ui.ctx()
                .data_mut(|data| data.insert_temp(revealed, id.to_owned()));
        }
    } else if ui
        .ctx()
        .data(|data| data.get_temp::<String>(revealed))
        .as_deref()
        == Some(id)
    {
        ui.ctx().data_mut(|data| data.remove::<String>(revealed));
    }
    if ui.is_rect_visible(rect) {
        if selected {
            widgets::row_highlight(ui, &palette, rect, palette.surface_active);
        } else if response.hovered() {
            widgets::row_highlight(ui, &palette, rect, palette.surface_hover);
        }
        let avatar_rect =
            Rect::from_center_size(pos2(rect.left() + 38.0, rect.center().y), Vec2::splat(48.0));
        let picture = app.avatar(id);
        widgets::paint_avatar(ui, &palette, avatar_rect, name, id, picture.as_deref());
        let left = rect.left() + 76.0;
        let name_line = widgets::line(
            ui,
            name,
            theme::medium(14.5),
            palette.text,
            rect.right() - 14.0 - left,
            1,
        );
        name_line.paint(ui, pos2(left, rect.top() + 14.0), palette.text);
        if let Some(detail) = detail {
            let phone_line = widgets::line(
                ui,
                detail,
                theme::regular(13.0),
                palette.dim,
                rect.right() - 14.0 - left,
                1,
            );
            phone_line.paint(ui, pos2(left, rect.top() + 38.0), palette.dim);
        }
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn row(app: &mut App, ui: &mut egui::Ui, chat: &Chat) -> egui::Response {
    let palette = app.palette;
    let title = app.chat_title(chat);
    // While searching, the result reached with the arrows is the selection;
    // before any arrow press it stays the open chat, as a click leaves it.
    let selected = app
        .search_selected
        .as_ref()
        .filter(|_| !app.search.trim().is_empty())
        .or(app.open_chat.as_ref())
        .is_some_and(|selected| *selected == chat.id);
    let now = crate::util::now();
    let muted = chat.muted(now);
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), theme::ROW_HEIGHT),
        Sense::click(),
    );
    app.note_drag_over(&chat.id, rect);
    theme::reveal_focus(&response);
    // The preview area and the whole last message, when the row cuts it short.
    let mut full_preview: Option<(Rect, String, String)> = None;
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Button,
            ui.is_enabled(),
            selected,
            unread_announcement(&title, chat),
        )
    });
    if ui.is_rect_visible(rect) {
        if selected {
            widgets::row_highlight(ui, &palette, rect, palette.surface_active);
        } else if response.hovered() {
            widgets::row_highlight(ui, &palette, rect, palette.surface_hover);
        }
        let avatar_rect = Rect::from_center_size(
            pos2(rect.left() + row_layout::AVATAR_CENTER, rect.center().y),
            Vec2::splat(row_layout::AVATAR),
        );
        let picture = app.avatar(&chat.id);
        widgets::paint_avatar(
            ui,
            &palette,
            avatar_rect,
            &title,
            &chat.id,
            picture.as_deref(),
        );
        if chat.disappearing_timer().is_some() {
            widgets::paint_disappearing_badge(ui, &palette, avatar_rect);
        }

        let left = rect.left() + row_layout::TEXT_LEFT;
        let right = rect.right() - row_layout::RIGHT_INSET;
        let stamp = if chat.last_activity > 0 {
            crate::util::chat_stamp(app.locale, chat.last_activity)
        } else {
            String::new()
        };
        let unread = chat.looks_unread();
        let stamp_color = if unread && !muted {
            palette.accent
        } else {
            palette.dim
        };
        let stamp_galley =
            ui.painter()
                .layout_no_wrap(stamp, theme::regular(row_layout::STAMP_SIZE), stamp_color);
        let name_top = rect.top() + row_layout::NAME_TOP;
        ui.painter().galley(
            pos2(right - stamp_galley.size().x, name_top + 1.0),
            stamp_galley.clone(),
            stamp_color,
        );
        let mut name_right = right - stamp_galley.size().x - 8.0;
        // A community's chat says which community, or Announcements, on a
        // small badge at the name line's end, so the row keeps its height.
        if let Some((badge, color)) = super::communities::chat_badge(app, chat) {
            let line_height = ui
                .painter()
                .layout_no_wrap(
                    "A".to_owned(),
                    theme::medium(row_layout::NAME_SIZE),
                    palette.text,
                )
                .size()
                .y;
            // At most half the room, so the chat's own name stays readable.
            let width = super::communities::paint_card_badge(
                ui,
                &palette,
                &badge,
                color,
                (name_right - left) * 0.5,
                name_right,
                name_top + line_height / 2.0,
            );
            if width > 0.0 {
                name_right -= width + 6.0;
            }
        }
        let name_width = (name_right - left).max(0.0);
        let name_font = if unread {
            theme::semibold(row_layout::NAME_SIZE)
        } else {
            theme::medium(row_layout::NAME_SIZE)
        };
        let name = widgets::name_line(ui, &title, name_font, palette.text, name_width);
        name.paint(ui, pos2(left, name_top), palette.text);

        // Leave room for badges beside the latest-message preview.
        let mut badge_right = right;
        let line_y = rect.top() + row_layout::LINE_TOP;
        if unread {
            let width = widgets::unread_indicator(
                ui,
                &palette,
                pos2(badge_right - 10.0, line_y + 8.0),
                chat.unread,
                chat.marked_unread,
                muted,
            );
            badge_right -= width + 6.0;
        }
        if chat.unread > 0 && chat.unread_mention.is_some() {
            // A mention calls even in a muted chat, as on WhatsApp.
            let width =
                widgets::mention_badge(ui, &palette, pos2(badge_right - 10.0, line_y + 8.0));
            badge_right -= width + 6.0;
        }
        if muted {
            let icon_rect =
                Rect::from_center_size(pos2(badge_right - 8.0, line_y + 8.0), Vec2::splat(15.0));
            Icon::VolumeX
                .image(palette.dim, 15.0)
                .paint_at(ui, icon_rect);
            badge_right -= 20.0;
        }
        if chat.pinned {
            let icon_rect =
                Rect::from_center_size(pos2(badge_right - 8.0, line_y + 8.0), Vec2::splat(14.0));
            Icon::Pin.image(palette.dim, 14.0).paint_at(ui, icon_rect);
            badge_right -= 20.0;
        }
        let mut x = left;
        let typing = app.typing_in(&chat.id);
        let mut preview_color = if unread && !muted {
            palette.secondary
        } else {
            palette.dim
        };
        let preview = if !typing.is_empty() {
            let recording = typing[0].2 == crate::model::ChatActivity::RecordingAudio;
            let who = if chat.is_group() && recording {
                tr("{name} is recording audio…")
                    .replace("{name}", typing[0].1.trim_start_matches('~'))
            } else if chat.is_group() {
                tr("{name} is typing…").replace("{name}", typing[0].1.trim_start_matches('~'))
            } else if recording {
                tr("recording audio…").to_owned()
            } else {
                tr("typing…").to_owned()
            };
            widgets::line(
                ui,
                &who,
                theme::medium(13.0),
                palette.accent,
                badge_right - x,
                1,
            )
        } else if let Some(draft) = app.draft_preview(&chat.id) {
            // Unsent text waits here as in WhatsApp, marked in the accent.
            let label = format!("{} ", crate::i18n::gettext(app.locale, "Draft:"));
            let label = widgets::line(
                ui,
                &label,
                theme::medium(13.0),
                palette.accent,
                (badge_right - x) * 0.5,
                1,
            );
            let width = label.size().x;
            label.paint(ui, pos2(x, line_y), palette.accent);
            x += width;
            widgets::line(
                ui,
                &draft,
                theme::regular(13.0),
                preview_color,
                (badge_right - x).max(0.0),
                1,
            )
        } else if let Some(reaction) = chat
            .last_reaction
            .as_ref()
            .filter(|reaction| reaction.timestamp >= chat.last_message_at)
        {
            let template = if reaction.from_me {
                crate::i18n::gettext(app.locale, "You reacted {emoji} to \"{message}\"")
                    .into_owned()
            } else if chat.is_group() {
                let sender = app.display_name_or(&reaction.sender, reaction.sender_name.as_deref());
                let first = app.short_name(&reaction.sender, &sender);
                crate::i18n::gettext(app.locale, "{name} reacted {emoji} to \"{message}\"")
                    .replace("{name}", first)
            } else {
                crate::i18n::gettext(app.locale, "Reacted {emoji} to \"{message}\"").into_owned()
            };
            let target = app.resolve_mention_tokens(&reaction.target_summary);
            let text = template
                .replace("{emoji}", &reaction.emoji)
                .replace("{message}", &target);
            widgets::line(
                ui,
                &crate::markup::plain(&text, &[]),
                theme::regular(13.0),
                preview_color,
                (badge_right - x).max(0.0),
                1,
            )
        } else if let Some(last) = &chat.last {
            let mut prefix = String::new();
            let preview_kind = last.preview_kind();
            let is_call = matches!(
                preview_kind,
                Some(crate::model::PreviewKind::MissedCall | crate::model::PreviewKind::Call)
            );
            if last.from_me && !is_call {
                let tick_rect =
                    Rect::from_center_size(pos2(x + 8.0, line_y + 8.0), Vec2::splat(16.0));
                widgets::ticks(ui, &palette, tick_rect, last.status);
                x += 20.0;
            } else if !last.from_me && chat.is_group() {
                let sender = app.display_name_or(&last.sender, last.sender_name.as_deref());
                let first = app.short_name(&last.sender, &sender);
                prefix = sender_prefix(first);
                let sender = widgets::line(
                    ui,
                    &prefix,
                    theme::regular(13.0),
                    preview_color,
                    (badge_right - x) * 0.5,
                    1,
                );
                let width = sender.size().x;
                sender.paint(ui, pos2(x, line_y), preview_color);
                x += width;
            }
            let preview_icon = preview_kind.map(|kind| {
                use crate::model::PreviewKind;
                match kind {
                    PreviewKind::MissedCall => {
                        preview_color = palette.danger;
                        (Icon::PhoneMissed, palette.danger)
                    }
                    PreviewKind::Call => (Icon::Phone, preview_color),
                    PreviewKind::Photo => (Icon::Image, preview_color),
                    PreviewKind::Video => (Icon::Video, preview_color),
                    PreviewKind::Gif => (Icon::Gif, preview_color),
                    PreviewKind::Voice => (Icon::Mic, preview_color),
                    PreviewKind::Audio => (Icon::Music, preview_color),
                    PreviewKind::Document => (Icon::FileText, preview_color),
                    PreviewKind::Sticker => (Icon::Sticker, preview_color),
                    PreviewKind::Location => (Icon::MapPin, preview_color),
                    PreviewKind::Contact => (Icon::Contact, preview_color),
                    PreviewKind::Poll => (Icon::ListChecks, preview_color),
                    PreviewKind::ViewOnce => (Icon::ViewOnce, preview_color),
                    PreviewKind::Deleted => (Icon::Ban, preview_color),
                    PreviewKind::PhoneOnly => (Icon::Smartphone, preview_color),
                }
            });
            let icon_x = x;
            if preview_icon.is_some() {
                x += 17.0;
            }
            // The row runs the message's lines together, as WhatsApp and
            // Telegram do, so a short first line reads on to an ellipsis
            // instead of looking like the whole message.
            let text = crate::markup::plain(&app.resolve_mention_tokens(last.preview_text()), &[]);
            let accessible = crate::markup::plain(&app.resolve_mention_tokens(&last.full), &[])
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            let words = widgets::line(
                ui,
                &text.split_whitespace().collect::<Vec<_>>().join(" "),
                theme::regular(13.0),
                preview_color,
                (badge_right - x).max(0.0),
                1,
            )
            .with_accessible_text(accessible);
            if let Some((icon, tint)) = preview_icon {
                let icon_rect = Rect::from_center_size(
                    pos2(icon_x + 6.5, line_y + words.size().y / 2.0 + 0.5),
                    Vec2::splat(13.0),
                );
                icon.image(tint, 13.0).paint_at(ui, icon_rect);
            }
            // Offer the whole message when the row cut it short or ran its
            // lines together.
            if words.galley.elided || last.full.trim_end() != last.summary {
                let area = Rect::from_min_max(
                    pos2(left, line_y - 4.0),
                    pos2(badge_right, line_y + words.size().y.max(16.0) + 4.0),
                );
                full_preview = Some((area, prefix, last.full.clone()));
            }
            words
        } else {
            widgets::line(ui, "", theme::regular(13.0), preview_color, 1.0, 1)
        };
        preview.paint(ui, pos2(x, line_y), preview_color);
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if let Some((area, prefix, full)) = full_preview {
        full_preview_tooltip(app, ui, &chat.id, area, &prefix, &full);
    }
    if response.clicked() {
        app.actions.push(Action::OpenChat(chat.id.clone()));
    }
    let menu_palette = palette;
    // The favorite item is translated, so its width counts in the reader's
    // language.
    // Every row is measured in the reader's language, so the menu is as wide
    // as its longest label there; a row left out could be cut short (#1162).
    let favorite_label = if chat.favorite {
        crate::i18n::gettext(app.locale, "Remove from favorites")
    } else {
        crate::i18n::gettext(app.locale, "Add to favorites")
    };
    let menu_width = widgets::menu_width(
        ui,
        &[
            tr("Mark as read"),
            tr("Mark as unread"),
            tr("Pin to top"),
            tr("Unpin"),
            favorite_label.as_ref(),
            tr("Archive"),
            tr("Unarchive"),
            &crate::i18n::gettext(app.locale, "Leave group"),
            &crate::i18n::gettext(app.locale, "Leave channel"),
            tr("Unmute"),
            tr("Lock chat"),
            tr("Unlock chat"),
            tr("Info"),
            tr("Delete chat"),
            tr("Add to contacts"),
            tr("Rename"),
            tr("Block…"),
            tr("Unblock"),
            tr("Copy number"),
        ],
        true,
    )
    // Submenu rows also carry a chevron.
    .max(
        widgets::menu_width(
            ui,
            &[
                tr("Notification sound"),
                tr("Mute…"),
                &crate::i18n::gettext(app.locale, "Labels"),
            ],
            true,
        ) + 24.0,
    )
    .max(190.0);
    let popup = egui::Popup::context_menu(&response)
        .width(menu_width)
        .frame(widgets::menu_frame(&menu_palette));
    #[cfg(any(test, feature = "demo"))]
    let popup = if app.open_chat_menu.as_deref() == Some(chat.id.as_str()) {
        popup
            .open_memory(Some(egui::SetOpenCommand::Bool(true)))
            .at_position(response.rect.left_top() + vec2(12.0, 8.0))
    } else {
        popup
    };
    popup.show(|ui| context_menu(app, ui, chat, &menu_palette));
    response
}

/// Where a chat row puts its parts, from the row's left and top edges. Other
/// lists beside the rail (Updates) lay their rows out the same way, so their
/// avatars and lines sit where the chats' do.
pub(crate) mod row_layout {
    /// The avatar's side, and its centre's distance from the row's left.
    pub const AVATAR: f32 = 48.0;
    pub const AVATAR_CENTER: f32 = 38.0;
    /// Where the name and the line under it start.
    pub const TEXT_LEFT: f32 = 76.0;
    /// The room right of the time and the badges.
    pub const RIGHT_INSET: f32 = 14.0;
    /// The top of the name, and of the line under it.
    pub const NAME_TOP: f32 = 14.0;
    pub const LINE_TOP: f32 = 38.0;
    /// The name's and the line's sizes, and the time's.
    pub const NAME_SIZE: f32 = 14.5;
    pub const LINE_SIZE: f32 = 13.0;
    pub const STAMP_SIZE: f32 = 11.5;
}

/// The widest a chat row's full-message tooltip grows before it wraps.
const FULL_PREVIEW_WIDTH: f32 = 360.0;
/// Lines a full-message tooltip shows before it ends in an ellipsis.
const FULL_PREVIEW_ROWS: usize = 12;
/// Characters of a message the tooltip lays out: far more than its rows
/// hold, so a very long message costs no more than a long one.
const FULL_PREVIEW_CHARS: usize = 2_000;

/// What a group row shows before its last message: the sender's name and a
/// colon. The name is isolated so a right-to-left one keeps the colon after
/// it, on its right, rather than taking the colon to its other side.
pub fn sender_prefix(name: &str) -> String {
    format!("{}: ", crate::bidi::isolate(name))
}

/// Where a chat row's latest-message preview sits, for hover tests.
pub fn preview_id(chat: &str) -> egui::Id {
    egui::Id::unique(("chat-preview", chat))
}

/// Shows the whole last message while the pointer rests on a chat row's
/// cut-short preview, as WhatsApp Web does. It keeps out of the way of an
/// open menu and of a drag.
fn full_preview_tooltip(
    app: &App,
    ui: &egui::Ui,
    chat: &str,
    area: Rect,
    prefix: &str,
    full: &str,
) {
    let hover = ui.interact(area, preview_id(chat), Sense::hover());
    if egui::Popup::is_any_open(ui.ctx()) || ui.ctx().dragged_id().is_some() {
        return;
    }
    egui::Tooltip::for_enabled(&hover)
        .width(FULL_PREVIEW_WIDTH)
        .show(|ui| {
            let full: String = full.chars().take(FULL_PREVIEW_CHARS).collect();
            let text = format!(
                "{prefix}{}",
                crate::markup::plain(&app.resolve_mention_tokens(&full), &[])
            );
            let color = ui.visuals().text_color();
            let line = widgets::line(
                ui,
                text.trim_end(),
                theme::regular(13.0),
                color,
                FULL_PREVIEW_WIDTH,
                FULL_PREVIEW_ROWS,
            );
            let (rect, _) = ui.allocate_exact_size(line.size(), Sense::hover());
            line.paint(ui, rect.min, color);
        });
}

/// Height of one avatar cell in the collapsed list.
const COMPACT_CELL: f32 = 52.0;
/// Avatar size inside a collapsed cell.
const COMPACT_AVATAR: f32 = 36.0;
/// Height of the fade over the rail's avatars where they scroll on.
const COMPACT_FADE: f32 = 16.0;

/// Where one avatar in the collapsed chat list was drawn.
pub fn compact_chat_id(chat: &str) -> egui::Id {
    egui::Id::unique(("chat-rail", chat))
}

/// Width of the navigation rail, which the chats' avatars fill while the
/// list is hidden. On macOS the traffic lights reach past it, over the
/// header beside it.
pub fn compact_width(ctx: &egui::Context, rail: bool) -> f32 {
    if rail {
        super::rail::WIDTH
    } else {
        COMPACT_WIDTH.max(theme::traffic_light_inset(ctx))
    }
}

/// Width of the collapsed list without the rail.
const COMPACT_WIDTH: f32 = 60.0;
/// Height of its top row, level with the conversation header.
const COMPACT_HEADER: f32 = 60.0;

/// The chat list collapsed to avatars, when there is no rail: the list is
/// out of the way, but every chat is still one click away.
pub fn compact_show(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    // Its own panel id: sharing the full list's would hand that resizable
    // panel this narrow width, and it would save it as the list's width.
    let panel = egui::Panel::left("chat-rail")
        .resizable(false)
        .exact_size(compact_width(ui.ctx(), false))
        .show_separator_line(false)
        .frame(Frame::new().fill(palette.panel).inner_margin(Margin::ZERO));
    let response = panel.show(ui, |ui| {
        let inset = theme::traffic_light_inset(ui.ctx());
        if inset > 0.0 {
            // The traffic lights take the top row; the button goes below.
            let (strip, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), COMPACT_HEADER), Sense::hover());
            super::titlebar_drag(ui, strip);
        }
        ui.allocate_ui_with_layout(
            vec2(
                ui.available_width(),
                if inset > 0.0 { 44.0 } else { COMPACT_HEADER },
            ),
            Layout::centered_and_justified(egui::Direction::TopDown),
            |ui| {
                if theme::icon_button(
                    ui,
                    Icon::PanelLeft,
                    18.0,
                    palette.secondary,
                    palette.text,
                    &super::keys::label(tr("Show the chat list (Ctrl+B)")),
                )
                .tab_stop(Stop::Sidebar)
                .clicked()
                {
                    app.actions.push(Action::ToggleSidebar);
                }
            },
        );
        compact_list(app, ui);
    });
    // Separate the rail from the conversation, exactly as the full list does.
    widgets::paint_edge_beside(ui, &palette, response.response.rect);
}

/// The rail's avatars while the list is hidden: the chats the full list
/// would show right now, under the same filter, search, archive, and
/// locked-folder state.
pub(super) fn compact_list(app: &mut App, ui: &mut egui::Ui) {
    // The copies a narrow window's slide draws show the real column's
    // offset, and leave its requests and carried scroll to it.
    let copy = ui
        .ctx()
        .data(|data| data.get_temp::<bool>(slide_copy_id()))
        .is_some();
    let to_top = !copy && std::mem::take(&mut app.scroll_chats_to_top);
    if !app.locked_folder_open() && app.secret_code_matched() {
        // As in the full list, the secret code reveals only the way in.
        compact_locked_entry(app, ui);
        return;
    }
    let order = app.visible_chat_indices();
    let mut scroll_area = egui::ScrollArea::vertical()
        .id_salt("chat-rail")
        .auto_shrink([false, false]);
    let list_id = ui.make_persistent_id(egui::IdSalt::new("chat-rail"));
    if let Some(offset) = widgets::take_scroll_offset(ui.ctx(), list_id) {
        scroll_area = scroll_area.vertical_scroll_offset(offset.y);
    }
    if to_top && near_top(ui, "chat-rail", COMPACT_CELL) {
        scroll_area = scroll_area.vertical_scroll_offset(0.0);
    }
    if copy
        && let Some(offset) = ui
            .ctx()
            .data(|data| data.get_temp::<f32>(shared_offset_id().with("rail")))
    {
        scroll_area = scroll_area.vertical_scroll_offset(offset);
    }
    // While the rail shows only part of this column, egui would reveal a
    // focused avatar in that part, and the rail then scrolls the column
    // under it. The rail scrolls first; the avatar is revealed in the whole
    // column the frame after.
    let column_shown = ui
        .clip_rect()
        .contains_rect(ui.available_rect_before_wrap());
    let refocus_id = list_id.with("refocus");
    let refocus = ui
        .ctx()
        .data_mut(|data| data.remove_temp::<crate::model::ChatId>(refocus_id))
        .filter(|_| !copy);
    // Alt+Up/Down reveals the chat it opens here too.
    let target_row = app
        .scroll_chat_into_view
        .as_ref()
        .or(refocus.as_ref())
        .filter(|_| !copy)
        .and_then(|target| {
            order
                .iter()
                .position(|&index| app.chats[index].id == *target)
        });
    if let Some(target_row) = target_row {
        let current = egui::scroll_area::State::load(ui.ctx(), list_id)
            .unwrap_or_default()
            .clamped_offset()
            .y;
        let offset = row_scroll_offset(
            current,
            ui.available_height(),
            target_row,
            COMPACT_CELL,
            ui.spacing().item_spacing.y,
        );
        scroll_area = scroll_area.vertical_scroll_offset(offset);
        app.scroll_chat_into_view = None;
    }
    let pane = crate::app::ScrollPane::Chats;
    let carried = if copy {
        0.0
    } else {
        app.scroll_route.take(pane)
    };
    // Only the avatars on screen are laid out, however many chats there are.
    let output = scroll_area.show_rows(ui, COMPACT_CELL, order.len(), |ui, range| {
        let mut focused = None;
        if carried != 0.0 {
            ui.scroll_with_delta_animation(
                vec2(0.0, carried),
                egui::style::ScrollAnimation::none(),
            );
        }
        let shown: Vec<Chat> = order[range]
            .iter()
            .map(|&index| app.chats[index].clone())
            .collect();
        for chat in &shown {
            let response = ui
                .push_id(("chat", &chat.id), |ui| {
                    compact_row(app, ui, chat, column_shown)
                })
                .inner;
            if response.clicked() && !app.locked_folder_open() && !app.show_archived {
                app.actions.push(Action::KeepUnread(chat.id.clone()));
            }
            if response.has_focus() {
                focused = Some((response, chat.id.clone()));
            }
        }
        focused
    });
    // The rail itself scrolls in a short window. The inner scroll area has
    // consumed the avatar's focus target; reveal its viewport in the outer
    // one as well, so a focused avatar cannot stay clipped by the rail.
    if let Some((mut focused, chat)) = output.inner {
        let revealing = focused.gained_focus() && !column_shown;
        focused.rect = output.inner_rect;
        focused.interact_rect = focused.rect.intersect(ui.clip_rect());
        theme::reveal_focus_in(ui, &focused);
        if revealing && !copy {
            ui.ctx().data_mut(|data| data.insert_temp(refocus_id, chat));
            ui.ctx().request_repaint();
        }
    }
    if !copy {
        ui.ctx().data_mut(|data| {
            data.insert_temp(
                shared_offset_id().with("rail"),
                output.state.clamped_offset().y,
            );
        });
        app.scroll_route.place(pane, output.inner_rect);
    }
    // Avatars cut off at either end fade into the rail, which says the
    // column scrolls on.
    let palette = app.palette;
    let fade = if app.settings.rail_layout {
        palette.rail()
    } else {
        palette.panel
    };
    {
        let rect = output.inner_rect;
        let offset = output.state.clamped_offset().y;
        if offset > 0.5 {
            widgets::fade_top(ui, rect, COMPACT_FADE, fade);
        }
        if output.content_size.y - offset - rect.height() > 0.5 {
            widgets::fade_bottom(ui, rect, COMPACT_FADE, fade);
        }
    }
    #[cfg(test)]
    ui.ctx().data_mut(|data| {
        data.insert_temp(
            list_offset_id().with("compact"),
            output.state.clamped_offset().y,
        );
        data.insert_temp(list_offset_id().with("compact-viewport"), output.inner_rect);
        data.insert_temp(list_offset_id().with("compact-id"), output.id);
    });
}

/// The collapsed form of the entry the secret code reveals.
fn compact_locked_entry(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), COMPACT_CELL), Sense::click());
    theme::reveal_focus(&response);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), tr("Locked chats"))
    });
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            ui.painter().rect_filled(
                Rect::from_center_size(rect.center(), Vec2::splat(COMPACT_CELL - 4.0)),
                egui::CornerRadius::same(theme::RADIUS),
                palette.surface_hover,
            );
        }
        Icon::LockOpen
            .image(palette.accent, 22.0)
            .paint_at(ui, Rect::from_center_size(rect.center(), Vec2::splat(22.0)));
    }
    ui.ctx()
        .data_mut(|data| data.insert_temp(compact_locked_id(), response.rect));
    if response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tr("Locked chats"))
        .clicked()
    {
        app.actions.push(Action::OpenLockedFolder);
    }
}

/// Where the collapsed locked-chats entry was drawn.
fn compact_locked_id() -> egui::Id {
    egui::Id::unique("chat-rail-locked")
}

/// One avatar in the collapsed chat list: a click opens the chat, hovering
/// names it, and unread chats carry the same badge as a full row.
fn compact_row(app: &mut App, ui: &mut egui::Ui, chat: &Chat, reveal: bool) -> egui::Response {
    let palette = app.palette;
    let title = app.chat_title(chat);
    let selected = app.open_chat.as_deref() == Some(chat.id.as_str());
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), COMPACT_CELL), Sense::click());
    app.note_drag_over(&chat.id, rect);
    // A short window leaves the rail's avatars little more than one row.
    if reveal {
        theme::reveal_focus(&response);
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Button,
            ui.is_enabled(),
            selected,
            unread_announcement(&title, chat),
        )
    });
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            ui.painter().rect_filled(
                Rect::from_center_size(rect.center(), Vec2::splat(COMPACT_CELL - 4.0)),
                egui::CornerRadius::same(theme::RADIUS),
                palette.surface_hover,
            );
        }
        let avatar_rect = Rect::from_center_size(rect.center(), Vec2::splat(COMPACT_AVATAR));
        let picture = app.avatar(&chat.id);
        widgets::paint_avatar(
            ui,
            &palette,
            avatar_rect,
            &title,
            &chat.id,
            picture.as_deref(),
        );
        if chat.disappearing_timer().is_some() {
            widgets::paint_disappearing_badge(ui, &palette, avatar_rect);
        }
        if selected {
            // A short accent bar stands in for the selected row's background.
            ui.painter().rect_filled(
                Rect::from_min_size(
                    pos2(rect.left() + 1.0, rect.center().y - 11.0),
                    vec2(3.0, 22.0),
                ),
                1.5,
                palette.accent,
            );
        }
        if chat.looks_unread() {
            // Top right, clear of the disappearing-messages timer in the
            // bottom right corner. A muted chat's badge is dimmed, as in the
            // full row.
            widgets::unread_indicator(
                ui,
                &palette,
                compact_badge_center(avatar_rect),
                chat.unread,
                chat.marked_unread,
                chat.muted(crate::util::now()),
            );
        }
    }
    ui.ctx()
        .data_mut(|data| data.insert_temp(compact_chat_id(&chat.id), response.rect));
    let response = response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(title);
    if response.clicked() {
        app.actions.push(Action::OpenChat(chat.id.clone()));
    }
    response
}

/// Centre of the unread badge on a collapsed avatar. A "99+" badge, the
/// widest, still ends inside the rail.
fn compact_badge_center(avatar: Rect) -> egui::Pos2 {
    pos2(avatar.right() - 10.0, avatar.top() + 2.0)
}

/// "Block…" or "Unblock" for a person's chat, the same in the chat list and
/// the chat header. It waits for a connection and for a change on its way.
pub(crate) fn block_menu_item(app: &mut App, ui: &mut egui::Ui, palette: &Palette, chat: &Chat) {
    if !app.can_block(&chat.id) {
        return;
    }
    let enabled = app.is_connected() && !app.blocking.contains(&chat.id);
    if chat.blocked {
        if widgets::menu_item_enabled(ui, palette, Some(Icon::CircleCheck), tr("Unblock"), enabled)
        {
            app.actions.push(Action::SetBlocked(chat.id.clone(), false));
        }
    } else if widgets::menu_item_enabled(ui, palette, Some(Icon::Ban), tr("Block…"), enabled) {
        app.actions
            .push(Action::ShowDialog(Dialog::ConfirmBlock(chat.id.clone())));
    }
}

fn context_menu(app: &mut App, ui: &mut egui::Ui, chat: &Chat, palette: &Palette) {
    if chat.looks_unread()
        && widgets::menu_item(ui, palette, Some(Icon::CheckCheck), tr("Mark as read"))
    {
        app.actions.push(Action::MarkRead(chat.id.clone()));
    }
    if !chat.looks_unread()
        && widgets::menu_item(ui, palette, Some(Icon::MessageCircle), tr("Mark as unread"))
    {
        app.actions.push(Action::MarkUnread(chat.id.clone()));
    }
    if widgets::menu_item(
        ui,
        palette,
        Some(if chat.pinned { Icon::PinOff } else { Icon::Pin }),
        if chat.pinned {
            tr("Unpin")
        } else {
            tr("Pin to top")
        },
    ) {
        app.actions
            .push(Action::SetPinned(chat.id.clone(), !chat.pinned));
    }
    // Channels cannot be favorites, as on the phone.
    if !chat.is_channel() {
        // Bound before the call so the translated text outlives the borrow.
        let favorite_label = if chat.favorite {
            crate::i18n::gettext(app.locale, "Remove from favorites")
        } else {
            crate::i18n::gettext(app.locale, "Add to favorites")
        };
        if widgets::menu_item(ui, palette, Some(Icon::Heart), favorite_label.as_ref()) {
            app.actions
                .push(Action::SetFavorite(chat.id.clone(), !chat.favorite));
        }
    }
    if widgets::menu_item(
        ui,
        palette,
        Some(Icon::Archive),
        if chat.archived {
            tr("Unarchive")
        } else {
            tr("Archive")
        },
    ) {
        app.actions
            .push(Action::SetArchived(chat.id.clone(), !chat.archived));
    }
    // Bound before the call so the translated text outlives the borrow.
    let leave_label = if chat.is_channel() {
        crate::i18n::gettext(app.locale, "Leave channel")
    } else {
        crate::i18n::gettext(app.locale, "Leave group")
    };
    if chat.can_leave(&app.our_ids())
        && widgets::menu_item(ui, palette, Some(Icon::LogOut), leave_label.as_ref())
    {
        app.actions
            .push(Action::ShowDialog(Dialog::ConfirmLeaveGroup(
                chat.id.clone(),
            )));
    }
    let now = crate::util::now();
    if chat.muted(now) {
        if widgets::menu_item(ui, palette, Some(Icon::Bell), tr("Unmute")) {
            app.actions.push(Action::SetMuted(chat.id.clone(), None));
        }
    } else {
        let choices = [
            (tr("For 8 hours"), Some(now + 8 * 3600)),
            (tr("For a week"), Some(now + 7 * 86_400)),
            (tr("Indefinitely"), Some(0)),
        ];
        let entries: Vec<&str> = choices.iter().map(|(label, _)| *label).collect();
        widgets::submenu(ui, palette, Icon::BellOff, tr("Mute…"), &entries, |ui| {
            for (label, until) in choices {
                if widgets::menu_item(ui, palette, None, label) {
                    app.actions.push(Action::SetMuted(chat.id.clone(), until));
                    ui.close();
                }
            }
        });
    }
    sound_menu(app, ui, palette, chat);
    labels::chat_menu(app, ui, chat, palette);
    if widgets::menu_item(
        ui,
        palette,
        Some(if chat.locked {
            Icon::LockOpen
        } else {
            Icon::Lock
        }),
        if chat.locked {
            tr("Unlock chat")
        } else {
            tr("Lock chat")
        },
    ) {
        app.actions.push(if chat.locked {
            Action::SetLocked(chat.id.clone(), false)
        } else {
            Action::ShowDialog(Dialog::ConfirmLockChat(chat.id.clone()))
        });
    }
    block_menu_item(app, ui, palette, chat);
    // The same as in the chat's info: it opens there, with the name being edited.
    if !chat.is_group()
        && !chat.is_channel()
        && app.me.as_deref() != Some(chat.id.as_str())
        && app.phone_of(&chat.id).is_some()
    {
        let label = if app.saved_name(&chat.id).is_some() {
            tr("Rename")
        } else {
            tr("Add to contacts")
        };
        if widgets::menu_item(ui, palette, Some(Icon::User), label) {
            let name = app.chat_title(chat);
            // The editor opens in the info panel, beside the chat.
            app.actions.push(Action::OpenChat(chat.id.clone()));
            app.actions.push(Action::OpenInfo(chat.id.clone()));
            app.actions.push(Action::EditContact {
                id: chat.id.clone(),
                name: name.trim_start_matches('~').to_owned(),
            });
        }
    }
    widgets::menu_separator(ui, palette);
    if let Some(phone) = chat.phone()
        && widgets::menu_item(ui, palette, Some(Icon::Copy), tr("Copy number"))
    {
        app.actions.push(Action::CopyText(format!("+{phone}")));
    }
    if widgets::menu_item(ui, palette, Some(Icon::Info), tr("Info")) {
        // The panel sits beside the conversation, so the chat opens first.
        app.actions.push(Action::OpenChat(chat.id.clone()));
        app.actions.push(Action::OpenInfo(chat.id.clone()));
    }
    // Deleting reaches the phone, so it waits for a connection.
    let connected = matches!(app.link, LinkStatus::Connected);
    if widgets::menu_item_enabled(ui, palette, Some(Icon::Trash), tr("Delete chat"), connected) {
        app.actions
            .push(Action::ShowDialog(Dialog::ConfirmDeleteChat(
                chat.id.clone(),
            )));
    }
}

/// What a screen reader reads out for a chat's unread state. A chat marked
/// unread by hand has no count to read, so it must not announce zero.
fn unread_announcement(title: &str, chat: &Chat) -> String {
    if chat.marked_unread && chat.unread == 0 {
        tr("{title}, unread").replace("{title}", title)
    } else if chat.unread > 0 && chat.unread_mention.is_some() {
        tr("{title}, {count} unread messages, mentioned you")
            .replace("{title}", title)
            .replace("{count}", &chat.unread.to_string())
    } else {
        tr("{title}, {count} unread messages")
            .replace("{title}", title)
            .replace("{count}", &chat.unread.to_string())
    }
}

/// A chat's own notification sound, overriding Settings for this chat.
fn sound_menu(app: &mut App, ui: &mut egui::Ui, palette: &Palette, chat: &Chat) {
    use crate::settings::NotificationSound;
    let sounds = [
        (None, tr("Default")),
        (Some(NotificationSound::Receive), "Pidgin"),
        (Some(NotificationSound::Alert), tr("Pidgin alert")),
        (Some(NotificationSound::System), tr("System sound")),
        (Some(NotificationSound::None), tr("No sound")),
    ];
    let custom = match &chat.notification_sound {
        Some(NotificationSound::Custom(path)) => Some(path.file_name().map_or_else(
            || tr("Custom").to_owned(),
            |name| name.to_string_lossy().into_owned(),
        )),
        _ => None,
    };
    let entries: Vec<&str> = sounds
        .iter()
        .map(|(_, label)| *label)
        .chain(custom.as_deref())
        .chain([tr("Choose a file…")])
        .collect();
    widgets::submenu(
        ui,
        palette,
        Icon::Volume2,
        tr("Notification sound"),
        &entries,
        |ui| {
            let current = chat.notification_sound.clone();
            for (sound, label) in sounds {
                let checked = current == sound;
                if widgets::menu_item(ui, palette, checked.then_some(Icon::Check), label) {
                    app.actions.push(Action::SetChatSound {
                        chat: chat.id.clone(),
                        sound,
                    });
                    ui.close();
                }
            }
            if let Some(name) = &custom {
                widgets::menu_item(ui, palette, Some(Icon::Check), name);
            }
            if widgets::menu_item(ui, palette, None, tr("Choose a file…")) {
                app.actions.push(Action::PickChatSound(chat.id.clone()));
                ui.close();
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A header title shows only when it fits before its buttons, whatever
    /// the language makes of it.
    #[test]
    fn header_titles_make_way_for_their_buttons() {
        let spacing = 8.0;
        // Two 30-point buttons take 30 + 8 + 30 = 68 points, and the title
        // keeps 8 from them.
        let two = row_width(2, 30.0, spacing);
        assert_eq!(two, 68.0);
        assert!(title_fits(100.0, 176.0, two, spacing));
        assert!(!title_fits(100.0, 175.0, two, spacing));
        // A third button, the Settings one off macOS, needs 38 more.
        let three = row_width(3, 30.0, spacing);
        assert!(!title_fits(100.0, 176.0, three, spacing));
        assert!(title_fits(100.0, 214.0, three, spacing));
        assert_eq!(row_width(0, 30.0, spacing), 0.0);
    }

    /// The title measures its room from the list the header draws: New chat,
    /// and Hide the chat list only when the window is wide enough to show the
    /// list beside a chat. Calls, Starred and Settings are in the rail.
    #[test]
    fn header_buttons_follow_the_width() {
        use HeaderButton::{HideList, NewChat};
        let buttons = |width: f32| {
            let ctx = egui::Context::default();
            let mut buttons = Vec::new();
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(width, 600.0),
                    )),
                    ..Default::default()
                },
                |ui| buttons = header_buttons(ui.ctx(), false),
            );
            output.textures_delta.clear();
            buttons
        };
        assert_eq!(buttons(1000.0), [NewChat, HideList]);
        assert_eq!(buttons(400.0), [NewChat]);
    }

    /// The Calls tab's header carries New call, as WhatsApp's Calls pane
    /// does; the new-call list's header and the starred messages' have none.
    #[test]
    fn the_calls_tab_header_offers_a_new_call() {
        use HeaderButton::NewCall;
        let root = tempfile::tempdir().unwrap();
        let (mut app, _) = App::headless(
            crate::paths::AppDirs::under(root.path()),
            crate::settings::Settings::default(),
        );
        app.settings.rail_layout = true;
        app.page = Page::Calls;
        let ctx = egui::Context::default();
        assert_eq!(list_header_buttons(&app, &ctx), [NewCall]);
        app.new_call = true;
        assert!(list_header_buttons(&app, &ctx).is_empty());
        app.page = Page::Chats;
        app.show_starred = true;
        assert!(list_header_buttons(&app, &ctx).is_empty());
    }

    /// Without the rail, the Updates page trades the menu for the red X back
    /// to the chats; every other page keeps the menu.
    #[test]
    fn the_updates_page_without_the_rail_closes_with_a_red_x() {
        use HeaderButton::{CloseUpdates, Menu, NewStatus};
        let root = tempfile::tempdir().unwrap();
        let (mut app, _) = App::headless(
            crate::paths::AppDirs::under(root.path()),
            crate::settings::Settings::default(),
        );
        app.settings.rail_layout = false;
        let ctx = egui::Context::default();
        app.page = Page::Updates;
        let buttons = list_header_buttons(&app, &ctx);
        assert_eq!(buttons.first(), Some(&CloseUpdates));
        assert!(!buttons.contains(&Menu));
        assert_eq!(buttons.last(), Some(&NewStatus));
        app.page = Page::Chats;
        let buttons = list_header_buttons(&app, &ctx);
        assert_eq!(buttons.first(), Some(&Menu));
        assert!(!buttons.contains(&CloseUpdates));
    }

    use crate::paths::AppDirs;
    use crate::settings::Settings;

    #[test]
    fn chat_context_menu_stays_compact_in_wide_windows() {
        for width in [360.0, 1180.0, 2000.0] {
            let directory = tempfile::tempdir().unwrap();
            let (mut app, _events) =
                App::headless(AppDirs::under(directory.path()), Settings::default());
            let chat = Chat::new("fixture@g.us".into(), "Fixture group".into());
            let ctx = egui::Context::default();
            app.attach(&ctx);
            let mut frame = |events| {
                let mut response = None;
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            egui::Pos2::ZERO,
                            vec2(width, 800.0),
                        )),
                        events,
                        ..Default::default()
                    },
                    |ui| response = Some(row(&mut app, ui, &chat)),
                );
                output.textures_delta.clear();
                response.unwrap()
            };
            let response = frame(vec![]);
            let position = response.rect.left_center() + vec2(20.0, 0.0);
            for pressed in [true, false] {
                frame(vec![
                    egui::Event::PointerMoved(position),
                    egui::Event::PointerButton {
                        pos: position,
                        button: egui::PointerButton::Secondary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ]);
            }
            for _ in 0..3 {
                frame(vec![]);
            }
            let popup = response.id.with("popup");
            assert!(egui::Popup::is_id_open(&ctx, popup));
            let rect = ctx.read_response(popup).expect("chat context menu").rect;
            assert!(
                (190.0..=240.0).contains(&rect.width()),
                "a {width}-point window produced a {}-point menu",
                rect.width()
            );
        }
    }

    #[test]
    fn alt_navigation_scrolls_the_destination_chat_into_view() {
        let root = std::env::temp_dir().join(format!(
            "zapfast-chat-list-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let (mut app, _events) = App::headless(AppDirs::under(&root), Settings::default());
        let mut first = String::new();
        let mut last = String::new();
        for index in 0..24 {
            let id = format!("49170000{index:04}@s.whatsapp.net");
            let mut chat = Chat::new(id.clone(), format!("Chat {index:02}"));
            crate::model::speak_in(std::slice::from_mut(&mut chat));
            chat.last_activity = 100 - i64::from(index);
            if index == 0 {
                first.clone_from(&id);
            }
            last.clone_from(&id);
            app.chats.push(chat);
        }
        app.open_chat = Some(first);

        let ctx = egui::Context::default();
        app.attach(&ctx);
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(360.0, 240.0))),
            events: vec![egui::Event::Key {
                key: egui::Key::ArrowUp,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::ALT,
            }],
            ..Default::default()
        };
        let mut offset = 0.0;
        let mut output = ctx.run_ui(input, |ui| {
            super::super::keys::handle(&mut app, ui.ctx());
            let scroll_id = ui.make_persistent_id(egui::IdSalt::new("chat-list"));
            list(&mut app, ui);
            offset = egui::scroll_area::State::load(ui.ctx(), scroll_id)
                .expect("chat-list scroll state")
                .clamped_offset()
                .y;
        });
        output.textures_delta.clear();

        assert!(
            app.actions.contains(&Action::OpenChat(last)),
            "Alt+Up wraps to the last visible chat"
        );
        assert!(app.scroll_chat_into_view.is_none(), "reveal was consumed");
        assert!(offset > 0.0, "the list moved down to reveal the last row");
    }

    /// Moves a drawn list (`id` names where its scroll area's id was kept)
    /// to `offset`, as a reader's scrolling would.
    fn scroll_list_to(ctx: &egui::Context, id: egui::Id, offset: f32) {
        let id = ctx
            .data(|data| data.get_temp::<egui::Id>(id))
            .expect("the list was drawn");
        widgets::scroll_offset_later(ctx, id, vec2(0.0, offset));
    }

    /// A send follows its chat to the top only from a list that is within a
    /// row of the top; further down, the reader keeps their place.
    #[test]
    fn a_sent_message_scrolls_the_chat_list_to_the_top_only_from_near_it() {
        let (_directory, mut app, ids, ctx) = rail_app(24);
        let frame = |app: &mut App| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(360.0, 240.0))),
                    ..Default::default()
                },
                |ui| list(app, ui),
            );
            output.textures_delta.clear();
            ctx.data(|data| data.get_temp::<f32>(list_offset_id()))
                .expect("chat-list offset")
        };
        app.scroll_chat_into_view = ids.last().cloned();
        let scrolled = frame(&mut app);
        assert!(scrolled > theme::ROW_HEIGHT, "the list starts far down");
        app.scroll_chats_to_top = true;
        assert_eq!(
            frame(&mut app),
            scrolled,
            "a reader far down keeps their place"
        );
        assert!(!app.scroll_chats_to_top, "the request was consumed");

        // Just over a row down still counts as working down the list.
        scroll_list_to(&ctx, list_offset_id().with("id"), theme::ROW_HEIGHT + 1.0);
        assert_eq!(frame(&mut app), theme::ROW_HEIGHT + 1.0);
        app.scroll_chats_to_top = true;
        assert_eq!(frame(&mut app), theme::ROW_HEIGHT + 1.0);

        scroll_list_to(&ctx, list_offset_id().with("id"), theme::ROW_HEIGHT / 2.0);
        assert_eq!(frame(&mut app), theme::ROW_HEIGHT / 2.0);
        app.scroll_chats_to_top = true;
        assert_eq!(frame(&mut app), 0.0, "the list is back at the top");
        assert_eq!(frame(&mut app), 0.0, "the list stays at the top");
    }

    #[test]
    fn a_send_while_search_results_show_does_not_move_the_list_later() {
        let (_directory, mut app, ids, ctx) = rail_app(24);
        let frame = |app: &mut App| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(360.0, 240.0))),
                    ..Default::default()
                },
                |ui| list(app, ui),
            );
            output.textures_delta.clear();
            ctx.data(|data| data.get_temp::<f32>(list_offset_id()))
                .expect("chat-list offset")
        };
        app.scroll_chat_into_view = ids.last().cloned();
        let scrolled = frame(&mut app);
        assert!(scrolled > 0.0, "the list starts scrolled down");

        app.search = "Chat".into();
        app.scroll_chats_to_top = true;
        frame(&mut app);
        assert!(!app.scroll_chats_to_top, "the request was dropped");
        app.search.clear();
        assert_eq!(frame(&mut app), scrolled, "the list keeps its place");
    }

    #[test]
    fn numbered_shortcuts_reveal_locked_chats_and_consume_the_scroll_request() {
        let (_directory, mut app, ids, ctx) = rail_app(24);
        for chat in &mut app.chats {
            chat.locked = true;
        }
        app.page = Page::Chats;
        app.settings.set_chat_lock_code(Some("fixture-code"));
        app.actions
            .push(Action::UnlockLockedFolder("fixture-code".into()));
        app.background_frame(&ctx);
        assert!(app.locked_folder_open());

        let mut frame = |key: Option<Key>| {
            let mut offset = 0.0;
            let mut height = 0.0;
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(360.0, 240.0))),
                    events: key
                        .into_iter()
                        .map(|key| egui::Event::Key {
                            key,
                            physical_key: None,
                            pressed: true,
                            repeat: false,
                            modifiers: egui::Modifiers::COMMAND,
                        })
                        .collect(),
                    ..Default::default()
                },
                |ui| {
                    super::super::keys::handle(&mut app, ui.ctx());
                    let scroll_id = ui.make_persistent_id(egui::IdSalt::new("locked-chats"));
                    height = ui.available_height();
                    list(&mut app, ui);
                    offset = egui::scroll_area::State::load(ui.ctx(), scroll_id)
                        .expect("locked-chats scroll state")
                        .clamped_offset()
                        .y;
                },
            );
            output.textures_delta.clear();
            (offset, height)
        };
        assert_eq!(frame(None).0, 0.0);
        let (offset, height) = frame(Some(Key::Num9));
        assert!(offset > 0.0, "the ninth locked chat starts off screen");
        assert!(8.0 * theme::ROW_HEIGHT >= offset);
        assert!(9.0 * theme::ROW_HEIGHT <= offset + height + 0.5);
        let (offset, _) = frame(Some(Key::Num1));
        assert_eq!(offset, 0.0, "navigating back reveals the first row");
        assert!(app.actions.contains(&Action::OpenChat(ids[8].clone())));
        assert!(app.actions.contains(&Action::OpenChat(ids[0].clone())));
        assert!(app.scroll_chat_into_view.is_none(), "reveal was consumed");
    }

    #[test]
    fn the_collapsed_list_is_narrow_and_opens_a_chat_on_click() {
        let directory = tempfile::tempdir().unwrap();
        let (mut app, _events) =
            App::headless(AppDirs::under(directory.path()), Settings::default());
        let mut first = Chat::new("491700000001@s.whatsapp.net".into(), "Alice".into());
        first.unread = 3;
        first.last_activity = 20;
        let second = Chat::new("491700000002@s.whatsapp.net".into(), "Bob".into());
        app.chats.push(first.clone());
        app.chats.push(second.clone());
        app.open_chat = Some(second.id.clone());
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let mut frame = |events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(360.0, 400.0))),
                    events,
                    ..Default::default()
                },
                |ui| super::super::rail::show(&mut app, ui, true),
            );
            output.textures_delta.clear();
        };
        frame(vec![]);
        let rect = ctx
            .data(|data| data.get_temp::<Rect>(compact_chat_id(&first.id)))
            .expect("the rail draws every visible chat");
        assert!(
            ctx.data(|data| data.get_temp::<Rect>(compact_chat_id(&second.id)))
                .is_some(),
            "the rail draws the second chat too"
        );
        assert!(
            (rect.width() - compact_width(&ctx, true)).abs() < 1.0,
            "an avatar cell is one panel wide, not {} points",
            rect.width()
        );
        let position = rect.center();
        for pressed in [true, false] {
            frame(vec![
                egui::Event::PointerMoved(position),
                egui::Event::PointerButton {
                    pos: position,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ]);
        }
        assert!(
            app.actions.contains(&Action::OpenChat(first.id.clone())),
            "clicking an avatar opens that chat: {:?}",
            app.actions
        );
    }

    /// An app with `count` chats, newest first, and a context to draw it in.
    fn rail_app(count: usize) -> (tempfile::TempDir, App, Vec<String>, egui::Context) {
        let directory = tempfile::tempdir().unwrap();
        let (mut app, _events) =
            App::headless(AppDirs::under(directory.path()), Settings::default());
        let mut ids = Vec::new();
        for index in 0..count {
            let id = format!("49170000{index:04}@s.whatsapp.net");
            let mut chat = Chat::new(id.clone(), format!("Chat {index:03}"));
            crate::model::speak_in(std::slice::from_mut(&mut chat));
            chat.last_activity = 10_000 - index as i64;
            app.chats.push(chat);
            ids.push(id);
        }
        let ctx = egui::Context::default();
        app.attach(&ctx);
        (directory, app, ids, ctx)
    }

    fn rail_frame(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>) {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(900.0, 400.0))),
                events,
                ..Default::default()
            },
            |ui| {
                super::super::keys::handle(app, ui.ctx());
                super::super::rail::show(app, ui, true);
            },
        );
        output.textures_delta.clear();
    }

    #[test]
    fn the_collapsed_list_lays_out_only_the_avatars_on_screen() {
        let (_directory, mut app, ids, ctx) = rail_app(2_000);
        rail_frame(&mut app, &ctx, vec![]);
        let drawn = ids
            .iter()
            .filter(|id| ctx.data(|data| data.get_temp::<Rect>(compact_chat_id(id)).is_some()))
            .count();
        assert!(drawn > 0, "the first avatars are drawn");
        assert!(
            drawn < 20,
            "a 400-point window has room for a few avatars, yet {drawn} were laid out"
        );
    }

    /// A backlog reply keeps the collapsed sidebar scrolled down even when
    /// normal activity ordering moves the recipient to the top.
    #[test]
    fn sending_far_down_leaves_the_collapsed_list_scrolled_down() {
        let (_directory, mut app, ids, ctx) = rail_app(40);
        let (backend, mut commands) = crate::backend::Backend::recording();
        app.backend = backend;
        app.open_chat = Some(ids[30].clone());
        app.scroll_chat_into_view = Some(ids[30].clone());
        rail_frame(&mut app, &ctx, vec![]);
        rail_frame(&mut app, &ctx, vec![]);
        let offset = || {
            ctx.data(|data| data.get_temp::<f32>(list_offset_id().with("compact")))
                .expect("the collapsed list was drawn")
        };
        let before = offset();
        assert!(before > COMPACT_CELL, "the rail starts far down");
        app.actions.push(Action::SendText {
            chat: ids[30].clone(),
            text: "Backlog reply fixture".into(),
            quoting: None,
        });
        app.background_frame(&ctx);
        assert!(
            std::iter::from_fn(|| commands.try_recv().ok()).any(|command| matches!(
                command,
                crate::backend::Command::SendText { chat, .. } if chat == ids[30]
            ))
        );
        // Normal activity ordering still moves the replied-to chat up.
        app.chats
            .iter_mut()
            .find(|chat| chat.id == ids[30])
            .unwrap()
            .last_activity = 20_000;
        rail_frame(&mut app, &ctx, vec![]);
        rail_frame(&mut app, &ctx, vec![]);
        assert_eq!(offset(), before, "sending keeps the sidebar offset");
        assert_eq!(app.visible_chats()[0].id, ids[30]);
    }

    #[test]
    fn a_sent_message_scrolls_the_collapsed_list_to_the_top_only_from_near_it() {
        let (_directory, mut app, ids, ctx) = rail_app(40);
        let offset = || {
            ctx.data(|data| data.get_temp::<f32>(list_offset_id().with("compact")))
                .expect("the collapsed list was drawn")
        };
        app.scroll_chat_into_view = Some(ids[39].clone());
        rail_frame(&mut app, &ctx, vec![]);
        rail_frame(&mut app, &ctx, vec![]);
        let scrolled = offset();
        assert!(
            scrolled > COMPACT_CELL,
            "the rail starts scrolled to the end"
        );
        app.scroll_chats_to_top = true;
        rail_frame(&mut app, &ctx, vec![]);
        assert!(!app.scroll_chats_to_top, "the request was consumed");
        assert_eq!(offset(), scrolled, "a reader far down keeps their place");

        scroll_list_to(
            &ctx,
            list_offset_id().with("compact-id"),
            COMPACT_CELL / 2.0,
        );
        rail_frame(&mut app, &ctx, vec![]);
        assert_eq!(offset(), COMPACT_CELL / 2.0);
        app.scroll_chats_to_top = true;
        rail_frame(&mut app, &ctx, vec![]);
        assert_eq!(offset(), 0.0, "the rail is back at the top");
    }

    #[test]
    fn alt_navigation_scrolls_the_collapsed_list_too() {
        let (_directory, mut app, ids, ctx) = rail_app(40);
        app.open_chat = Some(ids[0].clone());
        rail_frame(&mut app, &ctx, vec![]);
        assert!(
            ctx.data(|data| data.get_temp::<Rect>(compact_chat_id(&ids[39])))
                .is_none(),
            "the last avatar starts off screen"
        );
        let alt_up = egui::Event::Key {
            key: egui::Key::ArrowUp,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::ALT,
        };
        rail_frame(&mut app, &ctx, vec![alt_up]);
        assert!(app.actions.contains(&Action::OpenChat(ids[39].clone())));
        assert!(app.scroll_chat_into_view.is_none(), "reveal was consumed");
        rail_frame(&mut app, &ctx, vec![]);
        let rect = ctx
            .data(|data| data.get_temp::<Rect>(compact_chat_id(&ids[39])))
            .expect("the destination avatar is laid out");
        assert!(
            rect.bottom() <= 400.0 + 0.5,
            "the destination avatar is on screen: {rect:?}"
        );
    }

    #[test]
    fn the_secret_code_shows_only_the_way_into_the_locked_folder() {
        let (_directory, mut app, ids, ctx) = rail_app(3);
        app.chats[0].locked = true;
        // A code that also matches an ordinary chat's number.
        app.settings.set_chat_lock_code(Some("0001"));
        app.search = "0001".into();
        rail_frame(&mut app, &ctx, vec![]);
        for id in &ids {
            assert!(
                ctx.data(|data| data.get_temp::<Rect>(compact_chat_id(id)))
                    .is_none(),
                "no chat shows while the code is typed"
            );
        }
        let entry = ctx
            .data(|data| data.get_temp::<Rect>(compact_locked_id()))
            .expect("the locked entry is drawn");
        let position = entry.center();
        for pressed in [true, false] {
            rail_frame(
                &mut app,
                &ctx,
                vec![
                    egui::Event::PointerMoved(position),
                    egui::Event::PointerButton {
                        pos: position,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
        }
        assert!(app.actions.contains(&Action::OpenLockedFolder));
    }

    #[test]
    fn collapsing_and_expanding_keeps_the_saved_list_width() {
        let (_directory, mut app, _ids, ctx) = rail_app(3);
        app.settings.sidebar_width = 400.0;
        let frame = |app: &mut App, collapsed: bool| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1200.0, 600.0))),
                    ..Default::default()
                },
                |ui| {
                    if collapsed {
                        super::super::rail::show(app, ui, true);
                    } else {
                        show(app, ui);
                    }
                },
            );
            output.textures_delta.clear();
        };
        frame(&mut app, false);
        frame(&mut app, true);
        frame(&mut app, false);
        assert!(
            (app.settings.sidebar_width - 400.0).abs() < 1.0,
            "the full list came back {} points wide",
            app.settings.sidebar_width
        );
        assert!(!app.actions.contains(&Action::SettingsChanged));
    }

    #[test]
    fn the_widest_badge_stays_inside_the_collapsed_list() {
        let (_directory, _app, _ids, ctx) = rail_app(0);
        let rail = Rect::from_min_size(
            egui::Pos2::ZERO,
            vec2(super::super::rail::WIDTH, COMPACT_CELL),
        );
        let avatar = Rect::from_center_size(rail.center(), Vec2::splat(COMPACT_AVATAR));
        let mut width = 0.0;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let palette = Palette::dark();
            width = widgets::badge(ui, &palette, compact_badge_center(avatar), 120, true);
        });
        output.textures_delta.clear();
        let center = compact_badge_center(avatar);
        assert!(center.x + width / 2.0 <= rail.right(), "{width} too wide");
        assert!(center.y - 10.0 >= rail.top(), "the badge fits its cell");
    }

    /// Frame cost of the chat list search over a busy account with more
    /// unsaved numbers than `util::phone` caches.
    #[test]
    #[ignore = "benchmark"]
    fn search_results_frame_cost_with_unsaved_numbers() {
        let (_directory, mut app, _ids, ctx) = rail_app(1500);
        for index in 0..5000 {
            app.chats.push(Chat::new(
                format!("55119{index:08}@s.whatsapp.net"),
                String::new(),
            ));
        }
        app.search = "a".into();
        let mut times = Vec::new();
        for _ in 0..10 {
            let start = std::time::Instant::now();
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(400.0, 800.0))),
                    ..Default::default()
                },
                |ui| list(&mut app, ui),
            );
            output.textures_delta.clear();
            times.push(start.elapsed());
        }
        eprintln!("search list frames: {times:?}");
    }

    #[test]
    fn preview_kind_and_text_cover_calls_and_media() {
        use crate::model::{Delivery, LastMessage, PreviewKind};

        let preview = |summary: &str, kind: Option<PreviewKind>, missed_call: bool| LastMessage {
            from_me: false,
            sender: "alice".to_owned(),
            sender_name: None,
            summary: summary.to_owned(),
            full: summary.to_owned(),
            kind,
            missed_call,
            status: Delivery::Read,
        };
        assert_eq!(
            preview("Video call", Some(PreviewKind::Call), true).preview_kind(),
            Some(PreviewKind::MissedCall)
        );
        for (summary, kind, text) in [
            (
                "Document: Notes.pdf",
                Some(PreviewKind::Document),
                "Notes.pdf",
            ),
            ("Photo: Sunset", Some(PreviewKind::Photo), "Sunset"),
            ("Photo", Some(PreviewKind::Photo), "Photo"),
            (
                "Voice message (0:42)",
                Some(PreviewKind::Voice),
                "Voice message (0:42)",
            ),
            ("Document: Notes.pdf", None, "Document: Notes.pdf"),
        ] {
            let preview = preview(summary, kind, false);
            assert_eq!(preview.preview_kind(), kind);
            assert_eq!(preview.preview_text(), text);
        }
    }

    #[test]
    fn chat_list_paints_preview_icons_and_danger_for_missed_calls() {
        use crate::model::{Delivery, LastMessage, PreviewKind};

        let (_directory, mut app, _ids, ctx) = rail_app(0);
        ctx.enable_accesskit();
        let palette = app.palette;
        for (summary, expected_text, missed_call, expect_danger, expect_dim_icon) in [
            ("Missed video call", "Missed video call", true, true, false),
            ("Missed voice call", "Missed voice call", true, true, false),
            ("Video call", "Video call", true, true, false),
            (
                "Video call (3 min 5 s)",
                "Video call (3 min 5 s)",
                false,
                false,
                true,
            ),
            ("Document: Notes.pdf", "Notes.pdf", false, false, true),
            (
                "Voice message (0:42)",
                "Voice message (0:42)",
                false,
                false,
                true,
            ),
        ] {
            let kind = Some(match summary {
                "Document: Notes.pdf" => PreviewKind::Document,
                "Voice message (0:42)" => PreviewKind::Voice,
                _ => PreviewKind::Call,
            });
            let mut chat = Chat::new("alice@s.whatsapp.net".to_owned(), "Alice".to_owned());
            chat.last_activity = 1_700_000_000;
            chat.last = Some(LastMessage {
                from_me: missed_call && summary == "Video call",
                sender: "alice@s.whatsapp.net".to_owned(),
                sender_name: None,
                summary: summary.to_owned(),
                full: summary.to_owned(),
                kind,
                missed_call,
                status: Delivery::Read,
            });
            app.chats = vec![chat];
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(320.0, 240.0))),
                    ..Default::default()
                },
                |ui| {
                    egui::CentralPanel::default().show(ui, |ui| {
                        show(&mut app, ui);
                    });
                },
            );
            output.textures_delta.clear();
            let danger_icon = output.shapes.iter().any(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) => rect.fill == palette.danger,
                _ => false,
            });
            let dim_icon = output.shapes.iter().any(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) => {
                    rect.fill == palette.dim
                        && (rect.rect.width() - 13.0).abs() < 1.0
                        && (rect.rect.height() - 13.0).abs() < 1.0
                }
                _ => false,
            });
            let text_present = output.shapes.iter().any(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => text.galley.text() == expected_text,
                _ => false,
            });
            let danger_text = output.shapes.iter().any(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => {
                    text.galley.text() == expected_text
                        && (text.override_text_color == Some(palette.danger)
                            || text
                                .galley
                                .job
                                .sections
                                .iter()
                                .any(|section| section.format.color == palette.danger))
                }
                _ => false,
            });
            assert!(
                text_present,
                "{summary}: expected preview text {expected_text:?}"
            );
            let accessible_present = output
                .platform_output
                .accesskit_update
                .as_ref()
                .is_some_and(|update| {
                    update.nodes.iter().any(|(_, node)| {
                        node.label() == Some(summary) || node.value() == Some(summary)
                    })
                });
            assert!(
                accessible_present,
                "{summary}: expected accessible label {summary:?} in AccessKit tree"
            );
            assert_eq!(
                danger_icon, expect_danger,
                "{summary}: missed-call icon in danger colour"
            );
            assert_eq!(
                dim_icon, expect_dim_icon,
                "{summary}: preview icon in dim colour"
            );
            assert_eq!(
                danger_text, expect_danger,
                "{summary}: preview text in danger colour"
            );
        }
    }
}
