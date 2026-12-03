//! Shared avatars, fields, menus, and badges.

use crate::i18n::tr;
use std::path::Path;

use egui::{
    Align, Color32, CornerRadius, Layout, Rect, Sense, Stroke, Ui, UiBuilder, Vec2, pos2, vec2,
};

use crate::bidi;
use crate::emoji;
use crate::model::Delivery;
use crate::theme::{self, Icon, Palette};

/// Laid-out text and its color emoji placements.
pub struct Line {
    pub galley: std::sync::Arc<egui::Galley>,
    placements: Vec<String>,
    accessible_text: String,
}

impl Line {
    pub fn size(&self) -> Vec2 {
        self.galley.size()
    }

    pub fn paint(&self, ui: &Ui, pos: egui::Pos2, fallback: Color32) {
        let response = ui.interact(
            Rect::from_min_size(pos, self.size()),
            ui.scope_id()
                .with(("painted-text", pos.x.to_bits(), pos.y.to_bits())),
            Sense::hover(),
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), &self.accessible_text)
        });
        ui.painter().galley(pos, self.galley.clone(), fallback);
        emoji::paint(ui, &self.galley, pos, &self.placements);
    }
}

/// Lays out text within `width` and `max_rows`, with an ellipsis and color emoji.
pub fn line(
    ui: &Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
    width: f32,
    max_rows: usize,
) -> Line {
    let single = text.lines().next().unwrap_or_default();
    if max_rows == 1 && single.chars().any(bidi::is_strong_rtl) {
        return rtl_line(ui, text, single, font, color, width);
    }
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = width;
    job.wrap.max_rows = max_rows;
    // Break anywhere for single-line ellipsis; wrap multi-line text at words.
    job.wrap.break_anywhere = max_rows == 1;
    job.wrap.overflow_character = Some('…');
    let mut placements = Vec::new();
    let format = egui::TextFormat::simple(font, color);
    emoji::append(
        ui,
        &mut job,
        &mut placements,
        if max_rows == 1 { single } else { text },
        &format,
    );
    let galley = bidi::layout_job(ui, job);
    Line {
        galley,
        placements,
        accessible_text: text.to_owned(),
    }
}

/// One line of text holding right-to-left script, cut to `width` by its
/// logical end. egui cuts a line in the order it lays glyphs out, which for
/// Arabic and Hebrew is already the visual one, so its ellipsis replaced a
/// letter mid-line and the reordered line overflowed its width (#72). The
/// longest start of the text that fits beside an ellipsis is laid out
/// whole instead, so the ellipsis ends the text as a reader expects.
fn rtl_line(
    ui: &Ui,
    text: &str,
    single: &str,
    font: egui::FontId,
    color: Color32,
    width: f32,
) -> Line {
    let format = egui::TextFormat::simple(font, color);
    let layout = |shown: &str| {
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = f32::INFINITY;
        job.wrap.max_rows = 1;
        let mut placements = Vec::new();
        emoji::append(ui, &mut job, &mut placements, shown, &format);
        (bidi::layout_job(ui, job), placements)
    };
    let (mut galley, mut placements) = layout(single);
    if galley.size().x > width {
        let ends: Vec<usize> = single
            .char_indices()
            .map(|(at, _)| at)
            .skip(1)
            .chain(std::iter::once(single.len()))
            .collect();
        // Longest prefix, in characters, that fits with the ellipsis.
        let (mut low, mut high) = (0, ends.len());
        let mut best = layout("…");
        while low < high {
            let middle = (low + high).div_ceil(2);
            let shown = format!("{}…", single[..ends[middle - 1]].trim_end());
            let candidate = layout(&shown);
            if candidate.0.size().x <= width {
                best = candidate;
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        (galley, placements) = best;
    }
    Line {
        galley,
        placements,
        accessible_text: text.to_owned(),
    }
}

/// How long a [`scrolling_text`] rests at each end before it moves.
const SCROLL_REST: f64 = 3.0;
/// The average speed of a [`scrolling_text`] crossing, in points a second.
const SCROLL_SPEED: f64 = 40.0;
/// How wide the faded edge of a [`scrolling_text`] is where the text is cut.
const SCROLL_FADE: f32 = 24.0;

/// Where a line `overflow` points wider than its room is `elapsed` seconds
/// after it appeared: how far it has moved left, and how long until it next
/// needs repainting. It rests at its start, eases across to its end, rests
/// there, and eases back, over and over.
fn scroll_offset(elapsed: f64, overflow: f32) -> (f32, Option<std::time::Duration>) {
    if overflow <= 0.0 {
        return (0.0, None);
    }
    let travel = f64::from(overflow) / SCROLL_SPEED;
    let cycle = 2.0 * (SCROLL_REST + travel);
    let phase = elapsed.max(0.0) % cycle;
    let crossing = |at: f64| {
        let t = (at / travel).clamp(0.0, 1.0);
        // Smoothstep: starts and stops gently, as fast as SCROLL_SPEED on average.
        (t * t * (3.0 - 2.0 * t)) as f32 * overflow
    };
    let rest = |left: f64| Some(std::time::Duration::from_secs_f64(left));
    if phase < SCROLL_REST {
        (0.0, rest(SCROLL_REST - phase))
    } else if phase < SCROLL_REST + travel {
        (
            crossing(phase - SCROLL_REST),
            Some(std::time::Duration::ZERO),
        )
    } else if phase < 2.0 * SCROLL_REST + travel {
        (overflow, rest(2.0 * SCROLL_REST + travel - phase))
    } else {
        let back = phase - 2.0 * SCROLL_REST - travel;
        (overflow - crossing(back), Some(std::time::Duration::ZERO))
    }
}

/// One line of text with color emoji that never leaves the room it is
/// given. Text too wide for it scrolls from end to end, resting at each,
/// and fades into `background` wherever it is cut instead of ending in an
/// ellipsis. Right-to-left text starts at its right edge, where it begins.
pub fn scrolling_text(
    ui: &mut Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
    background: Color32,
) -> egui::Response {
    let width = ui.available_width().max(1.0);
    let line = line(ui, text, font, color, f32::INFINITY, 1);
    let (rect, response) = ui.allocate_exact_size(
        vec2(line.size().x.min(width), line.size().y),
        Sense::hover(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), text));
    let overflow = line.size().x - rect.width();
    // The clock starts when this text shows here, and again whenever it was
    // missing from the previous pass (the view closed, or the text changed).
    let id = response.id.with(text);
    let now = ui.input(|input| input.time);
    let pass = ui.ctx().cumulative_pass_nr();
    let since = ui.ctx().data_mut(|data| {
        let (since, seen) = data.get_temp_mut_or(id, (now, pass));
        if *seen + 1 < pass {
            *since = now;
        }
        *seen = pass;
        *since
    });
    let (travelled, repaint) = scroll_offset(now - since, overflow);
    // How much of the line is hidden past the left edge.
    let offset = if bidi::base_rtl(text.lines().next().unwrap_or_default()) {
        overflow.max(0.0) - travelled
    } else {
        travelled
    };
    if let Some(after) = repaint {
        // Decorative: stepped while a screen reader is attached.
        crate::motion::request_frame_after(ui.ctx(), after);
    }
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let mut clipped = ui.new_child(UiBuilder::new().max_rect(rect));
    clipped.set_clip_rect(rect.intersect(ui.clip_rect()));
    let origin = pos2(rect.left() - offset, rect.top());
    clipped.painter().galley(origin, line.galley.clone(), color);
    emoji::paint(&clipped, &line.galley, origin, &line.placements);
    // Each edge fades in as the text starts to run past it.
    let fade = SCROLL_FADE.min(rect.width() / 3.0);
    let strength = |hidden: f32| (hidden / fade).clamp(0.0, 1.0);
    if offset > 0.0 {
        fade_left(
            &clipped,
            rect,
            fade,
            background.gamma_multiply(strength(offset)),
        );
    }
    if overflow - offset > 0.0 {
        fade_right(
            &clipped,
            rect,
            fade,
            background.gamma_multiply(strength(overflow - offset)),
        );
    }
    response
}

/// Allocates one truncated line with color emoji.
pub fn rich_text(ui: &mut Ui, text: &str, font: egui::FontId, color: Color32) -> egui::Response {
    let width = ui.available_width().max(1.0);
    let line = line(ui, text, font, color, width, 1);
    let (rect, response) = ui.allocate_exact_size(line.size(), Sense::hover());
    if ui.is_rect_visible(rect) {
        line.paint(ui, rect.min, color);
    }
    response
}

/// Selectable version of [`rich_text`].
pub fn selectable_rich_text(
    ui: &mut Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
) -> egui::Response {
    let width = ui.available_width().max(1.0);
    let line = line(ui, text, font, color, width, 1);
    let (rect, response) = ui.allocate_exact_size(line.size(), Sense::CLICK | Sense::DRAG);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), text));
    // Register emoji placements so copied text restores the original sequences.
    if let Some(rows) = ui.ctx().data(|data| {
        data.get_temp::<std::sync::Arc<std::sync::Mutex<Vec<crate::transcript::Row>>>>(
            egui::Id::unique("copy-rows"),
        )
    }) {
        rows.lock()
            .unwrap_or_else(|p| p.into_inner())
            .push(crate::transcript::Row {
                header: String::new(),
                body: line.galley.text().to_owned(),
                placements: line.placements.clone(),
                ..Default::default()
            });
    }
    if ui.is_rect_visible(rect) {
        egui::text_selection::LabelSelectionState::label_text_selection(
            ui,
            &response,
            rect.min,
            line.galley.clone(),
            color,
            egui::Stroke::NONE,
        );
        crate::emoji::paint(ui, &line.galley, rect.min, &line.placements);
    }
    response
}

