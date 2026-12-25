//! Message-list keys. Actions use the same local capabilities as the bubble menu.
use crate::{
    app::App,
    model::{Action, Content, Dialog, Message},
    ui::{conversation, list_nav::Step},
};
use egui::{Key, Modifiers};

pub fn list_id(chat: &str) -> egui::Id {
    egui::Id::unique(("message-keyboard-list", chat))
}

pub fn rows(messages: &[Message], selecting: bool) -> Vec<usize> {
    let mut starts = Vec::new();
    let mut at = 0;
    while at < messages.len() {
        starts.push(at);
        at += if selecting {
            1
        } else {
            conversation::album_run(messages, at).map_or(1, <[Message]>::len)
        };
    }
    starts
}

fn available(app: &App) -> bool {
    app.chat_view()
        && app.open_chat.is_some()
        && app.dialog.is_none()
        && !app.show_update
        && app.picker.is_none()
        && app.reaction_target.is_none()
        && app.recording.is_none()
        && app.picture_edit.is_none()
        && app.image_preview.is_none()
        && app.sticker_view.is_none()
        && app.pending.is_empty()
        && !app.chat_search_calendar
}

fn take(input: &mut egui::InputState, modifier: Modifiers, key: Key) -> bool {
    let mut found = false;
    input.events.retain(|event| {
        if let egui::Event::Key {
            key: got,
            pressed: true,
            modifiers,
            repeat,
            ..
        } = event
            && *got == key
            && *modifiers == modifier
        {
            found |= key != Key::G || !repeat;
            false
        } else {
            true
        }
    });
    found
}

/// Returns true only when the message list owns the navigation keys.
pub fn handle(app: &mut App, ctx: &egui::Context) -> bool {
    if !available(app) {
        app.message_menu = None;
        return false;
    }
    if app.message_menu.as_ref().is_some_and(|(account, chat, _)| {
        *account != app.account().id || app.open_chat.as_ref() != Some(chat)
    }) {
        app.message_menu = None;
    }
    let chat = app.open_chat.clone().unwrap();
    let modifier = if cfg!(target_os = "macos") {
        Modifiers::CTRL
    } else {
        Modifiers::ALT
    };
    if ctx.input_mut(|input| take(input, modifier, Key::Num2)) {
        app.actions.push(Action::FocusMessages);
        return true;
    }
    if !ctx.memory(|memory| memory.has_focus(list_id(&chat))) {
        return false;
    }
    if egui::Popup::is_any_open(ctx) {
        return true;
    }
    let mut action = None;
    ctx.input_mut(|input| {
        for (key, step) in [
            (Key::ArrowUp, Step::Previous),
            (Key::ArrowDown, Step::Next),
            (Key::Home, Step::First),
            (Key::End, Step::Last),
            (Key::PageUp, Step::PageUp(8)),
            (Key::PageDown, Step::PageDown(8)),
        ] {
            if take(input, Modifiers::NONE, key) {
                action = Some(Action::MessageCursor(step));
                break;
            }
        }
    });
    if let Some(action) = action {
        app.actions.push(action);
        return true;
    }
    if app.selection.as_ref().is_some_and(|(id, _)| *id == chat) {
        return true;
    }
    let Some(messages) = app
        .conversations
        .get(&chat)
        .map(|conversation| &conversation.messages)
    else {
        return true;
    };
    let starts = rows(messages, false);
    let current = app
        .message_cursor
        .get(&chat)
        .and_then(|id| messages.iter().position(|message| message.id == *id));
    let index = current
        .and_then(|index| starts.iter().rev().find(|start| **start <= index).copied())
        .or_else(|| starts.last().copied());
    let Some(message) = index.and_then(|index| messages.get(index)) else {
        return true;
    };
    let mut key = None;
    ctx.input_mut(|input| {
        for (modifier, candidate) in [
            (Modifiers::SHIFT, Key::F10),
            (Modifiers::SHIFT, Key::Delete),
            (Modifiers::NONE, Key::R),
            (Modifiers::NONE, Key::E),
            (Modifiers::NONE, Key::C),
            (Modifiers::NONE, Key::F),
            (Modifiers::NONE, Key::G),
            (Modifiers::NONE, Key::Delete),
            (Modifiers::NONE, Key::Enter),
            (Modifiers::NONE, Key::Space),
        ] {
            if take(input, modifier, candidate) {
                key = Some((modifier, candidate));
                break;
            }
        }
        if cfg!(target_os = "macos") && key.is_none() {
            for modifier in [Modifiers::NONE, Modifiers::SHIFT] {
                if take(input, modifier, Key::Backspace) {
                    key = Some((modifier, Key::Delete));
                    break;
                }
            }
        }
        // Windows can report Shift+Delete as a native Cut event alone.
        if key.is_none()
            && input.modifiers == Modifiers::SHIFT
            && input
                .events
                .iter()
                .any(|event| matches!(event, egui::Event::Cut))
        {
            input
                .events
                .retain(|event| !matches!(event, egui::Event::Cut));
            key = Some((Modifiers::SHIFT, Key::Delete));
        }
    });
    if let Some((modifier, key)) = key {
        ctx.data_mut(|data| data.insert_temp(crate::theme::keyboard_focus_id(), true));
        app.actions.extend(actions(app, message, modifier, key));
    }
    true
}

