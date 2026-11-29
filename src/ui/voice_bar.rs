//! The line under a chat's header while a voice message from another chat
//! plays on, as its own bubble with the controls is not on screen: play or
//! pause, how far it has got, and stop. Clicking the line opens the message.

use egui::{Rect, Sense, pos2, vec2};

use crate::app::App;
use crate::audio::State;
use crate::model::Action;
use crate::theme::{self, Icon};
use crate::ui::widgets;

const HEIGHT: f32 = 48.0;
const INSET: f32 = 12.0;
const BUTTON: f32 = 28.0;
/// The interactive progress strip along the bottom of the bar.
const PROGRESS: f32 = 3.0;
const SEEK_HIT_HEIGHT: f32 = 14.0;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let Some((chat, message)) = app.voice_elsewhere() else {
        return;
    };
    let status = app.player.status(&message);
    let palette = app.palette;
    let title = app.voice_chat_title(&chat);
    // Without a chat header, keep the full-width player below any caption
    // buttons at the window's top corners.
    let room = super::caption_room(
        ui.ctx(),
        ui.available_rect_before_wrap(),
        ui.available_width(),
    );
    ui.add_space(room.top);
    let (bar, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::click());
    let seek_rect = Rect::from_min_max(
        pos2(bar.left(), bar.bottom() - SEEK_HIT_HEIGHT),
        pos2(bar.right(), bar.bottom()),
    );
    let seek_response = ui
        .interact(
            seek_rect,
            ui.id().with("voice-bar-seek"),
            Sense::click_and_drag(),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let status_fraction = if status.total.is_zero() {
        0.0
    } else {
        (status.position.as_secs_f32() / status.total.as_secs_f32()).clamp(0.0, 1.0)
    };
    let seek_pointed =
        if (seek_response.dragged() || seek_response.drag_stopped() || seek_response.clicked())
            && bar.width() > 0.0
        {
            seek_response
                .interact_pointer_pos()
                .map(|pointer| ((pointer.x - bar.left()) / bar.width()).clamp(0.0, 1.0))
        } else {
            None
        };
    let scrubbing = seek_response.dragged();
    let fraction = if scrubbing {
        seek_pointed.unwrap_or(status_fraction)
    } else {
        status_fraction
    };
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    ui.painter().rect_filled(
        bar,
        0.0,
        if response.hovered() && !seek_response.hovered() && !scrubbing {
            palette.surface_hover
        } else {
            palette.panel
        },
    );
    let content_center_y = bar.top() + (HEIGHT - SEEK_HIT_HEIGHT * 0.5) * 0.5;
    let playing = status.state == State::Playing;
    let (icon, tooltip) = if playing {
        (Icon::Pause, "Pause")
    } else {
        (Icon::Play, "Play")
    };
    let button_at = |left: f32| {
        Rect::from_center_size(
            pos2(left + BUTTON / 2.0, content_center_y),
            egui::Vec2::splat(BUTTON),
        )
    };
    let tooltip = crate::i18n::gettext(app.locale, tooltip);
    let hover = palette.accent.gamma_multiply(0.22);
    let mut toggled = false;
    ui.scope_builder(
        egui::UiBuilder::new().max_rect(button_at(bar.left() + INSET)),
        |ui| {
            toggled = theme::circle_button(
                ui,
                icon,
                BUTTON,
                palette.accent.gamma_multiply(0.12),
                hover,
                palette.accent,
                &tooltip,
            )
            .clicked();
        },
    );
    let stop_left = bar.right() - INSET - BUTTON;
    let stop_label = crate::i18n::gettext(app.locale, "Stop");
    let mut stopped = false;
    ui.scope_builder(
        egui::UiBuilder::new().max_rect(button_at(stop_left)),
        |ui| {
            stopped = theme::circle_button(
                ui,
                Icon::X,
                BUTTON,
                egui::Color32::TRANSPARENT,
                palette.surface_hover,
                palette.secondary,
                &stop_label,
            )
            .clicked();
        },
    );
    let shown_secs = if scrubbing && !status.total.is_zero() {
        (status.total.as_secs_f32() * fraction).round() as u32
    } else {
        status.position.as_secs() as u32
    };
    let clock = crate::util::duration(shown_secs);
    let clock = widgets::line(
        ui,
        &crate::markup::plain(&clock, &[]),
        theme::regular(12.0),
        palette.secondary,
        60.0,
        1,
    );
    let clock_left = stop_left - 8.0 - clock.size().x;
    clock.paint(
        ui,
        pos2(clock_left, content_center_y - clock.size().y / 2.0),
        palette.secondary,
    );
    let text_left = bar.left() + INSET + BUTTON + 10.0;
    let label = widgets::line(
        ui,
        &crate::markup::plain(&title, &[]),
        theme::regular(13.0),
        palette.text,
        (clock_left - 8.0 - text_left).max(1.0),
        1,
    );
    label.paint(
        ui,
        pos2(text_left, content_center_y - label.size().y / 2.0),
        palette.text,
    );
    let track_y = bar.bottom() - 5.0;
    let track = Rect::from_center_size(pos2(bar.center().x, track_y), vec2(bar.width(), PROGRESS));
    ui.painter()
        .rect_filled(track, 1.5, palette.secondary.gamma_multiply(0.35));
    let played_x = bar.left() + bar.width() * fraction;
    ui.painter().rect_filled(
        Rect::from_min_max(track.min, pos2(played_x, track.bottom())),
        1.5,
        palette.accent,
    );
    if bar.width() >= 10.0 {
        let radius = if scrubbing || seek_response.hovered() {
            5.5
        } else {
            4.0
        };
        let knob_x = played_x.clamp(bar.left() + radius, bar.right() - radius);
        ui.painter()
            .circle_filled(pos2(knob_x, track_y), radius, palette.accent);
    }
    theme::reveal_focus(&response);
    let described = crate::i18n::gettext(app.locale, "Voice message playing in {chat}")
        .replace("{chat}", &title);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), &described)
    });
    if toggled {
        app.actions.push(Action::ToggleVoice);
    } else if stopped {
        app.actions.push(Action::StopVoice);
    } else if (seek_response.clicked() || seek_response.drag_stopped())
        && let Some(target) = seek_pointed
    {
        app.actions.push(Action::SeekCurrentVoice(target));
    } else if response.clicked() && !scrubbing {
        app.actions.push(Action::OpenMessage { chat, message });
    }
}