/// An image for a local file, registered so egui's caches for it can be
/// released once it leaves the screen.
pub fn file_image(ui: &Ui, path: &Path) -> egui::Image<'static> {
    let uri = crate::util::image_uri(path);
    crate::image_cache::touch(ui.ctx(), &uri);
    egui::Image::new(uri)
}

/// An image for a local file shown at no more than `size` points, decoded
/// only as large as that needs ([`crate::bounded_image::scaled_uri`]) and
/// registered like [`file_image`].
pub fn scaled_image(ui: &Ui, path: &Path, size: Vec2) -> egui::Image<'static> {
    let uri = crate::bounded_image::scaled_uri(path, size, ui.ctx().pixels_per_point());
    crate::image_cache::touch(ui.ctx(), &uri);
    egui::Image::new(uri)
}

/// Round profile picture, or id-colored initials when no picture is available.
pub fn avatar(
    ui: &mut Ui,
    palette: &Palette,
    name: &str,
    id: &str,
    size: f32,
    picture: Option<&Path>,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    if ui.is_rect_visible(rect) {
        paint_avatar(ui, palette, rect, name, id, picture);
    }
    response
}

/// An avatar that acts as a button. It must be created clickable: first
/// creating it for hover and then calling `interact` registers the same id
/// twice, and the unfocusable first registration makes egui drop keyboard
/// focus from it on every frame.
pub fn clickable_avatar(
    ui: &mut Ui,
    palette: &Palette,
    name: &str,
    id: &str,
    size: f32,
    picture: Option<&Path>,
    label: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    theme::reveal_focus(&response);
    theme::focus_outline(ui, response.id, rect, size / 2.0);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    if ui.is_rect_visible(rect) {
        paint_avatar(ui, palette, rect, name, id, picture);
    }
    response
}

pub fn paint_avatar(
    ui: &Ui,
    palette: &Palette,
    rect: Rect,
    name: &str,
    id: &str,
    picture: Option<&Path>,
) {
    let size = rect.width();
    let mut painted = false;
    if let Some(picture) = picture {
        // Decoded at the size drawn: a profile picture is 640 pixels a
        // side, and the chat list shows dozens of them at a tenth of that.
        let image = scaled_image(ui, picture, Vec2::splat(size))
            .fit_to_exact_size(Vec2::splat(size))
            .corner_radius(size / 2.0);
        match image.load_for_size(ui.ctx(), Vec2::splat(size)) {
            Ok(egui::load::TexturePoll::Ready { .. }) => {
                image.paint_at(ui, rect);
                painted = true;
            }
            Ok(egui::load::TexturePoll::Pending { .. }) => {}
            // The file may be gone from the cache folder: wake once the app
            // next checks pictures against the disk, so it fetches it again.
            // A file that is there but unreadable has nothing to wait for.
            Err(_) if !picture.is_file() => {
                ui.ctx().request_repaint_after(crate::app::PICTURE_CHECK);
            }
            Err(_) => {}
        }
    }
    if !painted {
        let fill = palette.avatar(crate::util::hue(id));
        ui.painter().circle_filled(rect.center(), size / 2.0, fill);
        if crate::model::ChatKind::from_id(id) == crate::model::ChatKind::Group {
            theme::paint_icon(ui, Icon::Users, rect, size * 0.5, Color32::WHITE);
        } else if !name.chars().any(char::is_alphabetic) {
            // A bare phone number has no initials worth showing: "+55 (94) 8808-2733" would read
            // "52". A person stands in for it instead.
            theme::paint_icon(ui, Icon::User, rect, size * 0.5, Color32::WHITE);
        } else {
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                crate::util::initials(name),
                theme::semibold(size * 0.38),
                Color32::WHITE,
            );
        }
    }
}

pub fn paint_disappearing_badge(ui: &Ui, palette: &Palette, avatar: Rect) {
    let size = (avatar.width() * 0.38).clamp(14.0, 18.0);
    let rect = Rect::from_center_size(
        pos2(avatar.right() - size * 0.15, avatar.bottom() - size * 0.15),
        Vec2::splat(size),
    );
    ui.painter()
        .circle_filled(rect.center(), size * 0.58, palette.surface);
    theme::paint_icon(ui, Icon::Timer, rect, size, palette.accent);
}

/// Outgoing-message status ticks.
pub fn ticks(ui: &Ui, palette: &Palette, rect: Rect, status: Delivery) {
    ticks_in(ui, palette, rect, status, palette.secondary);
}

/// Status ticks with `plain` for the states that are not read or failed,
/// for ticks drawn over a picture.
pub fn ticks_in(ui: &Ui, palette: &Palette, rect: Rect, status: Delivery, plain: Color32) {
    let Some(icon) = tick_icon(status) else {
        return;
    };
    let color = match status {
        Delivery::Read | Delivery::Played => palette.read,
        Delivery::Failed => palette.danger,
        _ => plain,
    };
    theme::paint_icon(ui, icon, rect, rect.height(), color);
}

/// The glyph for a delivery state: our own ticks, both as tall as each
/// other, as people know them from their phone.
pub fn tick_icon(status: Delivery) -> Option<Icon> {
    Some(match status {
        Delivery::None => return None,
        Delivery::Pending => Icon::Clock,
        Delivery::Sent => Icon::DeliveryTick,
        Delivery::Delivered | Delivery::Read | Delivery::Played => Icon::DeliveryTicks,
        Delivery::Failed => Icon::CircleAlert,
    })
}

/// Chat-row unread badge.
pub fn badge(ui: &Ui, palette: &Palette, at: egui::Pos2, count: u32, muted: bool) -> f32 {
    let label = if count > 99 {
        "99+".to_owned()
    } else {
        count.to_string()
    };
    let galley = ui
        .painter()
        .layout_no_wrap(label, theme::semibold(11.0), palette.on_accent);
    let width = (galley.size().x + 12.0).max(20.0);
    let rect = Rect::from_center_size(at, vec2(width, 20.0));
    let fill = if muted { palette.dim } else { palette.accent };
    ui.painter().rect_filled(rect, 10.0, fill);
    ui.painter().galley(
        rect.center() - galley.size() / 2.0,
        galley,
        palette.on_accent,
    );
    width
}

/// "@" in the round of a count badge: an unread message mentions us.
pub fn mention_badge(ui: &Ui, palette: &Palette, at: egui::Pos2) -> f32 {
    let galley =
        ui.painter()
            .layout_no_wrap("@".to_owned(), theme::semibold(12.0), palette.on_accent);
    let rect = Rect::from_center_size(at, vec2(20.0, 20.0));
    ui.painter()
        .circle_filled(rect.center(), 10.0, palette.accent);
    ui.painter().galley(
        rect.center() - galley.size() / 2.0,
        galley,
        palette.on_accent,
    );
    20.0
}

/// Empty unread reminder: the same round as a count badge, with no digit.
pub fn unread_dot(ui: &Ui, palette: &Palette, at: egui::Pos2, muted: bool) -> f32 {
    let fill = if muted { palette.dim } else { palette.accent };
    ui.painter().circle_filled(at, 5.0, fill);
    10.0
}

/// The unread mark beside a chat: a numbered badge while messages are pending,
/// an empty dot for a chat marked unread by hand, nothing otherwise.
pub fn unread_indicator(
    ui: &Ui,
    palette: &Palette,
    at: egui::Pos2,
    count: u32,
    marked: bool,
    muted: bool,
) -> f32 {
    if count > 0 {
        badge(ui, palette, at, count, muted)
    } else if marked {
        unread_dot(ui, palette, at, muted)
    } else {
        0.0
    }
}

/// Moves the scroll area `id` to `offset` the next time it is shown, where
/// it takes [`take_scroll_offset`]. egui keeps the offset inside
/// `scroll_area::State` and sets it only through the area's builder.
pub fn scroll_offset_later(ctx: &egui::Context, id: egui::Id, offset: Vec2) {
    ctx.data_mut(|data| data.insert_temp(pending_offset_id(id), offset));
}

/// The offset [`scroll_offset_later`] asked the scroll area `id` to move to,
/// once.
pub fn take_scroll_offset(ctx: &egui::Context, id: egui::Id) -> Option<Vec2> {
    ctx.data_mut(|data| data.remove_temp::<Vec2>(pending_offset_id(id)))
}

fn pending_offset_id(id: egui::Id) -> egui::Id {
    id.with("pending-offset")
}

/// The height of a dialog's scrolling body: it grows with the content until
/// the whole dialog takes the window's height less a margin, up to a cap, and
/// then scrolls. Poll results set the measure; give the scroll area this as
/// both its maximum and its minimum scrolled height, so a modal does not
/// shrink it to the space below its first, smaller position.
pub fn dialog_scroll_height(ui: &Ui) -> f32 {
    // What the dialog has laid out above the scroll area: its title, and
    // anything else that stays in place.
    let above = (ui.cursor().top() - ui.min_rect().top()).max(0.0);
    (ui.ctx().content_rect().height() - 158.0 - above)
        .min(592.0 - above)
        .max(100.0)
}