fn actions(app: &App, message: &Message, modifier: Modifiers, key: Key) -> Vec<Action> {
    let id = &message.id;
    let chat = &message.chat;
    let menu = || vec![Action::OpenMessageMenu(id.clone())];
    if matches!(message.content, Content::DisappearingTimer { .. }) {
        return Vec::new();
    }
    if key == Key::F10 {
        return menu();
    }
    if matches!(message.content, Content::Call { .. }) {
        return if matches!(key, Key::Enter | Key::Space) {
            menu()
        } else {
            Vec::new()
        };
    }
    match key {
        Key::R if !matches!(message.content, Content::Revoked { .. }) => {
            vec![Action::Reply(id.clone()), Action::FocusComposer]
        }
        Key::E if !matches!(message.content, Content::Revoked { .. }) => {
            vec![Action::OpenReactionPicker {
                chat: chat.clone(),
                message: id.clone(),
                beside_menu: false,
            }]
        }
        Key::C => conversation::copyable_text(&message.content)
            .map(|text| Action::CopyText(crate::markup::plain(&text, &app.mention_list(message))))
            .into_iter()
            .collect(),
        Key::F if crate::app::can_forward(message) => {
            vec![Action::ShowDialog(Dialog::Forward {
                chat: chat.clone(),
                messages: vec![id.clone()],
            })]
        }
        Key::G => message
            .quoted
            .as_ref()
            .map(|quote| Action::OpenMessage {
                chat: quote.chat.clone().unwrap_or_else(|| chat.clone()),
                message: quote.id.clone(),
            })
            .into_iter()
            .collect(),
        Key::Delete
            if modifier == Modifiers::NONE
                || (message.from_me
                    && !matches!(message.content, Content::Revoked { .. })
                    && crate::util::now() - message.timestamp
                        <= crate::app::REVOKE_WINDOW.as_secs() as i64) =>
        {
            vec![Action::ShowDialog(Dialog::ConfirmDeleteMessage {
                chat: chat.clone(),
                messages: vec![id.clone()],
                for_everyone: modifier.shift,
                on_phone: !modifier.shift,
            })]
        }
        Key::Enter | Key::Space => activate(message).unwrap_or_default(),
        _ => Vec::new(),
    }
}

fn activate(message: &Message) -> Option<Vec<Action>> {
    let media = message.content.media()?;
    let path = media.path.as_ref().filter(|path| path.is_file());
    let action = if let Some(path) = path {
        match message.content {
            Content::Audio { .. } => Action::PlayVoice {
                message: message.id.clone(),
                path: path.clone(),
            },
            Content::Video { .. } => Action::PlayVideo {
                message: message.id.clone(),
                path: path.clone(),
            },
            Content::Image { .. } | Content::Sticker { .. } => Action::PreviewImage {
                card: None,
                path: path.clone(),
                chat: message.chat.clone(),
                message: message.id.clone(),
            },
            _ => Action::OpenFile(path.clone()),
        }
    } else {
        Action::Download {
            card: None,
            chat: message.chat.clone(),
            message: message.id.clone(),
        }
    };
    Some(vec![action])
}

/// Focus a keyboard-opened menu and return to the list when it closes.
pub fn menu_begin(ctx: &egui::Context, popup: egui::Id, requested: bool) -> Option<bool> {
    let state = popup.with("keyboard-entry");
    if requested {
        ctx.data_mut(|data| data.insert_temp(state, true));
    }
    let pending = ctx.data(|data| data.get_temp::<bool>(state));
    if pending == Some(false) {
        let inside = ctx
            .memory(|memory| memory.focused())
            .and_then(|id| ctx.read_response(id))
            .is_some_and(|response| response.layer_id.id == popup);
        if inside {
            let movement = ctx.input_mut(|input| {
                if take(input, Modifiers::NONE, Key::ArrowDown) {
                    Some(egui::FocusDirection::Next)
                } else if take(input, Modifiers::NONE, Key::ArrowUp) {
                    Some(egui::FocusDirection::Previous)
                } else {
                    None
                }
            });
            if let Some(movement) = movement {
                ctx.memory_mut(|memory| memory.move_focus(movement));
            }
        }
    }
    pending
}