/// Minimum width needed for menu labels.
pub fn menu_width(ui: &Ui, labels: &[&str], icons: bool) -> f32 {
    let widest = labels
        .iter()
        .map(|label| {
            ui.painter()
                .layout_no_wrap(label.to_string(), theme::regular(13.5), Color32::WHITE)
                .size()
                .x
        })
        .fold(0.0, f32::max);
    // Text padding, then `menu_frame`'s margin and its 1-point stroke on each
    // side: without the stroke the widest label lost its last letters.
    widest + if icons { 26.0 } else { 0.0 } + 20.0 + 12.0 + 2.0
}

/// A context-menu entry that opens a submenu, drawn like the plain entries
/// beside it, with a chevron. The submenu is as wide as the widest of
/// `entries` needs, not egui's default menu width.
pub fn submenu<R>(
    ui: &mut Ui,
    palette: &Palette,
    icon: Icon,
    label: &str,
    entries: &[&str],
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> Option<egui::InnerResponse<R>> {
    let submenu_width = menu_width(ui, entries, true).max(160.0);
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 28.0), Sense::click());
    theme::reveal_focus(&response);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    let open = egui::Popup::is_id_open(
        ui.ctx(),
        egui::containers::menu::SubMenu::id_from_widget_id(response.id),
    );
    if ui.is_rect_visible(rect) {
        if response.hovered() || open {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(6), palette.surface_hover);
        }
        let icon_rect =
            Rect::from_center_size(pos2(rect.left() + 18.0, rect.center().y), Vec2::splat(16.0));
        icon.image(palette.secondary, 16.0).paint_at(ui, icon_rect);
        let chevron = Rect::from_center_size(
            pos2(rect.right() - 16.0, rect.center().y),
            Vec2::splat(14.0),
        );
        Icon::ChevronRight
            .image(palette.secondary, 14.0)
            .paint_at(ui, chevron);
        let x = rect.left() + 36.0;
        let mut job = egui::text::LayoutJob::simple_singleline(
            label.to_string(),
            theme::regular(13.5),
            palette.text,
        );
        job.wrap = egui::text::TextWrapping {
            max_width: (chevron.left() - 6.0 - x).max(0.0),
            max_rows: 1,
            break_anywhere: true,
            overflow_character: Some('\u{2026}'),
        };
        let galley = crate::bidi::layout_job(ui, job);
        ui.painter().galley(
            pos2(x, rect.center().y - galley.size().y / 2.0),
            galley,
            palette.text,
        );
    }
    egui::containers::menu::SubMenu::new().show(ui, &response, |ui| {
        ui.set_width(submenu_width);
        add_contents(ui)
    })
}

pub fn menu_item(ui: &mut Ui, palette: &Palette, icon: Option<Icon>, label: &str) -> bool {
    menu_item_enabled(ui, palette, icon, label, true)
}

pub fn menu_item_enabled(
    ui: &mut Ui,
    palette: &Palette,
    icon: Option<Icon>,
    label: &str,
    enabled: bool,
) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(
        vec2(width, 28.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    theme::reveal_focus(&response);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, enabled && ui.is_enabled(), label)
    });
    if ui.is_rect_visible(rect) {
        if response.hovered() && enabled {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(6), palette.surface_hover);
        }
        let color = if enabled { palette.text } else { palette.dim };
        let mut x = rect.left() + 10.0;
        if let Some(icon) = icon {
            let icon_rect =
                Rect::from_center_size(pos2(x + 8.0, rect.center().y), Vec2::splat(16.0));
            icon.image(
                if enabled {
                    palette.secondary
                } else {
                    palette.dim
                },
                16.0,
            )
            .paint_at(ui, icon_rect);
            x += 26.0;
        }
        let mut job = egui::text::LayoutJob::simple_singleline(
            label.to_string(),
            theme::regular(13.5),
            color,
        );
        job.wrap = egui::text::TextWrapping {
            max_width: (rect.right() - 10.0 - x).max(0.0),
            max_rows: 1,
            break_anywhere: true,
            overflow_character: Some('\u{2026}'),
        };
        let galley = crate::bidi::layout_job(ui, job);
        ui.painter().galley(
            pos2(x, rect.center().y - galley.size().y / 2.0),
            galley,
            color,
        );
    }
    let clicked = enabled && response.clicked();
    if clicked {
        ui.close();
    }
    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    clicked
}

pub fn menu_separator(ui: &mut Ui, palette: &Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.0), Sense::hover());
    ui.painter().hline(
        rect.x_range().shrink(6.0),
        rect.center().y,
        Stroke::new(1.0, palette.outline),
    );
}

/// Shows `frame` raised like a message bubble: the same soft lift shadow
/// below it and the faint raised edge along its top, for surfaces that sit
/// on the chat (the composer, and the strips above it).
pub fn raised<R>(
    ui: &mut Ui,
    palette: &Palette,
    frame: egui::Frame,
    add: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    // Reserved before the frame paints, so the edge lies under its fill.
    let edge_at = ui.painter().add(egui::Shape::Noop);
    let (fill, radius) = (frame.fill, frame.corner_radius);
    let shown = frame.shadow(palette.bubble_shadow()).show(ui, add);
    ui.painter().set(
        edge_at,
        egui::Shape::rect_filled(
            shown
                .response
                .rect
                .translate(vec2(0.0, -theme::RAISED_EDGE)),
            radius,
            palette.raised_edge(fill),
        ),
    );
    shown
}

/// Shared popup-menu frame.
pub fn menu_frame(palette: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(palette.overlay)
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(CornerRadius::same(theme::RADIUS))
        .inner_margin(egui::Margin::same(6))
        .shadow(palette.float_shadow())
}

pub fn empty_state(ui: &mut Ui, palette: &Palette, icon: Icon, title: &str, body: &str) {
    ui.add_space(48.0);
    ui.vertical_centered(|ui| {
        theme::icon(ui, icon, 40.0, palette.dim);
        ui.add_space(8.0);
        theme::text(ui, title, theme::semibold(16.0), palette.text);
        ui.add_space(2.0);
        ui.add(
            egui::Label::new(
                egui::RichText::new(body)
                    .font(theme::regular(13.5))
                    .color(palette.secondary),
            )
            .wrap()
            .selectable(false),
        );
    });
}

/// Search field with icon and clear button.
pub fn search_field(
    ui: &mut Ui,
    palette: &Palette,
    id: egui::Id,
    text: &mut String,
    hint: &str,
    width: f32,
) -> egui::Response {
    let height = 34.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let has_focus = ui.memory(|memory| memory.has_focus(id));
    let fill = if has_focus {
        palette.surface_hover
    } else {
        palette.surface
    };
    ui.painter().rect_filled(rect, height / 2.0, fill);
    let icon_rect =
        Rect::from_center_size(pos2(rect.left() + 18.0, rect.center().y), Vec2::splat(16.0));
    Icon::Search
        .image(palette.secondary, 16.0)
        .paint_at(ui, icon_rect);
    let format = egui::TextFormat::simple(theme::regular(14.0), palette.text);
    let field_rect = Rect::from_min_max(
        pos2(rect.left() + 34.0, rect.top() + 1.0),
        pos2(rect.right() - 30.0, rect.bottom() - 1.0),
    );
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(field_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let mut layouter = |ui: &egui::Ui, buffer: &dyn egui::TextBuffer, _: f32| {
        bidi::layout_field(ui, buffer.as_str(), &format)
    };
    let align = if bidi::base_rtl(text) {
        Align::RIGHT
    } else {
        Align::LEFT
    };
    let response = child.add(
        egui::TextEdit::singleline(text)
            .id(id)
            .hint_text(
                egui::RichText::new(hint)
                    .color(palette.dim)
                    .font(theme::regular(14.0)),
            )
            .font(theme::regular(14.0))
            .text_color(palette.text)
            .frame(egui::Frame::NONE)
            .desired_width(field_rect.width())
            .align(egui::Align2([align, Align::Center]))
            .layouter(&mut layouter),
    );
    theme::focus_outline(ui, response.id, rect, height / 2.0);
    ui.ctx()
        .accesskit_node_builder(response.id, |node| node.set_label(hint));
    if !text.is_empty() {
        let clear_rect = Rect::from_center_size(
            pos2(rect.right() - 17.0, rect.center().y),
            Vec2::splat(24.0),
        );
        let mut clear = ui.new_child(
            UiBuilder::new()
                .max_rect(clear_rect)
                .layout(Layout::centered_and_justified(egui::Direction::LeftToRight)),
        );
        if theme::icon_button(
            &mut clear,
            Icon::X,
            15.0,
            palette.secondary,
            palette.text,
            tr("Clear"),
        )
        .clicked()
        {
            text.clear();
            ui.memory_mut(|memory| memory.request_focus(id));
        }
    }
    response
}

/// Switch control.
/// Switch that shows its state by shape as well as colour: off is an
/// outlined track with a small grey knob, on a filled track with a larger
/// white knob carrying a check (WCAG 1.4.1).
pub fn switch(ui: &mut Ui, palette: &Palette, on: &mut bool) -> egui::Response {
    let size = vec2(40.0, 22.0);
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let t = ui.ctx().animate_bool(response.id, *on);
        let fill = egui::lerp(
            egui::Rgba::from(palette.surface_active)..=egui::Rgba::from(palette.accent),
            t,
        );
        let radius = rect.height() / 2.0;
        ui.painter().rect_filled(rect, radius, Color32::from(fill));
        // The outline keeps the off track visible on a light panel.
        if t < 1.0 {
            ui.painter().rect_stroke(
                rect,
                radius,
                Stroke::new(1.5, palette.secondary.gamma_multiply(1.0 - t)),
                egui::StrokeKind::Inside,
            );
        }
        let center = pos2(
            egui::lerp(rect.left() + 11.0..=rect.right() - 11.0, t),
            rect.center().y,
        );
        let knob = egui::lerp(
            egui::Rgba::from(palette.secondary)..=egui::Rgba::from(Color32::WHITE),
            t,
        );
        ui.painter()
            .circle_filled(center, egui::lerp(6.0..=8.0, t), Color32::from(knob));
        if t > 0.5 {
            let check = Rect::from_center_size(center, Vec2::splat(12.0));
            Icon::Check
                .image(palette.accent.gamma_multiply((t - 0.5) * 2.0), 12.0)
                .paint_at(ui, check);
        }
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The author's website, linked from the credit line.
pub const AUTHOR_URL: &str = "https://paolino.me";

/// This fork's author's page, linked from the credit lines.
pub const FORK_AUTHOR_URL: &str = "https://twitter.com/intellq";

/// "Built with love by Carmine Paolino" and, below it, "With fixes and
/// changes by intell", with each name linking to its page. Returns the page
/// of the name clicked.
pub fn credit(ui: &mut Ui, palette: &Palette, locale: crate::i18n::Locale) -> Option<&'static str> {
    // Translators: {name} is replaced by the author's name, shown as a link.
    let sentence = crate::i18n::gettext(locale, "Built with love by {name}");
    // Translators: {name} is replaced by the fork author's handle, a link.
    let changes = crate::i18n::gettext(locale, "With fixes and changes by {name}");
    let mut clicked = None;
    let mut row = |ui: &mut Ui, mark: &dyn Fn(&mut Ui), sentence: &str, name: &str, url| {
        let (before, after) = sentence.split_once("{name}").unwrap_or((sentence, ""));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            mark(ui);
            theme::text(ui, before, theme::regular(13.0), palette.secondary);
            if theme::link(ui, name, theme::medium(13.0), palette.link)
                .on_hover_text(url)
                .clicked()
            {
                clicked = Some(url);
            }
            if !after.is_empty() {
                theme::text(ui, after, theme::regular(13.0), palette.secondary);
            }
        });
    };
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        row(
            ui,
            &|ui: &mut Ui| {
                theme::text(ui, "\u{2665}  ", theme::regular(13.0), palette.danger);
            },
            &sentence,
            "Carmine Paolino",
            AUTHOR_URL,
        );
        row(
            ui,
            &|ui: &mut Ui| {
                rich_text(
                    ui,
                    "\u{1F44D}\u{1F3FD} ",
                    theme::regular(13.0),
                    palette.secondary,
                );
            },
            &changes,
            "intell",
            FORK_AUTHOR_URL,
        );
    });
    clicked
}