pub fn menu_finish(
    ctx: &egui::Context,
    popup: egui::Id,
    list: egui::Id,
    was_open: bool,
    pending: Option<bool>,
    layer: Option<egui::LayerId>,
    reacting: bool,
) {
    let Some(pending) = pending else {
        return;
    };
    let state = popup.with("keyboard-entry");
    if !egui::Popup::is_id_open(ctx, popup) {
        ctx.data_mut(|data| data.remove::<bool>(state));
        if was_open && !ctx.input(|input| input.pointer.any_pressed() || input.pointer.any_click())
        {
            super::overlay::hand_back(ctx, list, ctx.memory(|memory| memory.focused()));
        }
    } else if let Some(layer) = layer.filter(|_| !reacting) {
        let inside = ctx
            .memory(|memory| memory.focused())
            .and_then(|id| ctx.read_response(id))
            .is_some_and(|response| {
                // A submenu, such as the pin durations, is part of the menu.
                response.layer_id == layer
                    || ctx.data(|data| {
                        data.get_temp::<egui::LayerId>(super::conversation::submenu_layer_key(
                            popup,
                        ))
                    }) == Some(response.layer_id)
            });
        if !pending && !inside && ctx.memory(|memory| memory.focused()).is_some() {
            egui::Popup::close_id(ctx, popup);
            ctx.data_mut(|data| data.remove::<bool>(state));
            return;
        }
        ctx.memory_mut(|memory| memory.set_modal_layer(layer));
        if pending {
            let first = ctx.viewport(|viewport| {
                viewport
                    .this_pass
                    .widgets
                    .layers()
                    .filter(|(id, _)| **id == layer)
                    .flat_map(|(_, widgets)| widgets.iter())
                    .find(|widget| widget.enabled && widget.visible && widget.sense.is_focusable())
                    .map(|widget| widget.id)
            });
            if let Some(first) = first {
                ctx.memory_mut(|memory| memory.request_focus(first));
                ctx.data_mut(|data| data.insert_temp(state, false));
            } else if ctx.current_pass_index() == 0 {
                ctx.request_discard("focus the visible keyboard menu");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (tempfile::TempDir, App, Message) {
        let root = tempfile::tempdir().unwrap();
        let app = App::headless(
            crate::paths::AppDirs::under(root.path()),
            crate::settings::Settings::default(),
        )
        .0;
        let message = crate::archive::tests::message(
            "fixture@s.whatsapp.net",
            "original",
            crate::util::now(),
            false,
        );
        (root, app, message)
    }
    #[test]
    fn deletion_keys_only_open_the_matching_confirmation() {
        let (_root, app, mut message) = fixture();
        assert!(matches!(
            actions(&app, &message, Modifiers::NONE, Key::Delete).as_slice(),
            [Action::ShowDialog(Dialog::ConfirmDeleteMessage {
                for_everyone: false,
                ..
            })]
        ));
        assert!(actions(&app, &message, Modifiers::SHIFT, Key::Delete).is_empty());
        message.from_me = true;
        assert!(matches!(
            actions(&app, &message, Modifiers::SHIFT, Key::Delete).as_slice(),
            [Action::ShowDialog(Dialog::ConfirmDeleteMessage {
                for_everyone: true,
                ..
            })]
        ));
        message.timestamp -= crate::app::REVOKE_WINDOW.as_secs() as i64 + 1;
        assert!(actions(&app, &message, Modifiers::SHIFT, Key::Delete).is_empty());
    }
    #[test]
    fn system_notices_never_offer_message_actions() {
        let (_root, app, mut message) = fixture();
        message.content = Content::DisappearingTimer { seconds: 604_800 };
        for key in [
            Key::R,
            Key::E,
            Key::C,
            Key::F,
            Key::G,
            Key::Delete,
            Key::Enter,
            Key::Space,
            Key::F10,
        ] {
            assert!(actions(&app, &message, Modifiers::NONE, key).is_empty());
        }
    }
    #[test]
    fn deleted_content_keeps_the_same_reply_and_forward_restrictions() {
        let (_root, app, mut message) = fixture();
        message.content = Content::Revoked {
            kept: Some(Box::new(Content::text("Synthetic retained text"))),
        };
        for key in [Key::R, Key::E, Key::F] {
            assert!(actions(&app, &message, Modifiers::NONE, key).is_empty());
        }
        assert!(
            actions(&app, &message, Modifiers::NONE, Key::C).is_empty(),
            "the revoked message's menu offers no Copy text action"
        );
    }
    #[test]
    fn call_records_only_activate_the_callback_menu() {
        let (_root, app, mut message) = fixture();
        message.content = Content::Call {
            video: false,
            status: crate::model::CallStatus::Missed,
            duration: 0,
            group: false,
        };
        for key in [Key::R, Key::E, Key::C, Key::F, Key::Delete] {
            assert!(actions(&app, &message, Modifiers::NONE, key).is_empty());
        }
        assert!(matches!(
            actions(&app, &message, Modifiers::NONE, Key::Enter).as_slice(),
            [Action::OpenMessageMenu(_)]
        ));
    }
    #[test]
    fn exact_keys_leave_modified_typing_untouched() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(
            egui::RawInput {
                events: vec![egui::Event::Key {
                    key: Key::R,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::CTRL,
                }],
                ..Default::default()
            },
            |ui| {
                assert!(!ui.input_mut(|input| take(input, Modifiers::NONE, Key::R)));
                assert!(ui.input_mut(|input| take(input, Modifiers::CTRL, Key::R)));
            },
        );
        output.textures_delta.clear();
    }
}