/// Labeled settings row.
pub fn setting_row(
    ui: &mut Ui,
    palette: &Palette,
    label: &str,
    description: &str,
    control_width: f32,
    control: impl FnOnce(&mut Ui),
) {
    let draw_text = |ui: &mut Ui| {
        let title = line(
            ui,
            label,
            theme::medium(14.0),
            palette.text,
            ui.available_width(),
            usize::MAX,
        );
        let (rect, _) = ui.allocate_exact_size(title.size(), Sense::hover());
        if ui.is_rect_visible(rect) {
            title.paint(ui, rect.min, palette.text);
        }
        if !description.is_empty() {
            let description = line(
                ui,
                description,
                theme::regular(12.5),
                palette.secondary,
                ui.available_width(),
                usize::MAX,
            );
            let (rect, _) = ui.allocate_exact_size(description.size(), Sense::hover());
            if ui.is_rect_visible(rect) {
                description.paint(ui, rect.min, palette.secondary);
            }
        }
    };
    let width = ui.available_width();
    ui.horizontal(|ui| {
        let text = ui.vertical(|ui| {
            ui.set_width((width - control_width - ui.spacing().item_spacing.x).max(1.0));
            draw_text(ui);
        });
        // For a control taller than one line, which centres itself on the text.
        ui.data_mut(|data| {
            data.insert_temp(setting_row_text_height(), text.response.rect.height())
        });
        ui.with_layout(Layout::right_to_left(Align::Center), control);
    });
    ui.add_space(10.0);
}

/// Where [`setting_row`] leaves the height of the row's text, for a control
/// that stacks several widgets and centres them against it.
pub fn setting_row_text_height() -> egui::Id {
    egui::Id::unique("setting-row-text-height")
}

pub fn paint_vertical_gradient(ui: &Ui, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
}

/// The hover or selection behind a chat-list row: a rounded card inset from
/// the list's edges rather than a full-width band.
pub fn row_highlight(ui: &Ui, palette: &Palette, rect: Rect, color: Color32) {
    highlight_card(ui, palette, rect.shrink2(vec2(8.0, 2.0)), color);
}

/// The card `row_highlight` paints, over `card` itself: the rail's lit and
/// hovered plates look as the selected and hovered chat rows do.
pub fn highlight_card(ui: &Ui, palette: &Palette, card: Rect, color: Color32) {
    let radius = CornerRadius::same(theme::RADIUS + 2);
    // Raised like a message bubble, only more gently: the list sits on a
    // flat panel, and a hovered row should not jump out.
    let mut shadow = palette.bubble_shadow();
    shadow.color = shadow.color.gamma_multiply(0.6);
    ui.painter().add(shadow.as_shape(card, radius));
    ui.painter().rect_filled(
        card.translate(vec2(0.0, -theme::RAISED_EDGE)),
        radius,
        palette.raised_edge(color),
    );
    ui.painter().rect_filled(card, radius, color);
}

/// The hover behind a row in a dialog's list: flat, since the dialog itself
/// already floats, with a bubble's corners. It stops two points short of the
/// row above and below, leaving four between neighbours; at the sides it
/// keeps the row's width, so the avatars sit four points inside it.
pub fn dialog_row_highlight(ui: &Ui, rect: Rect, color: Color32) {
    ui.painter().rect_filled(
        rect.shrink2(vec2(0.0, 2.0)),
        CornerRadius::same(BUBBLE_RADIUS),
        color,
    );
}

/// Fades the leftmost `width` points of `rect` into `color`; the mirror of
/// [`fade_right`].
pub fn fade_left(ui: &Ui, rect: Rect, width: f32, color: Color32) {
    let fade = Rect::from_min_max(rect.min, pos2(rect.left() + width, rect.bottom()));
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(fade.left_top(), color);
    mesh.colored_vertex(fade.right_top(), Color32::TRANSPARENT);
    mesh.colored_vertex(fade.right_bottom(), Color32::TRANSPARENT);
    mesh.colored_vertex(fade.left_bottom(), color);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
}

/// Fades the topmost `height` points of `rect` into `color`, for a column
/// that scrolls on above.
pub fn fade_top(ui: &Ui, rect: Rect, height: f32, color: Color32) {
    let fade = Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + height));
    vertical_fade(ui, fade, color, Color32::TRANSPARENT);
}

/// Fades the bottom `height` points of `rect` into `color`; the mirror of
/// [`fade_top`].
pub fn fade_bottom(ui: &Ui, rect: Rect, height: f32, color: Color32) {
    let fade = Rect::from_min_max(pos2(rect.left(), rect.bottom() - height), rect.max);
    vertical_fade(ui, fade, Color32::TRANSPARENT, color);
}

/// Fills `rect` with a gradient from `top` to `bottom`.
fn vertical_fade(ui: &Ui, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
}

/// A horizontal row of chips that scrolls sideways. Its scroll bar takes a
/// strip of its own under the chips, instead of floating over them.
pub fn chip_scroll<R>(
    ui: &mut Ui,
    id: &str,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::scroll_area::ScrollAreaOutput<R> {
    ui.scope(|ui| {
        let scroll = &mut ui.spacing_mut().scroll;
        scroll.floating_allocated_width =
            scroll.floating_width + scroll.bar_inner_margin + scroll.bar_outer_margin;
        egui::ScrollArea::horizontal()
            .id_salt(id)
            .animated(false)
            .auto_shrink([false, true])
            .show(ui, add_contents)
    })
    .inner
}

/// Fades the rightmost `width` points of `rect` into `color`, over content
/// that scrolls on past the edge. One gradient quad.
pub fn fade_right(ui: &Ui, rect: Rect, width: f32, color: Color32) {
    let fade = Rect::from_min_max(pos2(rect.right() - width, rect.top()), rect.max);
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(fade.left_top(), Color32::TRANSPARENT);
    mesh.colored_vertex(fade.right_top(), color);
    mesh.colored_vertex(fade.right_bottom(), color);
    mesh.colored_vertex(fade.left_bottom(), Color32::TRANSPARENT);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
}

/// How far the shadow of a bar or panel reaches over the content beside it.
const SHADOW_REACH: f32 = 9.0;

/// A soft shadow cast downward from `edge`, for a bar that content scrolls
/// under, beneath a hairline in the palette's outline colour. One gradient
/// quad.
pub fn paint_shadow_below(ui: &Ui, palette: &Palette, left: f32, right: f32, edge: f32) {
    ui.painter().rect_filled(
        Rect::from_min_max(pos2(left, edge - 1.0), pos2(right, edge)),
        0.0,
        palette.outline,
    );
    let rect = Rect::from_min_max(pos2(left, edge), pos2(right, edge + SHADOW_REACH));
    ui.painter()
        .add(shadow_mesh(palette, rect, [true, true, false, false]));
}

/// The hairline down the right edge of a panel beside content, in the
/// palette's outline colour and inside the panel, as the one along a bar's
/// bottom is. A stroke centred on the edge would lose the half the content
/// beside it paints over, and all but vanish at some display scales.
pub fn paint_edge_beside(ui: &Ui, palette: &Palette, panel: Rect) {
    ui.painter().rect_filled(
        Rect::from_min_max(
            pos2(panel.right() - 1.0, panel.top()),
            pos2(panel.right(), panel.bottom()),
        ),
        0.0,
        palette.outline,
    );
}

/// The same shadow cast to the right of `edge`, from `top` to `bottom`: for
/// a panel beside content on a lower level, as the chat list is beside the
/// conversation. The panel draws its own hairline.
pub fn paint_shadow_beside(ui: &Ui, palette: &Palette, edge: f32, top: f32, bottom: f32) {
    let rect = Rect::from_min_max(pos2(edge, top), pos2(edge + SHADOW_REACH, bottom));
    ui.painter()
        .add(shadow_mesh(palette, rect, [true, false, false, true]));
}

/// One gradient quad over `rect`, dark at the corners marked in `dark`
/// (left top, right top, right bottom, left bottom) and clear at the others.
fn shadow_mesh(palette: &Palette, rect: Rect, dark: [bool; 4]) -> egui::Shape {
    let shade = palette.lift_shadow().gamma_multiply(0.64);
    let mut mesh = egui::Mesh::default();
    let corners = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ];
    for (corner, dark) in corners.into_iter().zip(dark) {
        mesh.colored_vertex(corner, if dark { shade } else { Color32::TRANSPARENT });
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    egui::Shape::mesh(mesh)
}

/// The side a message bubble's tail points to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

/// Corner radius of a message bubble.
pub const BUBBLE_RADIUS: u8 = 10;
/// How far a bubble's tail reaches out from its side, and down from its top.
pub const TAIL_WIDTH: f32 = 8.0;
const TAIL_HEIGHT: f32 = 11.0;

/// The corners of a message bubble: the one its tail leaves is square.
pub fn bubble_corners(tail: Option<Side>) -> CornerRadius {
    let mut corners = CornerRadius::same(BUBBLE_RADIUS);
    match tail {
        Some(Side::Left) => corners.nw = 0,
        Some(Side::Right) => corners.ne = 0,
        None => {}
    }
    corners
}

/// A message bubble's backdrop: its soft shadow, its fill, and on the first
/// message of a run a small tail at the top corner toward the sender, as the
/// phone draws it. A handful of vertices; bubbles off screen are culled
/// before tessellation.
pub fn bubble_shape(
    palette: &Palette,
    rect: Rect,
    fill: Color32,
    tail: Option<Side>,
) -> egui::Shape {
    let corners = bubble_corners(tail);
    let shadow = palette.bubble_shadow();
    let mut shapes = vec![egui::Shape::Rect(shadow.as_shape(rect, corners))];
    // The tail overlaps the bubble by a few points so no seam shows where
    // the two anti-aliased edges meet.
    let tail_points = tail.map(|side| {
        let (edge, out, into): (f32, f32, f32) = match side {
            Side::Left => (rect.left(), -TAIL_WIDTH, 3.0),
            Side::Right => (rect.right(), TAIL_WIDTH, -3.0),
        };
        let top = rect.top();
        let reach = TAIL_HEIGHT * (TAIL_WIDTH + into.abs()) / TAIL_WIDTH;
        let mut points = vec![
            pos2(edge + into, top),
            pos2(edge + into, top + reach),
            pos2(edge + out, top),
        ];
        // Clockwise winding either way.
        if side == Side::Right {
            points.reverse();
        }
        points
    });
    if let Some(points) = &tail_points {
        let offset = vec2(shadow.offset[0].into(), shadow.offset[1].into());
        let points: Vec<_> = points.iter().map(|point| *point + offset).collect();
        shapes.push(soft_triangle(&points, shadow.color, shadow.blur.into()));
    }
    // The raised edge: the same outline a hair higher, under the fill, so
    // only its top shows, thinning out down the rounded corners.
    let edge = palette.raised_edge(fill);
    let lift = vec2(0.0, -theme::RAISED_EDGE);
    shapes.push(egui::Shape::rect_filled(
        rect.translate(lift),
        corners,
        edge,
    ));
    if let Some(points) = &tail_points {
        shapes.push(egui::Shape::convex_polygon(
            points.iter().map(|point| *point + lift).collect(),
            edge,
            Stroke::NONE,
        ));
    }
    shapes.push(egui::Shape::rect_filled(rect, corners, fill));
    if let Some(points) = tail_points {
        shapes.push(egui::Shape::convex_polygon(points, fill, Stroke::NONE));
    }
    egui::Shape::Vec(shapes)
}

/// A triangle in `color` that fades out over `blur` points around its
/// edges, like the blurred shadow of the bubble it belongs to: a sharp one
/// showed as a grey wedge beneath the tail's tip. Six vertices.
fn soft_triangle(points: &[egui::Pos2], color: Color32, blur: f32) -> egui::Shape {
    let centre = (points
        .iter()
        .fold(Vec2::ZERO, |sum, point| sum + point.to_vec2())
        / points.len() as f32)
        .to_pos2();
    let mut mesh = egui::Mesh::default();
    for point in points {
        let out = (*point - centre).normalized();
        mesh.colored_vertex(*point - out * blur / 4.0, color);
        mesh.colored_vertex(*point + out * blur / 2.0, Color32::TRANSPARENT);
    }
    let count = points.len() as u32;
    // Inner vertices are even, their faded partners odd.
    mesh.add_triangle(0, 2, 4);
    for index in 0..count {
        let next = (index + 1) % count;
        mesh.add_triangle(2 * index, 2 * index + 1, 2 * next + 1);
        mesh.add_triangle(2 * index, 2 * next + 1, 2 * next);
    }
    egui::Shape::mesh(mesh)
}

/// Small pill label used for date separators and pinned markers.
pub fn chip(ui: &mut Ui, palette: &Palette, label: &str) -> egui::Response {
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_owned(), theme::medium(12.0), palette.secondary);
    let size = galley.size() + vec2(20.0, 10.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    if ui.is_rect_visible(rect) {
        let radius = CornerRadius::from(rect.height() / 2.0);
        // A dark panel all but vanished on a dark chat; halfway to the
        // incoming bubble's colour it reads as a chip without shouting.
        let fill = if palette.dark {
            palette.panel.lerp_to_gamma(palette.bubble_in, 0.5)
        } else {
            palette.panel
        };
        ui.painter()
            .add(palette.bubble_shadow().as_shape(rect, radius));
        ui.painter().rect_filled(
            rect.translate(vec2(0.0, -theme::RAISED_EDGE)),
            radius,
            palette.raised_edge(fill),
        );
        ui.painter().rect_filled(rect, radius, fill);
        ui.painter().galley(
            rect.center() - galley.size() / 2.0,
            galley,
            palette.secondary,
        );
    }
    response
}

/// Selectable pill with an optional count, used for the chat-list filters.
pub fn filter_chip(
    ui: &mut Ui,
    palette: &Palette,
    label: &str,
    count: usize,
    selected: bool,
) -> egui::Response {
    dotted_chip(ui, palette, None, label, count, selected)
}

/// A filter chip led by a coloured dot, for filters the user named and
/// coloured, such as labels.
pub fn dotted_chip(
    ui: &mut Ui,
    palette: &Palette,
    dot: Option<Color32>,
    label: &str,
    count: usize,
    selected: bool,
) -> egui::Response {
    let color = if selected {
        palette.accent
    } else {
        palette.secondary
    };
    let painter = ui.painter();
    let text = painter.layout_no_wrap(label.to_owned(), theme::medium(12.5), color);
    let number =
        (count > 0).then(|| painter.layout_no_wrap(count.to_string(), theme::regular(11.5), color));
    let gap = 5.0;
    let dot_width = if dot.is_some() { 8.0 + gap } else { 0.0 };
    let width =
        dot_width + text.size().x + number.as_ref().map_or(0.0, |number| gap + number.size().x);
    let (rect, response) = ui.allocate_exact_size(vec2(width + 18.0, 28.0), Sense::click());
    theme::reveal_focus(&response);
    theme::focus_outline(ui, response.id, rect, rect.height() / 2.0);
    if ui.is_rect_visible(rect) {
        let radius = rect.height() / 2.0;
        if selected {
            ui.painter()
                .rect_filled(rect, radius, palette.accent.gamma_multiply(0.18));
        } else {
            if response.hovered() {
                ui.painter().rect_filled(rect, radius, palette.surface);
            }
            ui.painter().rect_stroke(
                rect,
                radius,
                Stroke::new(1.0, palette.surface_active),
                egui::StrokeKind::Inside,
            );
        }
        if let Some(dot) = dot {
            ui.painter()
                .circle_filled(pos2(rect.left() + 13.0, rect.center().y), 4.0, dot);
        }
        let mut pos = pos2(
            rect.left() + 9.0 + dot_width,
            rect.center().y - text.size().y / 2.0,
        );
        let advance = text.size().x + gap;
        ui.painter().galley(pos, text, color);
        if let Some(number) = number {
            pos.x += advance;
            pos.y = rect.center().y - number.size().y / 2.0;
            ui.painter().galley(pos, number, color);
        }
    }
    response.widget_info(|| {
        let label = if count > 0 {
            tr("{label}, {count} unread")
                .replace("{label}", label)
                .replace("{count}", &count.to_string())
        } else {
            label.to_owned()
        };
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, label)
    });
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A file's kind, from its extension, for the page it is drawn as.
fn file_kind_color(extension: &str) -> Color32 {
    match extension {
        "pdf" => Color32::from_rgb(0xe5, 0x53, 0x4b),
        "doc" | "docx" | "odt" | "rtf" | "pages" => Color32::from_rgb(0x4a, 0x8f, 0xe7),
        "xls" | "xlsx" | "ods" | "csv" | "tsv" | "numbers" => Color32::from_rgb(0x2f, 0xb6, 0x6b),
        "ppt" | "pptx" | "odp" | "key" => Color32::from_rgb(0xf0, 0x8c, 0x3a),
        "zip" | "rar" | "7z" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "zst" | "tar.gz"
        | "tar.xz" | "tar.bz2" | "tar.zst" | "iso" => Color32::from_rgb(0xe0, 0xb4, 0x3c),
        "json" | "xml" | "html" | "htm" | "css" | "js" | "ts" | "py" | "rs" | "c" | "cpp" | "h"
        | "java" | "sh" | "yml" | "yaml" | "toml" | "sql" | "ini" => {
            Color32::from_rgb(0x3f, 0xb9, 0xc4)
        }
        "mp3" | "m4a" | "aac" | "ogg" | "opus" | "wav" | "flac" | "wma" => {
            Color32::from_rgb(0xe0, 0x5e, 0xa8)
        }
        "mp4" | "mkv" | "mov" | "avi" | "webm" | "wmv" | "m4v" | "3gp" => {
            Color32::from_rgb(0xa3, 0x71, 0xf7)
        }
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "svg" | "bmp" | "heic" | "tif" | "tiff" => {
            Color32::from_rgb(0x5f, 0xb3, 0xf0)
        }
        "txt" | "md" | "log" => Color32::from_rgb(0x9a, 0xa5, 0xad),
        _ => Color32::from_rgb(0x7d, 0x8a, 0x93),
    }
}

/// A file name's extension in lower case, taking `.tar.gz` and its kin
/// whole; empty when it has none.
pub fn file_extension(name: &str) -> String {
    let lower = name.to_lowercase();
    for compound in ["tar.gz", "tar.xz", "tar.bz2", "tar.zst"] {
        if lower.ends_with(&format!(".{compound}")) {
            return compound.to_owned();
        }
    }
    match lower.rsplit_once('.') {
        Some((stem, extension))
            if !stem.is_empty()
                && !extension.is_empty()
                && extension.chars().all(|c| c.is_ascii_alphanumeric()) =>
        {
            extension.to_owned()
        }
        _ => String::new(),
    }
}

/// A file drawn as a page with a folded corner and a band in its kind's
/// color carrying its extension, as tall as `rect`, centered in it.
pub fn paint_file_badge(ui: &Ui, palette: &Palette, rect: Rect, file_name: &str) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let extension = file_extension(file_name);
    let height = rect.height();
    let width = height * 0.76;
    let left = rect.center().x - width / 2.0;
    let top = rect.top();
    let fold = width * 0.32;
    let (page, folded, edge) = if palette.dark {
        (
            Color32::from_rgb(0xe9, 0xed, 0xef),
            Color32::from_rgb(0xb9, 0xc3, 0xc8),
            Stroke::NONE,
        )
    } else {
        (
            Color32::WHITE,
            Color32::from_rgb(0xdd, 0xe3, 0xe6),
            Stroke::new(1.0, Color32::from_rgb(0xc9, 0xd1, 0xd5)),
        )
    };
    let painter = ui.painter();
    painter.add(egui::Shape::convex_polygon(
        vec![
            pos2(left, top),
            pos2(left + width - fold, top),
            pos2(left + width, top + fold),
            pos2(left + width, top + height),
            pos2(left, top + height),
        ],
        page,
        edge,
    ));
    painter.add(egui::Shape::convex_polygon(
        vec![
            pos2(left + width - fold, top),
            pos2(left + width - fold, top + fold),
            pos2(left + width, top + fold),
        ],
        folded,
        edge,
    ));
    if extension.is_empty() {
        return;
    }
    let label = extension.to_uppercase();
    let label: String = if label.chars().count() > 6 {
        label.chars().take(5).collect()
    } else {
        label
    };
    let band = Rect::from_min_size(
        pos2(left - height * 0.14, top + height * 0.5),
        vec2(width + height * 0.28, height * 0.3),
    );
    painter.rect_filled(band, height * 0.08, file_kind_color(&extension));
    // The largest size that fits the band.
    let mut size = height * 0.3;
    let galley = loop {
        let galley = painter.layout_no_wrap(label.clone(), theme::semibold(size), Color32::WHITE);
        if galley.size().x <= band.width() - 4.0 || size <= 6.0 {
            break galley;
        }
        size -= 0.5;
    };
    painter.galley(band.center() - galley.size() / 2.0, galley, Color32::WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A profile picture is decoded at the size the avatar is drawn, not at
    /// the 640 pixels a side WhatsApp sends, and still knows its own size.
    #[test]
    fn an_avatar_decodes_its_picture_at_the_size_drawn() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("picture.jpg");
        image::RgbImage::from_pixel(640, 640, image::Rgb([90, 120, 200]))
            .save(&path)
            .unwrap();
        let ctx = egui::Context::default();
        crate::bounded_image::install(&ctx);
        let palette = Palette::dark();
        let uri = crate::bounded_image::scaled_uri(&path, Vec2::splat(48.0), 1.0);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let texture = loop {
            let mut texture = None;
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let rect = Rect::from_min_size(egui::Pos2::ZERO, Vec2::splat(48.0));
                paint_avatar(ui, &palette, rect, "Ada", "ada@s.whatsapp.net", Some(&path));
                if let Ok(egui::load::TexturePoll::Ready { texture: ready }) =
                    egui::Image::new(uri.clone()).load_for_size(ui.ctx(), Vec2::splat(48.0))
                {
                    texture = Some(ready);
                }
            });
            output.textures_delta.clear();
            if let Some(texture) = texture {
                break texture;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "the picture never loaded"
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        };
        assert_eq!(texture.size, Vec2::splat(640.0), "it keeps its own size");
        let pixels = ctx
            .tex_manager()
            .read()
            .meta(texture.id)
            .expect("an allocated texture")
            .resolution;
        assert_eq!(pixels, [64, 64], "decoded at the drawn size, rounded up");
    }

    /// A menu open over a button, with a row for each of `labels` (one
    /// starting with `~` disabled), its first row focused, and the frames
    /// that letter navigation runs in.
    struct LetterMenu {
        ctx: egui::Context,
        labels: Vec<&'static str>,
        rows: Vec<egui::Id>,
        clicked: Vec<usize>,
        /// The events no one took in the last frame.
        left: Vec<egui::Event>,
    }

    impl LetterMenu {
        fn new(labels: &[&'static str]) -> Self {
            let mut menu = Self {
                ctx: egui::Context::default(),
                labels: labels.to_vec(),
                rows: Vec::new(),
                clicked: Vec::new(),
                left: Vec::new(),
            };
            // The popup's first pass only measures it.
            menu.frame(Vec::new());
            menu.frame(Vec::new());
            let first = menu.rows[0];
            menu.ctx.memory_mut(|memory| memory.request_focus(first));
            menu.frame(Vec::new());
            assert_eq!(menu.focused(), Some(0));
            menu
        }

        fn frame(&mut self, events: Vec<egui::Event>) {
            let palette = Palette::dark();
            let labels = self.labels.clone();
            let mut rows = Vec::new();
            let mut clicked = Vec::new();
            let mut left = Vec::new();
            let mut output = self.ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    menu_letters(ui.ctx());
                    let button = ui.button("Menu");
                    egui::Popup::menu(&button)
                        .open_memory(Some(egui::SetOpenCommand::Bool(true)))
                        .show(|ui| {
                            for (index, label) in labels.iter().enumerate() {
                                let (label, enabled) = match label.strip_prefix('~') {
                                    Some(label) => (label, false),
                                    None => (*label, true),
                                };
                                let response =
                                    menu_item_response(ui, &palette, None, label, enabled);
                                rows.push(response.id);
                                if enabled && response.clicked() {
                                    clicked.push(index);
                                }
                            }
                        });
                    left = ui.input(|input| input.events.clone());
                },
            );
            output.textures_delta.clear();
            if !rows.is_empty() {
                self.rows = rows;
            }
            self.clicked.extend(clicked);
            self.left = left;
        }

        /// Types `text` as a keyboard does: the key's press, then the text.
        fn type_text(&mut self, key: egui::Key, text: &str) -> Option<usize> {
            self.frame(vec![
                egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::Text(text.to_owned()),
            ]);
            self.frame(Vec::new());
            self.focused()
        }

        fn focused(&self) -> Option<usize> {
            let focused = self.ctx.memory(|memory| memory.focused())?;
            self.rows.iter().position(|row| *row == focused)
        }
    }

    /// A letter moves to the next row whose label starts with it, in either
    /// case; the same letter again goes on to the next such row and wraps
    /// at the end; a letter no row starts with leaves focus where it is.
    #[test]
    fn a_letter_moves_to_the_next_row_that_starts_with_it_and_wraps() {
        let mut menu = LetterMenu::new(&[
            "Reply",
            "React",
            "Copy text",
            "Forward",
            "Delete for me",
            "Delete for everyone",
        ]);
        assert_eq!(menu.type_text(egui::Key::C, "c"), Some(2));
        assert_eq!(menu.type_text(egui::Key::D, "D"), Some(4), "either case");
        assert_eq!(menu.type_text(egui::Key::D, "d"), Some(5), "the next one");
        assert_eq!(menu.type_text(egui::Key::D, "d"), Some(4), "wraps");
        assert_eq!(menu.type_text(egui::Key::R, "r"), Some(0), "past the end");
        assert_eq!(menu.type_text(egui::Key::R, "r"), Some(1));
        assert_eq!(menu.type_text(egui::Key::R, "r"), Some(0));
        assert_eq!(menu.type_text(egui::Key::Z, "z"), Some(0), "no Z row");
        assert_eq!(menu.type_text(egui::Key::F, "f"), Some(3));
        assert_eq!(menu.type_text(egui::Key::F, "f"), Some(3), "the only F row");
    }

    /// A row Tab and the arrows skip, a disabled one, letters skip too.
    #[test]
    fn letters_skip_the_rows_the_arrows_skip() {
        let mut menu = LetterMenu::new(&["Reply", "~Retry", "React"]);
        assert_eq!(menu.type_text(egui::Key::R, "r"), Some(2));
        assert_eq!(menu.type_text(egui::Key::R, "r"), Some(0));
    }

    /// Letters follow what was typed, not the key: an Arabic layout's letters
    /// find Arabic rows, and an alef with a hamza is found by the plain alef.
    #[test]
    fn arabic_letters_find_arabic_rows() {
        // Reply, Forward (starting with an alef with a hamza below), Delete
        // (starting with a plain alef), Copy.
        let mut menu = LetterMenu::new(&[
            "\u{631}\u{62f}",
            "\u{625}\u{639}\u{627}\u{62f}\u{629} \u{62a}\u{648}\u{62c}\u{64a}\u{647}",
            "\u{627}\u{62d}\u{630}\u{641}",
            "\u{646}\u{633}\u{62e}",
        ]);
        // The keys an Arabic layout types these letters with.
        assert_eq!(menu.type_text(egui::Key::K, "\u{646}"), Some(3));
        assert_eq!(menu.type_text(egui::Key::H, "\u{627}"), Some(1), "hamza");
        assert_eq!(menu.type_text(egui::Key::H, "\u{627}"), Some(2));
        assert_eq!(menu.type_text(egui::Key::V, "\u{631}"), Some(0));
    }

    /// A letter only moves focus: no row is chosen, the menu stays open, and
    /// neither the text nor the key that typed it is left for anyone else.
    /// Space, which presses the focused row, and Ctrl with a letter are left.
    #[test]
    fn a_letter_chooses_nothing_and_goes_to_no_one_else() {
        let mut menu = LetterMenu::new(&["Reply", "Copy text"]);
        menu.frame(vec![
            egui::Event::Key {
                key: egui::Key::C,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::Text("c".into()),
            egui::Event::Key {
                key: egui::Key::C,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            },
        ]);
        assert_eq!(menu.focused(), Some(1));
        assert!(menu.clicked.is_empty(), "{:?}", menu.clicked);
        assert!(egui::Popup::is_any_open(&menu.ctx));
        assert!(
            matches!(
                menu.left.as_slice(),
                [egui::Event::Key { key: egui::Key::C, modifiers, .. }] if modifiers.command
            ),
            "{:?}",
            menu.left
        );
        menu.frame(vec![egui::Event::Text(" ".into())]);
        assert!(
            matches!(menu.left.as_slice(), [egui::Event::Text(text)] if text == " "),
            "{:?}",
            menu.left
        );
        assert_eq!(menu.focused(), Some(1));
    }

    /// With focus outside the menu, what is typed is left for that control.
    #[test]
    fn letters_are_left_alone_without_a_focused_menu_row() {
        let mut menu = LetterMenu::new(&["Reply", "Copy text"]);
        menu.ctx
            .memory_mut(|memory| memory.surrender_focus(menu.rows[0]));
        menu.frame(vec![egui::Event::Text("c".into())]);
        assert!(
            matches!(menu.left.as_slice(), [egui::Event::Text(text)] if text == "c"),
            "{:?}",
            menu.left
        );
    }

    /// A name too wide for its room rests three seconds at its start, eases
    /// to its end at 40 points a second on average, rests there as long, and
    /// comes back the same way. One that fits never moves or repaints.
    #[test]
    fn scrolling_text_steps_its_crossing_while_a_screen_reader_is_attached() {
        use std::time::Duration;
        // Wide text in a narrow room, drawn in the middle of its first
        // crossing (after the 3 s rest), when it asks for every frame.
        let delay = |reader: bool| {
            let ctx = crate::motion::tests::reading(reader);
            let draw = |ctx: &egui::Context, time: f64| {
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        time: Some(time),
                        ..Default::default()
                    },
                    |ui| {
                        ui.set_max_width(60.0);
                        scrolling_text(
                            ui,
                            "A picture with a very long name indeed.jpg",
                            egui::FontId::proportional(14.0),
                            Color32::WHITE,
                            Color32::BLACK,
                        );
                    },
                );
                output.textures_delta.clear();
                output.viewport_output[&egui::ViewportId::ROOT].repaint_delay
            };
            draw(&ctx, 0.0);
            draw(&ctx, 3.5)
        };
        assert_eq!(delay(false), Duration::ZERO);
        let stepped = delay(true);
        assert!(
            stepped > Duration::from_millis(75) && stepped <= crate::motion::STEP,
            "{stepped:?}"
        );
    }

    #[test]
    fn scrolling_text_rests_at_each_end_and_crosses_in_between() {
        use std::time::Duration;
        assert_eq!(scroll_offset(10.0, 0.0), (0.0, None));
        // 80 points over: two seconds each way, a ten-second round trip.
        let at = |seconds| scroll_offset(seconds, 80.0);
        assert_eq!(at(0.0), (0.0, Some(Duration::from_secs(3))));
        assert_eq!(at(2.0).0, 0.0);
        assert_eq!(
            at(4.0),
            (40.0, Some(Duration::ZERO)),
            "halfway at the midpoint"
        );
        assert!(at(3.2).0 < 80.0 * 0.1 / 2.0, "starts gently");
        assert_eq!(at(5.0), (80.0, Some(Duration::from_secs(3))));
        assert_eq!(at(7.5).0, 80.0);
        assert_eq!(at(9.0).0, 40.0, "halfway back");
        assert_eq!(at(10.0).0, 0.0, "a new round trip begins at the start");
        assert_eq!(at(14.0).0, 40.0);
    }

    /// Opens a submenu of `items` in a window `window` points wide, and
    /// returns its rows' rect with what `menu_width` asks for them.
    fn shown_submenu(items: &[&str], window: f32) -> (Rect, f32) {
        let palette = Palette::dark();
        let ctx = egui::Context::default();
        let row = pos2(60.0, 60.0);
        let frame = |events| {
            let mut shown = None;
            let mut expected = 0.0;
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(window, 800.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    expected = menu_width(ui, items, true);
                    let button = ui.button("Menu");
                    egui::Popup::menu(&button)
                        .open_memory(Some(egui::SetOpenCommand::Bool(true)))
                        .at_position(row - vec2(40.0, 20.0))
                        .width(200.0)
                        .frame(menu_frame(&palette))
                        .show(|ui| {
                            shown = submenu(ui, &palette, Icon::Volume2, "Sound", items, |ui| {
                                for item in items {
                                    menu_item(ui, &palette, None, item);
                                }
                            })
                            .map(|inner| inner.response.rect);
                        });
                },
            );
            output.textures_delta.clear();
            shown.map(|rect| (rect, expected))
        };
        frame(vec![]);
        let mut shown = None;
        for _ in 0..4 {
            shown = frame(vec![egui::Event::PointerMoved(row)]);
        }
        shown.expect("the submenu opens on hover")
    }

    /// A submenu is as wide as its labels, not egui's whole `menu_width`,
    /// which left a wide blank strip after "Notification sound" and
    /// "Labels" rows.
    #[test]
    fn a_submenu_is_as_wide_as_its_labels() {
        let items = ["Default", "Choose a file…"];
        let (rect, expected) = shown_submenu(&items, 1600.0);
        assert!(
            (rect.width() - expected).abs() <= 4.0,
            "a submenu for {items:?} is {} points wide, not about {expected}",
            rect.width()
        );
    }

    /// A label wider than the window, such as a custom sound's long file
    /// name, leaves the submenu inside the window.
    #[test]
    fn a_submenu_never_outgrows_the_window() {
        let long = "a very long notification sound file name ".repeat(12) + ".ogg";
        let items = ["Default", long.as_str()];
        let window = 500.0;
        let (rect, expected) = shown_submenu(&items, window);
        assert!(expected > window, "the label is wider than the window");
        assert!(
            rect.left() >= 0.0 && rect.right() <= window,
            "a submenu at {rect:?} runs off a {window}-point window"
        );
        assert!(
            rect.width() + 2.0 * SUBMENU_WINDOW_GAP <= window + 0.5,
            "a submenu {} points wide leaves no gap in a {window}-point window",
            rect.width()
        );
    }

    /// The header's shadow and the chat list's are one shadow turned a
    /// quarter: as dark at the edge casting it, clear as far into the content.
    #[test]
    fn a_panel_casts_beside_it_the_shadow_a_bar_casts_below() {
        let palette = Palette::dark();
        let mesh = |shape: egui::Shape| match shape {
            egui::Shape::Mesh(mesh) => mesh,
            other => panic!("not a mesh: {other:?}"),
        };
        let below = mesh(shadow_mesh(
            &palette,
            Rect::from_min_max(pos2(100.0, 50.0), pos2(400.0, 50.0 + SHADOW_REACH)),
            [true, true, false, false],
        ));
        let beside = mesh(shadow_mesh(
            &palette,
            Rect::from_min_max(pos2(100.0, 50.0), pos2(100.0 + SHADOW_REACH, 300.0)),
            [true, false, false, true],
        ));
        let shade = palette.lift_shadow().gamma_multiply(0.64);
        assert_ne!(shade, Color32::TRANSPARENT);
        for vertex in &below.vertices {
            let at_edge = vertex.pos.y == 50.0;
            assert_eq!(vertex.color == shade, at_edge, "{:?}", vertex.pos);
            assert!(at_edge || vertex.color == Color32::TRANSPARENT);
        }
        for vertex in &beside.vertices {
            let at_edge = vertex.pos.x == 100.0;
            assert_eq!(vertex.color == shade, at_edge, "{:?}", vertex.pos);
            assert!(at_edge || vertex.color == Color32::TRANSPARENT);
        }
        // Both reach equally far from their edge.
        let reach = |mesh: &egui::Mesh, along: fn(&egui::epaint::Vertex) -> f32| {
            let values: Vec<f32> = mesh.vertices.iter().map(along).collect();
            values.iter().cloned().fold(f32::MIN, f32::max)
                - values.iter().cloned().fold(f32::MAX, f32::min)
        };
        assert_eq!(reach(&below, |v| v.pos.y), reach(&beside, |v| v.pos.x));
    }

    /// Sent shows one tick and delivered or read two, drawn from our own
    /// glyphs, where the second tick reaches as high as the first (#249).
    #[test]
    fn delivery_ticks_are_our_own_equal_height_glyphs() {
        assert_eq!(tick_icon(Delivery::Sent), Some(Icon::DeliveryTick));
        for status in [Delivery::Delivered, Delivery::Read, Delivery::Played] {
            assert_eq!(tick_icon(status), Some(Icon::DeliveryTicks));
        }
        assert_eq!(tick_icon(Delivery::None), None);
        let svg = include_str!("../../assets/icons/delivery-ticks.svg");
        let tops: Vec<(f32, f32)> = svg
            .lines()
            .filter_map(|line| line.trim().strip_prefix("<path d=\"M"))
            .map(|path| {
                let numbers: Vec<f32> = path
                    .split(['"', ' '])
                    .take(6)
                    .map(|number| number.parse().expect("a coordinate"))
                    .collect();
                // The long arm ends at the path's last point, its top.
                (numbers[4], numbers[5])
            })
            .collect();
        assert_eq!(tops.len(), 2, "two ticks");
        assert_eq!(tops[0].1, tops[1].1, "both ticks are as tall: {tops:?}");
        assert!(tops[1].0 > tops[0].0, "the second tick sits to the right");
    }

    /// A raised frame lies on its edge: one point higher, under its fill, in
    /// the palette's raised-edge colour, with the bubble's lift shadow.
    /// A line of Arabic cut to its width ends with the ellipsis where the
    /// text ends (its left, in a right-to-left line), inside the width, with
    /// whole words before it (#72).
    #[test]
    fn a_cut_right_to_left_line_stays_in_its_width_and_ends_in_an_ellipsis() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            for text in [
                "المنصب بتاعك مش هو اللي بيحدد قيمتك في الحياة يا صاحبي",
                "39: المنصب بتاعك مش هو اللي بيحدد قيمتك في الحياة",
            ] {
                let line = line(
                    ui,
                    text,
                    egui::FontId::proportional(13.0),
                    Color32::WHITE,
                    150.0,
                    1,
                );
                let galley = &line.galley;
                assert_eq!(galley.rows.len(), 1, "{text}");
                assert!(galley.size().x <= 150.0, "{text}: {}", galley.size().x);
                let shown = galley.text();
                assert!(shown.ends_with('…'), "{shown}");
                let kept = shown.trim_end_matches('…');
                assert!(text.starts_with(kept), "the start is kept: {shown}");
                // The ellipsis is drawn leftmost: the text ends on the left.
                let row = &galley.rows[0];
                let mark = row.glyphs.iter().find(|glyph| glyph.chr == '…').unwrap();
                assert!(
                    row.glyphs
                        .iter()
                        .filter(|glyph| bidi::is_strong_rtl(glyph.chr))
                        .all(|glyph| glyph.pos.x > mark.pos.x),
                    "{shown}"
                );
                assert_eq!(line.accessible_text, text);
            }
            // A line that fits is left alone.
            let short = line(
                ui,
                "مرحبا",
                egui::FontId::proportional(13.0),
                Color32::WHITE,
                150.0,
                1,
            );
            assert_eq!(short.galley.text(), "مرحبا");
        });
        output.textures_delta.clear();
    }

    #[test]
    fn a_raised_frame_draws_its_edge_under_its_fill() {
        let palette = Palette::dark();
        let ctx = egui::Context::default();
        let mut rect = Rect::NOTHING;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            rect = raised(
                ui,
                &palette,
                egui::Frame::new().fill(palette.surface).inner_margin(8),
                |ui| ui.label("x"),
            )
            .response
            .rect;
        });
        output.textures_delta.clear();
        // In paint order, looking inside grouped shapes (a frame groups its
        // shadow with its fill).
        let mut fills: Vec<(Rect, Color32)> = Vec::new();
        let mut pending: Vec<&egui::Shape> = output
            .shapes
            .iter()
            .rev()
            .map(|clipped| &clipped.shape)
            .collect();
        while let Some(shape) = pending.pop() {
            match shape {
                egui::Shape::Vec(shapes) => pending.extend(shapes.iter().rev()),
                egui::Shape::Rect(shape) => fills.push((shape.rect, shape.fill)),
                _ => {}
            }
        }
        let edge = fills
            .iter()
            .position(|(at, fill)| {
                *at == rect.translate(vec2(0.0, -theme::RAISED_EDGE))
                    && *fill == palette.raised_edge(palette.surface)
            })
            .expect("the edge is drawn");
        let body = fills
            .iter()
            .position(|(at, fill)| *at == rect && *fill == palette.surface)
            .expect("the frame is drawn");
        assert!(edge < body, "the edge lies under the fill");
    }

    #[test]
    fn a_tail_squares_its_corner_and_points_toward_the_sender() {
        assert_eq!(bubble_corners(None), CornerRadius::same(BUBBLE_RADIUS));
        let left = bubble_corners(Some(Side::Left));
        assert_eq!((left.nw, left.ne), (0, BUBBLE_RADIUS));
        let right = bubble_corners(Some(Side::Right));
        assert_eq!((right.nw, right.ne), (BUBBLE_RADIUS, 0));

        let rect = Rect::from_min_size(pos2(100.0, 50.0), vec2(200.0, 40.0));
        let palette = Palette::light();
        for (side, outside) in [(Side::Left, 92.0), (Side::Right, 308.0)] {
            let egui::Shape::Vec(shapes) =
                bubble_shape(&palette, rect, palette.bubble_out, Some(side))
            else {
                panic!("a bubble is a list of shapes");
            };
            // The tail's tip reaches out of the bubble at its top edge. The
            // tail is the last filled triangle, over its shadow and edge.
            let tip = shapes
                .iter()
                .rev()
                .find_map(|shape| match shape {
                    egui::Shape::Path(path) if path.fill == palette.bubble_out => Some(path),
                    _ => None,
                })
                .into_iter()
                .flat_map(|path| path.points.iter())
                .find(|point| !rect.contains(**point));
            assert_eq!(tip.copied(), Some(pos2(outside, rect.top())));
        }
        // Later messages of a run draw no tail.
        let egui::Shape::Vec(shapes) = bubble_shape(&palette, rect, palette.bubble_in, None) else {
            panic!("a bubble is a list of shapes");
        };
        assert!(
            !shapes
                .iter()
                .any(|shape| matches!(shape, egui::Shape::Path(_)))
        );
    }

    /// The knob radius and the track outline a switch paints in one state.
    fn switch_shapes(on: bool) -> (f32, f32) {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        let mut value = on;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            switch(ui, &crate::theme::Palette::light(), &mut value);
        });
        output.textures_delta.clear();
        let mut knob = 0.0_f32;
        let mut outline = 0.0_f32;
        for clipped in &output.shapes {
            match &clipped.shape {
                egui::Shape::Circle(circle) => knob = knob.max(circle.radius),
                egui::Shape::Rect(rect) => outline = outline.max(rect.stroke.width),
                _ => {}
            }
        }
        (knob, outline)
    }

    /// On and off differ in shape, not only in colour (WCAG 1.4.1).
    #[test]
    fn a_switch_shows_its_state_without_colour() {
        let (off_knob, off_outline) = switch_shapes(false);
        let (on_knob, on_outline) = switch_shapes(true);
        assert!(off_outline > 0.0, "the off track is outlined");
        assert_eq!(on_outline, 0.0, "the on track is filled, not outlined");
        assert!(on_knob > off_knob, "the knob grows when on");
    }
}
