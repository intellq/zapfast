//! Offline sample data for screenshots, recorded tours, and headless UI tests.

pub mod tour;

use std::collections::HashMap;

use crate::app::{App, Conversation, Presence};
use crate::backend::LinkStatus;
use crate::calls::{CallPhase, CallUpdate};
use crate::model::CallDirection;
use crate::model::{
    Chat, ChatMedia, Contact, Content, Delivery, Dialog, InfoPanel, InfoView, LinkPreview, Media,
    MediaTab, MentionRef, Message, Page, Quoted, Reaction,
};
use crate::settings::ThemeChoice;

const ME: &str = "15550001111@s.whatsapp.net";
const FAMILY: &str = "120363098765432109@g.us";

struct Sample {
    id: &'static str,
    name: &'static str,
    minutes_ago: i64,
    unread: u32,
    pinned: bool,
    muted: bool,
    archived: bool,
    locked: bool,
    lines: &'static [(bool, &'static str)],
}

/// Generates a small JPEG attachment preview.
pub fn sample_thumbnail(seed: u32) -> Vec<u8> {
    let (width, height) = (64u32, 48u32);
    let mut image = image::RgbImage::new(width, height);
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        let t = x as f32 / width as f32;
        let u = y as f32 / height as f32;
        let hue = ((seed * 37) % 360) as f32;
        let base = crate::theme::hsl_rgb(hue, 0.45, 0.35 + 0.3 * u);
        let dark = ((x as i32 - 40).pow(2) + (y as i32 - 30).pow(2)) < 120;
        *pixel = if dark {
            image::Rgb([30, 30, 34])
        } else {
            image::Rgb([
                (base[0] as f32 * (0.7 + 0.3 * t)) as u8,
                (base[1] as f32 * (0.7 + 0.3 * t)) as u8,
                (base[2] as f32 * (0.7 + 0.3 * t)) as u8,
            ])
        };
    }
    let mut bytes = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 70);
    let _ = encoder.encode_image(&image);
    bytes
}

/// A small street-map picture standing in for a location's map preview.
fn sample_map() -> Vec<u8> {
    let (width, height) = (208u32, 120u32);
    let image = image::RgbImage::from_fn(width, height, |x, y| {
        let (x, y) = (x as i32, y as i32);
        let river = (y - (60 + (x - 104) * (x - 104) / 180)).abs() < 5;
        let park = (130..185).contains(&x) && (12..44).contains(&y);
        let road = (x - 70).abs() < 3 || (y - 88).abs() < 3 || (x + y - 190).abs() < 3;
        let street = x % 34 == 0 || y % 26 == 0;
        image::Rgb(if road {
            [250, 214, 120]
        } else if river {
            [158, 196, 230]
        } else if park {
            [190, 222, 170]
        } else if street {
            [255, 255, 255]
        } else {
            [236, 232, 222]
        })
    });
    let mut bytes = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 85);
    let _ = encoder.encode_image(&image);
    bytes
}

const SAMPLES: &[Sample] = &[
    Sample {
        id: "393331234567@s.whatsapp.net",
        name: "Ada Lovelace",
        minutes_ago: 3,
        unread: 2,
        pinned: true,
        muted: false,
        archived: false,
        locked: false,
        lines: &[
            (false, "Did the analytical engine build finish?"),
            (true, "Yes! It compiles on stable now, no nightly needed."),
            (
                false,
                "That is wonderful news. Send me the branch when you can.",
            ),
            (
                false,
                "Also: https://en.wikipedia.org/wiki/Analytical_engine for the bedtime reading 😄",
            ),
        ],
    },
    Sample {
        id: "120363012345678901@g.us",
        name: "Rust Berlin",
        minutes_ago: 25,
        unread: 14,
        pinned: false,
        muted: true,
        archived: false,
        locked: false,
        lines: &[
            (false, "Anyone at the meetup tonight?"),
            (true, "I'll be there around 19:00"),
            (false, "Same. Bringing the egui demo"),
            (false, "Save me a seat 🙏"),
        ],
    },
    Sample {
        id: "441632960123@s.whatsapp.net",
        name: "Grace Hopper",
        minutes_ago: 90,
        unread: 0,
        pinned: false,
        muted: false,
        archived: false,
        locked: false,
        lines: &[
            (true, "Found the bug. It was a moth."),
            (false, "Literally?"),
            (true, "Literally. Taped it into the logbook."),
        ],
    },
    Sample {
        id: "4915112345678@s.whatsapp.net",
        name: "Katherine Johnson",
        minutes_ago: 60 * 26,
        unread: 0,
        pinned: false,
        muted: false,
        archived: false,
        locked: false,
        lines: &[
            (false, "Talk is cheap. Show me the code."),
            (true, "Pushed 😌"),
        ],
    },
    Sample {
        id: "120363098765432109@g.us",
        name: "Family",
        minutes_ago: 60 * 50,
        unread: 0,
        pinned: false,
        muted: false,
        archived: false,
        locked: false,
        lines: &[
            (false, "Dinner on Sunday at 13:00?"),
            (true, "We'll be there"),
            (false, "Bring the good bread 🥖"),
        ],
    },
    Sample {
        id: "14155550199@s.whatsapp.net",
        name: "Margaret Hamilton",
        minutes_ago: 60 * 24 * 4,
        unread: 0,
        pinned: false,
        muted: false,
        archived: false,
        locked: false,
        lines: &[
            (false, "The landing software held up."),
            (true, "Never doubted it."),
        ],
    },
    Sample {
        id: "120363011122233344@g.us",
        name: "Section 8 Berlin",
        minutes_ago: 60 * 5,
        unread: 0,
        pinned: false,
        muted: false,
        archived: false,
        locked: false,
        lines: &[
            (
                false,
                "*ARTIST CARE Timetable*\n\n20:00 – 21:00 @491701111111 (no pronouns)\n21:00 – 23:00 Melissa (she/they)\n23:00 – 07:00 @491703333333 (she/her)",
            ),
            (
                false,
                "We'd really appreciate if you could take 3 minutes to check out our *vision & values*. It helps set the tone for a smooth and healthy collaboration 💜\nsection8berlin.com\n\nIn the next days we will drop some more information🔥\n* Guestlist\n* Dresscode\n* Coatcheck",
            ),
        ],
    },
    Sample {
        id: "972501234567@s.whatsapp.net",
        name: "Yael",
        minutes_ago: 60 * 3,
        unread: 1,
        pinned: false,
        muted: false,
        archived: false,
        locked: true,
        lines: &[(false, "הכלב הגדול קפץ"), (true, "OK הכלב end")],
    },
    Sample {
        id: "33612345678@s.whatsapp.net",
        name: "Dentist",
        minutes_ago: 60 * 24 * 12,
        unread: 0,
        pinned: false,
        muted: false,
        archived: true,
        locked: false,
        lines: &[(false, "Reminder: your appointment is on Tuesday at 9:30.")],
    },
    Sample {
        id: "120363055566677788@newsletter",
        name: "Rust Weekly",
        minutes_ago: 60 * 8,
        unread: 0,
        pinned: false,
        muted: false,
        archived: false,
        locked: false,
        lines: &[(false, "A new client build is out.")],
    },
];

/// Builds synthetic attachment metadata for media-state and album regression tests.
fn media(mime: &str, size: u64, width: Option<u32>, height: Option<u32>) -> Media {
    Media {
        mime: mime.to_owned(),
        size,
        width,
        height,
        hd: false,
        album: None,
        path: None,
        state: Default::default(),
    }
}

/// Generates a speech-like demo waveform.
fn demo_waveform() -> Vec<u8> {
    (0..crate::voice::BARS)
        .map(|index| {
            let t = index as f32 * 0.55;
            (18.0 + 70.0 * (t.sin() * (t * 0.37).cos()).abs()) as u8
        })
        .collect()
}

/// Synthetic mixed-direction lines for the `rtl-self` page, one message each.
///
/// They cover neutrals, numbers, brackets, embedded Latin, a repeated-letter
/// word pair, bold, a link, emoji inside Hebrew and Arabic paragraphs, and
/// Arabic lam ligatures in a line long enough to wrap.
pub const RTL_SELF_CHAT: [&str; 3] = [
    "בדיקת RTL בלבד\nסער + מירון = ❤️\nשלום ❤️ עולם\nשלום (test 123) עולם!\nשלום 12:34, מחיר 50₪.\nHello שלום עולם world ❤️\nمرحبا بالعالم ❤️ (123)\nשלום 👨‍👩‍👧‍👦 עולם",
    "שלום!\nשלום 123\nHello שלום עולם end\nאב גד בא\nשלום (עולם)\nשלום *עולם* !\nשלום https://example.com עולם",
    "إلى السطر التالي\nالله أكبر، لا بأس 🌙\nهذا نص عربي طويل يختبر ترتيب الأسطر عندما تلتف الكلمات داخل فقاعة رسالة ضيقة إلى السطر التالي",
];

/// Numbers inside right-to-left text on the `rtl` page: Arabic-Indic and
/// European digits, a time, and a phone number, each reading left to right.
const RTL_NUMBERS: &str = "لدي ٤٥ رسالة، الساعة ١٢:٣٠\nعندي 45 رسالة\nاتصل على +00 (00) 00000-0000";

fn message(chat: &str, id: &str, from_me: bool, timestamp: i64, content: Content) -> Message {
    Message {
        id: id.to_owned(),
        chat: chat.to_owned(),
        sender: if from_me {
            ME.to_owned()
        } else {
            chat.to_owned()
        },
        sender_name: None,
        from_me,
        timestamp,
        content,
        status: if from_me {
            Delivery::Read
        } else {
            Delivery::None
        },
        delivered_at: None,
        read_at: None,
        quoted: None,
        reactions: Vec::new(),
        history_order: None,
        edited: false,
        mentions: Vec::new(),
        forwarded: false,
        thumbnail: None,
    }
}

/// Writes sample attachments and generated profile pictures to disk.
fn plant_avatars(app: &mut App) {
    let dir = app.dirs.avatar_cache_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let mut everyone: Vec<String> = sample_ids().iter().map(|id| (*id).to_owned()).collect();
    everyone.push(ME.to_owned());
    for chat in &app.chats {
        everyone.extend(chat.participants.iter().cloned());
    }
    for id in everyone {
        let kind = if id.ends_with("@g.us") {
            "group"
        } else {
            "person"
        };
        let path = dir.join(format!("demo-{kind}-{}.jpg", crate::util::hue(&id) as u32));
        if !path.exists() {
            let picture = painted_avatar(&id);
            if picture.save(&path).is_err() {
                continue;
            }
        }
        app.adopt_avatar(&id, path);
    }
}

/// Generates one 128-pixel id-colored profile picture.
fn painted_avatar(id: &str) -> image::RgbImage {
    let hue = crate::util::hue(id);
    let motif = (crate::util::hue(&format!("motif-{id}")) as u32) % 4;
    let side = 128u32;
    image::RgbImage::from_fn(side, side, |px, py| {
        let x = px as f32 / side as f32;
        let y = py as f32 / side as f32;
        match motif {
            0 => {
                // Landscape.
                let sky = tint(hue, 0.35, 0.92 - y * 0.25);
                let sun = ((x - 0.68) * (x - 0.68) + (y - 0.30) * (y - 0.30)).sqrt() < 0.13;
                let near = y > 0.62 + (x - 0.30).abs() * 0.9;
                let far = y > 0.55 + (x - 0.75).abs() * 1.1;
                if near {
                    tint(hue, 0.45, 0.35)
                } else if far {
                    tint(hue, 0.40, 0.5)
                } else if sun {
                    tint(hue + 40.0, 0.55, 0.95)
                } else {
                    sky
                }
            }
            1 => {
                // Portrait silhouette.
                let head = ((x - 0.5) * (x - 0.5) + (y - 0.40) * (y - 0.40)).sqrt() < 0.17;
                let shoulders = {
                    let dx = (x - 0.5) / 0.34;
                    let dy = (y - 1.02) / 0.42;
                    dx * dx + dy * dy < 1.0
                };
                if head || shoulders {
                    tint(hue, 0.40, 0.38)
                } else {
                    tint(hue, 0.30, 0.88 - y * 0.15)
                }
            }
            2 => {
                // Overlapping circles.
                let a = ((x - 0.35) * (x - 0.35) + (y - 0.38) * (y - 0.38)).sqrt() < 0.26;
                let b = ((x - 0.66) * (x - 0.66) + (y - 0.62) * (y - 0.62)).sqrt() < 0.30;
                match (a, b) {
                    (true, true) => tint(hue + 60.0, 0.55, 0.55),
                    (true, false) => tint(hue + 30.0, 0.50, 0.70),
                    (false, true) => tint(hue - 20.0, 0.50, 0.62),
                    _ => tint(hue, 0.28, 0.90),
                }
            }
            _ => {
                // Leaf silhouette.
                let leaf = {
                    let dx = (x - 0.5) / 0.24;
                    let dy = (y - 0.48) / 0.36;
                    let lean = dx + dy * 0.5;
                    lean * lean + dy * dy < 1.0
                };
                let stem = (x - 0.52).abs() < 0.02 && y > 0.45 && y < 0.92;
                if leaf || stem {
                    tint(hue + 90.0, 0.45, 0.45)
                } else {
                    tint(hue, 0.25, 0.90 - y * 0.10)
                }
            }
        }
    })
}

/// Converts HSV to pixel color.
fn tint(hue: f32, saturation: f32, value: f32) -> image::Rgb<u8> {
    let hue = hue.rem_euclid(360.0) / 60.0;
    let chroma = value * saturation;
    let second = chroma * (1.0 - (hue % 2.0 - 1.0).abs());
    let (r, g, b) = match hue as u32 {
        0 => (chroma, second, 0.0),
        1 => (second, chroma, 0.0),
        2 => (0.0, chroma, second),
        3 => (0.0, second, chroma),
        4 => (second, 0.0, chroma),
        _ => (chroma, 0.0, second),
    };
    let base = value - chroma;
    image::Rgb([
        ((r + base) * 255.0) as u8,
        ((g + base) * 255.0) as u8,
        ((b + base) * 255.0) as u8,
    ])
}

/// A synthetic screenshot: lines of black "words" on white, as text reads
/// from afar.
fn print_screenshot(width: u32, height: u32) -> Vec<u8> {
    image::RgbaImage::from_fn(width, height, |x, y| {
        let (line, row) = (y / 30, y % 30);
        let word = (x / 9 + line * 7) % 11;
        let ink = x >= 40 && x < width - 40 && (8..20).contains(&row) && word < 8 && x % 9 > 1;
        image::Rgba(if ink { [20, 20, 20, 255] } else { [255; 4] })
    })
    .into_raw()
}

/// One mark of each kind on a picture this big, placed by share of its sides.
fn picture_marks(width: f32, height: f32) -> Vec<crate::model::Mark> {
    use crate::model::{Ink, Mark, Thickness};
    let at = |x: f32, y: f32| [x * width, y * height];
    let line = |thickness: Thickness| thickness.pixels(width as u32, height as u32);
    let squiggle = (0..=24)
        .map(|step| {
            let t = step as f32 / 24.0;
            at(0.12 + 0.3 * t, 0.7 + 0.06 * (t * 12.0).sin())
        })
        .collect();
    vec![
        Mark::Pixelate {
            from: at(0.62, 0.12),
            to: at(0.9, 0.34),
        },
        // A zigzag over itself, so the crossings show the highlighter is one
        // even wash, as it is written.
        Mark::Highlighter {
            points: vec![at(0.1, 0.16), at(0.45, 0.28), at(0.45, 0.16), at(0.1, 0.28)],
            ink: Ink::Yellow,
            width: line(Thickness::Thick) * crate::model::HIGHLIGHTER_SPREAD,
        },
        Mark::Rectangle {
            from: at(0.55, 0.45),
            to: at(0.88, 0.85),
            ink: Ink::Blue,
            width: line(Thickness::Medium),
        },
        Mark::Arrow {
            from: at(0.3, 0.45),
            to: at(0.53, 0.6),
            ink: Ink::Red,
            width: line(Thickness::Medium),
        },
        Mark::Pen {
            points: squiggle,
            ink: Ink::Green,
            width: line(Thickness::Thick),
        },
    ]
}

fn sample_files(app: &App) -> (std::path::PathBuf, std::path::PathBuf) {
    let dir = app.dirs.media_cache_dir();
    let _ = std::fs::create_dir_all(&dir);
    let photo = dir.join("demo-photo.jpg");
    if !photo.exists() {
        let (width, height) = (900u32, 1200u32);
        let mut image = image::RgbImage::new(width, height);
        for (x, y, pixel) in image.enumerate_pixels_mut() {
            let t = y as f32 / height as f32;
            let base = crate::theme::hsl_rgb(200.0 + 40.0 * t, 0.5, 0.35 + 0.35 * t);
            let ring = ((x as i32 - 450).pow(2) + (y as i32 - 700).pow(2)) as f32;
            let on_ring = (ring.sqrt() - 260.0).abs() < 14.0;
            *pixel = if on_ring {
                image::Rgb([250, 244, 220])
            } else {
                image::Rgb(base)
            };
        }
        let _ = image.save(&photo);
    }
    let sticker = dir.join("demo-sticker.gif");
    if !sticker.exists()
        && let Ok(file) = std::fs::File::create(&sticker)
    {
        let mut encoder = image::codecs::gif::GifEncoder::new(file);
        let _ = encoder.set_repeat(image::codecs::gif::Repeat::Infinite);
        for step in 0..8u32 {
            let mut frame = image::RgbaImage::from_pixel(160, 160, image::Rgba([0, 0, 0, 0]));
            let angle = step as f32 * std::f32::consts::TAU / 8.0;
            let (cx, cy) = (80.0 + 40.0 * angle.cos(), 80.0 + 40.0 * angle.sin());
            for (x, y, pixel) in frame.enumerate_pixels_mut() {
                let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
                if d < 28.0 {
                    *pixel = image::Rgba([255, 200, 60, 255]);
                }
            }
            let _ = encoder.encode_frame(image::Frame::from_parts(
                frame,
                0,
                0,
                image::Delay::from_numer_denom_ms(120, 1),
            ));
        }
    }
    (photo, sticker)
}

/// Loads the sample account and opens its first chat.
pub fn populate(app: &mut App) {
    app.backend.set_offline(true);
    // With no backend to answer them, the interface's commands are answered
    // here instead.
    app.backend.record_demo_commands();
    // Demo mode has no backend to handle downloads.
    app.settings.auto_download_audio = false;
    app.settings.auto_download_video = false;
    app.settings.auto_download_image = false;
    app.settings.auto_download_animated_sticker = false;
    app.settings.auto_download_document = false;
    app.link = LinkStatus::Connected;
    app.me = Some(ME.to_owned());
    app.me_name = Some("Carmine".to_owned());
    app.chats.clear();
    app.conversations.clear();
    let now = crate::util::now();
    let group_members = [
        ("491701111111@s.whatsapp.net", "Jonas"),
        ("491702222222@s.whatsapp.net", "Mira"),
        ("491703333333@s.whatsapp.net", "Tom"),
    ];
    for (id, name) in group_members {
        app.contacts.insert(
            id.to_owned(),
            Contact {
                id: id.to_owned(),
                full_name: Some(name.to_owned()),
                first_name: None,
                push_name: None,
                saved: false,
            },
        );
    }
    // Include a contact without a chat for search results.
    app.contacts.insert(
        "12025550137@s.whatsapp.net".to_owned(),
        Contact {
            id: "12025550137@s.whatsapp.net".to_owned(),
            full_name: Some("Dorothy Vaughan".to_owned()),
            first_name: None,
            push_name: None,
            saved: false,
        },
    );
    for sample in SAMPLES {
        let mut chat = Chat::new(sample.id.to_owned(), sample.name.to_owned());
        chat.last_activity = now - sample.minutes_ago * 60;
        chat.unread = sample.unread;
        // Two favorites, in the phone's order rather than by recency.
        chat.favorite = matches!(sample.name, "Ada Lovelace" | "Margaret Hamilton");
        chat.favorite_position = u32::from(sample.name == "Ada Lovelace");
        // One chat carries the empty dot, so the sample shows both marks.
        chat.marked_unread = sample.name == "Grace Hopper";
        chat.pinned = sample.pinned;
        chat.pinned_at = if sample.pinned {
            (now - sample.minutes_ago * 60) * 1000
        } else {
            0
        };
        chat.muted_until = sample.muted.then_some(0);
        chat.archived = sample.archived;
        chat.locked = sample.locked;
        // Someone in Rust Berlin mentioned us among its unread messages.
        if sample.name == "Rust Berlin" {
            chat.unread_mention = Some(format!("{}-2", sample.id));
        }
        let mut conversation = Conversation {
            complete: true,
            requested: true,
            // Demo mode has no phone connection.
            phone_exhausted: true,
            ..Default::default()
        };
        let count = sample.lines.len() as i64;
        for (index, (from_me, text)) in sample.lines.iter().enumerate() {
            let timestamp = chat.last_activity - (count - index as i64 - 1) * 60 * 7;
            let mut row = message(
                sample.id,
                &format!("{}-{index}", sample.id),
                *from_me,
                timestamp,
                Content::text(*text),
            );
            if chat.is_group() && !from_me {
                let (sender, name) = group_members[index % group_members.len()];
                row.sender = sender.to_owned();
                row.sender_name = Some(name.to_owned());
                row.mentions = group_members
                    .iter()
                    .map(|(id, _)| MentionRef {
                        user: id.split('@').next().unwrap_or_default().to_owned(),
                        id: (*id).to_owned(),
                    })
                    .collect();
            }
            conversation.messages.push(row);
        }
        if chat.is_group() {
            chat.participants = group_members
                .iter()
                .map(|(id, _)| (*id).to_owned())
                .chain(std::iter::once(ME.to_owned()))
                .collect();
            chat.read_only = sample.name == "Section 8 Berlin";
            // Rust Berlin lets every member edit its info, Family is locked
            // but we are an admin, and Section 8 Berlin is locked for us.
            chat.info_locked = Some(sample.name != "Rust Berlin");
            chat.admin = sample.name == "Family";
            chat.group_description = Some(if sample.name == "Rust Berlin" {
                "Rust meetups in Berlin 🦀\nShare projects, ask questions, and help each other learn.\nNext meetup: Thursday at 19:00.".to_owned()
            } else {
                String::new()
            });
        }
        chat.last = conversation
            .messages
            .last()
            .map(|last| crate::model::LastMessage {
                kind: last.content.preview_kind(),
                missed_call: last.content.is_missed_call(),
                from_me: last.from_me,
                sender: last.sender.clone(),
                sender_name: last.sender_name.clone(),
                summary: last.summary(),
                full: last.content.full_summary(),
                status: last.status,
            });
        app.conversations.insert(sample.id.to_owned(), conversation);
        app.chats.push(chat);
    }

    plant_avatars(app);
    // Cover every supported bubble type in the first chat.
    let (photo, sticker) = sample_files(app);
    let ada = SAMPLES[0].id;
    let base = app.chats[0].last_activity;
    let older = base - 60 * 60 * 30;
    // Put representative messages at the end for screenshots.
    let latest = vec![
        {
            let mut row = message(
                ada,
                "ada-photo",
                false,
                base + 30,
                Content::Image {
                    motion: None,
                    caption: Some("The difference engine, finally assembled".into()),
                    media: media("image/jpeg", 1_843_201, Some(1600), Some(1200)),
                },
            );
            row.thumbnail = Some(sample_thumbnail(1));
            row.reactions.push(Reaction {
                sender: ME.into(),
                from_me: true,
                emoji: "❤️".into(),
            });
            row.reactions.push(Reaction {
                sender: ada.into(),
                from_me: false,
                emoji: "😂".into(),
            });
            row
        },
        message(
            ada,
            "ada-doc",
            true,
            base + 60,
            Content::Document {
                media: media("application/pdf", 482_113, None, None),
                file_name: "Notes on the Engine.pdf".into(),
                caption: None,
                pages: Some(12),
            },
        ),
        {
            let mut row = message(
                ada,
                "ada-voice",
                false,
                base + 90,
                Content::Audio {
                    media: media("audio/ogg; codecs=opus", 71_002, None, None),
                    seconds: Some(42),
                    voice_note: true,
                    waveform: demo_waveform(),
                },
            );
            // The reply below says it was heard.
            row.status = Delivery::Played;
            row
        },
        message(
            ada,
            "you-voice",
            true,
            base + 95,
            Content::Audio {
                media: media("audio/ogg; codecs=opus", 24_113, None, None),
                seconds: Some(11),
                voice_note: true,
                waveform: demo_waveform(),
            },
        ),
        {
            let mut row = message(
                ada,
                "ada-reply",
                true,
                base + 120,
                Content::text("Listened, agreed on *all three* points."),
            );
            row.quoted = Some(Quoted {
                chat: None,
                id: "ada-voice".into(),
                sender: ada.into(),
                sender_name: Some("Ada Lovelace".into()),
                summary: "Voice message (0:42)".into(),
                mentions: Vec::new(),
            });
            row.edited = true;
            row.status = Delivery::Delivered;
            row
        },
        {
            let mut row = message(
                ada,
                "ada-link",
                true,
                base + 150,
                Content::Text {
                    text: "btw I made my own Spotify app from scratch! https://spotifast.rocks/".into(),
                    preview: Some(LinkPreview {
                        url: "https://spotifast.rocks/".into(),
                        title: Some("spotifast.rocks".into()),
                        description: Some("Spotify, native and fast. A lightweight Spotify client written in Rust with egui.".into()),
                    }),
                },
            );
            row.thumbnail = Some(sample_thumbnail(3));
            row
        },
    ];
    let extra = vec![
        {
            let mut row = message(
                ada,
                "ada-video",
                true,
                older + 60,
                Content::Video {
                    caption: None,
                    media: media("video/mp4", 820_000, Some(1280), Some(720)),
                    seconds: Some(5),
                    gif: false,
                    note: false,
                },
            );
            row.thumbnail = Some(sample_thumbnail(2));
            row
        },
        message(
            ada,
            "ada-format",
            false,
            older + 60 * 16,
            Content::text(
                "_Reading list_ for the weekend:\n* ~Babbage's memoirs~ done\n* `sketch.rs` from the repo\n> and the essay you sent 🙏\nMail me at ada@analytical.engine or see engine.rocks",
            ),
        ),
        message(
            ada,
            "ada-emoji",
            true,
            older + 60 * 17,
            Content::text("😂🎉"),
        ),
        {
            let mut row = message(
                ada,
                "ada-tall",
                false,
                older + 60 * 18,
                Content::Image {
                    motion: None,
                    caption: None,
                    media: media("image/jpeg", 402_113, Some(900), Some(1200)),
                },
            );
            row.forwarded = true;
            if let Content::Image { media, .. } = &mut row.content {
                media.path = Some(photo.clone());
            }
            row
        },
        {
            let mut row = message(
                ada,
                "ada-sticker",
                true,
                older + 60 * 19,
                Content::Sticker {
                    media: media("image/webp", 20_000, Some(160), Some(160)),
                    animated: true,
                },
            );
            if let Content::Sticker { media, .. } = &mut row.content {
                media.path = Some(sticker.clone());
            }
            row
        },
        message(
            ada,
            "ada-location",
            false,
            older + 60 * 20,
            Content::Location {
                latitude: 51.5237,
                longitude: -0.1585,
                name: Some("Ada's place".into()),
                address: Some("12 St James's Square, London".into()),
            },
        ),
        {
            let mut row = message(
                ada,
                "ada-live",
                false,
                older + 60 * 21,
                Content::LiveLocation {
                    latitude: 51.5074,
                    longitude: -0.1278,
                    accuracy_m: Some(24),
                    speed_mps: Some(1.4),
                    heading_deg: Some(90),
                    sequence: 1,
                    ended: false,
                    updated: 0,
                    newer_on_phone: false,
                },
            );
            row.thumbnail = Some(sample_map());
            row
        },
        // A photo sent to be viewed once, which opens only on the phone.
        message(
            ada,
            "ada-view-once",
            false,
            older + 60 * 22,
            Content::PhoneOnly {
                view_once: true,
                live_location: false,
                once: Some(crate::model::OnceMedia::Photo),
            },
        ),
        message(ada, "ada-deleted", false, older + 60 * 25, Content::REVOKED),
    ];
    let conversation = app.conversations.get_mut(ada).expect("sample chat");
    conversation.messages.splice(0..0, extra);
    conversation.messages.extend(latest);

    // Cover a group image, mentioned reply, and poll.
    let group = SAMPLES[1].id;
    let group_base = app.chats[1].last_activity;
    let (jonas, mira, tom) = (group_members[0], group_members[1], group_members[2]);
    let group_extra = vec![
        {
            let mut row = message(
                group,
                "group-photo",
                false,
                group_base + 60,
                Content::Image {
                    motion: None,
                    caption: Some("Tonight's venue, doors at 18:30".into()),
                    media: media("image/jpeg", 1_204_551, Some(1600), Some(1200)),
                },
            );
            row.sender = tom.0.to_owned();
            row.sender_name = Some(tom.1.to_owned());
            row.thumbnail = Some(sample_thumbnail(2));
            row.reactions.push(Reaction {
                sender: jonas.0.into(),
                from_me: false,
                emoji: "🔥".into(),
            });
            row.reactions.push(Reaction {
                sender: mira.0.into(),
                from_me: false,
                emoji: "🏆".into(),
            });
            row.reactions.push(Reaction {
                sender: ME.into(),
                from_me: true,
                emoji: "🔥".into(),
            });
            row
        },
        {
            let mut row = message(
                group,
                "group-reply",
                false,
                group_base + 120,
                Content::text(format!(
                    "@{} will do, front row",
                    jonas.0.split('@').next().unwrap_or_default()
                )),
            );
            row.sender = mira.0.to_owned();
            row.sender_name = Some(mira.1.to_owned());
            row.quoted = Some(Quoted {
                chat: None,
                id: format!("{group}-3"),
                sender: jonas.0.into(),
                sender_name: Some(jonas.1.into()),
                summary: "Save me a seat 🙏".into(),
                mentions: Vec::new(),
            });
            row.mentions = vec![MentionRef {
                user: jonas.0.split('@').next().unwrap_or_default().to_owned(),
                id: jonas.0.to_owned(),
            }];
            row
        },
        {
            let mut row = message(
                group,
                "group-everyone",
                true,
                group_base + 165,
                Content::text("Heading over @all"),
            );
            row.mentions = vec![crate::mentions::everyone_ref()];
            row
        },
        message(
            group,
            "group-poll",
            true,
            group_base + 180,
            Content::Poll {
                question: "Pizza after the talks?".into(),
                state: crate::model::PollState {
                    selectable: 1,
                    counts: vec![3, 2, 0],
                    selected: vec![0],
                    voters: 5,
                    can_vote: true,
                    history_complete: true,
                    ..Default::default()
                },
                options: vec!["Yes".into(), "Only if it's Neapolitan".into(), "No".into()],
            },
        ),
    ];
    app.conversations
        .get_mut(group)
        .expect("sample group")
        .messages
        .extend(group_extra);

    // Sync chat-row previews with each conversation's last message.
    // chats and conversations live on Account; Deref would treat a joint
    // borrow as one exclusive lock, so the previews are collected first.
    let previews: Vec<(crate::model::ChatId, i64, crate::model::LastMessage)> = app
        .chats
        .iter()
        .filter_map(|chat| {
            app.conversations
                .get(&chat.id)
                .and_then(|conversation| conversation.messages.last())
                .map(|last| {
                    (
                        chat.id.clone(),
                        last.timestamp,
                        crate::model::LastMessage {
                            kind: last.content.preview_kind(),
                            missed_call: last.content.is_missed_call(),
                            from_me: last.from_me,
                            sender: last.sender.clone(),
                            sender_name: last.sender_name.clone(),
                            summary: last.summary(),
                            full: last.content.full_summary(),
                            status: last.status,
                        },
                    )
                })
        })
        .collect();
    for (id, activity, last) in previews {
        if let Some(chat) = app.chats.iter_mut().find(|chat| chat.id == id) {
            chat.last_activity = activity;
            chat.last = Some(last);
        }
    }
    app.typing.insert(
        SAMPLES[1].id.to_owned(),
        vec![(
            group_members[1].0.to_owned(),
            crate::model::ChatActivity::Typing,
            std::time::Instant::now(),
        )],
    );
    app.presence.insert(
        ada.to_owned(),
        Presence {
            online: true,
            last_seen: None,
        },
    );
    app.open_chat = Some(ada.to_owned());
    // Mark the open chat as read.
    if let Some(chat) = app.chats.iter_mut().find(|chat| chat.id == ada) {
        chat.unread = 0;
    }
    // The privacy rows read like a linked account, so the sample shows them
    // filled instead of disabled.
    app.account_privacy = crate::privacy::Snapshot::demo();
    // The storage rows read like a cache in use, not an empty one.
    app.storage_stats = Some(crate::model::StorageStats {
        images: 12,
        image_bytes: 8_388_608,
        videos: 3,
        video_bytes: 25_165_824,
        stickers: 18,
        sticker_bytes: 2_097_152,
        other: 4,
        other_bytes: 524_288,
    });
    app.scroll_to_bottom = true;
    app.focus_composer = false;
}

/// A WhatsApp sticker pack shared by Ada, and with `open`, its stickers in
/// the dialog that adds it.
fn shared_pack_sample(app: &mut App, open: bool) {
    let id = SAMPLES[0].id;
    let Some(conversation) = app.conversations.get_mut(id) else {
        return;
    };
    let Some(mut row) = conversation.messages.last().cloned() else {
        return;
    };
    row.id = "ada-pack".into();
    row.from_me = false;
    row.sender = id.into();
    row.quoted = None;
    row.reactions.clear();
    row.content = crate::model::Content::StickerPack {
        name: "Ducks".into(),
        publisher: "Ada Lovelace".into(),
        count: 6,
        caption: None,
    };
    conversation.messages.push(row);
    app.scroll_to_bottom = true;
    if open {
        sticker_sample(app, crate::model::StickerShelf::Recent, "");
        app.picker = None;
        let ducks = app.sticker_packs.first().cloned();
        app.sticker_preview = ducks.map(|pack| (pack, "Ada Lovelace".to_owned()));
        app.dialog = Some(Dialog::StickerPack);
    }
}

/// Opens the sticker tab on `shelf` with emoji stickers tagged the way
/// WhatsApp tags them, a Signal-style pack, and a pack made here.
fn sticker_sample(app: &mut App, shelf: crate::model::StickerShelf, search: &str) {
    let dir = app.dirs.media_cache_dir().join("demo-stickers");
    let _ = std::fs::create_dir_all(&dir);
    let make = |character: char| -> Option<std::path::PathBuf> {
        let path = dir.join(format!("{:x}.webp", character as u32));
        if !path.exists() {
            let emoji = tour::media::emoji_image(character, 150).ok()?;
            let mut tile = image::RgbaImage::new(192, 192);
            image::imageops::overlay(&mut tile, &emoji, 21, 21);
            let mut webp = Vec::new();
            image::codecs::webp::WebPEncoder::new_lossless(&mut webp)
                .encode(&tile, 192, 192, image::ExtendedColorType::Rgba8)
                .ok()?;
            let info = crate::sticker_meta::StickerInfo {
                emojis: vec![character.to_string()],
                ..Default::default()
            };
            std::fs::write(&path, crate::sticker_meta::write(&webp, &info)?).ok()?;
        }
        Some(path)
    };
    let set = |characters: &str| -> Vec<std::path::PathBuf> {
        characters.chars().filter_map(&make).collect()
    };
    app.picker = Some(crate::model::PickerTab::Stickers);
    app.stickers = set("😂🐸🎉👋😎🚀🥳🙏🔥");
    app.stickers_saved = set("❤😍🤣🐱");
    app.stickers_received = set("🐶🌮🎈🦄");
    let ducks = set("🦆🐤🐣🐥🦢🪿");
    let local = set("☕🌅🌻");
    app.sticker_packs = vec![
        crate::model::StickerPack {
            name: "Ducks".to_owned(),
            dir: app.dirs.media_cache_dir().join("Ducks"),
            stickers: ducks,
            local: false,
        },
        crate::model::StickerPack {
            name: "Bom dia".to_owned(),
            dir: app.dirs.media_cache_dir().join("Bom dia"),
            stickers: local,
            local: true,
        },
    ];
    app.sticker_emojis = app
        .stickers
        .iter()
        .chain(&app.stickers_saved)
        .chain(&app.stickers_received)
        .chain(app.sticker_packs.iter().flat_map(|pack| &pack.stickers))
        .filter_map(|path| {
            let emojis = crate::sticker_meta::emojis(&std::fs::read(path).ok()?);
            Some((path.clone(), emojis))
        })
        .collect();
    app.stickers_pending = false;
    app.sticker_shelf = shelf;
    app.sticker_search = search.to_owned();
}

/// Opens the sample group with an own reply quoting another member, beside
/// the member's reply quoting a third.
fn quote_sample(app: &mut App) {
    let group = SAMPLES[1].id;
    app.open_chat = Some(group.to_owned());
    let Some(conversation) = app.conversations.get_mut(group) else {
        return;
    };
    let quoted = conversation
        .messages
        .iter()
        .position(|row| row.id == "group-reply");
    if let Some(index) = quoted {
        let original = &conversation.messages[index];
        let (sender, sender_name) = (original.sender.clone(), original.sender_name.clone());
        // The quoted reply mentions Jonas, so the quote names him too.
        let (summary, mentions) = (original.summary(), original.mentions.clone());
        let mut reply = message(
            group,
            "quote-own",
            true,
            original.timestamp + 30,
            Content::text("See you there!"),
        );
        reply.quoted = Some(Quoted {
            chat: None,
            id: "group-reply".into(),
            sender,
            sender_name,
            summary,
            mentions,
        });
        conversation.messages.insert(index + 1, reply);
    }
}

/// A chat with Meta AI: a question and a rich reply, drawn as the text the
/// worker makes of it (#253).
fn meta_ai_sample(app: &mut App) {
    let id = "15550100000@s.whatsapp.net";
    let now = crate::util::now();
    let question = message(
        id,
        "meta-ai-question",
        true,
        now - 60,
        Content::text("How do I reverse a string in Rust?"),
    );
    let mut reply = message(
        id,
        "meta-ai-reply",
        false,
        now,
        Content::text(
            "Collect its characters in reverse order:\n\n```\nlet reversed: String = text.chars().rev().collect();\n```\n\nMethod | Handles\nchars().rev() | Unicode scalar values\ngraphemes(true).rev() | Combined emoji and accents",
        ),
    );
    reply.quoted = Some(Quoted {
        chat: None,
        id: "meta-ai-question".into(),
        sender: ME.into(),
        sender_name: None,
        summary: "How do I reverse a string in Rust?".into(),
        mentions: Vec::new(),
    });
    let mut chat = Chat::new(id.into(), "Meta AI".into());
    chat.last_activity = now;
    chat.last = Some(crate::model::LastMessage {
        kind: None,
        missed_call: false,
        from_me: false,
        sender: reply.sender.clone(),
        sender_name: None,
        summary: reply.summary(),
        full: reply.content.full_summary(),
        status: reply.status,
    });
    app.chats.insert(0, chat);
    app.conversations.entry(id.into()).or_default().messages = vec![question, reply];
    app.open_chat = Some(id.into());
}

/// A Recent shelf of animated stickers, more frames than the animation cache
/// holds at once, for the picker's paused tiles (#165).
fn animated_sticker_sample(app: &mut App) {
    sticker_sample(app, crate::model::StickerShelf::Recent, "");
    let dir = app.dirs.media_cache_dir().join("demo-stickers");
    let make = |character: char| -> Option<std::path::PathBuf> {
        let path = dir.join(format!("{:x}-bounce.webp", character as u32));
        if !path.exists() {
            let emoji = tour::media::emoji_image(character, 132).ok()?;
            let mut encoder = webp_animation::Encoder::new((192, 192)).ok()?;
            let frames = 30;
            for index in 0..frames {
                let phase = index as f32 / frames as f32 * std::f32::consts::TAU;
                let lift = (phase.sin().abs() * 28.0) as i64;
                let mut tile = image::RgbaImage::new(192, 192);
                image::imageops::overlay(&mut tile, &emoji, 30, 44 - lift);
                encoder.add_frame(&tile, index * 50).ok()?;
            }
            let webp = encoder.finalize(frames * 50).ok()?;
            std::fs::write(&path, &*webp).ok()?;
        }
        Some(path)
    };
    let animated: Vec<_> = "😂🐸🎉👋😎🚀🥳🙏🔥❤😍🤣🐱🦆🐤🐣🐥🦢☕🌅🌻💃🕺🎈🎂"
        .chars()
        .filter_map(make)
        .collect();
    app.stickers = animated.into_iter().chain(app.stickers.clone()).collect();
}

/// Applies the UI state selected by `--demo-page`.
fn interactive_sample(app: &mut App, with_image: bool) {
    use crate::model::{InteractiveButton, InteractiveCard};
    let id = SAMPLES[0].id;
    let now = crate::util::now();
    let body = if with_image {
        "A little more room for your day. 🌤️\n\nExplore the new *Cedar Mobile* plans, with more data for the things you enjoy."
    } else {
        "Hi! Our *creative workshop* starts tonight at 19:00. 🎨\n\nWe saved a few free places for this session. Choose an option below to find out more."
    };
    let labels = if with_image {
        ["View plans", "Maybe later", "Stop messages"]
    } else {
        ["Tell me more", "Send the invitation", "Stop messages"]
    };
    let mut picture = with_image.then(|| media("image/jpeg", 48_000, Some(900), Some(1200)));
    if let Some(picture) = &mut picture {
        picture.path = Some(sample_files(app).0);
    }
    let text = std::iter::once(body.to_owned())
        .chain(labels.iter().map(|label| format!("• {label}")))
        .collect::<Vec<_>>()
        .join("\n\n");
    let mut messages = vec![message(
        id,
        "interactive-card",
        false,
        now - 180,
        Content::Interactive {
            text,
            card: Some(Box::new(InteractiveCard {
                body: body.into(),
                buttons: labels
                    .iter()
                    .map(|label| InteractiveButton {
                        label: (*label).into(),
                        url: None,
                        action: crate::model::InteractiveAction::Reply,
                    })
                    .collect(),
                image: picture,
                needs_phone: false,
                ..Default::default()
            })),
        },
    )];
    let mut reply = message(
        id,
        "interactive-reply",
        true,
        now - 120,
        Content::Interactive {
            text: labels[0].into(),
            card: None,
        },
    );
    reply.quoted = Some(Quoted {
        chat: None,
        id: "interactive-card".into(),
        sender: id.into(),
        sender_name: Some("Cedar Studio".into()),
        summary: body.lines().next().unwrap().into(),
        mentions: Vec::new(),
    });
    messages.push(reply);
    messages.push(message(
        id,
        "interactive-link",
        false,
        now - 60,
        Content::Interactive {
            text: "Here are all the details.\n\n• Visit our website".into(),
            card: Some(Box::new(InteractiveCard {
                body: "Here are all the details.".into(),
                buttons: vec![InteractiveButton {
                    label: "Visit our website".into(),
                    url: Some("https://example.com/".into()),
                    action: crate::model::InteractiveAction::Unavailable,
                }],
                ..Default::default()
            })),
        },
    ));
    if let Some(chat) = app.chats.iter_mut().find(|chat| chat.id == id) {
        chat.name = "Cedar Studio".into();
        let last = messages.last().unwrap();
        chat.last_activity = last.timestamp;
        chat.last = Some(crate::model::LastMessage {
            kind: last.content.preview_kind(),
            missed_call: last.content.is_missed_call(),
            from_me: last.from_me,
            sender: last.sender.clone(),
            sender_name: None,
            summary: last.summary(),
            full: last.content.full_summary(),
            status: last.status,
        });
    }
    app.conversations.get_mut(id).unwrap().messages = messages;
    app.open_chat = Some(id.into());
    app.typing.clear();
    app.scroll_to_bottom = true;
}

fn interactive_document_sample(app: &mut App) {
    use crate::model::{
        InteractiveAction, InteractiveButton, InteractiveCard, InteractiveDocument,
    };
    interactive_sample(app, false);
    let id = SAMPLES[0].id;
    let body = "Your workshop notes are ready. Keep a copy for the next session.";
    let c = app.conversations.get_mut(id).unwrap();
    c.messages.truncate(1);
    c.messages[0].content = Content::Interactive {
        text: format!("{body}\n\n• View details"),
        card: Some(Box::new(InteractiveCard {
            body: body.into(),
            buttons: vec![InteractiveButton {
                label: "View details".into(),
                url: Some("https://example.com/workshops".into()),
                action: InteractiveAction::Unavailable,
            }],
            document: Some(InteractiveDocument {
                media: media("application/pdf", 482_113, None, None),
                file_name: "Workshop notes.pdf".into(),
                pages: Some(3),
            }),
            ..Default::default()
        })),
    };
    c.messages.push(message(
        id,
        "interactive-document-only",
        false,
        crate::util::now() - 60,
        Content::Interactive {
            text: "Document: Workshop resources.zip".into(),
            card: Some(Box::new(InteractiveCard {
                document: Some(InteractiveDocument {
                    media: media("application/zip", 21_804, None, None),
                    file_name: "Workshop resources.zip".into(),
                    pages: None,
                }),
                ..Default::default()
            })),
        },
    ));
}

/// The first chat with only its last two messages: a conversation shorter
/// than the view, which sits at its bottom.
fn short_chat_sample(app: &mut App) {
    let id = SAMPLES[0].id;
    let conversation = app.conversations.get_mut(id).unwrap();
    let keep = conversation.messages.len().saturating_sub(2);
    conversation.messages.drain(..keep);
    conversation.complete = true;
    app.open_chat = Some(id.into());
    app.typing.clear();
    app.scroll_to_bottom = true;
}

fn interactive_actions_sample(app: &mut App) {
    use crate::model::{InteractiveAction, InteractiveButton, InteractiveCard, InteractiveOption};
    interactive_sample(app, false);
    let source = &mut app.conversations.get_mut(SAMPLES[0].id).unwrap().messages[0];
    let body =
        "Your *creative workshop* is ready. 🎨\n\nChoose a session or copy your invitation code.";
    let buttons = vec![
        InteractiveButton {
            label: "Tell me more".into(),
            url: None,
            action: InteractiveAction::Reply,
        },
        InteractiveButton {
            label: "Choose a session".into(),
            url: None,
            action: InteractiveAction::Select(vec![
                InteractiveOption {
                    section: "Available sessions".into(),
                    title: "Morning ☀️".into(),
                    description: "Tuesday at 10:00. Bring your sketchbook.".into(),
                },
                InteractiveOption {
                    section: "Available sessions".into(),
                    title: "Evening 🎨".into(),
                    description: "Tuesday at 19:00. Materials included.".into(),
                },
            ]),
        },
        InteractiveButton {
            label: "Copy invitation code".into(),
            url: None,
            action: InteractiveAction::Copy("CEDAR20".into()),
        },
        InteractiveButton {
            label: "Open registration form".into(),
            url: None,
            action: InteractiveAction::Unavailable,
        },
    ];
    source.content = Content::Interactive {
        text: std::iter::once(body.to_owned())
            .chain(buttons.iter().map(|b| format!("• {}", b.label)))
            .collect::<Vec<_>>()
            .join("\n\n"),
        card: Some(Box::new(InteractiveCard {
            body: body.into(),
            buttons,
            ..Default::default()
        })),
    };
    if let Some(quote) = &mut app.conversations.get_mut(SAMPLES[0].id).unwrap().messages[1].quoted {
        quote.summary = body.lines().next().unwrap().into();
    }
}

fn interactive_list_sample(app: &mut App) {
    interactive_actions_sample(app);
    let row = &mut app.conversations.get_mut(SAMPLES[0].id).unwrap().messages[0];
    let Content::Interactive {
        text,
        card: Some(card),
    } = &mut row.content
    else {
        return;
    };
    card.body = "Creative workshops\n\nFind a session that works for you.".into();
    card.buttons = vec![crate::model::InteractiveButton {
        label: "Browse sessions".into(),
        url: None,
        action: crate::model::InteractiveAction::Select(
            [
                (
                    "Drawing",
                    "Sketchbook morning ☀️",
                    "An easy start, materials included",
                ),
                (
                    "Drawing",
                    "Evening illustration",
                    "Bring your favourite ideas",
                ),
                (
                    "Photography",
                    "A walk in the city",
                    "Discover new ways to see familiar places",
                ),
                (
                    "Photography",
                    "Studio portraits",
                    "Light, composition and a little practice",
                ),
            ]
            .into_iter()
            .map(
                |(section, title, description)| crate::model::InteractiveOption {
                    section: section.into(),
                    title: title.into(),
                    description: description.into(),
                },
            )
            .collect(),
        ),
    }];
    *text = card.body.clone();
    app.conversations
        .get_mut(SAMPLES[0].id)
        .unwrap()
        .messages
        .truncate(1);
}

fn carousel_sample(app: &mut App, count: usize) {
    interactive_sample(app, true);
    let path = sample_files(app).0;
    let cards = [
        (
            "Sketchbook set 🎨",
            "Make room for your next idea.",
            "DRAW20",
        ),
        (
            "Photo workshop 📷",
            "Find a new perspective this weekend.",
            "PHOTO15",
        ),
        ("Evening studio", "Create something together.", "STUDIO10"),
    ]
    .into_iter()
    .take(count)
    .map(|(title, body, code)| {
        let mut picture = media("image/jpeg", 48_000, Some(900), Some(1200));
        picture.path = Some(path.clone());
        crate::model::InteractiveCard {
            body: format!("*{title}*\n{body}"),
            image: Some(picture),
            buttons: vec![
                crate::model::InteractiveButton {
                    label: "Copy code".into(),
                    url: None,
                    action: crate::model::InteractiveAction::Copy(code.into()),
                },
                crate::model::InteractiveButton {
                    label: "View details".into(),
                    url: Some("https://example.com/workshops".into()),
                    action: crate::model::InteractiveAction::Unavailable,
                },
                crate::model::InteractiveButton {
                    label: "Call the studio".into(),
                    url: None,
                    action: crate::model::InteractiveAction::Unavailable,
                },
            ],
            ..Default::default()
        }
    })
    .collect();
    let c = app.conversations.get_mut(SAMPLES[0].id).unwrap();
    c.messages.truncate(1);
    c.messages[0].content = Content::Interactive {
        text: "Explore our creative sessions".into(),
        card: Some(Box::new(crate::model::InteractiveCard {
            body: "Explore our creative sessions".into(),
            carousel: cards,
            ..Default::default()
        })),
    };
}

fn poll_sample(app: &mut App, voted: bool, results: bool) {
    interactive_sample(app, false);
    let now = crate::util::now();
    let c = app.conversations.get_mut(SAMPLES[0].id).unwrap();
    c.messages.truncate(1);
    c.messages[0].id = "poll-demo".into();
    c.messages[0].content = Content::Poll {
        question: "When would you like to join the workshop?".into(),
        options: vec![
            "Morning (08:00–12:00)".into(),
            "Afternoon (13:00–17:00)".into(),
            "Evening (18:00–22:00)".into(),
        ],
        state: crate::model::PollState {
            selectable: 1,
            can_vote: true,
            history_complete: true,
            voters: if voted { 3 } else { 0 },
            counts: if voted { vec![2, 1, 0] } else { vec![0; 3] },
            selected: if voted { vec![0] } else { vec![] },
            votes: if voted {
                vec![
                    crate::model::PollVoter {
                        id: ME.into(),
                        name: "You".into(),
                        from_me: true,
                        timestamp: now - 20,
                        choices: vec![0],
                    },
                    crate::model::PollVoter {
                        id: SAMPLES[2].id.into(),
                        name: "Grace Hopper".into(),
                        from_me: false,
                        timestamp: now - 90,
                        choices: vec![0],
                    },
                    crate::model::PollVoter {
                        id: SAMPLES[4].id.into(),
                        name: "Katherine Johnson".into(),
                        from_me: false,
                        timestamp: now - 120,
                        choices: vec![1],
                    },
                ]
            } else {
                vec![]
            },
            ..Default::default()
        },
    };
    if results {
        app.dialog = Some(Dialog::PollResults {
            chat: SAMPLES[0].id.into(),
            message: "poll-demo".into(),
        });
    }
}

/// A bigger group's audience for one of our messages: some members read it,
/// some only have it, and the rest have not received it yet.
fn sample_recipients(now: i64) -> Vec<crate::model::Recipient> {
    let recipient = |id: &str, delivered: Option<i64>, read: Option<i64>| crate::model::Recipient {
        id: id.into(),
        expected: true,
        delivered_at: delivered.map(|minutes| now - minutes * 60),
        read_at: read.map(|minutes| now - minutes * 60),
        played_at: None,
    };
    vec![
        recipient("491701111111@s.whatsapp.net", Some(24), Some(3)),
        recipient("491702222222@s.whatsapp.net", Some(24), Some(11)),
        recipient(SAMPLES[2].id, Some(23), Some(19)),
        recipient("491703333333@s.whatsapp.net", Some(22), None),
        recipient(SAMPLES[4].id, Some(9), None),
        recipient("12025550137@s.whatsapp.net", Some(20), None),
        recipient("491704444444@s.whatsapp.net", None, None),
        recipient("491705555555@s.whatsapp.net", None, None),
        recipient("491706666666@s.whatsapp.net", None, None),
    ]
}

/// "Message info" for our message in a bigger group: some members read it,
/// some only have it, and the rest have not received it yet. Without a saved
/// audience, the dialog explains that earlier receipts are unknown.
fn message_info_sample(app: &mut App, recorded: bool) {
    let chat = SAMPLES[1].id;
    let now = crate::util::now();
    app.open_chat = Some(chat.into());
    app.typing.clear();
    let c = app.conversations.get_mut(chat).unwrap();
    let message = c
        .messages
        .iter_mut()
        .rev()
        .find(|m| m.from_me && matches!(m.content, Content::Text { .. }))
        .unwrap();
    message.status = crate::model::Delivery::Delivered;
    let id = message.id.clone();
    app.message_receipts = Some(crate::model::MessageReceipts {
        chat: chat.into(),
        message: id.clone(),
        recipients: if recorded {
            sample_recipients(now)
        } else {
            Vec::new()
        },
    });
    app.receipts_watch = Some((chat.into(), id.clone()));
    app.dialog = Some(Dialog::MessageInfo {
        chat: chat.into(),
        message: id,
    });
}

/// A three-second H.264 and AAC clip, the same one the video tests decode.
const DEMO_VIDEO: &[u8] = include_bytes!("../tests/fixtures/video/sample.mp4");

/// The Updates page's sample: our own post, a person with one post seen
/// and one new, a new picture, a picture that could not be downloaded, a
/// new video, and a person whose only post was seen.
fn statuses_sample(app: &mut App) {
    use crate::model::StatusUpdate;
    use crate::ui::updates::BACKGROUNDS;
    app.page = Page::Updates;
    let now = crate::util::now();
    // One contact is saved by a different name than the one on their posts.
    let ada = &SAMPLES[0];
    app.contacts.insert(
        ada.id.into(),
        Contact {
            id: ada.id.into(),
            full_name: Some(ada.name.into()),
            push_name: Some("Countess of Lovelace".into()),
            saved: true,
            ..Contact::default()
        },
    );
    let status = |id: &str, sample: usize, minutes: i64, content: Content, viewed: bool| {
        let (sender, name) = match SAMPLES.get(sample) {
            Some(sample) if sample.id == ada.id => (sample.id, Some("Countess of Lovelace".into())),
            Some(sample) => (sample.id, Some(sample.name.to_owned())),
            None => (ME, None),
        };
        StatusUpdate {
            id: id.into(),
            sender: sender.into(),
            sender_name: name,
            timestamp: now - minutes * 60,
            from_me: sender == ME,
            content,
            background: Some(BACKGROUNDS[(minutes as usize) % BACKGROUNDS.len()]),
            viewed,
            download_failed: false,
        }
    };
    let picture = |path: Option<std::path::PathBuf>, caption: Option<&str>| {
        // The fork's demo has no stock photos: the picture is not on disk.
        let mut media = media("image/jpeg", 48_000, Some(1200), Some(800));
        media.path = path;
        Content::Image {
            caption: caption.map(Into::into),
            media,
            motion: None,
        }
    };
    let mut failed = status("status-katherine", 3, 95, picture(None, None), false);
    failed.download_failed = true;
    // The fork's demo has no stock clip: the video is not on disk.
    let clip_media = media("video/mp4", 900_000, Some(640), Some(360));
    let video = Content::Video {
        caption: Some("Liftoff, seen from the causeway".into()),
        media: clip_media,
        seconds: Some(8),
        gif: false,
        note: false,
    };
    app.statuses = vec![
        status(
            "status-mine",
            usize::MAX,
            240,
            Content::text("Slides from tonight's meetup are up"),
            true,
        ),
        status(
            "status-ada-1",
            0,
            180,
            Content::text("Notes on the Analytical Engine, part one"),
            true,
        ),
        status(
            "status-ada-2",
            0,
            25,
            Content::text("The engine might compose elaborate pieces of music"),
            false,
        ),
        status(
            "status-grace",
            2,
            12,
            picture(None, Some("Sunset over the harbour")),
            false,
        ),
        failed,
        status("status-yael", 7, 40, video, false),
        status("status-margaret", 5, 600, Content::text("Launch day"), true),
    ];
    app.statuses_loaded = true;
}
/// Pictures with and without captions, forwarded or not, from both sides,
/// so the forwarded label and the time over a picture can be checked.
fn photos_sample(app: &mut App) {
    let id = SAMPLES[0].id;
    let now = crate::util::now();
    let dir = app.dirs.media_cache_dir();
    let _ = std::fs::create_dir_all(&dir);
    let wide = dir.join("demo-photo-wide.jpg");
    if !wide.exists() {
        // Light towards the bottom, where the time sits over it.
        let (width, height) = (1200u32, 800u32);
        let image = image::RgbImage::from_fn(width, height, |x, y| {
            let t = y as f32 / height as f32;
            let hue = 30.0 + 20.0 * x as f32 / width as f32;
            image::Rgb(crate::theme::hsl_rgb(hue, 0.55, 0.45 + 0.45 * t))
        });
        let _ = image.save(&wide);
    }
    let photo = |caption: Option<&str>| {
        let mut media = media("image/jpeg", 312_400, Some(1200), Some(800));
        media.path = Some(wide.clone());
        Content::Image {
            motion: None,
            caption: caption.map(str::to_owned),
            media,
        }
    };
    let mut rows = vec![
        message(
            id,
            "photos-caption",
            true,
            0,
            photo(Some("The workshop, from the gallery")),
        ),
        message(id, "photos-in", false, 0, photo(None)),
        message(id, "photos-out", true, 0, photo(None)),
        message(
            id,
            "photos-forwarded-in",
            false,
            0,
            Content::text("Minutes from Tuesday, as promised"),
        ),
        message(
            id,
            "photos-forwarded-out",
            true,
            0,
            Content::text("Passing this along"),
        ),
    ];
    for (index, row) in rows.iter_mut().enumerate() {
        row.timestamp = now - 600 + index as i64 * 100;
        row.forwarded = matches!(
            row.id.as_str(),
            "photos-forwarded-in" | "photos-forwarded-out" | "photos-in"
        );
    }
    app.conversations.entry(id.into()).or_default().messages = rows;
    app.open_chat = Some(id.into());
    app.scroll_to_bottom = true;
}

/// A motion photo with its clip downloaded. `playing` plays it in the bubble.
fn motion_sample(app: &mut App, playing: bool) {
    let id = SAMPLES[0].id;
    let dir = app.dirs.media_cache_dir();
    let _ = std::fs::create_dir_all(&dir);
    let picture = dir.join("demo-motion.jpg");
    if !picture.exists() {
        let (width, height) = (960u32, 540u32);
        let image = image::RgbImage::from_fn(width, height, |x, y| {
            let t = y as f32 / height as f32;
            let hue = 200.0 + 30.0 * x as f32 / width as f32;
            image::Rgb(crate::theme::hsl_rgb(hue, 0.5, 0.35 + 0.4 * t))
        });
        let _ = image.save(&picture);
    }
    let clip = dir.join("demo-video.mp4");
    let _ = std::fs::write(&clip, DEMO_VIDEO);
    let mut media = media("image/jpeg", 184_000, Some(960), Some(540));
    media.path = Some(picture);
    let photo = Content::Image {
        caption: Some("Liftoff, as it happened".into()),
        media,
        motion: Some(crate::model::Motion {
            path: Some(clip),
            ..Default::default()
        }),
    };
    app.conversations.entry(id.into()).or_default().messages = vec![message(
        id,
        "demo-motion",
        false,
        crate::util::now() - 60,
        photo,
    )];
    app.open_chat = Some(id.into());
    app.motion_playing = playing.then(|| (id.into(), "demo-motion".into()));
}

/// Replaces the first chat with videos: a downloaded one, a round video
/// message of our own, and one still on WhatsApp's servers. `play` starts
/// one of them.
fn video_sample(app: &mut App, play: Option<&str>) {
    let id = SAMPLES[0].id;
    let now = crate::util::now();
    let path = app.dirs.media_cache_dir().join("demo-video.mp4");
    let _ = std::fs::create_dir_all(app.dirs.media_cache_dir());
    let _ = std::fs::write(&path, DEMO_VIDEO);
    let clip = |note: bool, downloaded: bool| {
        let mut media = media("video/mp4", DEMO_VIDEO.len() as u64, Some(320), Some(180));
        if downloaded {
            media.path = Some(path.clone());
        }
        Content::Video {
            caption: None,
            media,
            seconds: Some(3),
            gif: false,
            note,
        }
    };
    let mut rows = vec![
        message(id, "demo-note-remote", false, 0, clip(true, false)),
        message(id, "demo-video", false, 0, clip(false, true)),
        message(id, "demo-note", true, 0, clip(true, true)),
    ];
    // The one that plays comes last, so it is on screen.
    if let Some(index) = play.and_then(|play| rows.iter().position(|row| row.id == play)) {
        let playing = rows.remove(index);
        rows.push(playing);
    }
    for (index, row) in rows.iter_mut().enumerate() {
        row.thumbnail = Some(sample_thumbnail(index as u32 + 5));
        row.timestamp = now - 300 + index as i64 * 100;
    }
    app.conversations.entry(id.into()).or_default().messages = rows;
    app.open_chat = Some(id.into());
    // Screenshots stay quiet.
    app.video.silence();
    if let Some(message) = play {
        app.actions.push(crate::model::Action::PlayVideo {
            message: message.into(),
            path,
        });
    }
}

/// Replaces the first chat with a synthetic four-picture WhatsApp album.
fn media_album_sample(app: &mut App, grouped: bool) {
    let chat = SAMPLES[0].id;
    let now = crate::util::now();
    // Keep the ordinary album fixture inside today's local date, including at midnight.
    let start = crate::util::day_key(now)
        .and_then(crate::util::day_bounds)
        .map_or(now - 30, |(start, _)| start);
    let at = (now - 30).max(start);
    let rows = (0..4)
        .map(|index| {
            let mut attachment =
                media("image/jpeg", 180_000 + index * 10_000, Some(900), Some(700));
            attachment.album = grouped.then(|| "demo-album".into());
            let mut row = message(
                chat,
                &format!("album-{index}"),
                false,
                at + index as i64,
                Content::Image {
                    motion: None,
                    caption: (index == 0).then(|| "Weekend references, all in one place".into()),
                    media: attachment,
                },
            );
            row.thumbnail = Some(sample_thumbnail(index as u32 + 10));
            row
        })
        .collect();
    app.conversations.entry(chat.into()).or_default().messages = rows;
    app.open_chat = Some(chat.into());
    app.scroll_to_bottom = true;
}

/// The search pane over the sample chat with the most matches for
/// `query`, listing them newest first as the archive would.
fn chat_search_sample(app: &mut App, query: &str) {
    let matches = |conversation: &crate::app::Conversation| -> Vec<crate::model::Message> {
        conversation
            .messages
            .iter()
            .rev()
            .filter(|message| message.text_matching(query).is_some())
            .cloned()
            .collect()
    };
    let Some((chat, hits)) = app
        .conversations
        .iter()
        .map(|(chat, conversation)| (chat.clone(), matches(conversation)))
        .max_by_key(|(chat, hits)| (hits.len(), std::cmp::Reverse(chat.clone())))
    else {
        return;
    };
    app.open_chat = Some(chat);
    app.chat_search_open = true;
    app.chat_search = query.into();
    app.chat_search_hits = hits;
}

/// Opens the info panel on `chat`, listed from the sample's own messages:
/// the demo has no worker to answer for the archive.
fn info_sample(app: &mut App, chat: &str, view: InfoView) {
    let rows = app
        .conversations
        .get(chat)
        .map(|conversation| conversation.messages.clone())
        .unwrap_or_default();
    app.info = Some(InfoPanel {
        chat: chat.to_owned(),
        view,
    });
    app.set_info_media(ChatMedia::collect(
        chat.to_owned(),
        rows,
        crate::model::MEDIA_LIST_LIMIT,
    ));
}

/// The made-up members [`large_group_sample`] adds, as many as it takes to
/// give the group 114.
const LARGE_GROUP: usize = 114;

/// Fills `group` up to [`LARGE_GROUP`] members, named contacts all, and
/// gives it a description longer than the overview shows at first.
fn large_group_sample(app: &mut App, group: &str) {
    const FIRST: [&str; 12] = [
        "Anna", "Ben", "Clara", "David", "Elif", "Felix", "Greta", "Hugo", "Ines", "Jakob", "Lena",
        "Malik",
    ];
    const LAST: [&str; 10] = [
        "Albrecht", "Brandt", "Costa", "Demir", "Engel", "Fischer", "Günther", "Hoffmann",
        "Ivanova", "Jansen",
    ];
    let Some(index) = app.chats.iter().position(|chat| chat.id == group) else {
        return;
    };
    let mut extra = 0;
    while app.chats[index].participants.len() < LARGE_GROUP {
        let id = format!("49152{extra:07}@s.whatsapp.net");
        let name = format!(
            "{} {}",
            FIRST[extra % FIRST.len()],
            LAST[(extra / FIRST.len()) % LAST.len()]
        );
        app.contacts.insert(
            id.clone(),
            Contact {
                id: id.clone(),
                full_name: Some(name),
                first_name: None,
                push_name: None,
                saved: true,
            },
        );
        app.chats[index].participants.push(id);
        extra += 1;
    }
    app.chats[index].group_description = Some(
        [
            "Everything for the family in one place 🏡",
            "Birthdays, holidays and who brings what to Sunday lunch.",
            "Please keep it friendly: no forwarded chain letters.",
            "Photos from trips go in the shared album, not here.",
            "Grandma's recipes are pinned at the top of the chat.",
            "Summer trip: we leave on the first Saturday of August.",
            "Ask Mira for the holiday house's door code.",
            "Muted on weekdays? Then check in on Sundays.",
        ]
        .join("\n"),
    );
}

/// Three local labels worn by some of the sample chats.
fn labels_sample(app: &mut App) {
    let label = |id: &str, name: &str, color_hex: &str, created_at| crate::model::Label {
        id: id.to_owned(),
        name: name.to_owned(),
        color_hex: color_hex.to_owned(),
        created_at,
    };
    app.labels = vec![
        label("label-work", "Work", "#3b82f6", 1),
        label("label-family", "Family", "#22c55e", 2),
        label("label-follow-up", "Follow up", "#f97316", 3),
    ];
    let worn: [(usize, &[&str]); 5] = [
        (0, &["label-work", "label-follow-up"]),
        (1, &["label-work"]),
        (2, &["label-follow-up"]),
        (4, &["label-family"]),
        (6, &["label-work"]),
    ];
    for (index, labels) in worn {
        if let Some(chat) = app
            .chats
            .iter_mut()
            .find(|chat| chat.id == SAMPLES[index].id)
        {
            chat.labels = labels.iter().map(|id| (*id).to_owned()).collect();
        }
    }
}

/// The sample community's id: no chat has it, as a community is not one.
const COMMUNITY: &str = "120363055566677788@g.us";

/// Synthetic WhatsApp Community linking two sample groups plus an unjoined subgroup.
fn communities_sample(app: &mut App) {
    let community_id = COMMUNITY.to_owned();
    let announce_id = SAMPLES[6].id.to_owned();
    let rust_id = SAMPLES[1].id.to_owned();
    let workshops_id = "120363055566677799@g.us".to_owned();

    app.communities = vec![crate::model::CommunityInfo {
        id: community_id.clone(),
        name: "Berlin Tech Community".into(),
        description: Some(
            "Meetups, study groups, and announcements for Rust and systems engineers in Berlin."
                .into(),
        ),
        participant_count: Some(84),
        subgroups: vec![
            crate::model::CommunitySubgroup {
                id: announce_id.clone(),
                name: "Announcements".into(),
                participant_count: Some(84),
                is_default_sub_group: true,
                is_general_chat: false,
                is_hidden_group: false,
            },
            crate::model::CommunitySubgroup {
                id: rust_id.clone(),
                name: "Rust Berlin".into(),
                participant_count: Some(42),
                is_default_sub_group: false,
                is_general_chat: false,
                is_hidden_group: false,
            },
            crate::model::CommunitySubgroup {
                id: workshops_id,
                name: "Weekend Workshops".into(),
                participant_count: Some(24),
                is_default_sub_group: false,
                is_general_chat: false,
                is_hidden_group: false,
            },
        ],
    }];

    for chat in &mut app.chats {
        if chat.id == announce_id {
            chat.parent_group_jid = Some(community_id.clone());
            chat.is_default_sub_group = true;
        } else if chat.id == rust_id {
            chat.parent_group_jid = Some(community_id.clone());
        }
    }
}

/// A synthetic dusk gradient as the wallpaper image, shown at once. The file
/// is never written: the sample hands the decoded image over directly.
/// Sets the demo password ("demo-password") and locks.
fn app_lock_sample(app: &mut App) {
    app.settings.app_lock_hash = Some(crate::app_lock::verifier("demo-password"));
    app.lock_app();
}

fn wallpaper_image_sample(app: &mut App) {
    let (width, height) = (1600usize, 1000usize);
    let pixels = (0..height)
        .flat_map(|y| {
            (0..width).map(move |x| {
                let across = x as f32 / width as f32;
                let down = y as f32 / height as f32;
                let sun =
                    (1.0 - ((across - 0.7).powi(2) + (down - 0.35).powi(2)).sqrt() * 3.0).max(0.0);
                egui::Color32::from_rgb(
                    (40.0 + 150.0 * down + 60.0 * sun) as u8,
                    (50.0 + 60.0 * down + 50.0 * sun) as u8,
                    (110.0 - 40.0 * down + 20.0 * sun) as u8,
                )
            })
        })
        .collect();
    let image = egui::ColorImage::new([width, height], pixels);
    let path = app.dirs.wallpaper_file("png");
    app.wallpaper_image.show_now(&path, image);
    app.account_mut().settings.wallpaper_image = Some(path);
}

/// Sample stars, and the left panel that lists them. `menu` keeps one row's
/// own context menu open, so a screenshot and a layout test can see it.
fn starred_sample(app: &mut App, menu: Option<&str>) {
    let chat = SAMPLES[0].id.to_owned();
    let starred = app.conversations[&chat]
        .messages
        .iter()
        .find(|row| row.id == "ada-link")
        .cloned()
        .expect("the sample link message");
    app.stars
        .insert(chat.clone(), [starred.id.clone()].into_iter().collect());
    app.starred = vec![crate::archive::Starred {
        message: starred,
        starred_at: crate::util::now(),
    }];
    app.show_starred = true;
    app.open_list_menu = menu.map(|id| (chat, id.to_owned()));
}

/// Configures synthetic offline demo states and appearance for tests and screenshots.
/// Audio fixtures vary voice-note and forwarding metadata independently without playback.
pub fn apply_flags(app: &mut App, page: Option<&str>) {
    let Some(page) = page else {
        return;
    };
    for part in page.split(',').map(str::trim) {
        match part {
            "chat" | "" => {}
            "phone-menu" => phone_menu_sample(app),
            "short-chat" => short_chat_sample(app),
            "chat-menu" => app.open_chat_menu = Some(app.chats[0].id.clone()),
            "archive-failed" => {
                let (backend, events) = crate::backend::Backend::detached();
                app.backend = backend;
                app.page = Page::Chats;
                app.show_archived = false;
                app.show_starred = false;
                let chat = SAMPLES[0].id.to_owned();
                app.open_chat = Some(chat.clone());
                app.actions
                    .push(crate::model::Action::SetArchived(chat, true));
                app.background_frame(&egui::Context::default());
                app.backend.record_demo_commands();
                let _ = events.send(crate::backend::Event::ArchiveFailed {
                    archived: true,
                    failure: crate::backend::ArchiveFailure::Sync,
                });
            }
            "chat-header-menu" => app.open_header_menu = app.open_chat.clone(),
            "interactive-actions" => interactive_actions_sample(app),
            "interactive-document" => interactive_document_sample(app),
            "interactive-list" => interactive_list_sample(app),
            "interactive-list-dialog" => {
                interactive_list_sample(app);
                app.dialog = Some(Dialog::InteractiveList {
                    chat: SAMPLES[0].id.into(),
                    message: "interactive-card".into(),
                    button: 0,
                });
            }
            "carousel" => carousel_sample(app, 3),
            "carousel-pair" => carousel_sample(app, 2),
            // A carousel card's picture in the viewer, among the chat's album.
            "carousel-viewer" => {
                carousel_sample(app, 3);
                let chat = SAMPLES[0].id.to_owned();
                let card = app.conversations[&chat].messages[0].clone();
                app.viewer_media = crate::model::MediaItem::of_message(&card);
                app.viewer_media_chat = Some(chat.clone());
                let path = app.viewer_media.get(1).and_then(|item| item.path.clone());
                app.image_preview = Some(
                    crate::image_preview::PreviewState::new(path, chat, card.id).with_card(Some(1)),
                );
            }
            "poll-empty" => poll_sample(app, false, false),
            "poll-voted" => poll_sample(app, true, false),
            "poll-results" => poll_sample(app, true, true),
            "photos" => photos_sample(app),
            "drafts" => {
                // Unsent text in two chats besides the open one, whose
                // draft is in the composer.
                app.drafts
                    .insert(SAMPLES[3].id.into(), "Bring the spare HDMI adapter".into());
                app.drafts.insert(
                    SAMPLES[2].id.into(),
                    "Sounds good, see you at\nthe station".into(),
                );
                app.composer = "Still typing this one".into();
            }
            "motion" => motion_sample(app, false),
            "motion-playing" => motion_sample(app, true),
            "motion-preview" => {
                motion_sample(app, false);
                app.actions.push(crate::model::Action::PreviewImage {
                    path: app.dirs.media_cache_dir().join("demo-motion.jpg"),
                    chat: SAMPLES[0].id.into(),
                    message: "demo-motion".into(),
                    card: None,
                });
            }
            // The motion photo's clip playing over the photo in the viewer.
            "motion-viewer" => {
                motion_sample(app, false);
                app.actions.push(crate::model::Action::ExpandVideo {
                    message: "demo-motion".into(),
                    path: app.dirs.media_cache_dir().join("demo-video.mp4"),
                });
            }
            "lottie" => {
                use std::io::Write;
                let path = app.dirs.media_cache_dir().join("demo-lottie.was");
                if let Ok(file) = std::fs::File::create(&path) {
                    let mut zip = zip::ZipWriter::new(file);
                    if zip
                        .start_file("animation.json", zip::write::SimpleFileOptions::default())
                        .is_ok()
                    {
                        let _ = zip.write_all(crate::lottie::SAMPLE.as_bytes());
                        let _ = zip.finish();
                    }
                }
                let mut attachment = media("application/was", 1024, Some(64), Some(64));
                attachment.path = Some(path);
                let row = message(
                    SAMPLES[0].id,
                    "demo-lottie",
                    false,
                    crate::util::now(),
                    Content::Sticker {
                        media: attachment,
                        animated: true,
                    },
                );
                app.conversations.get_mut(SAMPLES[0].id).unwrap().messages = vec![row];
            }
            "voice-bar" => {
                app.player.hold_paused("demo-voice");
                app.play_clip_from(SAMPLES[1].id);
            }
            "video" => video_sample(app, None),
            "video-playing" => video_sample(app, Some("demo-video")),
            "media-album" => media_album_sample(app, true),
            "media-album-failed" => {
                media_album_sample(app, true);
                let messages = &mut app.conversations.get_mut(SAMPLES[0].id).unwrap().messages;
                for message in &mut *messages {
                    message.from_me = true;
                    message.status = Delivery::Sent;
                }
                messages[1].status = Delivery::Failed;
            }
            "media-album-partial" => {
                media_album_sample(app, true);
                let (saved, _) = sample_files(app);
                let messages = &mut app.conversations.get_mut(SAMPLES[0].id).unwrap().messages;
                messages[3].content.media_at_mut(None).unwrap().path = Some(saved);
                messages[2].quoted = Some(crate::model::Quoted {
                    id: "synthetic-quoted-message".into(),
                    sender: SAMPLES[0].id.into(),
                    sender_name: Some("Alex".into()),
                    summary: "A reference for the album".into(),
                    mentions: Vec::new(),
                    chat: None,
                });
            }
            "media-album-midnight" => {
                media_album_sample(app, true);
                let midnight = crate::util::day_key(crate::util::now())
                    .and_then(crate::util::day_bounds)
                    .unwrap()
                    .0;
                for (message, offset) in app
                    .conversations
                    .get_mut(SAMPLES[0].id)
                    .unwrap()
                    .messages
                    .iter_mut()
                    .zip([-2, -1, 1, 2])
                {
                    message.timestamp = midnight + offset;
                }
            }
            "media-album-before" => media_album_sample(app, false),
            // One sent to us from someone not saved yet, and one we sent of a
            // person with a chat and a picture.
            "shared-contact" => {
                let chat = SAMPLES[0].id;
                let now = crate::util::now();
                let card = |name: &str, account: &str| Content::Contact {
                    display_name: "Contact from sender".into(),
                    vcard: format!(
                        "BEGIN:VCARD\nVERSION:3.0\nFN:{name}\nTEL;TYPE=CELL;waid={account}:+{account}\nEND:VCARD"
                    ),
                };
                let known = SAMPLES
                    .iter()
                    .skip(1)
                    .find(|sample| sample.id.ends_with("@s.whatsapp.net"))
                    .expect("a sample person");
                let account = known.id.split('@').next().unwrap_or_default();
                app.contacts
                    .entry(known.id.to_owned())
                    .or_insert_with(|| crate::model::Contact {
                        id: known.id.to_owned(),
                        full_name: Some(known.name.to_owned()),
                        ..Default::default()
                    });
                app.conversations
                    .entry(chat.into())
                    .or_default()
                    .messages
                    .extend([
                        message(
                            chat,
                            "shared-contact",
                            false,
                            now,
                            card("Jordan Rivera", "15550002222"),
                        ),
                        message(
                            chat,
                            "shared-contact-sent",
                            true,
                            now,
                            card(known.name, account),
                        ),
                    ]);
                app.open_chat = Some(chat.into());
            }
            "note-playing" => video_sample(app, Some("demo-note")),
            "interactive" | "interactive-media" => {
                interactive_sample(app, part == "interactive-media")
            }
            "empty" => app.open_chat = None,
            "channel" => {
                let id = "fixture@newsletter";
                let mut chat = Chat::new(id.into(), "Demo announcements".into());
                chat.last_activity = crate::util::now();
                app.chats.insert(0, chat);
                app.conversations.entry(id.into()).or_default().messages = vec![message(
                    id,
                    "channel-fixture",
                    false,
                    crate::util::now(),
                    Content::text("A synthetic announcement from a read-only channel."),
                )];
                app.open_chat = Some(id.into());
            }
            "meta-ai" => meta_ai_sample(app),
            "locked" => {
                app.chats[0].locked = true;
                app.open_chat = None;
            }
            "locked-prompt" => {
                app.chats[0].locked = true;
                app.settings.set_chat_lock_code(Some("demo-code"));
                app.dialog = Some(crate::model::Dialog::UnlockLockedChats);
                app.open_chat = None;
            }
            "locked-setup" => app.dialog = Some(crate::model::Dialog::UnlockLockedChats),
            // The app lock's screen, over the sample chats it hides.
            "app-lock" => app_lock_sample(app),
            "app-lock-wrong" => {
                app_lock_sample(app);
                // Enough wrong tries for an eight-second wait.
                for _ in 0..6 {
                    app.app_lock.unlocked(false);
                }
            }
            "app-lock-forgot" => {
                app_lock_sample(app);
                app.app_lock.forgetting = crate::app_lock::Forgetting::Confirming;
            }
            // Settings with a password set and the form to change it open.
            "app-lock-settings" => {
                app.settings.app_lock_hash = Some(crate::app_lock::verifier("demo-password"));
                app.page = Page::Settings;
                app.settings_search = "app lock".into();
                app.app_lock.form = Some(crate::app_lock::Form::new(
                    crate::app_lock::FormMode::Change,
                ));
            }
            "app-lock-setup" => {
                app.page = Page::Settings;
                app.settings_search = "app lock".into();
                let mut form = crate::app_lock::Form::new(crate::app_lock::FormMode::Set);
                form.new = "short".into();
                form.error = Some(crate::app_lock::FormError::TooShort);
                app.app_lock.form = Some(form);
            }
            "new-chat" => app.dialog = Some(crate::model::Dialog::NewChat),
            "unnamed-group" => {
                app.typing.clear();
                let mut ids = Vec::new();
                for (index, name) in [
                    "Andrea North",
                    "Andrea South",
                    "Andrea West",
                    "Giacomo East",
                ]
                .iter()
                .enumerate()
                {
                    let id = format!("1555000000{index}@s.whatsapp.net");
                    app.contacts.insert(
                        id.clone(),
                        Contact {
                            id: id.clone(),
                            full_name: Some((*name).to_owned()),
                            first_name: None,
                            push_name: None,
                            saved: false,
                        },
                    );
                    ids.push(id);
                }
                ids.push(ME.to_owned());
                if let Some(chat) = app.chats.iter_mut().find(|chat| chat.is_group()) {
                    chat.name = "Group".to_owned();
                    chat.group_subject_known = false;
                    chat.participants = ids;
                    app.open_chat = Some(chat.id.clone());
                }
            }
            "locked-open" => {
                app.chats[0].locked = true;
                app.settings.set_chat_lock_code(Some("demo-code"));
                app.open_chat = None;
                app.actions
                    .push(crate::model::Action::UnlockLockedFolder("demo-code".into()));
                app.actions
                    .push(crate::model::Action::OpenChat(app.chats[0].id.clone()));
            }
            "keyring" => {
                unlink(app);
                app.link = LinkStatus::KeyLost("The archive is encrypted but its OS keyring key is missing. Restore the original keyring; the archive has not been changed".into());
            }
            "message-info" => message_info_sample(app, true),
            "message-info-unknown" => message_info_sample(app, false),
            "message-info-partial" => {
                message_info_sample(app, true);
                // One reader, from receipts kept before the audience was.
                if let Some(receipts) = &mut app.message_receipts {
                    receipts.recipients.truncate(1);
                    receipts.recipients[0].expected = false;
                }
            }
            "message-info-direct" => {
                let chat = SAMPLES[0].id;
                let c = app.conversations.get_mut(chat).unwrap();
                let message = c
                    .messages
                    .iter_mut()
                    .rev()
                    .find(|m| m.from_me && matches!(m.content, Content::Text { .. }))
                    .unwrap();
                message.status = crate::model::Delivery::Read;
                message.delivered_at = Some(message.timestamp + 4);
                message.read_at = Some(message.timestamp + 3 * 60);
                app.dialog = Some(Dialog::MessageInfo {
                    chat: chat.into(),
                    message: message.id.clone(),
                });
            }
            "disappearing" => {
                let chat = app
                    .chats
                    .iter_mut()
                    .find(|chat| chat.id == SAMPLES[1].id)
                    .unwrap();
                chat.ephemeral_expiration = Some(86_400);
                app.open_chat = Some(chat.id.clone());
                app.typing.clear();
                app.scroll_to_bottom = true;
            }
            "timer-notice" => {
                let chat = app.open_chat.clone().unwrap();
                app.conversations
                    .get_mut(&chat)
                    .unwrap()
                    .messages
                    .push(message(
                        &chat,
                        "zapfast-timer-demo",
                        true,
                        crate::util::now(),
                        Content::DisappearingTimer { seconds: 604_800 },
                    ));
                app.scroll_to_bottom = true;
            }
            "timer-menu" => {
                app.open_timer_menu = app.open_chat.clone();
            }
            "disappearing-direct" => {
                // A one-to-one chat with its own duration, so the timer shows
                // in the contact details as well as the group's.
                let chat = app
                    .chats
                    .iter_mut()
                    .find(|chat| chat.id == SAMPLES[0].id)
                    .unwrap();
                chat.ephemeral_expiration = Some(604_800);
                app.open_chat = Some(chat.id.clone());
                app.typing.clear();
                app.scroll_to_bottom = true;
            }
            "disappearing-off" => {
                // A chat whose timer the phone turned off: the details say so
                // rather than staying quiet about it.
                let chat = app
                    .chats
                    .iter_mut()
                    .find(|chat| chat.id == SAMPLES[2].id)
                    .unwrap();
                chat.ephemeral_expiration = Some(0);
                app.open_chat = Some(chat.id.clone());
                app.typing.clear();
                app.scroll_to_bottom = true;
            }
            "arabic-reply" => {
                let chat = SAMPLES[0].id;
                let now = crate::util::now();
                let original = message(
                    chat,
                    "arabic-original",
                    false,
                    now - 120,
                    Content::text("مساء الخير"),
                );
                let mut messages = vec![original];
                for (id, own) in [("arabic-incoming", false), ("arabic-outgoing", true)] {
                    let mut reply =
                        message(chat, id, own, now - 60, Content::text("Reply preview test"));
                    reply.quoted = Some(Quoted {
                        chat: None,
                        id: "arabic-original".into(),
                        sender: chat.into(),
                        sender_name: Some("Demo contact".into()),
                        summary: "مساء الخير".into(),
                        mentions: Vec::new(),
                    });
                    messages.push(reply);
                }
                app.conversations.get_mut(chat).unwrap().messages = messages;
                app.open_chat = Some(chat.into());
                app.reply_to = Some("arabic-original".into());
                app.typing.clear();
                app.scroll_to_bottom = true;
            }
            "rtl" => {
                let id = SAMPLES[1].id;
                let now = crate::util::now();
                let messages = vec![
                    message(
                        id,
                        "rtl-hebrew",
                        false,
                        now - 120,
                        Content::text("הכלב הגדול קפץ 🐕"),
                    ),
                    message(
                        id,
                        "rtl-arabic",
                        false,
                        now - 60,
                        Content::text("مرحبا بالعالم الجميل 🌍"),
                    ),
                    {
                        let mut reply =
                            message(id, "rtl-reply", true, now, Content::text("שלום עולם"));
                        reply.quoted = Some(Quoted {
                            chat: None,
                            id: "rtl-hebrew".into(),
                            sender: SAMPLES[0].id.into(),
                            sender_name: Some("שלום עולם".into()),
                            summary: "הכלב הגדול קפץ 🐕".into(),
                            mentions: Vec::new(),
                        });
                        reply
                    },
                    // Numbers keep their left-to-right order inside
                    // right-to-left text, and alone (#184).
                    message(id, "rtl-numbers", false, now, Content::text(RTL_NUMBERS)),
                    message(id, "rtl-digits", true, now, Content::text("٤٥")),
                    {
                        let text = Content::text("עולה 3.14 ש״ח");
                        let mut reply = message(id, "rtl-digits-reply", false, now, text);
                        reply.quoted = Some(Quoted {
                            chat: None,
                            id: "rtl-digits".into(),
                            sender: ME.into(),
                            sender_name: None,
                            summary: "٤٥".into(),
                            mentions: Vec::new(),
                        });
                        reply
                    },
                ];
                if let Some(chat) = app.chats.iter_mut().find(|chat| chat.id == id) {
                    chat.name = "שלום יזמות ונדל\"ן".into();
                    if let Some(last) = &mut chat.last {
                        last.summary = "٤٥".into();
                        last.full = "٤٥".into();
                    }
                }
                app.conversations.get_mut(id).expect("demo group").messages = messages;
                app.composer = "١٢:٣٠".into();
                app.open_chat = Some(id.into());
                app.typing.clear();
                app.scroll_to_bottom = true;
            }
            // Right-to-left names inside interface text: the group rows'
            // "Name: " and the reactions in Rust Berlin. The tests in
            // `rtl_names` cover the other right-to-left scripts.
            "rtl-names" => {
                for (id, name) in [
                    ("491701111111@s.whatsapp.net", "إبراهيم حاتم سالم"),
                    ("491702222222@s.whatsapp.net", "سارة الأحمد"),
                    ("491703333333@s.whatsapp.net", "خالد منصور"),
                ] {
                    if let Some(contact) = app.contacts.get_mut(id) {
                        contact.full_name = Some(name.to_owned());
                    }
                }
                app.typing.clear();
                app.open_chat = Some("120363012345678901@g.us".into());
                app.scroll_to_bottom = true;
            }
            "rtl-self" => {
                let now = crate::util::now();
                let count = RTL_SELF_CHAT.len() as i64;
                let messages: Vec<Message> = RTL_SELF_CHAT
                    .iter()
                    .enumerate()
                    .map(|(index, text)| {
                        let timestamp = now - (count - index as i64) * 60 * 5;
                        let id = format!("rtl-self-{index}");
                        message(ME, &id, true, timestamp, Content::text(*text))
                    })
                    .collect();
                let mut chat = Chat::new(ME.into(), "You".into());
                chat.last_activity = now;
                chat.last = messages.last().map(|last| crate::model::LastMessage {
                    kind: last.content.preview_kind(),
                    missed_call: last.content.is_missed_call(),
                    from_me: true,
                    sender: last.sender.clone(),
                    sender_name: None,
                    summary: last.summary(),
                    full: last.content.full_summary(),
                    status: last.status,
                });
                app.chats.insert(0, chat);
                app.conversations.insert(
                    ME.into(),
                    Conversation {
                        messages,
                        complete: true,
                        requested: true,
                        phone_exhausted: true,
                        ..Default::default()
                    },
                );
                app.open_chat = Some(ME.into());
                app.typing.clear();
                app.scroll_to_bottom = true;
            }
            "settings" => app.page = Page::Settings,
            // Settings' updates rows, after a check that went each way.
            "settings-update-checking" | "settings-update-current" | "settings-update-failed" => {
                use crate::updates::CheckState;
                app.page = Page::Settings;
                app.settings_search = "Check for updates".to_owned();
                app.update_check = match part {
                    "settings-update-checking" => CheckState::Checking,
                    "settings-update-current" => CheckState::Checked,
                    _ => CheckState::Failed("the connection timed out".to_owned()),
                };
            }
            // Settings' Audio and video section, with a microphone picked
            // and a camera that is not plugged in now.
            "settings-devices" => {
                app.page = Page::Settings;
                app.settings_search = "Audio and video".to_owned();
                app.call_devices = sample_devices();
                app.settings.devices.microphone = Some("studio-mic".into());
                app.settings.devices.camera = Some("usb-webcam".into());
                app.settings.devices.camera_name = Some("USB Webcam".into());
            }
            choice if choice.starts_with("settings-search=") => {
                app.page = Page::Settings;
                app.settings_search = choice["settings-search=".len()..].to_owned();
            }
            "wallpaper" => app.page = Page::Wallpaper,
            // The call surface itself: the incoming call waiting to be answered, and a call that
            // has been up for a few minutes.
            "call" => call_sample(app, true, false),
            // A call rings while a proxy is set: the prompt says the call
            // goes around it.
            "call-proxy" | "call-proxy-asked" => {
                let proxy = [1; 32];
                app.proxy_for_calls = Some(Some(proxy));
                call_sample(app, true, false);
                if part == "call-proxy-asked" {
                    app.call_proxy_asked = app.call.as_ref().map(|call| (call.generation, proxy));
                }
            }
            // Placing a call while a proxy is set asks first.
            "call-without-proxy" => {
                let proxy = [1; 32];
                app.proxy_for_calls = Some(Some(proxy));
                app.dialog = Some(Dialog::ConfirmCallWithoutProxy {
                    chat: SAMPLES[2].id.to_owned(),
                    video: false,
                    proxy,
                });
            }
            // A call link from a message asks before joining, voice or
            // video, and with a proxy set says the call goes around it.
            "call-link-confirm" | "call-link-confirm-video" | "call-link-confirm-proxy" => {
                let proxy = (part == "call-link-confirm-proxy").then_some([1; 32]);
                app.proxy_for_calls = Some(proxy);
                app.dialog = Some(Dialog::ConfirmJoinCallLink {
                    token: "AbCdEf1234567890".to_owned(),
                    video: part == "call-link-confirm-video",
                    proxy,
                });
            }
            "call-active" => call_sample(app, false, false),
            // The other states of a call: dialing, muted with the device
            // pickers open and a headset gone, its farewell, and the strip a
            // call keeps while the reader is in a chat.
            "call-outgoing" => {
                call_sample(app, false, false);
                if let Some(call) = app.call.as_mut() {
                    call.phase = CallPhase::Ringing;
                    call.started = None;
                }
            }
            // A call whose button was just pressed: on screen at once, before
            // its offer has gone out.
            "call-connecting" => {
                call_sample(app, false, false);
                if let Some(call) = app.call.as_mut() {
                    call.phase = CallPhase::Placing;
                    call.started = None;
                }
            }
            // A call that could not be placed, saying so before it goes.
            "call-failed" => {
                call_sample(app, false, false);
                if let Some(call) = app.call.as_mut() {
                    call.phase = CallPhase::Failed;
                    call.started = None;
                    call.outcome = Some(crate::calls::CallOutcome::Failed);
                }
            }
            "call-devices" => {
                call_sample(app, false, false);
                app.call_devices = sample_devices();
                app.call_window
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .devices_open = true;
                if let Some(call) = app.call.as_mut() {
                    call.muted = true;
                    call.speaker = Some("desk-speakers".into());
                    call.lost_devices = vec![crate::calls::LostDevice {
                        kind: crate::calls::DeviceKind::Microphone,
                        name: "Wireless Headset".into(),
                    }];
                }
            }
            // The speaker silenced here, its button lit.
            "call-speaker-off" => {
                call_sample(app, false, false);
                if let Some(call) = app.call.as_mut() {
                    call.speaker_muted = true;
                }
            }
            "call-ended" => {
                call_sample(app, false, false);
                if let Some(call) = app.call.as_mut() {
                    call.phase = CallPhase::Ended;
                    call.outcome = Some(crate::calls::CallOutcome::Answered);
                }
            }
            // A group's call: ringing with who started it and who is on it, and
            // up with a tile for each member, one of them only asked to it.
            "call-group" => group_call_sample(app, true, false),
            "call-group-active" => group_call_sample(app, false, false),
            // A group's video call: three members' cameras on, Tom's off, and
            // ours in the corner.
            "call-group-video" => group_call_sample(app, false, true),
            // The same call with our microphone muted: our own tile says so.
            "call-group-muted" => {
                group_call_sample(app, false, false);
                if let Some(call) = app.call.as_mut() {
                    call.muted = true;
                }
            }
            // A call link from a message, while the call service lets us in.
            "call-link" => {
                call_sample(app, false, false);
                if let Some(call) = app.call.as_mut() {
                    call.chat = String::new();
                    call.phase = CallPhase::Connecting;
                    call.started = None;
                    call.group = Some(crate::calls::GroupCall {
                        link: true,
                        ..crate::calls::GroupCall::default()
                    });
                }
            }
            "call-entries" => {
                // Calls among the open chat's messages, as WhatsApp files them.
                let open = app.open_chat.clone().unwrap_or_default();
                let entries: Vec<Message> = call_entries(crate::util::now())
                    .into_iter()
                    .filter(|entry| entry.chat == open)
                    .collect();
                if let Some(conversation) = app.conversations.get_mut(&open) {
                    conversation.messages.extend(entries);
                    conversation
                        .messages
                        .sort_by_key(|message| message.timestamp);
                }
                app.scroll_to_bottom = true;
            }
            // The Calls tab: with no chat open, its start pane; with the
            // chat that was open, that chat beside the history; with a row
            // picked, that row's chat at the call.
            // The Missed chip picked, and with no missed call to show.
            "calls" | "calls-chat" | "calls-info" | "new-call" | "calls-missed"
            | "calls-missed-none" | "calls-link" => {
                app.page = Page::Calls;
                if part != "calls-chat" {
                    app.open_chat = None;
                }
                let mut log = call_entries(crate::util::now());
                if part == "calls-link" {
                    // A video call joined through a link half an hour ago,
                    // which no chat holds.
                    log.push(message(
                        crate::model::CALL_LINK_CHAT,
                        &format!("{}link-1", crate::model::CALL_ENTRY_PREFIX),
                        true,
                        crate::util::now() - 30,
                        Content::Call {
                            video: true,
                            status: crate::model::CallStatus::Answered,
                            duration: 1_260,
                            group: true,
                        },
                    ));
                }
                if part.starts_with("calls-missed") {
                    app.call_filter = crate::model::CallFilter::Missed;
                }
                if part == "calls-missed-none" {
                    log.retain(|message| {
                        !crate::ui::calls::Entry::of(message).is_some_and(|entry| entry.missed())
                    });
                }
                log.sort_by_key(|message| std::cmp::Reverse(message.timestamp));
                if part == "calls-info" {
                    // The newest row, Ada's two missed calls, picked: her
                    // chat opens at the call, filed among its messages.
                    let (chat, id) = (log[0].chat.clone(), log[0].id.clone());
                    if let Some(conversation) = app.conversations.get_mut(&chat) {
                        conversation
                            .messages
                            .extend(log.iter().filter(|entry| entry.chat == chat).cloned());
                        conversation
                            .messages
                            .sort_by_key(|message| message.timestamp);
                    }
                    app.actions
                        .push(crate::model::Action::PickCall { chat, message: id });
                }
                app.new_call = part == "new-call";
                app.call_log = log;
                app.call_log_loaded = true;
            }
            // The Updates page: the list of posters, the viewer on a text
            // post, a picture, a picture that failed to download and a video,
            // and the composer for a new status.
            "updates" | "updates-viewer" | "updates-picture" | "updates-retry"
            | "updates-video" | "updates-composer" | "updates-rtl" => {
                statuses_sample(app);
                match part {
                    "updates-viewer" => {
                        app.status_viewer = Some(SAMPLES[0].id.to_owned());
                        app.status_index = 1;
                    }
                    "updates-picture" => app.status_viewer = Some(SAMPLES[2].id.to_owned()),
                    "updates-retry" => app.status_viewer = Some(SAMPLES[3].id.to_owned()),
                    "updates-video" => {
                        app.status_viewer = Some(SAMPLES[7].id.to_owned());
                        // Screenshots and layout tests stay quiet.
                        app.video.silence();
                    }
                    "updates-composer" => {
                        app.status_composing = true;
                        app.status_text = "Off to the launch, back on Monday 🚀".into();
                        app.status_background = crate::ui::updates::BACKGROUNDS[1];
                    }
                    _ => {}
                }
            }
            "call-video" => call_sample(app, false, true),
            "call-video-incoming" => call_sample(app, true, true),
            "call-video-off" => {
                call_sample(app, false, true);
                if let Some(call) = app.call.as_mut() {
                    call.remote_video = false;
                    call.camera_on = false;
                }
                app.call_remote_frame = None;
                app.call_local_frame = None;
            }
            "wallpaper-image" => wallpaper_image_sample(app),
            "omarchy" | "omarchy-light" => {
                let mut themes: Vec<_> = crate::theme::presets().collect();
                let filename = if part == "omarchy-light" {
                    "Catppuccin Latte.json"
                } else {
                    "Catppuccin.json"
                };
                let mut system = themes
                    .iter()
                    .find(|t| t.filename == filename)
                    .unwrap()
                    .clone();
                system.filename = "omarchy.json".into();
                app.settings.theme = crate::settings::ThemeChoice::System;
                app.settings.custom_theme = None;
                app.settings.system_theme_cache = Some(system.clone());
                themes.push(system);
                app.custom_themes = crate::theme::Catalog::preview(themes, true);
            }
            choice if choice.starts_with("theme=") => {
                let themes: Vec<_> = crate::theme::presets().collect();
                if let Some(theme) = themes
                    .iter()
                    .find(|theme| Some(theme.filename.as_str()) == choice.strip_prefix("theme="))
                {
                    app.settings.custom_theme = Some(theme.filename.clone());
                    app.settings.custom_theme_cache = Some(theme.clone());
                }
                app.custom_themes = crate::theme::Catalog::preview(themes, false);
            }
            "themes" => {
                use crate::theme::{Catalog, CustomTheme};
                let mut palette = crate::theme::Palette::dark();
                palette.accent = egui::Color32::from_rgb(137, 180, 250);
                palette.bubble_out = egui::Color32::from_rgb(41, 57, 84);
                let theme = CustomTheme {
                    filename: "Moonlight 🌙.json".into(),
                    palette,
                };
                let mut themes: Vec<_> = crate::theme::presets().collect();
                themes.push(theme.clone());
                app.custom_themes = Catalog::preview(themes, false);
                app.settings.custom_theme = Some(theme.filename.clone());
                app.settings.custom_theme_cache = Some(theme);
                app.page = Page::Settings;
            }
            "update" | "update-downloading" | "update-ready" | "update-failed"
            | "update-managed" => {
                use crate::updates::{DownloadState, Installation, Kind, Prepared};
                app.update = Some(crate::updates::Release {
                    version: "99.0.0".to_owned(),
                    url: "https://github.com/intellq/zapfast/releases/latest".to_owned(),
                    published_at: None,
                });
                app.show_update = true;
                let installation = Installation {
                    executable: "/demo/zapfast".into(),
                    kind: Kind::Portable,
                };
                app.update_support = Some(Ok(installation.clone()));
                app.update_download = match part {
                    "update-downloading" => DownloadState::Downloading {
                        received: 8_000_000,
                        total: 20_000_000,
                    },
                    "update-ready" => {
                        DownloadState::Ready(Box::new(Prepared::sample(installation, "99.0.0")))
                    }
                    "update-failed" => DownloadState::Failed(
                        "The download could not be verified. Try downloading it again.".into(),
                    ),
                    _ => DownloadState::Idle,
                };
                if part == "update-managed" {
                    app.update_support = Some(Err(
                        "Update this installation through your package manager or software center."
                            .into(),
                    ));
                }
            }
            "poll" => {
                app.open_chat = Some(SAMPLES[1].id.into());
                app.scroll_to_bottom = true;
                app.typing.clear();
            }
            "poll-create" => {
                app.dialog = app.open_chat.clone().map(Dialog::CreatePoll);
                app.poll_draft = crate::model::PollDraft {
                    question: "Pizza after the talks? 🍕".into(),
                    options: vec!["Yes".into(), "Only if it’s Neapolitan".into(), "No".into()],
                    multiple: false,
                };
            }
            // The location dialog, with a spot pasted in.
            "location" => {
                app.dialog = app.open_chat.clone().map(Dialog::SendLocation);
                app.location_draft = "-23.5505, -46.6333".into();
            }
            "send-contact" => {
                app.dialog = app.open_chat.clone().map(Dialog::SendContact);
            }
            // The question asked once a contact is picked.
            "send-contact-confirm" | "send-contact-group" => {
                if part == "send-contact-group" {
                    app.open_chat = Some(FAMILY.to_owned());
                }
                app.dialog = app.open_chat.clone().map(Dialog::SendContact);
                app.actions
                    .push(crate::model::Action::PickContact(SAMPLES[2].id.to_owned()));
            }
            "shortcuts" => app.dialog = Some(Dialog::Shortcuts),
            "about" => app.dialog = Some(Dialog::About),
            "failed" => {
                // The newest outgoing message in the open chat failed to send.
                if let Some(message) = app
                    .open_chat
                    .clone()
                    .and_then(|chat| app.conversations.get_mut(&chat))
                    .and_then(|conversation| {
                        conversation
                            .messages
                            .iter_mut()
                            .rev()
                            .find(|message| message.from_me)
                    })
                {
                    message.status = crate::model::Delivery::Failed;
                }
            }
            // Jonas's mention in Rust Berlin, clicked: his contact info beside the group.
            "mention-info" => {
                app.open_chat = Some(SAMPLES[1].id.into());
                app.scroll_to_bottom = true;
                app.typing.clear();
                info_sample(app, "491701111111@s.whatsapp.net", InfoView::Overview);
            }
            "info" | "info-rename" | "info-media" | "info-docs" | "info-links" => {
                let view = match part {
                    "info-media" => InfoView::Media(MediaTab::Media),
                    "info-docs" => InfoView::Media(MediaTab::Docs),
                    "info-links" => InfoView::Media(MediaTab::Links),
                    _ => InfoView::Overview,
                };
                if let Some(chat) = app.open_chat.clone() {
                    info_sample(app, &chat, view);
                }
                if part == "info-rename" {
                    app.contact_edit = Some(("Ada".into(), "Lovelace".into()));
                }
            }
            "group-info-large" | "group-members" => {
                // Family grown to 114 members, with a long description: the
                // overview's first members and View all, or every member.
                large_group_sample(app, FAMILY);
                app.open_chat = Some(FAMILY.to_owned());
                let view = if part == "group-members" {
                    InfoView::Members
                } else {
                    InfoView::Overview
                };
                info_sample(app, FAMILY, view);
            }
            "group-info" | "group-info-rename" | "group-info-locked" | "group-info-saving" => {
                // A group whose name and photo we may change, the same with its
                // name being typed or its change on the way, and one locked for us.
                let group = if part == "group-info-locked" {
                    "120363011122233344@g.us"
                } else {
                    SAMPLES[1].id
                };
                app.open_chat = Some(group.to_owned());
                info_sample(app, group, InfoView::Overview);
                if part == "group-info-rename" {
                    app.group_name_edit = Some("Rust Berlin 🦀".to_owned());
                }
                if part == "group-info-saving" {
                    app.group_saving.insert(group.to_owned());
                }
            }
            "forward" => {
                app.dialog = app.open_chat.clone().map(|chat| Dialog::Forward {
                    chat,
                    messages: vec!["ada-format".to_owned()],
                });
            }
            "unlink" => app.dialog = Some(Dialog::ConfirmUnlink),
            "clear-media" => {
                app.dialog = Some(Dialog::ConfirmClearMediaCache(app.account().id.clone()));
            }
            "leave-group" => {
                let group = SAMPLES[1].id.to_owned();
                app.open_chat = Some(group.clone());
                app.dialog = Some(Dialog::ConfirmLeaveGroup(group));
            }
            "left-group" => {
                // The chat after the phone confirmed the leave.
                let group = SAMPLES[1].id.to_owned();
                let ours: Vec<String> = app.our_ids().into_iter().map(str::to_owned).collect();
                if let Some(chat) = app.chats.iter_mut().find(|chat| chat.id == group) {
                    chat.left = true;
                    chat.read_only = true;
                    chat.participants.retain(|id| !ours.contains(id));
                }
                app.open_chat = Some(group);
            }
            "leave-channel" => {
                let channel = SAMPLES
                    .iter()
                    .find(|sample| sample.id.ends_with("@newsletter"))
                    .expect("channel sample")
                    .id
                    .to_owned();
                app.open_chat = Some(channel.clone());
                app.dialog = Some(Dialog::ConfirmLeaveGroup(channel));
            }
            "toasts" => {
                app.toast("History loaded");
                app.toast_error(
                    "Could not open the attachment: No application knows how to open \"Notes on the Engine.pdf\" (error -10814)",
                );
            }
            "delete-chat" => {
                app.dialog = app.open_chat.clone().map(Dialog::ConfirmDeleteChat);
            }
            "export-chat" | "export-chat-progress" => {
                app.dialog = app.open_chat.clone().map(|chat| Dialog::ExportChat {
                    chat,
                    include_media: true,
                });
                if part == "export-chat-progress" {
                    app.chat_export = Some((
                        1,
                        crate::archive::chat_export::Counts {
                            messages: 128,
                            files: 12,
                            missing: 2,
                        },
                    ));
                }
            }
            "clear-chat" => {
                app.dialog = app.open_chat.clone().map(Dialog::ConfirmClearChat);
            }
            "select" => {
                if let Some(chat) = app.open_chat.clone() {
                    let ids: Vec<String> = app
                        .conversations
                        .get(&chat)
                        .map(|conversation| {
                            conversation
                                .messages
                                .iter()
                                .rev()
                                .take(3)
                                .step_by(2)
                                .map(|message| message.id.clone())
                                .rev()
                                .collect()
                        })
                        .unwrap_or_default();
                    app.selection = Some((chat, ids));
                }
            }
            "quotes" => {
                quote_sample(app);
                app.scroll_to_bottom = false;
                app.at_bottom = false;
                app.scroll_anchor = Some("quote-own".into());
            }
            "quote-jump" => {
                // A clicked quote has scrolled back to the message it quotes,
                // which flashes.
                quote_sample(app);
                let group = SAMPLES[1].id;
                let target = format!("{group}-3");
                app.scroll_to_bottom = false;
                app.at_bottom = false;
                app.scroll_anchor = Some(target.clone());
                app.jump_highlight = Some(crate::app::JumpHighlight::new(group.to_owned(), target));
            }
            "unread-divider" => {
                let id = SAMPLES[1].id.to_owned();
                app.open_chat = Some(id.clone());
                app.unread_divider = Some(crate::app::UnreadDivider {
                    chat: id,
                    count: 3,
                    placed: false,
                });
                app.scroll_to_bottom = true;
            }
            "group-invitation" => {
                let chat = SAMPLES[0].id;
                let now = crate::util::now();
                let messages = [
                    message(
                        chat,
                        "received-invite",
                        false,
                        now - 120,
                        Content::GroupInvitation {
                            name: Some("Weekend walkers".into()),
                            caption: Some("Meet us at the north gate on Saturday.".into()),
                            expires: Some(now + 86400),
                            missing_join_fields: false,
                        },
                    ),
                    message(
                        chat,
                        "sent-invite",
                        true,
                        now - 60,
                        Content::GroupInvitation {
                            name: Some("Book club".into()),
                            caption: Some("Here is the invitation for everyone joining the reading group this month.".into()),
                            expires: Some(now - 10),
                            missing_join_fields: true,
                        },
                    ),
                ];
                app.conversations.get_mut(chat).unwrap().messages = messages.into();
                app.open_chat = Some(chat.into());
                app.typing.clear();
                app.scroll_to_bottom = true;
            }
            "invite" => {
                app.invite = Some(crate::model::GroupInvite {
                    target: crate::model::InviteTarget::Link("DemoInviteCode123".into()),
                    state: crate::model::InviteState::Ready(crate::model::InviteInfo {
                        id: "120363000000000000@g.us".into(),
                        subject: "Analytical Engine Club 🛠️".into(),
                        description: Some(
                            "Notes, diagrams and bad puns about difference engines.".into(),
                        ),
                        members: Some(42),
                        approval: true,
                    }),
                });
                app.dialog = Some(Dialog::JoinGroup);
            }
            "delete-message" => {
                app.dialog = app
                    .open_chat
                    .clone()
                    .map(|chat| Dialog::ConfirmDeleteMessage {
                        chat,
                        messages: vec!["ada-emoji".to_owned()],
                        for_everyone: true,
                        on_phone: false,
                    });
            }
            "remove-pack" => {
                apply_flags(app, Some("stickers"));
                app.dialog = Some(Dialog::ConfirmRemoveStickerPack {
                    name: "Happy Frogs".to_owned(),
                    dir: std::path::PathBuf::from("Happy Frogs"),
                });
            }
            "delete-message-mine" => {
                app.dialog = app
                    .open_chat
                    .clone()
                    .map(|chat| Dialog::ConfirmDeleteMessage {
                        chat,
                        messages: vec!["ada-format".to_owned()],
                        for_everyone: false,
                        on_phone: true,
                    });
            }
            "new-contact" => app.dialog = Some(Dialog::NewContact),
            // A formatted number with no name: the dialog offers Message.
            "new-contact-number" => {
                app.dialog = Some(Dialog::NewContact);
                app.new_contact_phone = "+1 (555) 010-4477".to_owned();
            }
            // The switcher under our avatar open with the one account.
            "account-menu" => app.account_menu = true,
            // A second number linked beside the first, with unread chats of
            // its own, and the switcher under our avatar open.
            "accounts" | "accounts-closed" => {
                if app.accounts.len() < 2 {
                    let id = crate::model::AccountId::parse("2").expect("demo account");
                    if let Ok((mut work, _)) = crate::account::Account::detached(
                        &app.dirs,
                        id,
                        crate::settings::AccountSettings::default(),
                    ) {
                        work.me = Some("15550002222@s.whatsapp.net".into());
                        work.me_name = Some("Carmine (Studio)".into());
                        work.link = crate::backend::LinkStatus::Connected;
                        for (id, name, unread) in [
                            ("15550003333@s.whatsapp.net", "Grace", 2),
                            ("120363000000000099@g.us", "Studio team", 5),
                        ] {
                            let mut chat = Chat::new(id.into(), name.into());
                            chat.unread = unread;
                            chat.last_activity = crate::util::now();
                            work.chats.push(chat);
                        }
                        app.accounts.push(work);
                    }
                }
                app.account_menu = part == "accounts";
            }
            // One pinned message: its line under the chat header and its mark
            // on the bubble.
            "pinned" => pin_sample(app),
            "light" => {
                app.settings.theme = ThemeChoice::Light;
            }
            "whatsapp-dark" => {
                app.settings.theme = ThemeChoice::WhatsAppDark;
            }
            "login" => {
                unlink(app);
                app.link = LinkStatus::Unlinked {
                    qr: Some(sample_qr()),
                    pair_code: None,
                    pairing_phone: None,
                };
            }
            "pair" => {
                unlink(app);
                app.link = LinkStatus::Unlinked {
                    qr: None,
                    pair_code: Some("FWAP1234".into()),
                    pairing_phone: Some("15550001111".into()),
                };
            }
            "phone" => {
                unlink(app);
                app.link = LinkStatus::Unlinked {
                    qr: Some(sample_qr()),
                    pair_code: None,
                    pairing_phone: None,
                };
                app.dialog = Some(Dialog::PairWithPhone);
            }
            "offline" => {
                app.link = LinkStatus::Disconnected {
                    reason: "stream ended".into(),
                };
            }
            "syncing" => app.syncing = true,
            // Ada shares where she is now.
            "live" => {
                let ada = SAMPLES[0].id;
                let now = crate::util::now();
                let mut row = message(
                    ada,
                    "ada-live-now",
                    false,
                    now - 60 * 12,
                    Content::LiveLocation {
                        latitude: 51.5226,
                        longitude: -0.1571,
                        accuracy_m: Some(12),
                        speed_mps: Some(1.4),
                        heading_deg: Some(90),
                        sequence: 14,
                        ended: false,
                        updated: now - 60,
                        // The phone has posted newer positions this device
                        // cannot read, so the card says where they are.
                        newer_on_phone: true,
                    },
                );
                row.thumbnail = Some(sample_map());
                // Then a plain location of our own, without a preview.
                let pinned = message(
                    ada,
                    "ada-location-now",
                    true,
                    now - 60 * 2,
                    Content::Location {
                        latitude: 51.5226,
                        longitude: -0.1571,
                        name: None,
                        address: None,
                    },
                );
                if let Some(conversation) = app.conversations.get_mut(ada) {
                    conversation.messages.push(row);
                    conversation.messages.push(pinned);
                }
                app.open_chat = Some(ada.to_owned());
                app.scroll_to_bottom = true;
            }
            // Our phone shares a live location in our own chat, masked from
            // linked devices as WhatsApp does.
            "live-phone" => {
                let now = crate::util::now();
                let messages = vec![
                    message(
                        ME,
                        "self-note",
                        true,
                        now - 60 * 5,
                        Content::text("Parking"),
                    ),
                    message(
                        ME,
                        "self-live",
                        true,
                        now - 60 * 2,
                        Content::PhoneOnly {
                            view_once: false,
                            live_location: true,
                            once: None,
                        },
                    ),
                ];
                let mut chat = Chat::new(ME.into(), "You".into());
                chat.last_activity = now;
                chat.last = messages.last().map(|last| crate::model::LastMessage {
                    kind: last.content.preview_kind(),
                    missed_call: last.content.is_missed_call(),
                    from_me: true,
                    sender: last.sender.clone(),
                    sender_name: None,
                    summary: last.summary(),
                    full: last.content.full_summary(),
                    status: last.status,
                });
                app.chats.insert(0, chat);
                app.conversations.insert(
                    ME.into(),
                    Conversation {
                        messages,
                        complete: true,
                        requested: true,
                        phone_exhausted: true,
                        ..Default::default()
                    },
                );
                app.open_chat = Some(ME.into());
                app.typing.clear();
                app.scroll_to_bottom = true;
            }
            "typing" => {
                app.composer = (1..=9)
                    .map(|line| format!("line {line}"))
                    .collect::<Vec<_>>()
                    .join("\n");
                app.focus_composer = true;
            }
            "composer-tools" => {
                app.open_chat = Some(SAMPLES[0].id.to_owned());
                app.composer_tools_open = true;
                app.focus_composer = true;
            }
            "camera" | "camera-failed" => {
                app.open_chat = Some(SAMPLES[0].id.to_owned());
                // A stock picture stands in for the camera, as in calls.
                app.camera_chat = app.camera_target();
                app.camera = Some(if part == "camera" {
                    crate::camera::Viewfinder::showing(camera_frame())
                } else {
                    crate::camera::Viewfinder::failed("no camera is connected")
                });
            }
            "mention" => {
                let group = SAMPLES[1].id;
                app.open_chat = Some(group.to_owned());
                app.composer = "@mi".to_owned();
                app.mention_start = Some(0);
                app.mention_selected = 0;
                app.focus_composer = true;
            }
            "mention-everyone" => {
                let group = SAMPLES[1].id;
                app.open_chat = Some(group.to_owned());
                app.composer = "@".to_owned();
                app.mention_start = Some(0);
                app.mention_selected = 0;
                app.focus_composer = true;
            }
            "emoji-complete" => {
                app.composer = "hello :gri".to_owned();
                app.emoji_start = Some(6);
                app.emoji_selected = 0;
                app.focus_composer = true;
            }
            // A draft's markup styled while it is typed, markers dimmed.
            "composer-markup" => {
                app.open_chat = Some(SAMPLES[0].id.to_owned());
                app.composer = [
                    "Dinner moved to *eight*, not ~seven~ 🍝",
                    "_Bring dessert_ and the `projector`",
                    "> Who is driving?",
                    "```",
                    "north gate, 7:45",
                    "```",
                ]
                .join("\n");
                app.focus_composer = true;
            }
            // The strips above the composer: a reply, an edit, and a voice
            // message WhatsApp refused.
            "reply" => {
                app.open_chat = Some(SAMPLES[0].id.to_owned());
                app.reply_to = Some("ada-photo".into());
                app.focus_composer = true;
            }
            "group-admin-message-menu" => {
                // Tom's message in Family, which we run, sent a minute ago,
                // with its menu open: an admin may delete it for everyone.
                let id = format!("{FAMILY}-2");
                app.open_chat = Some(FAMILY.to_owned());
                if let Some(message) = app
                    .conversations
                    .get_mut(FAMILY)
                    .and_then(|conversation| conversation.message_mut(&id))
                {
                    message.timestamp = crate::util::now() - 60;
                }
                app.open_message_menu = Some(id.clone());
                app.scroll_to_bottom = false;
                app.scroll_anchor = Some(id);
            }
            "private-reply" | "private-reply-menu" | "private-reply-locked-source" => {
                let group = SAMPLES[1].id;
                app.open_chat = Some(group.into());
                if part == "private-reply-menu" {
                    app.open_message_menu = Some("group-photo".into());
                    app.scroll_to_bottom = false;
                    app.scroll_anchor = Some("group-photo".into());
                } else if part == "private-reply-locked-source" {
                    let recipient = app.conversations[group]
                        .message("group-photo")
                        .unwrap()
                        .sender
                        .clone();
                    if !app.chats.iter().any(|chat| chat.id == recipient) {
                        app.chats.push(Chat::new(
                            recipient.clone(),
                            "Private recipient fixture".into(),
                        ));
                    }
                    app.conversations.entry(recipient.clone()).or_default();
                    app.open_chat = Some(recipient);
                    app.reply_to = Some(crate::model::ReplyTarget {
                        id: "group-photo".into(),
                        chat: Some(group.into()),
                    });
                    app.chats
                        .iter_mut()
                        .find(|chat| chat.id == group)
                        .unwrap()
                        .locked = true;
                } else {
                    app.actions.push(crate::model::Action::ReplyPrivately {
                        chat: group.into(),
                        message: "group-photo".into(),
                    });
                }
            }
            "edit" => {
                let chat = SAMPLES[0].id;
                app.open_chat = Some(chat.to_owned());
                let own =
                    app.conversations.get(chat).and_then(|conversation| {
                        conversation.messages.iter().rev().find_map(|message| {
                            match &message.content {
                                Content::Text { text, .. } if message.from_me => {
                                    Some((message.id.clone(), text.clone()))
                                }
                                _ => None,
                            }
                        })
                    });
                if let Some((id, text)) = own {
                    app.composer = text;
                    app.editing = Some(id);
                }
                app.focus_composer = true;
            }
            // Reading back through the first chat, away from its end: the
            // button back to the newest message shows.
            "scrolled" => {
                let chat = SAMPLES[0].id;
                app.open_chat = Some(chat.to_owned());
                app.scroll_to_bottom = false;
                app.at_bottom = false;
                app.scroll_anchor = app
                    .conversations
                    .get(chat)
                    .and_then(|conversation| conversation.messages.get(4))
                    .map(|message| message.id.clone());
            }
            // The group photo with its reactions, and the day above it.
            "reactions" => {
                app.open_chat = Some(SAMPLES[1].id.to_owned());
                app.scroll_to_bottom = false;
                app.at_bottom = false;
                app.scroll_anchor = Some("group-photo".into());
            }
            "unsent-voice" => {
                let chat = SAMPLES[0].id;
                app.open_chat = Some(chat.to_owned());
                app.unsent_voice =
                    Some((chat.to_owned(), vec![0.0; crate::voice::RATE as usize * 6]));
            }
            // Show two simultaneous group typers.
            "typers" => {
                let group = SAMPLES[1].id;
                app.open_chat = Some(group.to_owned());
                if let Some(chat) = app.chats.iter_mut().find(|chat| chat.id == group) {
                    chat.unread = 0;
                }
                app.typing.insert(
                    group.to_owned(),
                    vec![
                        (
                            "491702222222@s.whatsapp.net".to_owned(),
                            crate::model::ChatActivity::Typing,
                            std::time::Instant::now(),
                        ),
                        (
                            "491703333333@s.whatsapp.net".to_owned(),
                            crate::model::ChatActivity::Typing,
                            std::time::Instant::now(),
                        ),
                    ],
                );
            }
            // A contact recording a voice message instead of typing.
            "voice-presence" => {
                let chat = SAMPLES[0].id;
                app.open_chat = Some(chat.to_owned());
                app.typing.insert(
                    chat.to_owned(),
                    vec![(
                        chat.to_owned(),
                        crate::model::ChatActivity::RecordingAudio,
                        std::time::Instant::now() + std::time::Duration::from_secs(3600),
                    )],
                );
            }
            // The chat list collapsed to avatars with unread badges.
            "nosidebar" | "rail" => app.sidebar_visible = false,
            // A list wide enough for the whole chip row, which scrolls out of
            // sight at the default width.
            "wide" => app.settings.sidebar_width = 560.0,
            "search" => {
                app.search = "do".into();
                let mut hits = Vec::new();
                for (chat, id) in [
                    ("120363012345678901@g.us", "group-reply"),
                    ("120363012345678901@g.us", "group-photo"),
                    ("14155550199@s.whatsapp.net", "14155550199@s.whatsapp.net-1"),
                ] {
                    if let Some(message) = app
                        .conversations
                        .get(chat)
                        .and_then(|conversation| conversation.message(id))
                    {
                        hits.push(message.clone());
                    }
                }
                hits.sort_by_key(|message| std::cmp::Reverse(message.timestamp));
                app.search_hits = hits;
            }
            "audio-types" => {
                let chat = app.open_chat.clone().unwrap_or_default();
                if let Some(conversation) = app.conversations.get_mut(&chat) {
                    let source = conversation
                        .messages
                        .iter()
                        .find(|message| message.id == "ada-voice")
                        .cloned();
                    if let Some(source) = source {
                        conversation.messages = [
                            ("audio-original", true, false, 8),
                            ("audio-file", false, false, 52),
                            ("audio-forwarded", false, true, 52),
                        ]
                        .into_iter()
                        .enumerate()
                        .map(|(index, (id, voice_note, forwarded, seconds))| {
                            let mut row = source.clone();
                            row.id = id.into();
                            row.timestamp += index as i64;
                            row.forwarded = forwarded;
                            if let Content::Audio {
                                seconds: duration,
                                voice_note: note,
                                ..
                            } = &mut row.content
                            {
                                *duration = Some(seconds);
                                *note = voice_note;
                            }
                            row
                        })
                        .collect();
                    }
                }
            }
            "voice" => {
                // Use a valid clip for playback tests.
                let tone: Vec<f32> = (0..crate::voice::RATE * 6)
                    .map(|i| {
                        let t = i as f32 / crate::voice::RATE as f32;
                        (t * 220.0 * std::f32::consts::TAU).sin() * 0.4 * (t * 1.3).sin().abs()
                    })
                    .collect();
                let path = app.dirs.media_cache_dir().join("demo-voice.ogg");
                if let Ok(bytes) = crate::voice::encode(&tone) {
                    let _ = std::fs::create_dir_all(path.parent().expect("a directory"));
                    let _ = std::fs::write(&path, bytes);
                }
                let waveform = crate::voice::waveform(&tone);
                let open = app.open_chat.clone().unwrap_or_default();
                for id in ["ada-voice", "you-voice"] {
                    if let Some(message) = app
                        .conversations
                        .get_mut(&open)
                        .and_then(|conversation| conversation.message_mut(id))
                        && let crate::model::Content::Audio {
                            media,
                            waveform: bars,
                            seconds,
                            ..
                        } = &mut message.content
                    {
                        media.path = Some(path.clone());
                        *bars = waveform.clone();
                        *seconds = Some(6);
                    }
                }
            }
            "recording" => app.recording = Some(crate::audio::Recorder::rehearsal()),
            "recording-paused" => {
                app.recording = Some(crate::audio::Recorder::paused_rehearsal());
            }
            // Shows the native image preview over the demo chat.
            "preview" => {
                // Three photos with a text between the second and the third,
                // the viewer open on the second over the chat's album.
                let chat = app.open_chat.clone().expect("demo chat");
                let (sample, _) = sample_files(app);
                let now = crate::util::now();
                let mut rows = (0..3)
                    .map(|index| {
                        let copy = app
                            .dirs
                            .media_cache_dir()
                            .join(format!("demo-preview-{index}.jpg"));
                        let _ = std::fs::copy(&sample, &copy);
                        let size = std::fs::metadata(&copy).map_or(0, |meta| meta.len());
                        let mut attachment = media("image/jpeg", size, Some(900), Some(1200));
                        attachment.path = Some(copy);
                        message(
                            &chat,
                            &format!("preview-{index}"),
                            false,
                            now + index as i64 * 2,
                            Content::Image {
                                motion: None,
                                caption: None,
                                media: attachment,
                            },
                        )
                    })
                    .collect::<Vec<_>>();
                rows.insert(
                    2,
                    message(
                        &chat,
                        "preview-text",
                        false,
                        now + 3,
                        Content::text("One more photo below."),
                    ),
                );
                let selected = rows[1].content.media().unwrap().path.clone();
                app.viewer_media = rows
                    .iter()
                    .flat_map(crate::model::MediaItem::of_message)
                    .collect();
                app.conversations.get_mut(&chat).unwrap().messages = rows;
                app.viewer_media_chat = Some(chat.clone());
                app.image_preview = Some(crate::image_preview::PreviewState::new(
                    selected,
                    chat,
                    "preview-1".to_owned(),
                ));
            }
            "compose-emoji" => {
                app.composer = "Andiamo 😊 con due 👍🏽 e poi testo normale".to_owned();
            }
            "message-keys" | "message-key-menu" => {
                app.actions.push(crate::model::Action::FocusMessages);
                if part == "message-key-menu"
                    && let Some(message) = app
                        .open_chat
                        .as_ref()
                        .and_then(|chat| app.conversations.get(chat)?.messages.last())
                {
                    app.actions
                        .push(crate::model::Action::OpenMessageMenu(message.id.clone()));
                }
            }
            "large-paste" => {
                app.stage(crate::app::Pending::Picture {
                    width: 2048,
                    height: 1024,
                    rgba: std::sync::Arc::new([48, 140, 180, 255].repeat(2048 * 1024)),
                    texture: None,
                });
            }
            "attachment-draft-away" | "attachment-draft-return" => {
                apply_flags(app, Some("staged"));
                app.actions
                    .push(crate::model::Action::OpenChat(SAMPLES[1].id.into()));
                if part == "attachment-draft-return" {
                    app.actions
                        .push(crate::model::Action::OpenChat(SAMPLES[0].id.into()));
                }
            }
            "staged" => {
                let (photo, _) = sample_files(app);
                let side = 48usize;
                let rgba: Vec<u8> = (0..side * side)
                    .flat_map(|index| {
                        let x = (index % side) as u8;
                        let y = (index / side) as u8;
                        [x * 5, 120, 255 - y * 5, 255]
                    })
                    .collect();
                app.stage(crate::app::Pending::Picture {
                    width: side,
                    height: side,
                    rgba: std::sync::Arc::new(rgba),
                    texture: None,
                });
                app.stage(crate::app::Pending::File(photo.clone()));
                // The same picture staged to go as a document shows as a file.
                app.stage(crate::app::Pending::Document(photo));
                app.stage(crate::app::Pending::File("/tmp/notes.pdf".into()));
                app.composer = "Look at these".into();
            }
            // Opens the cropper on a sample picture. The demo has no worker
            // to read a picture's size, so it is read here instead.
            "crop" => {
                let (photo, _) = sample_files(app);
                let (width, height) = image::image_dimensions(&photo).unwrap_or((4, 3));
                // The photo is named by the strip, so another page having
                // staged pictures already cannot point this at the wrong one.
                let target = app.stage(crate::app::Pending::File(photo.clone()));
                app.picture_edit = Some(crate::model::PictureEdit::new(
                    target,
                    crate::model::PictureSource::File(photo),
                    width,
                    height,
                ));
                app.picture_brush.tool = crate::model::PictureTool::Crop;
            }
            "picture-marks" => {
                let (photo, _) = sample_files(app);
                let (width, height) = image::image_dimensions(&photo).unwrap_or((4, 3));
                let target = app.stage(crate::app::Pending::File(photo.clone()));
                let mut edit = crate::model::PictureEdit::new(
                    target,
                    crate::model::PictureSource::File(photo),
                    width,
                    height,
                );
                edit.marks = picture_marks(width as f32, height as f32);
                app.picture_edit = Some(edit);
                app.picture_brush = crate::model::Brush {
                    tool: crate::model::PictureTool::Highlighter,
                    ink: crate::model::Ink::Yellow,
                    thickness: crate::model::Thickness::Thick,
                };
            }
            // Beside a page that opens the editor, picks what it draws with.
            "tool-pen" => app.picture_brush.tool = crate::model::PictureTool::Pen,
            "tool-arrow" => app.picture_brush.tool = crate::model::PictureTool::Arrow,
            "tool-rectangle" => app.picture_brush.tool = crate::model::PictureTool::Rectangle,
            "picture-pixelate" => {
                let (width, height) = (720u32, 420u32);
                let rgba = print_screenshot(width, height);
                let target = app.stage(crate::app::Pending::Picture {
                    width: width as usize,
                    height: height as usize,
                    rgba: std::sync::Arc::new(rgba.clone()),
                    texture: None,
                });
                let mut edit = crate::model::PictureEdit::new(
                    target,
                    crate::model::PictureSource::Pasted(std::sync::Arc::new(rgba)),
                    width,
                    height,
                );
                edit.marks = vec![crate::model::Mark::Pixelate {
                    from: [40.0, 130.0],
                    to: [520.0, 190.0],
                }];
                app.picture_edit = Some(edit);
                app.picture_brush.tool = crate::model::PictureTool::Pixelate;
            }
            "archived" => app.show_archived = true,
            "labels" | "label-chips" => labels_sample(app),
            "label-filter" => {
                labels_sample(app);
                app.label_filter = Some("label-work".into());
            }
            "labels-dialog" => {
                labels_sample(app);
                app.dialog = Some(Dialog::Labels);
            }
            // The Communities tab: the list alone, a community's overview
            // beside it, and one of its groups open beside it.
            "communities" | "communities-list" | "communities-chat" => {
                communities_sample(app);
                app.page = Page::Communities;
                app.open_chat = None;
                match part {
                    "communities" => {
                        app.selected_community = Some(COMMUNITY.into());
                    }
                    "communities-chat" => app.open_chat = Some(SAMPLES[1].id.to_owned()),
                    _ => {}
                }
            }
            // A community's group in the chat list and open, with its info
            // panel (`community-chat`) or without (`community-badges`).
            "community-chat" | "community-badges" => {
                communities_sample(app);
                app.page = Page::Chats;
                app.open_chat = Some(SAMPLES[1].id.to_owned());
                if part == "community-chat" {
                    info_sample(app, SAMPLES[1].id, InfoView::Overview);
                }
            }
            "chat-search" => chat_search_sample(app, "engine"),
            // Right-to-left previews with emoji.
            "chat-search-rtl" => chat_search_sample(app, "שלום"),
            // A list cut at its limit, with the button that lists more.
            "chat-search-more" => {
                chat_search_sample(app, "engine");
                app.chat_search_truncated = true;
            }
            // The same pane with the day filter open.
            "chat-search-day" => {
                chat_search_sample(app, "engine");
                app.chat_search_day = app
                    .chat_search_hits
                    .first()
                    .and_then(|hit| crate::util::day_key(hit.timestamp));
                if let Some(day) = app.chat_search_day {
                    app.chat_search_month = day;
                    app.chat_search_hits
                        .retain(|hit| crate::util::day_key(hit.timestamp) == Some(day));
                }
                app.chat_search_calendar = true;
            }
            "unread" => app.chat_filter = crate::model::ChatFilter::Unread,
            "private" => app.chat_filter = crate::model::ChatFilter::Private,
            "favorites" => app.chat_filter = crate::model::ChatFilter::Favorites,
            "groups" => app.chat_filter = crate::model::ChatFilter::Groups,
            "picker" => app.picker = Some(crate::model::PickerTab::Emoji),
            "picker-tone" | "picker-tone-mixed" => {
                app.picker = Some(crate::model::PickerTab::Emoji);
                app.emoji_tone_target = Some(
                    if part == "picker-tone-mixed" {
                        "🤝"
                    } else {
                        "👍"
                    }
                    .into(),
                );
                app.settings.recent_emoji =
                    vec!["👍".into(), "🙌".into(), "🙏".into(), "🤝".into()];
            }
            "stickers" => sticker_sample(app, crate::model::StickerShelf::Recent, ""),
            "sticker-favorites" => sticker_sample(app, crate::model::StickerShelf::Favorites, ""),
            "sticker-received" => sticker_sample(app, crate::model::StickerShelf::Received, ""),
            "sticker-pack" => {
                let pack =
                    crate::model::StickerShelf::Pack(app.dirs.media_cache_dir().join("Ducks"));
                sticker_sample(app, pack, "")
            }
            "sticker-search" => sticker_sample(app, crate::model::StickerShelf::Recent, "laugh"),
            "sticker-animated" => animated_sticker_sample(app),
            "sticker-add" => sticker_sample(app, crate::model::StickerShelf::Add, ""),
            // A received sticker shown large, not yet a favorite.
            "sticker-view" => {
                sticker_sample(app, crate::model::StickerShelf::Recent, "");
                app.picker = None;
                app.sticker_view = app
                    .stickers_received
                    .first()
                    .map(|path| crate::image_preview::StickerPreview::new(path.clone()));
            }
            "sticker-maker" => {
                let (photo, _) = sample_files(app);
                let crop = crate::model::StickerCrop::centered(900, 1200).resized(620, 900, 1200);
                app.sticker_draft = Some(crate::model::StickerDraft {
                    source: photo,
                    width: 900,
                    height: 1200,
                    transparent: false,
                    crop: crop.moved(0, 130, 900, 1200),
                    keep_transparent: false,
                    emojis: "🌅 🌊".into(),
                });
                app.dialog = Some(Dialog::StickerMaker);
            }
            "sticker-pack-message" | "sticker-pack-view" => {
                shared_pack_sample(app, part == "sticker-pack-view")
            }
            "gifs" | "gifs-more" => {
                app.gif_next_offset = (part == "gifs-more").then_some(24);
                app.picker = Some(crate::model::PickerTab::Gifs);
                app.settings.giphy_key = "demo".into();
                let (still, animated) = sample_files(app);
                app.gif_results = (0..6)
                    .map(|index| crate::model::Gif {
                        id: format!("demo{index}"),
                        still: Some(still.clone()),
                        animated: Some(animated.clone()),
                        animated_source: None,
                        mp4: String::new(),
                        width: 200,
                        height: if index % 2 == 0 { 150 } else { 200 },
                    })
                    .collect();
            }
            // Show the rejected GIPHY key state.
            "gifs-badkey" => {
                app.picker = Some(crate::model::PickerTab::Gifs);
                app.settings.giphy_key = "demo".into();
                app.gif_error = Some(crate::model::GifError {
                    message: "GIPHY rejected the API key (error 401).".into(),
                    bad_key: true,
                });
            }
            // With "voice": the menu of a playable voice message, which
            // lists every playback speed.
            "voice-menu" => app.open_message_menu = Some("ada-voice".into()),
            "sticker-uploading-menu" => {
                if let Some(chat) = app.conversations.get_mut(SAMPLES[0].id)
                    && let Some(at) = chat.messages.iter().position(|row| row.id == "ada-sticker")
                {
                    chat.messages.truncate(at + 1);
                    chat.messages[at].status = Delivery::Pending;
                }
                app.open_message_menu = Some("ada-sticker".into());
            }
            "react-menu" => {
                app.open_message_menu = Some("ada-link".into());
                if let Some(row) = app
                    .conversations
                    .get_mut(SAMPLES[0].id)
                    .and_then(|conversation| conversation.message_mut("ada-link"))
                {
                    row.delivered_at = Some(row.timestamp);
                    row.read_at = Some(row.timestamp + 60 * 60 * 7);
                }
            }
            "starred" => starred_sample(app, None),
            "star-menu" => starred_sample(app, Some("ada-link")),
            "react-picker" => {
                let chat = SAMPLES[0].id.to_owned();
                app.reaction_target = Some((chat, "ada-link".into()));
                app.reaction_beside_menu = true;
                app.scroll_to_bottom = false;
                app.scroll_anchor = Some("ada-link".into());
                app.picker_focus = true;
                app.settings.recent_emoji = vec![
                    "👍".into(),
                    "❤️".into(),
                    "😂".into(),
                    "🦀".into(),
                    "🎉".into(),
                    "🔥".into(),
                ];
                app.settings.reaction_emoji = app
                    .settings
                    .recent_emoji
                    .iter()
                    .map(|emoji| (emoji.clone(), 1))
                    .collect();
            }
            "react-picker-empty" => {
                let chat = SAMPLES[0].id.to_owned();
                app.reaction_target = Some((chat, "ada-link".into()));
                app.reaction_beside_menu = true;
                app.scroll_to_bottom = false;
                app.scroll_anchor = Some("ada-link".into());
                app.picker_focus = true;
                app.settings.recent_emoji.clear();
            }
            "react-custom" => {
                if let Some(row) = app
                    .conversations
                    .get_mut(SAMPLES[0].id)
                    .and_then(|conversation| conversation.message_mut("ada-link"))
                {
                    row.reactions.retain(|reaction| !reaction.from_me);
                    row.reactions.push(crate::model::Reaction {
                        sender: ME.into(),
                        from_me: true,
                        emoji: "🦀".into(),
                    });
                }
            }
            "react-other" => {
                let group = SAMPLES[1].id;
                app.open_chat = Some(group.to_owned());
                if let Some(chat) = app.chats.iter_mut().find(|chat| chat.id == group) {
                    chat.unread = 0;
                }
                app.scroll_to_bottom = true;
            }
            other => {
                if app.chat(other).is_some() {
                    app.open_chat = Some(other.to_owned());
                    if let Some(chat) = app.chats.iter_mut().find(|chat| chat.id == other) {
                        chat.unread = 0;
                    }
                } else {
                    log::warn!("unknown demo page {other}");
                }
            }
        }
    }
}

const PHONE_MENU_SAMPLE: &str = "Call +1 (555) 010-2040 to arrange the pickup.";

fn phone_menu_sample(app: &mut App) {
    let Some(row) = app
        .conversations
        .get_mut(SAMPLES[0].id)
        .and_then(|conversation| conversation.message_mut("ada-link"))
    else {
        return;
    };
    row.content = Content::text(PHONE_MENU_SAMPLE);
    row.from_me = false;
    app.open_chat = Some(SAMPLES[0].id.into());
    app.scroll_to_bottom = true;
}

pub fn phone_menu_popup_id() -> egui::Id {
    let start = PHONE_MENU_SAMPLE.find('+').unwrap();
    let end = start + "+1 (555) 010-2040".len();
    crate::ui::conversation::bubble_id(SAMPLES[0].id, "ada-link")
        .with(("phone-link", start, end, 0usize))
        .with("popup")
}

/// Three pinned messages in the first sample chat: their lines under the
/// header, their marks on the bubbles, and the notice each pin leaves in the
/// transcript. Plain text, a long line that gets cut, and emoji, so one
/// capture covers all three.
fn pin_sample(app: &mut App) {
    let chat = SAMPLES[0].id;
    let now = crate::util::now();
    // Each pin is made just after the message it names, and the list is handed
    // over newest first, the way `chat_pins` reads it. The notices then belong
    // one above each pinned message, rather than all at the end of the
    // transcript, which is what the ordering bug looked like.
    let sample = [
        (
            "ada-link",
            "btw I made my own Spotify app from scratch! https://spotifast.rocks/",
            2,
        ),
        ("ada-reply", "Listened, agreed on all three points.", 2),
        ("ada-emoji", "😂🎉", 2),
    ];
    let mut rows = Vec::new();
    for (id, text, after) in sample {
        let sent_at = app
            .conversations
            .get(chat)
            .and_then(|conversation| conversation.message(id))
            .map_or(now, |message| message.timestamp);
        app.pins.entry(chat.into()).or_default().insert(id.into());
        rows.push(crate::archive::Pinned {
            chat: chat.into(),
            id: id.into(),
            pinned_at: sent_at + after,
            expires_at: sent_at + 7 * 24 * 60 * 60,
            text: text.into(),
            from_me: true,
            sent_at,
            pinner: crate::archive::Pinner {
                by_me: true,
                sender: String::new(),
            },
        });
    }
    app.chat_pins.insert(chat.into(), rows);
}

fn unlink(app: &mut App) {
    app.chats.clear();
    app.conversations.clear();
    app.open_chat = None;
    app.me = None;
}

fn sample_qr() -> String {
    "2@P0wCq0m3R7bC5w8kJgyEUvE8g4mR6qJ1u5o0dQ+K0nH1Lf6xw1GZrJH9fdQmKX3xJfN0oT2XQ5YV8W2v4u7aV1I=,\
     Q9Y8x7W6v5U4t3S2r1Q0p9O8n7M6l5K4j3I2h1G0f9E8d7C6b5A4z3Y2x1W0=,K8j7H6g5F4d3S2a1Q0w9E8r7T6y5U4i3O2p1L0k9J8h7G6f5D4s3A2z1X0c9V8=,\
     v7B6n5M4k3J2h1G0f9D8s7A6z5X4c3V2b1N0m9L8k7J6h5G4f3D2s1A0q9W8e7R6="
        .to_owned()
}

/// Names of all sample chats.
pub fn sample_ids() -> Vec<&'static str> {
    SAMPLES.iter().map(|sample| sample.id).collect()
}

/// Puts a synthetic call on screen, for the call previews and their layout test.
///
/// Demo mode has no engine, no peer, and no camera, so the surface is handed the same snapshot a
/// real call publishes, filled in by hand: an invented call id, one of the sample chats, and a
/// picture that is plainly a test pattern rather than anybody's room. `incoming` is the call
/// waiting to be accepted; otherwise the call is one that has been up for a few minutes.
/// Calls across the sample chats: answered, missed, declined and unanswered,
/// voice and video, one in a group.
fn call_entries(now: i64) -> Vec<Message> {
    use crate::model::CallStatus;
    let call = |chat: &str, id: &str, from_me: bool, minutes: i64, video, status, duration| {
        message(
            chat,
            &format!("{}{id}", crate::model::CALL_ENTRY_PREFIX),
            from_me,
            now - minutes * 60,
            Content::Call {
                video,
                status,
                duration,
                group: false,
            },
        )
    };
    let mut entries = vec![
        call(
            SAMPLES[0].id,
            "ada-1",
            false,
            1,
            false,
            CallStatus::Missed,
            0,
        ),
        // Two missed calls in a row fold into one history row.
        call(
            SAMPLES[0].id,
            "ada-1b",
            false,
            3,
            false,
            CallStatus::Missed,
            0,
        ),
        call(
            SAMPLES[0].id,
            "ada-2",
            true,
            5,
            true,
            CallStatus::Answered,
            754,
        ),
        call(
            SAMPLES[0].id,
            "ada-3",
            false,
            70,
            false,
            CallStatus::Answered,
            221,
        ),
        call(
            SAMPLES[2].id,
            "grace",
            true,
            300,
            false,
            CallStatus::NoAnswer,
            0,
        ),
        call(
            SAMPLES[3].id,
            "katherine",
            false,
            1500,
            true,
            CallStatus::Declined,
            0,
        ),
        call(
            SAMPLES[5].id,
            "margaret",
            true,
            3000,
            false,
            CallStatus::Answered,
            3725,
        ),
    ];
    let mut group = call(
        SAMPLES[1].id,
        "group",
        false,
        600,
        true,
        CallStatus::Missed,
        0,
    );
    group.sender = SAMPLES[2].id.to_owned();
    if let Content::Call { group, .. } = &mut group.content {
        *group = true;
    }
    entries.push(group);
    for entry in &mut entries {
        entry.status = Delivery::None;
    }
    entries
}

/// The microphones, speakers and cameras the device pickers offer in the demo.
fn sample_devices() -> crate::calls::DeviceList {
    crate::calls::DeviceList {
        microphones: vec![
            crate::calls::AudioDevice {
                id: "studio-mic".into(),
                label: "Studio Microphone".into(),
            },
            crate::calls::AudioDevice {
                id: "laptop-mic".into(),
                label: "Built-in Microphone".into(),
            },
        ],
        speakers: vec![crate::calls::AudioDevice {
            id: "desk-speakers".into(),
            label: "Desk Speakers".into(),
        }],
        cameras: vec![crate::calls::CameraDevice {
            id: "0".into(),
            label: "Integrated Camera".into(),
        }],
    }
}

pub fn call_sample(app: &mut App, incoming: bool, video: bool) {
    let chat = SAMPLES[0].id;
    app.call = Some(CallUpdate {
        generation: 1,
        chat: chat.to_owned(),
        direction: if incoming {
            CallDirection::Incoming
        } else {
            CallDirection::Outgoing
        },
        video,
        phase: if incoming {
            CallPhase::Incoming
        } else {
            CallPhase::Active
        },
        // A call already up for three minutes and forty-one seconds, so the previews show the
        // duration the way a real one counts it.
        started: (!incoming)
            .then(|| std::time::Instant::now() - std::time::Duration::from_secs(221)),
        muted: false,
        camera_on: video,
        speaker_muted: false,
        remote_video: video && !incoming,
        video_requested: false,
        outcome: None,
        peer_audio: None,
        lost_devices: Vec::new(),
        microphone: None,
        speaker: None,
        camera: None,
        group: None,
    });
    app.call_account = Some(app.account().id.clone());
    // A call that is up is shown in its own window; one that rings, on the card.
    app.call_windowed = (!incoming).then_some(1);
    if video && !incoming {
        app.call_remote_frame = Some(std::sync::Arc::new(stock_frame(
            [18, 32, 64],
            [4, 8, 16],
            true,
            720,
        )));
        app.call_local_frame = Some(std::sync::Arc::new(stock_frame(
            [240, 140, 60],
            [40, 30, 80],
            false,
            320,
        )));
    }
}

/// A call in the Rust Berlin group, started by Jonas: Mira, Tom and Ada are
/// on it, and Grace was asked and has not joined.
pub fn group_call_sample(app: &mut App, incoming: bool, video: bool) {
    call_sample(app, incoming, video);
    let roster = [
        ("491701111111@s.whatsapp.net", true),
        ("491702222222@s.whatsapp.net", true),
        ("491703333333@s.whatsapp.net", true),
        (SAMPLES[0].id, true),
        (SAMPLES[2].id, false),
    ];
    // Who sends a picture on a video call, and which stand-in it is.
    let cameras = [
        (roster[0].0, ([200, 150, 80], [60, 40, 90])),
        (roster[1].0, ([70, 110, 190], [20, 20, 50])),
        (roster[3].0, ([230, 110, 90], [40, 30, 60])),
    ];
    let sending = |id: &str| video && cameras.iter().any(|(camera, _)| *camera == id);
    if let Some(call) = app.call.as_mut() {
        call.chat = SAMPLES[1].id.to_owned();
        call.remote_video = false;
        call.group = Some(crate::calls::GroupCall {
            link: false,
            caller: Some(roster[0].0.to_owned()),
            participants: roster
                .iter()
                .map(|(id, joined)| crate::calls::Participant {
                    id: (*id).to_owned(),
                    joined: *joined,
                    video: sending(id),
                })
                .collect(),
        });
    }
    app.call_remote_frame = None;
    if video && !incoming {
        for (id, (top, bottom)) in cameras {
            app.call_member_frames.insert(
                id.to_owned(),
                std::sync::Arc::new(stock_frame(top, bottom, false, 360)),
            );
        }
    }
}

/// A gradient as a video frame `height` tall, in portrait or landscape: the
/// demo's stand-in for a camera, with no person a real call could show. The
/// fork has no stock photos, so the frame is drawn from two colors.
fn stock_frame(top: [u8; 3], bottom: [u8; 3], portrait: bool, height: u32) -> egui::ColorImage {
    let height = height as usize;
    let width = if portrait {
        height * 3 / 4
    } else {
        height * 3 / 2
    };
    let mut pixels = Vec::with_capacity(width * height);
    for y in 0..height {
        let t = y as f32 / height.max(1) as f32;
        let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
        let color = egui::Color32::from_rgb(
            mix(top[0], bottom[0]),
            mix(top[1], bottom[1]),
            mix(top[2], bottom[2]),
        );
        pixels.extend(std::iter::repeat_n(color, width));
    }
    egui::ColorImage::new([width, height], pixels)
}

/// What the camera shows in the demo and in tests: a drawn frame, never a
/// real camera.
pub fn camera_frame() -> egui::ColorImage {
    stock_frame([40, 60, 90], [200, 120, 80], false, 720)
}

/// Synthetic call records for the Calls view and the transcript entries.
///
#[allow(dead_code)]
fn contacts_by_id(app: &App) -> HashMap<&str, &Contact> {
    app.contacts
        .iter()
        .map(|(id, contact)| (id.as_str(), contact))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::AppDirs;
    use crate::settings::Settings;

    pub(super) fn app() -> App {
        let root = std::env::temp_dir().join(format!(
            "zapfast-demo-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let (mut app, _events) = App::headless(AppDirs::under(&root), Settings::default());
        populate(&mut app);
        app
    }

    /// Lays out several frames without a display to catch view panics.
    pub(super) fn render(app: &mut App, ctx: &egui::Context) {
        for _ in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 780.0),
                )),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            });
            // Headless tests must apply font-atlas updates themselves.
            output.textures_delta.clear();
        }
    }

    /// One frame of `render`'s window with these events, and what it asked of
    /// the system.
    pub(super) fn render_events(
        app: &mut App,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1180.0, 780.0),
            )),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            app.background_frame(&ctx);
            app.frame_ui(ui);
        });
        output.textures_delta.clear();
        output
    }

    /// Paging up to the top of the loaded history and receiving the older
    /// page lands the view on the seam with the page below, not in the middle
    /// of the new one: the rows' remembered rects from before the page came
    /// must not aim the scroll.
    #[test]
    fn an_older_page_lands_the_view_at_the_seam() {
        let root = std::env::temp_dir().join(format!("zapfast-seam-{}", std::process::id()));
        let (mut app, events) = App::headless(AppDirs::under(&root), Settings::default());
        populate(&mut app);
        let chat = SAMPLES[0].id;
        let page = |from: usize, to: usize| -> Vec<Message> {
            (from..to)
                .map(|index| {
                    let words = "word ".repeat(3 + (index * 7) % 60);
                    message(
                        chat,
                        &format!("m-{index:04}"),
                        false,
                        1_600_000_000 + index as i64 * 600,
                        Content::text(format!("{index} {words}")),
                    )
                })
                .collect()
        };
        let conversation = app.conversations.get_mut(chat).unwrap();
        conversation.messages = page(200, 300);
        conversation.complete = false;
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let run = |app: &mut App, events: Vec<egui::Event>| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 780.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
        };
        let page_up = vec![egui::Event::Key {
            key: egui::Key::PageUp,
            physical_key: Some(egui::Key::PageUp),
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }];
        for _ in 0..4 {
            run(&mut app, vec![]);
        }
        for _ in 0..400 {
            run(&mut app, page_up.clone());
            if app.conversations[chat].loading_older {
                break;
            }
        }
        assert!(
            app.conversations[chat].loading_older,
            "paging up asked for more"
        );
        assert_eq!(app.scroll_anchor.as_deref(), Some("m-0200"));
        // The last page-up has finished by the time the page comes.
        for _ in 0..40 {
            run(&mut app, vec![]);
        }
        events
            .send(crate::backend::Event::Messages {
                chat: chat.to_owned(),
                messages: page(100, 200),
                older: true,
                complete: false,
            })
            .unwrap();
        app.handle_events();
        for _ in 0..4 {
            run(&mut app, vec![]);
        }
        let top = |id: &str| {
            ctx.data(|data| {
                data.get_temp::<egui::Rect>(
                    crate::ui::conversation::bubble_id(chat, id).with("body"),
                )
            })
            .map(|rect| rect.top())
        };
        // The message the reader was looking at first is where it was, at the
        // top of the view, and the new page is just above it.
        let seam = top("m-0200").expect("the seam is in view");
        assert!(
            (0.0..150.0).contains(&seam),
            "the seam is at the top: {seam}"
        );
        let on_screen = |id: &str| top(id).is_some();
        assert!(!on_screen("m-0150"), "the middle of the new page is not");
    }

    /// Two contacts typing in the open group keep the window drawing about
    /// 30 times a second, and only about ten while a screen reader is
    /// attached: at the display's rate its thread could not answer the
    /// reader's window messages in time.
    #[test]
    fn a_contact_typing_steps_the_window_only_with_a_screen_reader() {
        let run = |reader: bool| {
            let mut app = app();
            apply_flags(&mut app, Some("typers"));
            let ctx = egui::Context::default();
            app.attach(&ctx);
            if reader {
                ctx.enable_accesskit();
            }
            let mut delay = std::time::Duration::MAX;
            // Avatars and media load on threads that ask for a frame when
            // they finish; measure once three frames in a row had none
            // pending.
            let mut settled = 0;
            for frame in 0..400 {
                if ctx.has_pending_images() {
                    settled = 0;
                    std::thread::sleep(std::time::Duration::from_millis(10));
                } else {
                    settled += 1;
                }
                if frame >= 8 && settled > 3 {
                    break;
                }
                let input = egui::RawInput {
                    time: Some(10.0 + f64::from(frame) * 0.1),
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 780.0),
                    )),
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                });
                output.textures_delta.clear();
                delay = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
            }
            (delay, ctx.repaint_causes())
        };
        let from_the_dots = |causes: &[egui::RepaintCause]| {
            causes
                .iter()
                .any(|cause| cause.file.ends_with("conversation.rs"))
        };
        let (plain, causes) = run(false);
        assert!(
            plain.abs_diff(crate::motion::LOOP_FRAME) < std::time::Duration::from_millis(1),
            "{plain:?}: {causes:?}"
        );
        assert!(from_the_dots(&causes), "{causes:?}");
        let (stepped, causes) = run(true);
        assert!(
            stepped > std::time::Duration::from_millis(75) && stepped <= crate::motion::STEP,
            "{stepped:?}: {causes:?}"
        );
        assert!(from_the_dots(&causes), "{causes:?}");
    }

    /// A sent message moves its chat up, and a chat list within a row of the
    /// top follows it there; a list scrolled further down keeps its place.
    #[test]
    fn sending_a_message_scrolls_the_chat_list_back_to_the_top_only_from_near_it() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let offset = || {
            ctx.data(|data| data.get_temp::<f32>(crate::ui::chats::list_offset_id()))
                .expect("the chat list was drawn")
        };
        // Short enough that the sample chats do not all fit.
        let render = |app: &mut App| {
            for _ in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 420.0),
                    )),
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                });
                output.textures_delta.clear();
            }
        };
        let send = |app: &mut App| {
            let last = app.visible_chats().last().map(|chat| chat.id.clone());
            app.actions.push(crate::model::Action::SendText {
                chat: last.expect("sample chats"),
                text: "Fixture".into(),
                quoting: None,
            });
            render(app);
        };
        let last = app.visible_chats().last().map(|chat| chat.id.clone());
        app.scroll_chat_into_view = last;
        render(&mut app);
        let far = offset();
        assert!(far > crate::theme::ROW_HEIGHT, "the list starts far down");
        send(&mut app);
        assert_eq!(offset(), far, "a reader far down keeps their place");

        let near = crate::theme::ROW_HEIGHT / 2.0;
        let id = ctx
            .data(|data| data.get_temp::<egui::Id>(crate::ui::chats::list_offset_id().with("id")))
            .expect("the chat list was drawn");
        crate::ui::widgets::scroll_offset_later(&ctx, id, egui::vec2(0.0, near));
        render(&mut app);
        assert_eq!(offset(), near, "the list is just below the top");
        send(&mut app);
        assert_eq!(offset(), 0.0, "the list is back at the top");
    }

    /// A clicked notification lands on the message it announced and keeps it
    /// in view, even with the unread divider far above it.
    #[test]
    fn an_opened_message_stays_in_view_below_a_distant_unread_divider() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = SAMPLES[0].id;
        let conversation = app.conversations.get_mut(chat).unwrap();
        let mut template = conversation.messages.last().unwrap().clone();
        template.from_me = false;
        for n in 0..40 {
            let mut row = template.clone();
            row.id = format!("unread-{n}");
            row.timestamp = template.timestamp + 1 + n;
            row.content = crate::model::Content::text(format!("Unread line {n}"));
            conversation.messages.push(row);
        }
        let mut announced = template.clone();
        announced.id = "announced".into();
        announced.timestamp = template.timestamp + 100;
        announced.content = crate::model::Content::text("The announced message");
        conversation.messages.push(announced);
        app.chats
            .iter_mut()
            .find(|row| row.id == chat)
            .unwrap()
            .unread = 41;
        app.open_chat = None;

        app.actions.push(crate::model::Action::OpenMessage {
            chat: chat.into(),
            message: "announced".into(),
        });
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let shapes = frame_sized(&mut app, &ctx, 780.0, Vec::new());
        let visible = shapes.iter().any(|clipped| {
            matches!(&clipped.shape, egui::Shape::Text(text)
                if text.galley.text().contains("The announced message")
                    && clipped.clip_rect.contains(text.pos + egui::vec2(1.0, 1.0)))
        });
        assert!(visible, "the announced message is on screen");
    }

    /// Paints the self-chat through the real bubble path and checks what reaches
    /// the screen: every row in bidi order, brackets mirrored, the message
    /// flush right, and the time on its own row at the bottom right.
    #[test]
    fn rtl_self_chat_bubbles_render_like_whatsapp() {
        fn collect(
            shape: &egui::Shape,
            out: &mut Vec<(egui::Pos2, std::sync::Arc<egui::Galley>)>,
            images: &mut Vec<egui::Rect>,
        ) {
            match shape {
                egui::Shape::Text(text) => out.push((text.pos, text.galley.clone())),
                egui::Shape::Mesh(mesh) if mesh.texture_id != egui::TextureId::default() => {
                    images.push(mesh.calc_bounds());
                }
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        collect(shape, out, images);
                    }
                }
                _ => {}
            }
        }
        let mut app = app();
        apply_flags(&mut app, Some("rtl-self"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let shapes = frame_sized(&mut app, &ctx, 780.0, Vec::new());
        let mut texts = Vec::new();
        let mut images = Vec::new();
        for shape in &shapes {
            collect(&shape.shape, &mut texts, &mut images);
        }
        let atlas = ctx.fonts(|fonts| fonts.image());
        let clocks: Vec<String> = app.conversations[ME]
            .messages
            .iter()
            .map(|message| crate::util::clock(message.timestamp))
            .collect();
        assert_ne!(clocks[0], clocks[1], "each bubble has its own time");
        for (first_line, clock) in [
            ("בדיקת RTL בלבד\n", &clocks[0]),
            ("שלום!\n", &clocks[1]),
            ("إلى السطر التالي\n", &clocks[2]),
        ] {
            let (pos, body) = texts
                .iter()
                .find(|(_, galley)| galley.text().starts_with(first_line))
                .unwrap_or_else(|| panic!("painted body starting {first_line:?}"));
            crate::bidi::assert_rows_follow_uba(body, &atlas);
            crate::bidi::assert_right_aligned(body);
            let body_right = body
                .rows
                .iter()
                .flat_map(|placed| {
                    placed
                        .row
                        .glyphs
                        .iter()
                        .map(move |glyph| pos.x + placed.pos.x + glyph.max_x())
                })
                .fold(f32::NEG_INFINITY, f32::max);
            let body_bottom = pos.y + body.rows.last().expect("rows").rect().max.y;
            let (time_pos, time) = texts
                .iter()
                .find(|(_, galley)| galley.text() == clock.as_str())
                .unwrap_or_else(|| panic!("painted time {clock}"));
            assert!(
                time_pos.y >= body_bottom - 0.5,
                "time at {} overlaps the last row ending at {body_bottom}",
                time_pos.y
            );
            let gap = body_right - (time_pos.x + time.size().x);
            assert!(
                (0.0..40.0).contains(&gap),
                "time should end beside the ticks at the right edge, {gap} short of it"
            );
            let body_rect = body
                .rows
                .iter()
                .map(|placed| placed.rect().translate(pos.to_vec2()))
                .reduce(|a, b| a.union(b))
                .expect("rows");
            let row_height = body.rows[0].row.size.y;
            // A picture may overhang its row: Apple's cell, transparent above
            // and below the emoji, and Segoe UI Emoji's narrower families,
            // drawn at their full height, reach up to a tenth of a row past it.
            let overhang = row_height * 0.1;
            // Only images inside the text are emoji; a wallpaper tile behind
            // the bubble can have its centre there too.
            let emoji: Vec<&egui::Rect> = images
                .iter()
                .filter(|image| {
                    body_rect
                        .expand2(egui::vec2(1.0, overhang))
                        .contains_rect(**image)
                })
                .collect();
            let placeholders = body.text().matches(crate::emoji::PLACEHOLDER).count();
            if crate::emoji::available() {
                assert_eq!(emoji.len(), placeholders, "one bitmap per emoji");
            }
            for image in &emoji {
                assert!(
                    image.width().max(image.height()) >= row_height,
                    "emoji {image:?} shrank below the row height {row_height}"
                );
            }
            for placed in &body.rows {
                for glyph in &placed.row.glyphs {
                    if glyph.uv_rect.is_nothing()
                        || glyph.chr.is_whitespace()
                        || glyph.chr == crate::emoji::PLACEHOLDER
                    {
                        continue;
                    }
                    let ink = egui::Rect::from_min_size(
                        *pos + placed.pos.to_vec2() + egui::vec2(glyph.pos.x, 0.0),
                        egui::vec2(glyph.advance_width, placed.row.size.y),
                    );
                    for image in &emoji {
                        // Only a sideways overlap in the same line counts.
                        assert!(
                            !image.shrink2(egui::vec2(0.5, overhang)).intersects(ink),
                            "emoji at {image:?} overlaps {:?} at {ink:?}",
                            glyph.chr
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn interactive_text_participates_in_selection_and_transcripts() {
        let mut app = app();
        apply_flags(&mut app, Some("interactive"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let rows = app.copy_rows.lock().unwrap();
        assert!(rows.iter().any(|row| row.body.contains("Tell me more")));
        assert!(
            rows.iter()
                .all(|row| !row.body.contains("View full message"))
        );
        assert!(rows.iter().filter(|row| row.body == "Tell me more").count() == 1);
        let body =
            crate::ui::conversation::bubble_id(SAMPLES[0].id, "interactive-reply").with("body");
        let rect = ctx
            .data(|data| data.get_temp::<egui::Rect>(body))
            .expect("selectable body");
        assert!(rect.is_positive());
    }

    #[test]
    fn interactive_card_images_join_transcripts_once() {
        for (single, body) in [(true, false), (false, false), (true, true), (false, true)] {
            let mut app = app();
            carousel_sample(&mut app, 2);
            let message = &mut app.conversations.get_mut(SAMPLES[0].id).unwrap().messages[0];
            message.reactions = vec![crate::model::Reaction {
                sender: SAMPLES[0].id.into(),
                from_me: false,
                emoji: "👍".into(),
            }];
            let Content::Interactive {
                card: Some(card), ..
            } = &mut message.content
            else {
                panic!("interactive sample");
            };
            if !body {
                card.body.clear();
            }
            if single {
                card.image = card.carousel[0].image.clone();
                card.carousel.clear();
            }
            let ctx = egui::Context::default();
            app.attach(&ctx);
            render(&mut app, &ctx);
            let rows = app.copy_rows.lock().unwrap();
            let case = format!("single card: {single}, body: {body}");
            assert_eq!(
                rows.iter()
                    .filter(|row| row.marker.as_deref() == Some("[photo]"))
                    .count(),
                1,
                "{case}"
            );
            // Carousel cards are parts of one message, not replies or reactions.
            assert_eq!(
                rows.iter().filter(|row| !row.reactions.is_empty()).count(),
                1,
                "{case}"
            );
        }
    }

    #[test]
    fn interactive_document_demo_draws_files_and_preserves_the_body() {
        let mut app = app();
        apply_flags(&mut app, Some("interactive-document"));
        let mut document = app.conversations[SAMPLES[0].id].messages[1].clone();
        assert_eq!(
            app.message_text(&document),
            "Document: Workshop resources.zip"
        );
        if let Content::Interactive { text, .. } = &mut document.content {
            *text = "Document: Invoice@12345.pdf".into();
        }
        app.me = Some("12345@s.whatsapp.net".into());
        assert_eq!(app.message_text(&document), "Document: Invoice@12345.pdf");
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let rows = app.copy_rows.lock().unwrap();
        assert!(
            rows.iter()
                .any(|row| row.body.contains("Your workshop notes are ready"))
        );
        assert!(
            rows.iter()
                .any(|row| row.marker.as_deref() == Some("[document: Workshop notes.pdf]"))
        );
        assert!(
            rows.iter()
                .any(|row| row.marker.as_deref() == Some("[document: Workshop resources.zip]"))
        );
    }

    #[test]
    fn interactive_links_and_replies_activate_by_click_and_keyboard() {
        let mut app = app();
        apply_flags(&mut app, Some("interactive"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let run = |app: &mut App, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 780.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
            output
                .platform_output
                .commands
                .into_iter()
                .filter_map(|command| match command {
                    egui::OutputCommand::OpenUrl(url) => Some(url.url),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        app.backend.record_demo_commands();
        for (id, expected) in [
            ("interactive-card", Vec::new()),
            ("interactive-link", vec!["https://example.com/".to_owned()]),
        ] {
            let button = crate::ui::conversation::bubble_id(SAMPLES[0].id, id)
                .with(("interactive-button", 0usize));
            let rect = ctx
                .data(|data| data.get_temp::<egui::Rect>(button))
                .unwrap();
            let pos = rect.center();
            let press = |pressed| egui::Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: egui::Modifiers::NONE,
            };
            run(&mut app, vec![egui::Event::PointerMoved(pos), press(true)]);
            assert_eq!(run(&mut app, vec![press(false)]), expected);
            assert_eq!(app.conversations[SAMPLES[0].id].messages.len(), 3);
        }
        let commands = app.backend.take_demo_commands();
        assert_eq!(commands.iter().filter(|command| matches!(command, crate::backend::Command::ReplyInteractive { chat, message, button: 0, choice: None } if chat == SAMPLES[0].id && message == "interactive-card")).count(), 1);
        let reply_button = crate::ui::conversation::bubble_id(SAMPLES[0].id, "interactive-card")
            .with(("interactive-action", 0usize));
        ctx.memory_mut(|memory| memory.request_focus(reply_button));
        run(&mut app, vec![key(egui::Key::Enter, egui::Modifiers::NONE)]);
        assert!(
            app.backend
                .take_demo_commands()
                .iter()
                .any(|command| matches!(
                    command,
                    crate::backend::Command::ReplyInteractive {
                        button: 0,
                        choice: None,
                        ..
                    }
                ))
        );
        let button = crate::ui::conversation::bubble_id(SAMPLES[0].id, "interactive-link")
            .with(("interactive-action", 0usize));
        ctx.memory_mut(|memory| memory.request_focus(button));
        assert_eq!(
            run(&mut app, vec![key(egui::Key::Enter, egui::Modifiers::NONE)]),
            vec!["https://example.com/"]
        );
    }

    #[test]
    fn clicking_a_mention_opens_contact_info() {
        let mut app = app();
        let group = SAMPLES[1].id;
        let contact = "12025550142@s.whatsapp.net";
        app.open_chat = Some(group.into());
        let mut row = message(
            group,
            "fixture-mention",
            false,
            crate::util::now(),
            Content::text("Hello @12025550142 and @all"),
        );
        row.mentions = vec![
            crate::model::MentionRef {
                user: "12025550142".into(),
                id: contact.into(),
            },
            crate::mentions::everyone_ref(),
        ];
        app.conversations.get_mut(group).unwrap().messages = vec![row];

        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        app.attach(&ctx);
        let label = format!("@{}", app.mention_name(contact));
        assert!(
            !accessible_nodes(&mut app, &ctx, Vec::new())
                .iter()
                .any(|(name, role, _)| name == "@all" && *role == egui::accesskit::Role::Button)
        );
        click_review_button(&mut app, &ctx, &label);
        assert_eq!(app.open_chat.as_deref(), Some(group));
        assert_eq!(
            app.info.as_ref().map(|info| info.chat.as_str()),
            Some(contact)
        );
    }

    /// The reaction chip shows only emoji and a count, so who reacted is its
    /// description for a screen reader, whether or not the tooltip is open.
    #[test]
    fn a_reaction_chip_describes_who_reacted() {
        let mut app = app();
        let group = SAMPLES[1].id;
        app.open_chat = Some(group.into());
        let mut row = message(
            group,
            "fixture-reaction",
            false,
            crate::util::now(),
            Content::text("Hello"),
        );
        row.reactions = vec![crate::model::Reaction {
            sender: "me".into(),
            from_me: true,
            emoji: "👍".into(),
        }];
        app.conversations.get_mut(group).unwrap().messages = vec![row];
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        app.attach(&ctx);
        let mut described = false;
        for _ in 0..3 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 780.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
            described = output
                .platform_output
                .accesskit_update
                .expect("accessibility tree")
                .nodes
                .iter()
                .any(|(_, node)| {
                    node.description()
                        .is_some_and(|text| text.starts_with("👍: ") && text.contains("You"))
                });
        }
        assert!(described, "the chip says who reacted");
    }

    #[test]
    fn clicking_link_text_below_a_preview_opens_the_url() {
        let mut app = app();
        let chat = SAMPLES[0].id;
        let url = "https://www.instagram.com/reel/Example123-A/?stkn=abcdefghijklmnopqrst";
        let mut row = message(
            chat,
            "preview-link-click",
            false,
            100,
            Content::Text {
                text: url.to_owned(),
                preview: Some(LinkPreview {
                    url: url.to_owned(),
                    title: Some("Instagram".to_owned()),
                    description: Some("An example preview".to_owned()),
                }),
            },
        );
        row.thumbnail = Some(sample_thumbnail(3));
        let mut messages: Vec<_> = (0..100)
            .map(|index| {
                message(
                    chat,
                    &format!("older-{index}"),
                    false,
                    index,
                    Content::text("An older message in the conversation"),
                )
            })
            .collect();
        messages.push(message(
            chat,
            "plain-before-link",
            false,
            101,
            Content::text("Earlier words to select"),
        ));
        messages.push(row);
        app.conversations.get_mut(chat).unwrap().messages = messages;
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let id = crate::ui::conversation::bubble_id(chat, "preview-link-click");
        let body = ctx
            .data(|data| data.get_temp::<egui::Rect>(id.with("body")))
            .expect("the link text is visible");
        let preview = ctx
            .data(|data| data.get_temp::<egui::Rect>(id.with("preview")))
            .expect("the preview card is visible");
        let run = |app: &mut App, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 780.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
            output.platform_output
        };
        let plain = ctx
            .data(|data| {
                data.get_temp::<egui::Rect>(
                    crate::ui::conversation::bubble_id(chat, "plain-before-link").with("body"),
                )
            })
            .expect("the earlier message is visible");
        let from = plain.left_top() + egui::vec2(10.0, 9.0);
        let to = body.left_top() + egui::vec2(35.0, 9.0);
        let event = |pos, pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        let initial_hover = run(&mut app, vec![egui::Event::PointerMoved(to)]);
        assert_eq!(initial_hover.cursor_icon, egui::CursorIcon::PointingHand);
        run(&mut app, vec![event(to, true)]);
        let first_click = run(&mut app, vec![event(to, false)]);
        assert!(
            first_click.commands.iter().any(|command| matches!(command,
                egui::OutputCommand::OpenUrl(opened) if opened.url == url
            )),
            "first click after opening the conversation"
        );
        run(
            &mut app,
            vec![egui::Event::PointerMoved(from), event(from, true)],
        );
        run(&mut app, vec![egui::Event::PointerMoved(to)]);
        run(&mut app, vec![event(to, false)]);
        assert!(
            ctx.plugin::<egui::text_selection::LabelSelectionState>()
                .lock()
                .has_selection()
        );
        let pos = body.left_top() + egui::vec2(35.0, 9.0);
        assert!(
            !preview.contains(pos),
            "test clicks the link text, not the card"
        );
        let hovered = run(&mut app, vec![egui::Event::PointerMoved(pos)]);
        assert_eq!(hovered.cursor_icon, egui::CursorIcon::PointingHand);
        run(&mut app, vec![event(pos, true)]);
        let released = run(&mut app, vec![event(pos, false)]);
        assert!(released.commands.iter().any(|command| matches!(command,
            egui::OutputCommand::OpenUrl(opened) if opened.url == url
        )));
    }

    #[test]
    fn phone_number_link_opens_its_actions_from_the_keyboard() {
        let mut app = app();
        app.backend.record_demo_commands();
        let chat = SAMPLES[0].id;
        let row = app
            .conversations
            .get_mut(chat)
            .unwrap()
            .message_mut("ada-link")
            .unwrap();
        let body = "اتصل على +99 (999) 99999-9999";
        row.content = Content::text(body);
        row.from_me = false;

        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let run = |app: &mut App, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(400.0, 780.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
            output.platform_output.commands
        };
        // Register controls at the same width used by synthetic keyboard
        // input so a wrapped link has the same hit-region id in both passes.
        run(&mut app, vec![]);
        let phone_links = crate::ui::focus::stops(&ctx)
            .into_iter()
            .filter_map(|(stop, id)| {
                matches!(stop, crate::ui::focus::Stop::MessageLink(_)).then_some(id)
            })
            .collect::<Vec<_>>();
        assert!(
            !phone_links.is_empty(),
            "the phone link is keyboard reachable"
        );
        let phone = phone_links[0];
        let phone_last = *phone_links.last().unwrap();
        let previous = crate::ui::focus::control(&ctx, crate::ui::focus::Stop::Messages).unwrap();
        let next = crate::ui::focus::control(&ctx, crate::ui::focus::Stop::ChatSearch).unwrap();
        let open_menu = |app: &mut App, from: egui::Id, target: egui::Id, tab: egui::Modifiers| {
            ctx.memory_mut(|memory| memory.request_focus(from));
            run(app, vec![key(egui::Key::Tab, tab)]);
            assert_eq!(ctx.memory(|memory| memory.focused()), Some(target));
            run(app, vec![key(egui::Key::Enter, egui::Modifiers::NONE)]);
            run(app, vec![]);
            assert!(egui::Popup::is_id_open(&ctx, target.with("popup")));
        };
        let click = |app: &mut App, rect: egui::Rect| {
            let pos = rect.center();
            let button = |pressed| egui::Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: egui::Modifiers::NONE,
            };
            run(app, vec![egui::Event::PointerMoved(pos), button(true)]);
            run(app, vec![button(false)])
        };

        open_menu(&mut app, previous, phone, egui::Modifiers::NONE);
        let copy_rect = ctx
            .data(|data| data.get_temp::<egui::Rect>(phone.with("test-copy-action")))
            .unwrap();
        let copied = click(&mut app, copy_rect)
            .into_iter()
            .find_map(|command| match command {
                egui::OutputCommand::CopyText(text) => Some(text),
                _ => None,
            })
            .unwrap();
        assert_eq!(copied, "+99 (999) 99999-9999");

        open_menu(&mut app, next, phone_last, egui::Modifiers::SHIFT);
        let message_rect = ctx
            .data(|data| data.get_temp::<egui::Rect>(phone_last.with("test-message-action")))
            .unwrap();
        click(&mut app, message_rect);
        // The menu is activated through the existing NewContact command,
        // whose worker path checks whether the number is registered.
        assert!(
            app.backend
                .take_demo_commands()
                .iter()
                .any(|command| matches!(
                    command,
                    crate::backend::Command::NewContact {
                        phone,
                        full_name: None,
                        ..
                    } if phone == "99999999999999"
                ))
        );
    }

    #[test]
    fn interactive_lists_copy_codes_and_unavailable_actions_use_the_correct_paths() {
        let mut app = app();
        apply_flags(&mut app, Some("interactive-actions"));
        app.backend.record_demo_commands();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let run = |app: &mut App, events| {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 780.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            out.textures_delta.clear();
            out.platform_output.commands
        };
        let bubble = crate::ui::conversation::bubble_id(SAMPLES[0].id, "interactive-card");
        // Keyboard opens the modal; choosing a row sends only its index.
        ctx.memory_mut(|memory| memory.request_focus(bubble.with(("interactive-action", 1usize))));
        run(&mut app, vec![key(egui::Key::Enter, egui::Modifiers::NONE)]);
        render(&mut app, &ctx);
        assert!(
            !app.backend
                .take_demo_commands()
                .iter()
                .any(|c| matches!(c, crate::backend::Command::ReplyInteractive { .. }))
        );
        assert!(matches!(
            app.dialog,
            Some(Dialog::InteractiveList { button: 1, .. })
        ));
        let option = bubble.with(("interactive-option", 1usize, 1usize));
        assert!(
            ctx.data(|data| data.get_temp::<egui::Rect>(option))
                .is_some()
        );
        ctx.memory_mut(|memory| memory.request_focus(option));
        run(&mut app, vec![key(egui::Key::Enter, egui::Modifiers::NONE)]);
        assert!(app.backend.take_demo_commands().iter().any(|c| matches!(
            c,
            crate::backend::Command::ReplyInteractive {
                button: 1,
                choice: Some(1),
                ..
            }
        )));
        assert!(app.dialog.is_none(), "choosing an item closes the dialog");
        render(&mut app, &ctx);
        for index in [2usize, 3] {
            let rect = ctx
                .data(|data| {
                    data.get_temp::<egui::Rect>(bubble.with(("interactive-button", index)))
                })
                .unwrap();
            let press = |pressed| egui::Event::PointerButton {
                pos: rect.center(),
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: egui::Modifiers::NONE,
            };
            run(
                &mut app,
                vec![egui::Event::PointerMoved(rect.center()), press(true)],
            );
            let output = run(&mut app, vec![press(false)]);
            let copied: Vec<_> = output
                .iter()
                .filter_map(|c| {
                    if let egui::OutputCommand::CopyText(text) = c {
                        Some(text.as_str())
                    } else {
                        None
                    }
                })
                .collect();
            assert_eq!(
                copied,
                if index == 2 {
                    vec!["CEDAR20"]
                } else {
                    Vec::new()
                }
            );
            assert!(!app.backend.take_demo_commands().iter().any(|c| matches!(
                c,
                crate::backend::Command::ReplyInteractive { .. }
                    | crate::backend::Command::SendText { .. }
            )));
        }
    }

    #[test]
    fn interactive_replies_disable_only_while_unavailable_or_sending() {
        for state in ["offline", "readonly", "own", "pending", "available"] {
            let mut app = app();
            apply_flags(&mut app, Some("interactive"));
            app.backend.record_demo_commands();
            match state {
                "offline" => app.link = crate::backend::LinkStatus::Connecting,
                "readonly" => {
                    app.chats
                        .iter_mut()
                        .find(|chat| chat.id == SAMPLES[0].id)
                        .unwrap()
                        .read_only = true
                }
                "own" => {
                    app.conversations.get_mut(SAMPLES[0].id).unwrap().messages[0].from_me = true
                }
                "pending" => {
                    app.interactive_sending
                        .insert((SAMPLES[0].id.into(), "interactive-card".into()));
                }
                _ => {}
            }
            let ctx = egui::Context::default();
            app.attach(&ctx);
            render(&mut app, &ctx);
            let id = crate::ui::conversation::bubble_id(SAMPLES[0].id, "interactive-card")
                .with(("interactive-button", 0usize));
            let rect = ctx.data(|data| data.get_temp::<egui::Rect>(id)).unwrap();
            let press = |pressed| egui::Event::PointerButton {
                pos: rect.center(),
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: egui::Modifiers::NONE,
            };
            frame_with(
                &mut app,
                &ctx,
                vec![egui::Event::PointerMoved(rect.center()), press(true)],
            );
            frame_with(&mut app, &ctx, vec![press(false)]);
            let sent = app
                .backend
                .take_demo_commands()
                .iter()
                .any(|c| matches!(c, crate::backend::Command::ReplyInteractive { .. }));
            assert_eq!(sent, state == "available", "{state}");
        }
    }

    #[test]
    fn interactive_rows_stay_inside_the_bubble_at_narrow_widths() {
        for (width, light, own) in [
            (640.0, false, false),
            (640.0, true, false),
            (1180.0, false, false),
            (640.0, false, true),
            (1180.0, true, true),
        ] {
            let mut app = app();
            apply_flags(&mut app, Some("interactive-media"));
            if own {
                let message = &mut app.conversations.get_mut(SAMPLES[0].id).unwrap().messages[0];
                message.from_me = true;
                message.sender = ME.into();
            }
            if light {
                app.settings.theme = ThemeChoice::Light;
            }
            let ctx = egui::Context::default();
            app.attach(&ctx);
            for _ in 0..4 {
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(width, 1100.0),
                        )),
                        ..Default::default()
                    },
                    |ui| {
                        app.frame_ui(ui);
                    },
                );
                output.textures_delta.clear();
            }
            let bubble = crate::ui::conversation::bubble_id(SAMPLES[0].id, "interactive-card");
            let bounds = ctx
                .data(|data| data.get_temp::<egui::Rect>(bubble.with("rect")))
                .unwrap();
            assert!(bounds.right() <= width + 1.0, "{bounds:?}");
            for index in 0..3usize {
                let row = ctx
                    .data(|data| {
                        data.get_temp::<egui::Rect>(bubble.with(("interactive-button", index)))
                    })
                    .unwrap();
                assert!(row.left() >= bounds.left() && row.right() <= bounds.right());
                assert!(row.height() >= 44.0);
            }
        }
    }

    #[test]
    fn poll_results_keep_zero_vote_options_visible() {
        let mut app = app();
        poll_sample(&mut app, true, true);
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let id = crate::ui::conversation::bubble_id(SAMPLES[0].id, "poll-demo");
        let viewport = ctx
            .data(|data| data.get_temp::<egui::Rect>(id.with("poll-results-viewport")))
            .unwrap();
        for index in 0..3usize {
            let row = ctx
                .data(|data| data.get_temp::<egui::Rect>(id.with(("poll-result-option", index))))
                .unwrap();
            assert!(
                viewport.contains_rect(row),
                "option {index}: {row:?}, viewport: {viewport:?}"
            );
        }
    }

    /// Message info grows with its content like poll results, so a short
    /// list, the note about missing receipts included, shows without
    /// scrolling.
    #[test]
    fn short_message_info_shows_in_full() {
        for page in [
            "message-info-partial",
            "message-info-unknown",
            "message-info-direct",
        ] {
            let mut app = app();
            apply_flags(&mut app, Some(page));
            let ctx = egui::Context::default();
            app.attach(&ctx);
            render(&mut app, &ctx);
            let Some(Dialog::MessageInfo { chat, message }) = app.dialog.clone() else {
                panic!("{page}: no message info");
            };
            let id = crate::ui::conversation::bubble_id(&chat, &message);
            let viewport = ctx
                .data(|data| data.get_temp::<egui::Rect>(id.with("message-info-viewport")))
                .unwrap();
            let content = ctx
                .data(|data| data.get_temp::<egui::Vec2>(id.with("message-info-content")))
                .unwrap();
            assert!(
                content.y <= viewport.height() + 0.5,
                "{page}: content {content:?}, viewport {viewport:?}"
            );
        }
    }

    #[test]
    fn list_dialog_dismissal_and_connection_changes_do_not_send_replies() {
        for state in ["escape", "disconnected", "pending", "edited", "removed"] {
            let mut app = app();
            interactive_list_sample(&mut app);
            app.backend.record_demo_commands();
            let ctx = egui::Context::default();
            app.attach(&ctx);
            render(&mut app, &ctx);
            app.actions
                .push(crate::model::Action::ShowDialog(Dialog::InteractiveList {
                    chat: SAMPLES[0].id.into(),
                    message: "interactive-card".into(),
                    button: 0,
                }));
            render(&mut app, &ctx);
            let option = crate::ui::conversation::bubble_id(SAMPLES[0].id, "interactive-card")
                .with(("interactive-option", 0usize, 0usize));
            match state {
                "disconnected" => {
                    app.link = LinkStatus::Disconnected {
                        reason: "Offline".into(),
                    }
                }
                "pending" => {
                    app.interactive_sending
                        .insert((SAMPLES[0].id.into(), "interactive-card".into()));
                }
                "edited" => {
                    app.conversations.get_mut(SAMPLES[0].id).unwrap().messages[0].edited = true
                }
                "removed" => app
                    .conversations
                    .get_mut(SAMPLES[0].id)
                    .unwrap()
                    .messages
                    .clear(),
                _ => {}
            }
            render(&mut app, &ctx);
            ctx.memory_mut(|memory| memory.request_focus(option));
            frame_with(
                &mut app,
                &ctx,
                vec![key(
                    if state == "escape" {
                        egui::Key::Escape
                    } else {
                        egui::Key::Enter
                    },
                    egui::Modifiers::NONE,
                )],
            );
            assert!(
                !app.backend
                    .take_demo_commands()
                    .iter()
                    .any(|c| matches!(c, crate::backend::Command::ReplyInteractive { .. })),
                "{state}"
            );
            if state == "escape" {
                assert!(app.dialog.is_none());
            }
        }
    }

    #[test]
    fn poll_results_open_only_with_votes_and_ballots_send_choices() {
        for voted in [false, true] {
            let mut app = app();
            poll_sample(&mut app, voted, false);
            app.backend.record_demo_commands();
            let ctx = egui::Context::default();
            app.attach(&ctx);
            render(&mut app, &ctx);
            let bubble = crate::ui::conversation::bubble_id(SAMPLES[0].id, "poll-demo");
            let rect = ctx
                .data(|data| data.get_temp::<egui::Rect>(bubble.with("poll-results-rect")))
                .unwrap();
            let click = |pressed| egui::Event::PointerButton {
                pos: rect.center(),
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: egui::Modifiers::NONE,
            };
            frame_with(
                &mut app,
                &ctx,
                vec![egui::Event::PointerMoved(rect.center()), click(true)],
            );
            frame_with(&mut app, &ctx, vec![click(false)]);
            assert_eq!(
                matches!(app.dialog, Some(Dialog::PollResults { .. })),
                voted
            );
            assert!(
                !app.backend
                    .take_demo_commands()
                    .iter()
                    .any(|c| matches!(c, crate::backend::Command::VotePoll { .. }))
            );
            if !voted {
                let rect = ctx
                    .data(|data| data.get_temp::<egui::Rect>(bubble.with(("poll-option", 1usize))))
                    .unwrap();
                let click = |pressed| egui::Event::PointerButton {
                    pos: rect.center(),
                    pressed,
                    button: egui::PointerButton::Primary,
                    modifiers: egui::Modifiers::NONE,
                };
                frame_with(
                    &mut app,
                    &ctx,
                    vec![egui::Event::PointerMoved(rect.center()), click(true)],
                );
                frame_with(&mut app, &ctx, vec![click(false)]);
                assert!(app.backend.take_demo_commands().iter().any(|c| matches!(c, crate::backend::Command::VotePoll { choices, .. } if choices == &[1])));
            }
        }
    }

    /// A call in the chat is a bubble as wide as its words, on either side:
    /// in an own bubble the row runs right to left, and its text column once
    /// took every point the row offered, stretching across the transcript.
    #[test]
    fn a_call_bubble_is_as_wide_as_its_words() {
        let mut app = app();
        let chat = SAMPLES[0].id;
        app.open_chat = Some(chat.to_owned());
        let call = |id: &str, from_me: bool| {
            message(
                chat,
                &format!("{}{id}", crate::model::CALL_ENTRY_PREFIX),
                from_me,
                crate::util::now(),
                Content::Call {
                    video: false,
                    status: crate::model::CallStatus::Declined,
                    duration: 0,
                    group: false,
                },
            )
        };
        let conversation = app.conversations.get_mut(chat).unwrap();
        conversation.messages.push(call("width-in", false));
        conversation.messages.push(call("width-out", true));
        app.scroll_to_bottom = true;
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let width = |id: &str| {
            let id = crate::ui::conversation::bubble_id(
                chat,
                &format!("{}{id}", crate::model::CALL_ENTRY_PREFIX),
            )
            .with("rect");
            ctx.data(|data| data.get_temp::<egui::Rect>(id))
                .expect("the call bubble was drawn")
                .width()
        };
        let incoming = width("width-in");
        let own = width("width-out");
        assert!(own < 240.0, "an own call bubble fits its words: {own}");
        assert!(
            (own - incoming).abs() < 24.0,
            "both sides are alike: {own} and {incoming}"
        );
    }

    /// A chat shorter than the view sits at its bottom, by the composer, as
    /// on WhatsApp (#378), and stays there when a message arrives.
    #[test]
    fn a_short_chat_sits_at_the_bottom_of_the_view() {
        let mut app = app();
        short_chat_sample(&mut app);
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let chat = SAMPLES[0].id;
        let rect_of = |app: &App, ctx: &egui::Context, index: usize| {
            let message = &app.conversations[chat].messages[index];
            let id = crate::ui::conversation::bubble_id(chat, &message.id).with("rect");
            ctx.data(|data| data.get_temp::<egui::Rect>(id)).unwrap()
        };
        let first = rect_of(&app, &ctx, 0);
        let last = rect_of(&app, &ctx, 1);
        // The window is 780 points tall; the composer takes its foot.
        assert!(first.top() > 300.0, "the messages moved down: {first:?}");
        assert!(
            last.bottom() > 600.0,
            "the last one is by the composer: {last:?}"
        );

        let mut arrival = app.conversations[chat].messages[1].clone();
        arrival.id = "short-arrival".into();
        arrival.timestamp += 1;
        app.conversations
            .get_mut(chat)
            .unwrap()
            .messages
            .push(arrival);
        render(&mut app, &ctx);
        let newest = rect_of(&app, &ctx, 2);
        assert!(
            (newest.bottom() - last.bottom()).abs() < 2.0,
            "the newest message takes the bottom: {newest:?} {last:?}"
        );
        assert!(
            rect_of(&app, &ctx, 0).top() < first.top(),
            "older ones move up"
        );
    }

    #[test]
    fn carousel_cards_scroll_without_widening_the_chat_and_copy_locally() {
        for (width, cards) in [(640.0, 3), (1180.0, 3), (1180.0, 2), (1180.0, 1)] {
            let mut app = app();
            carousel_sample(&mut app, cards);
            app.backend.record_demo_commands();
            let ctx = egui::Context::default();
            app.attach(&ctx);
            let run = |app: &mut App, events| {
                let mut out = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(width, 1100.0),
                        )),
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        app.background_frame(&ctx);
                        app.frame_ui(ui);
                    },
                );
                out.textures_delta.clear();
                out
            };
            for _ in 0..4 {
                run(&mut app, vec![]);
            }
            let bubble = crate::ui::conversation::bubble_id(SAMPLES[0].id, "interactive-card");
            let bounds = ctx
                .data(|data| data.get_temp::<egui::Rect>(bubble.with("rect")))
                .unwrap();
            assert!(bounds.right() <= width + 1.0, "{bounds:?}");
            let first = ctx
                .data(|data| data.get_temp::<egui::Rect>(bubble.with(("carousel-card", 0usize))))
                .unwrap();
            if cards > 1 {
                let second = ctx
                    .data(|data| {
                        data.get_temp::<egui::Rect>(bubble.with(("carousel-card", 1usize)))
                    })
                    .unwrap();
                assert!(second.left() >= first.right());
            }
            if cards < 3 {
                for direction in [-1, 1] {
                    assert!(
                        ctx.data(|data| data
                            .get_temp::<egui::Rect>(bubble.with(("carousel-arrow", direction))))
                            .is_none(),
                        "fitting cards need no navigation arrows"
                    );
                }
                let last = ctx
                    .data(|data| {
                        data.get_temp::<egui::Rect>(bubble.with(("carousel-card", cards - 1)))
                    })
                    .unwrap();
                let output = run(&mut app, vec![]);
                let stamp =
                    crate::util::clock(app.conversations[SAMPLES[0].id].messages[0].timestamp);
                let time = output
                    .shapes
                    .iter()
                    .find_map(|shape| {
                        let egui::Shape::Text(text) = &shape.shape else {
                            return None;
                        };
                        (text.galley.text() == stamp
                            && bounds.contains(text.pos)
                            && text.pos.y >= last.bottom())
                        .then(|| egui::Rect::from_min_size(text.pos, text.galley.size()))
                    })
                    .expect("timestamp below the cards");
                assert!(
                    (time.right() - last.right()).abs() < 1.0,
                    "timestamp {time:?} must follow the last card {last:?}"
                );
            }
            let id = crate::ui::conversation::bubble_id(SAMPLES[0].id, "interactive-card-card-0")
                .with(("interactive-action", 0usize));
            ctx.memory_mut(|memory| memory.request_focus(id));
            let output = run(&mut app, vec![key(egui::Key::Enter, egui::Modifiers::NONE)]);
            assert!(
                output
                    .platform_output
                    .commands
                    .iter()
                    .any(|c| matches!(c, egui::OutputCommand::CopyText(text) if text == "DRAW20"))
            );
            assert!(!app.backend.take_demo_commands().iter().any(|c| matches!(
                c,
                crate::backend::Command::ReplyInteractive { .. }
                    | crate::backend::Command::SendText { .. }
            )));
        }
    }

    #[test]
    fn carousel_arrows_navigate_without_activating_cards_and_preserve_wheel_scrolling() {
        let mut app = app();
        carousel_sample(&mut app, 3);
        // Put action rows beneath the arrows to catch clicks reaching a card.
        if let Content::Interactive {
            card: Some(card), ..
        } = &mut app.conversations.get_mut(SAMPLES[0].id).unwrap().messages[0].content
        {
            for child in &mut card.carousel {
                child.image = None;
            }
        }
        app.backend.record_demo_commands();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let time = std::cell::Cell::new(0.0);
        let run = |app: &mut App, events| {
            time.set(time.get() + 1.0 / 60.0);
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(640.0, 780.0),
                    )),
                    time: Some(time.get()),
                    events,
                    ..Default::default()
                },
                |ui| {
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            out.textures_delta.clear();
            assert!(
                out.platform_output.commands.iter().all(|command| !matches!(
                    command,
                    egui::OutputCommand::OpenUrl(_) | egui::OutputCommand::CopyText(_)
                )),
                "navigation must not activate a card action"
            );
        };
        let settle = |app: &mut App| {
            for _ in 0..40 {
                run(app, vec![]);
            }
        };
        settle(&mut app);
        let bubble = crate::ui::conversation::bubble_id(SAMPLES[0].id, "interactive-card");
        let arrow = |direction| {
            ctx.data(|data| data.get_temp::<egui::Rect>(bubble.with(("carousel-arrow", direction))))
        };
        let first_card = || {
            ctx.data(|data| data.get_temp::<egui::Rect>(bubble.with(("carousel-card", 0usize))))
                .unwrap()
        };
        let start = first_card().left();
        assert!(arrow(-1).is_none());
        assert!(arrow(1).is_some());
        let viewport = ctx
            .data(|data| data.get_temp::<egui::Rect>(bubble.with("carousel-viewport")))
            .unwrap();
        let top = first_card().top();
        // A vertical mouse wheel with Shift is mapped by egui to horizontal
        // motion; it must survive the app's trackpad axis-lock handling.
        for unit in [egui::MouseWheelUnit::Line, egui::MouseWheelUnit::Point] {
            for direction in [-1.0, 1.0] {
                let delta = direction
                    * if unit == egui::MouseWheelUnit::Line {
                        3.0
                    } else {
                        360.0
                    };
                run(
                    &mut app,
                    vec![
                        egui::Event::PointerMoved(viewport.center()),
                        egui::Event::MouseWheel {
                            unit,
                            delta: egui::vec2(0.0, delta),
                            modifiers: egui::Modifiers::SHIFT,
                            phase: egui::TouchPhase::Move,
                            source: egui::MouseWheelSource::Unknown,
                        },
                    ],
                );
                settle(&mut app);
                assert!(
                    (first_card().top() - top).abs() < 1.0,
                    "Shift-wheel must not move the chat vertically"
                );
                if delta < 0.0 {
                    assert!(
                        first_card().left() < start - 10.0,
                        "Shift-wheel advances cards"
                    );
                } else {
                    assert!(
                        (first_card().left() - start).abs() < 1.0,
                        "Shift-wheel goes back"
                    );
                }
            }
        }
        for end in [false, true] {
            let rect = arrow(1).expect("next card");
            let click = |pressed| egui::Event::PointerButton {
                pos: rect.center(),
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: egui::Modifiers::NONE,
            };
            run(
                &mut app,
                vec![egui::Event::PointerMoved(rect.center()), click(true)],
            );
            run(&mut app, vec![click(false)]);
            settle(&mut app);
            assert!(first_card().left() < start - 10.0);
            assert!(arrow(-1).is_some());
            assert_eq!(arrow(1).is_none(), end);
        }
        let end = first_card().left();
        ctx.memory_mut(|memory| memory.request_focus(bubble.with(("carousel-arrow", -1))));
        run(&mut app, vec![key(egui::Key::Enter, egui::Modifiers::NONE)]);
        settle(&mut app);
        assert!(first_card().left() > end + 10.0, "keyboard goes back");
        assert!(arrow(1).is_some());
        run(
            &mut app,
            vec![
                egui::Event::PointerMoved(viewport.center()),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(1000.0, 0.0),
                    modifiers: egui::Modifiers::NONE,
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                },
            ],
        );
        settle(&mut app);
        assert!(
            (first_card().left() - start).abs() < 1.0,
            "wheel returns to the first card"
        );
        assert!(arrow(-1).is_none());
        assert!(arrow(1).is_some());
        assert!(
            app.reply_to.is_none(),
            "arrows do not trigger a message reply"
        );
        assert!(
            !app.backend
                .take_demo_commands()
                .iter()
                .any(|command| matches!(
                    command,
                    crate::backend::Command::ReplyInteractive { .. }
                        | crate::backend::Command::SendText { .. }
                ))
        );
    }

    #[test]
    fn issue_126_arabic_word_order_in_both_quotes_and_composer() {
        fn collect(shape: &egui::Shape, galleys: &mut Vec<std::sync::Arc<egui::Galley>>) {
            match shape {
                egui::Shape::Text(text) if text.galley.text() == "مساء الخير" => {
                    galleys.push(text.galley.clone());
                }
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        collect(shape, galleys);
                    }
                }
                _ => {}
            }
        }
        let mut app = app();
        apply_flags(&mut app, Some("arabic-reply"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let shapes = frame_sized(&mut app, &ctx, 780.0, Vec::new());
        let mut galleys = Vec::new();
        for shape in shapes {
            collect(&shape.shape, &mut galleys);
        }
        assert_eq!(
            galleys.len(),
            4,
            "original, incoming quote, outgoing quote, composer preview"
        );
        let mut reversed = Vec::new();
        for (index, galley) in galleys.into_iter().enumerate() {
            let x = |letter| {
                galley
                    .rows
                    .iter()
                    .flat_map(|row| row.glyphs.iter())
                    .find(|glyph| glyph.chr == letter)
                    .expect("Arabic glyph")
                    .pos
                    .x
            };
            if x('م') <= x('خ') {
                reversed.push((index, x('م'), x('خ')));
            }
            assert_eq!(galley.text(), "مساء الخير", "copy retains logical order");
            let mut repeated = (*galley).clone();
            crate::bidi::reorder_rtl_runs(&mut repeated);
            assert_eq!(
                repeated, *galley,
                "a second layout correction must not reverse the words again"
            );
        }
        assert!(
            reversed.is_empty(),
            "مساء must be right of الخير; reversed instances (index, م x, خ x): {reversed:?}"
        );
    }

    /// Issue #184: "٤٥" drew as "٥٤". Every number on the `rtl` page, in the
    /// bubbles, the quote, the chat list preview, and the composer, must read
    /// left to right, alone or inside right-to-left text.
    #[test]
    fn issue_184_numbers_read_left_to_right_everywhere() {
        fn collect(shape: &egui::Shape, galleys: &mut Vec<std::sync::Arc<egui::Galley>>) {
            match shape {
                egui::Shape::Text(text) => galleys.push(text.galley.clone()),
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        collect(shape, galleys);
                    }
                }
                _ => {}
            }
        }
        let mut app = app();
        apply_flags(&mut app, Some("rtl"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let shapes = frame_sized(&mut app, &ctx, 780.0, Vec::new());
        let mut galleys = Vec::new();
        for shape in shapes {
            collect(&shape.shape, &mut galleys);
        }
        let count = |text: &str| galleys.iter().filter(|g| g.text() == text).count();
        assert!(
            count("٤٥") >= 3,
            "bubble, quote, and chat list preview of \"٤٥\""
        );
        assert_eq!(count("١٢:٣٠"), 1, "composer");
        assert_eq!(
            galleys
                .iter()
                .filter(|g| g.text().replace(crate::emoji::PLACEHOLDER, "") == RTL_NUMBERS)
                .count(),
            1,
            "bubble with numbers inside Arabic"
        );
        let mut reversed = Vec::new();
        for galley in &galleys {
            for placed in &galley.rows {
                // A row that was never reordered keeps its glyphs in shaped
                // order, so compare them in logical (cluster) order.
                let mut logical: Vec<_> = placed.row.glyphs.iter().collect();
                logical.sort_by_key(|glyph| glyph.cluster);
                for pair in logical.windows(2) {
                    let [left, right] = pair else { continue };
                    if left.chr.is_numeric() && right.chr.is_numeric() && left.pos.x >= right.pos.x
                    {
                        reversed.push((galley.text().to_owned(), left.chr, right.chr));
                    }
                }
            }
        }
        assert!(reversed.is_empty(), "reversed digits: {reversed:?}");
    }

    #[test]
    fn the_sample_has_every_kind_of_row() {
        let app = app();
        assert!(app.chats.len() >= 5);
        assert!(app.chats.iter().any(|chat| chat.is_group()));
        assert!(app.chats.iter().any(|chat| chat.is_channel()));
        assert!(app.chats.iter().any(|chat| chat.archived));
        assert!(app.chats.iter().any(|chat| chat.pinned));
        let ada = app.conversations.get(sample_ids()[0]).expect("first chat");
        assert!(
            ada.messages
                .iter()
                .any(|m| matches!(m.content, Content::Image { .. }))
        );
        assert!(
            ada.messages
                .iter()
                .any(|m| matches!(m.content, Content::Revoked { .. }))
        );
        assert!(ada.messages.iter().any(|m| m.quoted.is_some()));
    }

    #[test]
    fn demo_assets_stay_in_the_demo_directories() {
        let mut app = app();
        let avatar = app.avatar(sample_ids()[0]).expect("sample avatar");
        assert!(avatar.starts_with(app.dirs.avatar_cache_dir()));
        assert!(avatar.is_file());
        apply_flags(&mut app, Some("voice"));
        assert!(app.dirs.media_cache_dir().join("demo-voice.ogg").is_file());
    }

    #[test]
    fn custom_controls_and_messages_expose_accessible_labels() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        crate::theme::install(&ctx);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let palette = crate::theme::Palette::dark();
            crate::theme::icon_button(
                ui,
                crate::theme::Icon::Send,
                20.0,
                palette.text,
                palette.accent,
                "Send message",
            );
            crate::ui::widgets::rich_text(
                ui,
                "Fixture hello 🙂",
                crate::theme::regular(14.0),
                palette.text,
            );
            let text = crate::markup::layout(
                ui,
                "*Fixture body* 🙂",
                &[],
                &crate::markup::Style {
                    size: 14.0,
                    color: palette.text,
                    secondary: palette.secondary,
                    link: palette.accent,
                    mention: palette.accent,
                },
                300.0,
            );
            let (rect, response) =
                ui.allocate_exact_size(text.galley.size(), egui::Sense::click_and_drag());
            crate::markup::paint_selectable(ui, &text, &response, rect.min, palette.text, true);
        });
        output.textures_delta.clear();
        let tree = output
            .platform_output
            .accesskit_update
            .expect("accessibility tree");
        let labels: Vec<_> = tree
            .nodes
            .iter()
            .filter_map(|(_, node)| node.label().or_else(|| node.value()))
            .collect();
        for expected in ["Send message", "Fixture hello 🙂", "Fixture body 🙂"] {
            assert!(
                labels.contains(&expected),
                "missing accessible label: {expected}"
            );
        }
    }

    /// Our own sticker waits to be sent before it can be forwarded.
    #[test]
    fn our_sticker_is_forwarded_only_once_sent() {
        let app = app();
        let mut sticker = app.conversations[SAMPLES[0].id]
            .message("ada-sticker")
            .expect("sticker")
            .clone();
        sticker.from_me = true;
        sticker.status = Delivery::Pending;
        assert!(!crate::app::can_forward(&sticker));
        sticker.status = Delivery::Sent;
        assert!(crate::app::can_forward(&sticker));
    }

    #[test]
    fn locked_folder_explains_its_read_only_state() {
        let mut app = app();
        apply_flags(&mut app, Some("locked-open"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        assert!(
            app.search.is_empty(),
            "unlocking must not expose the code in search"
        );
        ctx.enable_accesskit();
        assert!(!app.current_chat().unwrap().can_send());
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 780.0),
                )),
                ..Default::default()
            },
            |ui| app.frame_ui(ui),
        );
        output.textures_delta.clear();
        let tree = output.platform_output.accesskit_update.unwrap();
        let labels: Vec<_> = tree
            .nodes
            .iter()
            .filter_map(|(_, node)| node.label().or_else(|| node.value()))
            .collect();
        assert!(
            labels.contains(&"Locked chats are read-only in ZapFast"),
            "{labels:?}"
        );
        assert!(!labels.contains(&"admins"));
    }

    /// Every label and value in the accessibility tree of one frame.
    fn accessible_labels(app: &mut App, ctx: &egui::Context) -> Vec<String> {
        render(app, ctx);
        ctx.enable_accesskit();
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 780.0),
                )),
                ..Default::default()
            },
            |ui| app.frame_ui(ui),
        );
        output.textures_delta.clear();
        output
            .platform_output
            .accesskit_update
            .expect("accessibility tree")
            .nodes
            .iter()
            .filter_map(|(_, node)| node.label().or_else(|| node.value()))
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn announcer_nodes_are_in_every_frame() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        app.announcer
            .say(crate::announcer::Category::Status, "Fixture status");
        let labels = accessible_labels(&mut app, &ctx);
        assert!(
            labels.iter().any(|label| label == "Fixture status"),
            "{labels:?}"
        );
    }

    #[test]
    fn the_lock_screen_draws_no_chat_name_or_message() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        apply_flags(&mut app, Some("app-lock"));
        let labels = accessible_labels(&mut app, &ctx);
        assert!(labels.iter().any(|label| label == "Unlock"), "{labels:?}");
        let leaks = |labels: &[String]| -> Vec<String> {
            SAMPLES
                .iter()
                .flat_map(|sample| {
                    std::iter::once(sample.name).chain(sample.lines.iter().map(|(_, line)| *line))
                })
                .filter(|private| labels.iter().any(|label| label.contains(private)))
                .map(str::to_owned)
                .collect()
        };
        assert_eq!(leaks(&labels), Vec::<String>::new());
        assert!(
            app.copy_rows
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .is_empty(),
            "no message body is drawn for copying"
        );
        // The same app unlocked shows them, so the check above means something.
        app.app_lock.release();
        let labels = accessible_labels(&mut app, &ctx);
        assert!(!leaks(&labels).is_empty());
    }

    /// Lays out each synthetic demo screen and checks that its controls fit the visible surface.
    #[test]
    fn a_blocked_contact_offers_unblocking_instead_of_the_composer() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let id = app
            .chats
            .iter()
            .find(|chat| chat.kind == crate::model::ChatKind::Direct && app.can_block(&chat.id))
            .map(|chat| chat.id.clone())
            .expect("the demo has a person to chat with");
        app.open_chat = Some(id.clone());
        app.chat_mut(&id).unwrap().blocked = true;
        render(&mut app, &ctx);
        ctx.enable_accesskit();
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 780.0),
                )),
                ..Default::default()
            },
            |ui| app.frame_ui(ui),
        );
        output.textures_delta.clear();
        let tree = output.platform_output.accesskit_update.unwrap();
        let labels: Vec<_> = tree
            .nodes
            .iter()
            .filter_map(|(_, node)| node.label().or_else(|| node.value()))
            .collect();
        assert!(labels.contains(&"You blocked this contact."), "{labels:?}");
        assert!(labels.contains(&"Unblock"), "{labels:?}");
        assert!(!labels.contains(&"Send message"), "{labels:?}");
        assert!(!labels.contains(&"Voice call"), "{labels:?}");
    }

    #[test]
    fn keeping_a_crop_stages_the_cropped_picture_and_remembers_its_original() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        apply_flags(&mut app, Some("crop"));
        render(&mut app, &ctx);
        let edit = app.picture_edit.clone().expect("the cropper is open");
        // A region well inside the picture, so the size proves the crop ran.
        app.picture_edit = Some(crate::model::PictureEdit {
            crop: crate::model::PictureCrop {
                x: 10,
                y: 20,
                width: 40,
                height: 30,
            },
            ..edit
        });
        app.actions.push(crate::model::Action::ApplyPictureEdit);
        render(&mut app, &ctx);
        crate::demo::tour::respond(&mut app);
        let staged = app.pending.first().expect("a picture is staged");
        let path = match &staged.item {
            crate::app::Pending::File(path) => path.clone(),
            _ => panic!("the crop should leave a file staged"),
        };
        assert_eq!(image::image_dimensions(&path).expect("reads"), (40, 30));
        assert!(
            app.picture_origins.contains_key(&staged.id),
            "the original is remembered against that attachment, so cropping again starts over from it"
        );
        assert!(app.picture_edit.is_none(), "keeping the crop closes it");
    }

    /// Keeping a drawn-on picture writes the marks into the staged file and
    /// remembers them apart, so they can still be taken back.
    #[test]
    fn keeping_marks_draws_them_and_reopening_finds_them_editable() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        apply_flags(&mut app, Some("picture-marks"));
        render(&mut app, &ctx);
        let edit = app.picture_edit.clone().expect("the editor is open");
        let (target, marks) = (edit.target, edit.marks.clone());
        assert_eq!(marks.len(), 5);
        let plain = crate::backend::picture_edit::write(
            &crate::model::PictureOrigin {
                marks: Vec::new(),
                ..edit.origin()
            },
            &app.dirs.media_cache_dir().join("plain"),
        )
        .expect("writes the picture without marks");
        app.actions.push(crate::model::Action::ApplyPictureEdit);
        render(&mut app, &ctx);
        crate::demo::tour::respond(&mut app);
        let at = app.staged_at(target).expect("still staged");
        let path = match &app.pending[at].item {
            crate::app::Pending::File(path) => path.clone(),
            _ => panic!("the edit leaves a file staged"),
        };
        assert_ne!(
            std::fs::read(&path).unwrap(),
            std::fs::read(&plain).unwrap(),
            "the marks are in the written picture"
        );
        app.actions.push(crate::model::Action::EditPicture(target));
        render(&mut app, &ctx);
        let again = app.picture_edit.as_ref().expect("the editor opened again");
        assert_eq!(again.marks, marks, "each mark can still be undone");
        assert!(
            matches!(&again.source, crate::model::PictureSource::File(source) if *source != path),
            "drawn from the original, not the written copy"
        );
    }

    /// Each drawing tool shows its own cursor over the picture instead of the
    /// system's, and the crop can be seen to move where it can be moved.
    #[test]
    fn the_picture_editors_cursor_follows_the_tool() {
        use crate::model::PictureTool;
        use egui::CursorIcon;
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        apply_flags(&mut app, Some("crop"));
        let at = egui::pos2(590.0, 390.0);
        let frame = |app: &mut App, pos: egui::Pos2| {
            // Hovering follows the widgets of the frame before.
            for _ in 0..2 {
                render_events(app, &ctx, vec![egui::Event::PointerMoved(pos)]);
            }
            let output = render_events(app, &ctx, vec![egui::Event::PointerMoved(pos)]);
            // The pointer's picture, by the texture it is painted from.
            let drawn: Vec<egui::TextureId> = output
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Rect(shape)
                        if shape.rect.size() == egui::Vec2::splat(44.0)
                            && shape.rect.contains(pos) =>
                    {
                        shape.brush.as_ref().map(|brush| brush.fill_texture_id)
                    }
                    _ => None,
                })
                .collect();
            (output.platform_output.cursor_icon, drawn)
        };
        let mut seen = Vec::new();
        for tool in PictureTool::ALL {
            if tool == PictureTool::Crop {
                continue;
            }
            app.picture_brush.tool = tool;
            let (icon, drawn) = frame(&mut app, at);
            assert_eq!(icon, CursorIcon::None, "{tool:?} draws its own cursor");
            assert_eq!(drawn.len(), 1, "{tool:?} shows one pointer");
            assert!(!seen.contains(&drawn), "{tool:?} looks like another tool");
            seen.push(drawn);
        }
        app.picture_brush.tool = PictureTool::Pen;
        for ink in crate::model::Ink::ALL {
            if ink == crate::model::Brush::default().ink {
                continue;
            }
            app.picture_brush.ink = ink;
            let (_, drawn) = frame(&mut app, at);
            assert_eq!(drawn.len(), 1, "{ink:?} shows one pointer");
            assert!(!seen.contains(&drawn), "{ink:?} looks like another ink");
            seen.push(drawn);
        }
        let (icon, _) = frame(&mut app, egui::pos2(4.0, 390.0));
        assert_eq!(icon, CursorIcon::Default, "beside the picture");

        app.picture_brush.tool = PictureTool::Crop;
        let (icon, _) = frame(&mut app, at);
        assert_eq!(icon, CursorIcon::Default, "the whole picture cannot move");
        let edit = app.picture_edit.as_mut().expect("the editor is open");
        let (width, height) = (edit.width, edit.height);
        edit.crop = crate::model::PictureCrop {
            x: width / 4,
            y: height / 4,
            width: width / 2,
            height: height / 2,
        };
        let (icon, _) = frame(&mut app, at);
        assert_eq!(icon, CursorIcon::Grab, "a smaller crop can");
    }

    /// A shared contact's buttons run across the foot of its bubble: to write
    /// to the person, and to save someone not known yet.
    #[test]
    fn a_shared_contacts_buttons_fill_the_foot_of_its_bubble() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        apply_flags(&mut app, Some("shared-contact"));
        let chat = SAMPLES[0].id;
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let rect = |part: egui::Id| ctx.data(|data| data.get_temp::<egui::Rect>(part));
        let bubble = |message: &str| crate::ui::conversation::bubble_id(chat, message);
        let button = |message: &str, index: usize| {
            rect(bubble(message).with(("contact-button", index)).with("rect"))
        };
        let whole =
            rect(bubble("shared-contact").with("rect")).expect("the received card is drawn");
        let write = button("shared-contact", 0).expect("its Message button");
        let add = button("shared-contact", 1).expect("its Add contact button");
        assert!((write.left() - whole.left()).abs() < 1.0);
        assert!((write.right() - add.left()).abs() < 1.0);
        assert!((add.right() - whole.right()).abs() < 1.0);
        for button in [write, add] {
            assert!((button.bottom() - whole.bottom()).abs() < 1.0);
        }

        // The person on the card we sent is known, so there is one button.
        let whole =
            rect(bubble("shared-contact-sent").with("rect")).expect("the sent card is drawn");
        let write = button("shared-contact-sent", 0).expect("its Message button");
        assert!(button("shared-contact-sent", 1).is_none());
        assert!((write.width() - whole.width()).abs() < 1.0);
        let press = |pressed| egui::Event::PointerButton {
            pos: write.center(),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for events in [
            vec![egui::Event::PointerMoved(write.center())],
            vec![press(true)],
            vec![press(false)],
        ] {
            render_events(&mut app, &ctx, events);
        }
        render(&mut app, &ctx);
        let known = SAMPLES
            .iter()
            .skip(1)
            .find(|sample| sample.id.ends_with("@s.whatsapp.net"))
            .expect("a sample person");
        assert_eq!(
            app.open_chat.as_deref(),
            Some(known.id),
            "it opens the chat"
        );
    }

    /// The editor's controls stay inside the window and clear of each other,
    /// from the smallest window ZapFast allows to a wide one, with the inks
    /// shown and without them.
    #[test]
    fn the_picture_editors_controls_fit_every_window() {
        let editor =
            egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("picture-editor"));
        for size in [
            egui::vec2(400.0, 300.0),
            egui::vec2(480.0, 720.0),
            egui::vec2(700.0, 500.0),
            egui::vec2(1180.0, 780.0),
        ] {
            for (page, mac) in [
                ("picture-marks", false),
                ("picture-marks", true),
                ("crop", false),
                ("crop", true),
            ] {
                let mut app = self::app();
                let ctx = egui::Context::default();
                app.attach(&ctx);
                if mac {
                    crate::theme::preview_macos(&ctx);
                }
                apply_flags(&mut app, Some(page));
                render_sized(&mut app, &ctx, size);
                let window = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
                let buttons: Vec<egui::Rect> = ctx.viewport(|viewport| {
                    viewport
                        .prev_pass
                        .widgets
                        .layers()
                        .filter(|(layer, _)| **layer == editor)
                        .flat_map(|(_, widgets)| widgets.iter())
                        // The area itself senses the window's whole size.
                        .filter(|widget| {
                            widget.visible
                                && widget.sense.senses_click()
                                && widget.interact_rect != window
                        })
                        // Not `interact_rect`, which is cut off at the window.
                        .map(|widget| widget.rect)
                        .collect()
                });
                if mac {
                    let lights = egui::Rect::from_min_size(
                        window.min,
                        egui::vec2(
                            crate::theme::traffic_light_inset(&ctx),
                            crate::theme::TOP_BAR_HEIGHT,
                        ),
                    );
                    assert!(
                        buttons
                            .iter()
                            .all(|button| !button.shrink(0.5).intersects(lights)),
                        "{page} at {size:?}: a button under the traffic lights"
                    );
                }
                let least = if page == "crop" { 10 } else { 20 };
                assert!(
                    buttons.len() >= least,
                    "{page} at {size:?}: {} buttons",
                    buttons.len()
                );
                for (at, button) in buttons.iter().enumerate() {
                    assert!(
                        window.contains_rect(*button),
                        "{page} at {size:?}: {button:?} leaves the window"
                    );
                    for other in &buttons[at + 1..] {
                        assert!(
                            !button.shrink(0.5).intersects(other.shrink(0.5)),
                            "{page} at {size:?}: {button:?} overlaps {other:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn reopening_a_cropped_pasted_picture_finds_its_pixels_again() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        apply_flags(&mut app, Some("staged"));
        render(&mut app, &ctx);
        let at = app
            .pending
            .iter()
            .position(|staged| matches!(staged.item, crate::app::Pending::Picture { .. }))
            .expect("the demo stages a pasted picture");
        let target = app.pending[at].id;
        let (rgba, width, height) = match &app.pending[at].item {
            crate::app::Pending::Picture {
                width,
                height,
                rgba,
                ..
            } => (rgba.clone(), *width as u32, *height as u32),
            _ => unreachable!(),
        };
        // What keeping a crop leaves behind: a file in the strip, and the
        // pixels it came from remembered against that attachment.
        app.pending[at].item = crate::app::Pending::File("/fixture/edited.jpg".into());
        app.picture_origins.insert(
            target,
            crate::model::PictureOrigin {
                source: crate::model::PictureSource::Pasted(rgba),
                file: None,
                width,
                height,
                crop: crate::model::PictureCrop::full(width, height),
                turns: 0,
                marks: Vec::new(),
            },
        );
        app.actions.push(crate::model::Action::EditPicture(target));
        render(&mut app, &ctx);
        assert!(
            matches!(
                app.picture_edit.as_ref().map(|edit| &edit.source),
                Some(crate::model::PictureSource::Pasted(_))
            ),
            "the cropper opened on the pixels it came from"
        );
        assert!(
            app.picture_texture.is_some(),
            "and found something to draw them with, rather than an empty frame"
        );
    }

    #[test]
    fn the_crop_page_opens_on_the_photo_it_stages() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        // Both pages at once: staged fills the strip before crop adds its own.
        apply_flags(&mut app, Some("staged,crop"));
        render(&mut app, &ctx);
        let edit = app.picture_edit.as_ref().expect("the cropper is open");
        let at = app.staged_at(edit.target).expect("the target is staged");
        let staged = match &app.pending[at].item {
            crate::app::Pending::File(path) => path.clone(),
            _ => panic!("the cropper points at the file it staged"),
        };
        assert!(
            matches!(&edit.source, crate::model::PictureSource::File(path) if *path == staged),
            "the editor and the staged attachment are the same picture"
        );
    }

    #[test]
    fn the_archive_failure_demo_keeps_the_chat_and_shows_the_error() {
        for flags in ["archive-failed", "archive-failed,light"] {
            let mut app = app();
            apply_flags(&mut app, Some(flags));
            let ctx = egui::Context::default();
            app.attach(&ctx);
            render(&mut app, &ctx);
            assert_eq!(app.open_chat.as_deref(), Some(SAMPLES[0].id));
            assert!(
                !app.chats
                    .iter()
                    .find(|chat| chat.id == SAMPLES[0].id)
                    .unwrap()
                    .archived
            );
            assert!(
                app.toasts
                    .iter()
                    .any(|toast| toast.message
                        == "Could not confirm archiving on WhatsApp. Try again")
            );
            app.actions.push(crate::model::Action::SetArchived(
                SAMPLES[0].id.into(),
                true,
            ));
            app.background_frame(&ctx);
            render(&mut app, &ctx);
            assert_eq!(app.open_chat.as_deref(), Some(SAMPLES[0].id));
            assert!(
                !app.chats
                    .iter()
                    .find(|chat| chat.id == SAMPLES[0].id)
                    .unwrap()
                    .archived
            );
            crate::demo::tour::respond(&mut app);
            render(&mut app, &ctx);
            assert!(
                app.chats
                    .iter()
                    .find(|chat| chat.id == SAMPLES[0].id)
                    .unwrap()
                    .archived
            );
            assert!(app.open_chat.is_none());
        }
    }

    #[test]
    fn composer_format_menu_preserves_selection_for_mouse_and_keyboard() {
        let mut app = app();
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        app.attach(&ctx);
        app.composer = "Hi 👋 café!".into();
        render(&mut app, &ctx);
        let id = egui::Id::unique("composer-text");
        let mut state = egui::TextEdit::load_state(&ctx, id).unwrap();
        state
            .cursor
            .set_char_range(Some(egui::text::CCursorRange::two(
                egui::text::CCursor::new(3),
                egui::text::CCursor::new(9),
            )));
        egui::TextEdit::store_state(&ctx, id, state);
        ctx.memory_mut(|memory| memory.request_focus(id));
        render(&mut app, &ctx);
        let rect = ctx.read_response(id).unwrap().rect;
        let at = rect.center();
        let secondary = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame_sized(
            &mut app,
            &ctx,
            780.0,
            vec![egui::Event::PointerMoved(at), secondary(true)],
        );
        frame_sized(&mut app, &ctx, 780.0, vec![secondary(false)]);
        let nodes = accessible_nodes(&mut app, &ctx, vec![]);
        let bold = nodes
            .iter()
            .find(|(label, _, _)| label == "Bold")
            .expect("Bold menu item")
            .2;
        frame_sized(&mut app, &ctx, 780.0, vec![egui::Event::PointerMoved(bold)]);
        frame_sized(&mut app, &ctx, 780.0, vec![primary(bold, true)]);
        frame_sized(&mut app, &ctx, 780.0, vec![primary(bold, false)]);
        assert_eq!(app.composer, "Hi *👋 café*!");
        assert_eq!(ctx.memory(|memory| memory.focused()), Some(id));
        frame_sized(
            &mut app,
            &ctx,
            780.0,
            vec![key(egui::Key::Z, egui::Modifiers::COMMAND)],
        );
        assert_eq!(
            app.composer, "Hi 👋 café!",
            "one Undo removes the formatting"
        );
        frame_sized(
            &mut app,
            &ctx,
            780.0,
            vec![key(
                egui::Key::Z,
                egui::Modifiers {
                    command: true,
                    shift: true,
                    ..Default::default()
                },
            )],
        );
        assert_eq!(app.composer, "Hi *👋 café*!");
    }

    #[test]
    fn an_unheard_voice_message_has_a_dot() {
        for (from_me, status, dot) in [
            (false, Delivery::None, true),
            (false, Delivery::Played, false),
            (true, Delivery::Read, false),
        ] {
            let mut app = app();
            apply_flags(&mut app, Some("audio-types"));
            let chat = app.open_chat.clone().unwrap();
            for row in &mut app.conversations.get_mut(&chat).unwrap().messages {
                row.from_me = from_me;
                row.status = status;
            }
            let ctx = egui::Context::default();
            app.attach(&ctx);
            render(&mut app, &ctx);
            let bubble = crate::ui::conversation::bubble_id(&chat, "audio-original");
            let shown = ctx.data(|data| data.get_temp::<egui::Rect>(bubble.with("unheard")));
            assert_eq!(shown.is_some(), dot, "from me: {from_me}, {status:?}");
            assert!(
                ctx.data(|data| {
                    data.get_temp::<egui::Rect>(
                        crate::ui::conversation::bubble_id(&chat, "audio-file").with("unheard"),
                    )
                })
                .is_none(),
                "an audio file has no dot"
            );
        }
    }

    fn frames(
        app: &mut App,
        ctx: &egui::Context,
        size: egui::Vec2,
    ) -> Vec<egui::epaint::ClippedShape> {
        let mut shapes = Vec::new();
        for _ in 0..3 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
            shapes = output.shapes;
        }
        shapes
    }

    fn rect(ctx: &egui::Context, id: egui::Id) -> Option<egui::Rect> {
        ctx.data(|data| data.get_temp::<egui::Rect>(id))
    }

    fn icon_tints(shapes: &[egui::epaint::ClippedShape], at: egui::Pos2) -> Vec<egui::Color32> {
        fn collect(shape: &egui::Shape, at: egui::Pos2, out: &mut Vec<egui::Color32>) {
            match shape {
                // The painter snaps the rectangle to pixels, so within one.
                egui::Shape::Rect(rect)
                    if rect.brush.is_some() && rect.rect.center().distance(at) < 1.0 =>
                {
                    out.push(rect.fill);
                }
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        collect(shape, at, out);
                    }
                }
                _ => {}
            }
        }
        let mut out = Vec::new();
        for shape in shapes {
            collect(&shape.shape, at, &mut out);
        }
        out
    }

    /// Our voice message shows a microphone beside its length, lit once
    /// they have played it; theirs and audio files never have one.
    #[test]
    fn our_voice_message_says_when_it_was_played() {
        for (from_me, status, mic, played) in [
            (true, Delivery::Pending, false, false),
            (true, Delivery::Delivered, true, false),
            (true, Delivery::Read, true, false),
            (true, Delivery::Played, true, true),
            (false, Delivery::Played, false, false),
        ] {
            let mut app = app();
            apply_flags(&mut app, Some("audio-types"));
            let chat = app.open_chat.clone().unwrap();
            for row in &mut app.conversations.get_mut(&chat).unwrap().messages {
                row.from_me = from_me;
                row.status = status;
            }
            let ctx = egui::Context::default();
            app.attach(&ctx);
            let shapes = frames(&mut app, &ctx, egui::vec2(1180.0, 780.0));
            let bubble = crate::ui::conversation::bubble_id(&chat, "audio-original");
            let shown = rect(&ctx, bubble.with("mic"));
            assert_eq!(shown.is_some(), mic, "from me: {from_me}, {status:?}");
            assert_eq!(
                rect(&ctx, bubble.with("played")).is_some(),
                played,
                "from me: {from_me}, {status:?}"
            );
            if let Some(shown) = shown {
                let frame = rect(&ctx, bubble.with("rect")).expect("voice bubble drawn");
                assert!(
                    frame.contains_rect(shown),
                    "the microphone is inside its bubble"
                );
                // Grey until played, then the read ticks' colour, both as
                // our bubble draws them.
                let inside = app.palette.on_bubble(true);
                let expected = if played {
                    inside.read
                } else {
                    inside.secondary
                };
                assert_ne!(inside.read, inside.secondary, "the two states differ");
                assert_eq!(
                    icon_tints(&shapes, shown.center()),
                    vec![expected],
                    "the microphone is painted once, in its colour: {status:?}"
                );
            }
            let file = crate::ui::conversation::bubble_id(&chat, "audio-file");
            assert!(
                rect(&ctx, file.with("mic")).is_none(),
                "an audio file has none"
            );
        }
    }

    /// One frame of a `width` by `height` window with `events`, returning
    /// what it drew.
    fn info_frame(
        app: &mut App,
        ctx: &egui::Context,
        (width, height): (f32, f32),
        events: Vec<egui::Event>,
    ) -> Vec<egui::epaint::ClippedShape> {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, height),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                app.background_frame(ui.ctx());
                app.frame_ui(ui);
            },
        );
        output.textures_delta.clear();
        output.shapes
    }

    /// A click at `at`, then a frame to apply what it asked for.
    fn info_click(app: &mut App, ctx: &egui::Context, size: (f32, f32), at: egui::Pos2) {
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        info_frame(
            app,
            ctx,
            size,
            vec![egui::Event::PointerMoved(at), button(true)],
        );
        info_frame(app, ctx, size, vec![button(false)]);
        info_frame(app, ctx, size, Vec::new());
    }

    /// A big group lists its first ten members in the panel's own scroll, a
    /// full row each rather than a strip of two, and View all opens the
    /// Members page, which lists everyone and searches them.
    #[test]
    fn a_big_groups_members_list_ten_and_view_all_opens_every_member() {
        use crate::ui::info::{member_matches_id, member_row_id, view_members_id};
        for size in [(1280.0, 800.0), (900.0, 600.0)] {
            let mut app = app();
            apply_flags(&mut app, Some("group-info-large"));
            let ctx = egui::Context::default();
            app.attach(&ctx);
            for _ in 0..3 {
                info_frame(&mut app, &ctx, size, Vec::new());
            }
            let members = app
                .chat(FAMILY)
                .map(|chat| app.participant_list(chat))
                .unwrap();
            assert_eq!(members.len(), LARGE_GROUP);
            let rect = |id| ctx.data(|data| data.get_temp::<egui::Rect>(id));
            let rows: Vec<egui::Rect> = members[..10]
                .iter()
                .map(|(member, _)| rect(member_row_id(member)).expect("an inline member"))
                .collect();
            assert!(
                members[10..]
                    .iter()
                    .all(|(member, _)| rect(member_row_id(member)).is_none()),
                "{size:?}: only ten members inline"
            );
            for row in &rows {
                assert_eq!(row.height(), 30.0, "{size:?}: a full row each");
            }
            let mut view_all = rect(view_members_id()).expect("View all");
            assert!(
                view_all.top() >= rows[9].bottom(),
                "{size:?}: after the rows"
            );
            // The panel scrolls on to View all, and a click opens the page.
            for _ in 0..20 {
                if view_all.bottom() <= size.1 {
                    break;
                }
                info_frame(
                    &mut app,
                    &ctx,
                    size,
                    vec![
                        egui::Event::PointerMoved(
                            view_all
                                .center()
                                .clamp(egui::Pos2::ZERO, egui::pos2(size.0 - 1.0, size.1 - 40.0)),
                        ),
                        egui::Event::MouseWheel {
                            unit: egui::MouseWheelUnit::Point,
                            delta: egui::vec2(0.0, -200.0),
                            phase: egui::TouchPhase::Move,
                            modifiers: egui::Modifiers::NONE,
                            source: egui::MouseWheelSource::Unknown,
                        },
                    ],
                );
                info_frame(&mut app, &ctx, size, Vec::new());
                view_all = rect(view_members_id()).unwrap();
            }
            let shapes = info_frame(&mut app, &ctx, size, Vec::new());
            assert!(
                drawn_text(&shapes)
                    .iter()
                    .any(|text| text == "View all (104 more)"),
                "{size:?}: View all says how many more"
            );
            info_click(&mut app, &ctx, size, view_all.center());
            assert_eq!(
                app.info.as_ref().map(|info| info.view),
                Some(InfoView::Members),
                "{size:?}: View all opens the page"
            );
            info_frame(&mut app, &ctx, size, Vec::new());
            let listed = |ctx: &egui::Context| {
                ctx.data(|data| data.get_temp::<usize>(member_matches_id()))
                    .unwrap()
            };
            assert_eq!(listed(&ctx), LARGE_GROUP, "{size:?}: everyone");
        }
    }

    /// The Members page searches names without regard to case or accents,
    /// and numbers by their digits; it starts empty each time it opens.
    #[test]
    fn the_members_page_searches_names_and_numbers() {
        use crate::ui::info::member_matches_id;
        let size = (1280.0, 800.0);
        let mut app = app();
        apply_flags(&mut app, Some("group-members"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let members = app
            .chat(FAMILY)
            .map(|chat| app.participant_list(chat))
            .unwrap();
        let count = |app: &mut App, query: &str| {
            app.info_member_search = query.to_owned();
            info_frame(app, &ctx, size, Vec::new());
            info_frame(app, &ctx, size, Vec::new());
            ctx.data(|data| data.get_temp::<usize>(member_matches_id()))
                .unwrap()
        };
        let named = |part: &str| {
            members
                .iter()
                .filter(|(_, name)| name.contains(part))
                .count()
        };
        assert_eq!(count(&mut app, ""), LARGE_GROUP);
        assert!(named("Günther") > 0);
        assert_eq!(count(&mut app, "GUNTHER"), named("Günther"));
        assert_eq!(count(&mut app, "anna"), named("Anna"));
        assert_eq!(count(&mut app, "+49 152 000 000"), 10, "a number's digits");
        assert_eq!(count(&mut app, "nobody by this name"), 0);
        // Back, and in again: the search starts over.
        for view in [InfoView::Overview, InfoView::Members] {
            app.actions.push(crate::model::Action::ShowInfo(view));
            info_frame(&mut app, &ctx, size, Vec::new());
        }
        assert!(app.info_member_search.is_empty());
        // A group we left has no members page.
        if let Some(chat) = app.chats.iter_mut().find(|chat| chat.id == FAMILY) {
            chat.left = true;
        }
        info_frame(&mut app, &ctx, size, Vec::new());
        assert_eq!(
            app.info.as_ref().map(|info| info.view),
            Some(InfoView::Overview)
        );
    }

    /// A long description shows its first six lines and Read more, which
    /// opens the rest in place; a short one shows in full without it.
    #[test]
    fn a_long_group_description_reads_more_in_place() {
        use crate::ui::info::read_more_id;
        fn description(shapes: &[egui::epaint::ClippedShape]) -> Option<(egui::Rect, usize)> {
            fn find(shape: &egui::Shape) -> Option<&egui::epaint::TextShape> {
                match shape {
                    egui::Shape::Text(text)
                        if text.galley.text().starts_with("Everything for the family") =>
                    {
                        Some(text)
                    }
                    egui::Shape::Vec(shapes) => shapes.iter().find_map(find),
                    _ => None,
                }
            }
            shapes.iter().find_map(|clipped| {
                find(&clipped.shape).map(|text| (clipped.clip_rect, text.galley.rows.len()))
            })
        }
        let size = (1280.0, 800.0);
        let mut app = app();
        apply_flags(&mut app, Some("group-info-large"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let mut shapes = Vec::new();
        for _ in 0..3 {
            shapes = info_frame(&mut app, &ctx, size, Vec::new());
        }
        let (clip, rows) = description(&shapes).expect("the description");
        assert!(rows > 6, "the sample runs past six lines");
        let line = clip.height() / 6.0;
        assert!(
            (14.0..=24.0).contains(&line),
            "six lines show: {}",
            clip.height()
        );
        let more = ctx
            .data(|data| data.get_temp::<egui::Rect>(read_more_id()))
            .expect("Read more");
        assert!(more.top() >= clip.bottom() - 1.0, "under the six lines");
        info_click(&mut app, &ctx, size, more.center());
        assert!(app.info_expanded.description);
        ctx.data_mut(|data| data.remove::<egui::Rect>(read_more_id()));
        let shapes = info_frame(&mut app, &ctx, size, Vec::new());
        let (clip, rows) = description(&shapes).expect("the description");
        assert!(
            clip.height() >= line * rows as f32 - 1.0,
            "every line shows"
        );
        assert!(
            ctx.data(|data| data.get_temp::<egui::Rect>(read_more_id()))
                .is_none(),
            "no Read more once open"
        );
        // Another chat's panel starts short again.
        app.actions
            .push(crate::model::Action::OpenInfo(SAMPLES[1].id.to_owned()));
        info_frame(&mut app, &ctx, size, Vec::new());
        assert!(!app.info_expanded.description);

        // A short description has no Read more.
        let mut app = self::app();
        apply_flags(&mut app, Some("group-info"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        for _ in 0..3 {
            info_frame(&mut app, &ctx, size, Vec::new());
        }
        assert!(
            ctx.data(|data| data.get_temp::<egui::Rect>(read_more_id()))
                .is_none()
        );
    }

    /// A person's groups in common list five, then View all, which shows the
    /// rest in the panel rather than in a scroll of their own.
    #[test]
    fn groups_in_common_show_five_and_view_all_shows_the_rest() {
        const JONAS: &str = "491701111111@s.whatsapp.net";
        use crate::ui::info::view_common_groups_id;
        let size = (1280.0, 800.0);
        let mut app = app();
        // Seven more groups with Jonas and us.
        for index in 0..7 {
            let mut chat = Chat::new(
                format!("12036300000000000{index}@g.us"),
                format!("Common group {index}"),
            );
            chat.participants = vec![JONAS.to_owned(), ME.to_owned()];
            app.chats.push(chat);
        }
        app.open_chat = Some(JONAS.to_owned());
        info_sample(&mut app, JONAS, InfoView::Overview);
        let ctx = egui::Context::default();
        app.attach(&ctx);
        // The panel's rows, not the chat list's.
        let groups = |shapes: &[egui::epaint::ClippedShape]| {
            fn find(shape: &egui::Shape, out: &mut usize) {
                match shape {
                    egui::Shape::Text(text)
                        if text.galley.text().starts_with("Common group") && text.pos.x > 800.0 =>
                    {
                        *out += 1
                    }
                    egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| find(shape, out)),
                    _ => {}
                }
            }
            let mut count = 0;
            for shape in shapes {
                find(&shape.shape, &mut count);
            }
            count
        };
        let mut shapes = Vec::new();
        for _ in 0..3 {
            shapes = info_frame(&mut app, &ctx, size, Vec::new());
        }
        let total = drawn_text(&shapes)
            .into_iter()
            .find_map(|text| {
                text.strip_suffix(" groups in common")
                    .and_then(|count| count.parse::<usize>().ok())
            })
            .expect("the heading");
        assert!(total > 5, "{total}");
        assert_eq!(groups(&shapes), 5);
        let more = format!("View all ({} more)", total - 5);
        assert!(drawn_text(&shapes).contains(&more), "{more}");
        let view_all = ctx
            .data(|data| data.get_temp::<egui::Rect>(view_common_groups_id()))
            .unwrap();
        assert!(view_all.bottom() <= size.1, "in view without scrolling");
        info_click(&mut app, &ctx, size, view_all.center());
        assert!(app.info_expanded.common_groups);
        let shapes = info_frame(&mut app, &ctx, size, Vec::new());
        assert!(!drawn_text(&shapes).contains(&more));
        assert_eq!(groups(&shapes), 7, "every group shows");
    }

    /// The text of every shape drawn.
    fn drawn_text(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
        fn texts(shape: &egui::Shape, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(text) => out.push(text.galley.text().to_owned()),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| texts(shape, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        for shape in shapes {
            texts(&shape.shape, &mut out);
        }
        out
    }

    #[test]
    fn a_lost_archive_key_offers_to_start_over_in_every_language() {
        for locale in [
            crate::i18n::Locale::English,
            crate::i18n::Locale::PortugueseBrazil,
        ] {
            let mut app = app();
            apply_flags(&mut app, Some("keyring"));
            app.locale = locale;
            let ctx = egui::Context::default();
            app.attach(&ctx);
            let start_over = crate::i18n::gettext(locale, "Start over…").into_owned();
            let size = (900.0, 700.0);
            info_frame(&mut app, &ctx, size, Vec::new());
            let shapes = info_frame(&mut app, &ctx, size, Vec::new());
            assert!(drawn_text(&shapes).contains(&start_over), "{start_over}");
        }
    }

    /// The info panel's header ends where the chat header beside it ends, so
    /// their edges meet in one line (#639).
    #[test]
    fn the_info_panel_header_ends_level_with_the_chat_header() {
        for page in ["group-info", "light,group-info", "messages,group-info"] {
            let mut app = app();
            let ctx = egui::Context::default();
            app.attach(&ctx);
            apply_flags(&mut app, Some(page));
            render(&mut app, &ctx);
            let chat = ctx
                .data(|data| data.get_temp::<egui::Rect>(crate::ui::conversation::header_rect_id()))
                .expect("the chat header");
            let edge = ctx
                .data(|data| data.get_temp::<f32>(crate::ui::info::header_edge_id()))
                .expect("the info header");
            assert_eq!(edge, chat.bottom(), "{page}");
        }
    }

    #[test]
    fn the_updates_list_and_viewer_show_the_saved_contact_name() {
        let (_ctx, drawn) = painted_texts("updates-viewer");
        let visible = |wanted: &str| drawn.iter().filter(|(text, _)| text == wanted).count();
        // The row and the viewer's header use the same name.
        assert_eq!(visible(SAMPLES[0].name), 2);
        assert_eq!(visible("Countess of Lovelace"), 0);
    }

    #[test]
    fn sent_group_invite_keeps_the_expiry_above_its_wrapped_caption() {
        let (_, drawn) = painted_texts("group-invitation");
        let rect = |needle: &str| {
            drawn
                .iter()
                .find(|(s, _)| s.contains(needle))
                .unwrap_or_else(|| panic!("missing {needle}"))
                .1
        };
        let name = rect("Book club");
        let status = rect("Invite expired");
        let caption = rect("Here is the invitation");
        assert!(name.bottom() <= status.top());
        assert!(status.bottom() <= caption.top());
        assert!(caption.height() > 1.5 * name.height(), "the note wraps");
        let previews: Vec<_> = drawn.iter().filter(|(s, _)| s == "View invite").collect();
        assert_eq!(previews.len(), 1);
        assert!(
            previews[0].1.bottom() < name.top(),
            "only the incoming invite can be opened"
        );
    }

    #[test]
    /// Checks all synthetic demo surfaces fit their tested window sizes and themes.
    fn every_surface_lays_out() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        for id in sample_ids() {
            apply_flags(&mut app, Some(id));
            render(&mut app, &ctx);
        }
        for page in [
            "export-chat",
            "export-chat,light",
            "export-chat-progress",
            "export-chat-progress,light",
            "chat-menu",
            "archive-failed",
            "archive-failed,light",
            "chat-header-menu",
            "channel",
            "meta-ai",
            "locked",
            "locked-open",
            "locked-prompt",
            "locked-setup",
            "app-lock",
            "app-lock-wrong",
            "app-lock-forgot",
            "app-lock-settings",
            "app-lock-setup",
            "new-chat",
            "new-contact-number",
            "carousel-viewer",
            "media-album",
            "media-album-before",
            "media-album-oversized",
            "media-album-oversized,light",
            "media-album-midnight",
            "media-album-midnight,light",
            "unnamed-group",
            "keyring",
            "interactive",
            "interactive-actions",
            "interactive-document",
            "interactive-media",
            "interactive-list",
            "interactive-list-dialog",
            "carousel",
            "carousel-pair",
            "poll-empty",
            "poll-voted",
            "poll-results",
            "message-info",
            "message-info-unknown",
            "message-info-partial",
            "message-info-direct",
            "motion",
            "motion-playing",
            "motion-preview",
            "motion-viewer",
            "voice-presence",
            "voice-bar",
            "lottie",
            "video",
            "video-playing",
            "shared-contact",
            "note-playing",
            "empty",
            "rtl",
            "disappearing",
            "disappearing-direct",
            "disappearing-off",
            "disappearing,group-info",
            "disappearing-direct,info",
            "disappearing-direct,info,timer-menu",
            "timer-notice",
            "disappearing-off,info",
            "settings",
            "settings-search=Notifications",
            "settings-search=System",
            "settings-search=Storage",
            "clear-media",
            "wallpaper",
            "wallpaper,light",
            "wallpaper,wallpaper-image",
            "wallpaper,wallpaper-image,light",
            "wallpaper,theme=Nord.json",
            "wallpaper-image",
            "update",
            "update-downloading",
            "update-ready",
            "update-failed",
            "update-managed",
            "themes",
            "settings,omarchy",
            "settings,omarchy-light",
            "poll",
            "poll-create",
            "theme=Catppuccin.json",
            "theme=Catppuccin Latte.json",
            "theme=Nord.json",
            "theme=Ristretto.json",
            "theme=Rose Pine.json",
            "theme=Rose Pine Moon.json",
            "theme=Rose Pine Dawn.json",
            "theme=Tokyo Night.json",
            "shortcuts",
            "about",
            "failed",
            "info",
            "mention-info",
            "info-media",
            "info-docs",
            "info-links",
            "group-info-large",
            "group-members",
            "group-info",
            "group-info-rename",
            "group-info-locked",
            "group-info-saving",
            "forward",
            "unlink",
            "leave-group",
            "left-group",
            "leave-channel",
            "toasts",
            "delete-chat",
            "clear-chat",
            "invite",
            "unread-divider",
            "quotes",
            "quote-jump",
            "select",
            "delete-message",
            "delete-message-mine",
            "remove-pack",
            "new-contact",
            "send-contact",
            "send-contact,light",
            "send-contact-confirm",
            "send-contact-group,light",
            "accounts",
            "accounts,light",
            "accounts-closed",
            "account-menu",
            "light",
            "archived",
            "communities",
            "communities,light",
            "communities-list",
            "communities-chat",
            "community-badges",
            "community-chat",
            "community-chat,light",
            "chat-search",
            "chat-search-day",
            "chat-search-rtl",
            "unread",
            "private",
            "favorites",
            "groups",
            "offline",
            "syncing",
            "picker",
            "picker-tone",
            "picker-tone-mixed",
            "stickers",
            "sticker-favorites",
            "sticker-received",
            "sticker-pack",
            "sticker-search",
            "sticker-animated",
            "sticker-add",
            "sticker-view",
            "sticker-uploading-menu",
            "sticker-pack-message",
            "sticker-maker",
            "sticker-pack-view",
            "typing",
            "composer-tools",
            "mention",
            "mention-everyone",
            "emoji-complete",
            "composer-markup",
            "composer-markup,light",
            "reply",
            "private-reply",
            "private-reply,light",
            "private-reply-menu",
            "private-reply-menu,light",
            "group-admin-message-menu",
            "group-admin-message-menu,light",
            "private-reply-locked-source",
            "private-reply-locked-source,light",
            "edit",
            "unsent-voice",
            "scrolled",
            "reactions",
            "typers",
            "nosidebar",
            "wide",
            "rail",
            "search",
            "staged",
            "attachment-draft-away",
            "attachment-draft-return",
            "large-paste",
            "message-keys",
            "message-key-menu",
            "crop",
            "picture-marks",
            "picture-marks,light",
            "picture-pixelate",
            "compose-emoji",
            "voice",
            "voice,voice-menu",
            "recording",
            "recording-paused",
            "preview",
            "gifs",
            "gifs-badkey",
            "react-menu",
            "starred",
            "star-menu",
            "react-picker",
            "react-picker-empty",
            "react-custom",
            "react-other",
            "calls",
            "calls-chat",
            "calls-info",
            "calls-missed",
            "calls-missed-none",
            "new-call",
            "call-entries",
            "call",
            "call-proxy",
            "call-proxy-asked",
            "call-without-proxy",
            "call-active",
            "pinned",
            "call-outgoing",
            "call-connecting",
            "call-failed",
            "call-devices",
            "settings-devices",
            "call-speaker-off",
            "call-ended",
            "call-group",
            "call-group-active",
            "call-group-video",
            "call-group-muted",
            "call-link",
            "call-link-confirm",
            "call-link-confirm-video",
            "call-link-confirm-proxy",
            "calls-link",
            "call-video",
            "call-video,light",
            "call-video-incoming",
            "call-video-off",
        ] {
            let mut app = self::app();
            apply_flags(&mut app, Some(page));
            render(&mut app, &ctx);
        }
        for page in ["login", "pair", "phone"] {
            let mut app = self::app();
            apply_flags(&mut app, Some(page));
            render(&mut app, &ctx);
            assert!(!app.is_linked());
        }
    }

    /// Where fastframe-titlebar draws the caption buttons for a footprint
    /// in a window `width` wide: GNOME's round ones from 14 to 42 points
    /// down, or Windows' square ones centred in the header's height.
    fn caption_rects(footprint: fastframe_titlebar::Footprint, width: f32) -> Vec<egui::Rect> {
        let linux = footprint.height < crate::theme::TOP_BAR_HEIGHT;
        let (top, bottom) = if linux {
            (0.0, 42.0)
        } else {
            (0.0, (footprint.height - 36.0) / 2.0 + 2.0 + 36.0)
        };
        let mut rects = Vec::new();
        if footprint.left > 0.0 {
            rects.push(egui::Rect::from_x_y_ranges(
                0.0..=footprint.left,
                top..=bottom,
            ));
        }
        if footprint.right > 0.0 {
            rects.push(egui::Rect::from_x_y_ranges(
                width - footprint.right..=width,
                top..=bottom,
            ));
        }
        rects
    }

    /// The clickable widgets of the last frame that lie under `rects`,
    /// leaving out what catches clicks across a whole screen or panel (the
    /// call screen's and the viewer's backdrops).
    fn widgets_under(ctx: &egui::Context, rects: &[egui::Rect]) -> Vec<(egui::Id, egui::Rect)> {
        let window = ctx.content_rect();
        ctx.viewport(|viewport| {
            viewport
                .prev_pass
                .widgets
                .layers()
                .flat_map(|(_, widgets)| widgets.iter())
                .filter(|widget| {
                    widget.enabled
                        && widget.visible
                        && widget.sense.senses_click()
                        && widget.interact_rect.is_positive()
                        && widget.interact_rect.height() < window.height() / 2.0
                        && widget.interact_rect.width() < window.width() * 0.9
                        && rects
                            .iter()
                            .any(|rect| rect.intersects(widget.interact_rect.shrink(0.5)))
                })
                .map(|widget| (widget.id, widget.interact_rect))
                .collect()
        })
    }

    /// Lays out a few frames of a window `size` points big.
    fn render_sized(app: &mut App, ctx: &egui::Context, size: egui::Vec2) {
        for _ in 0..4 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
        }
    }

    #[test]
    fn incoming_proxy_confirmation_fits_the_minimum_window_at_150_percent() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.locale = crate::i18n::Locale::English;
        app.settings.zoom = 1.5;
        apply_flags(&mut app, Some("call-proxy-asked"));
        // egui receives the window size in points after applying the zoom.
        let size = egui::vec2(400.0, 300.0) / app.settings.zoom;
        render_sized(&mut app, &ctx, size);
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                ..Default::default()
            },
            |ui| app.frame_ui(ui),
        );
        output.textures_delta.clear();
        let warning = crate::ui::dialogs::proxy_skipped_by_calls(app.locale);
        for label in [warning.as_str(), "Decline", "Answer anyway"] {
            assert!(
                output.shapes.iter().any(|clipped| matches!(
                    &clipped.shape,
                    egui::Shape::Text(text) if text.galley.text() == label
                        && clipped.clip_rect.contains_rect(text.visual_bounding_rect())
                )),
                "{label:?} should be fully visible"
            );
        }
    }

    /// With the title bar ZapFast draws on Windows and Linux, no header
    /// control lies under the caption buttons, at either end of the top edge
    /// and in each layout: GNOME's buttons at the right or the left, and
    /// Windows' taller row. Headers that reach a corner leave the buttons
    /// room beside their own controls, or move them down when narrow.
    #[test]
    fn header_controls_keep_clear_of_the_drawn_caption_buttons() {
        use fastframe_titlebar::Footprint;
        let footprints = [
            // GNOME elsewhere than GNOME: minimize, maximize and close.
            Footprint {
                left: 0.0,
                right: 3.0 * 36.0 + 14.0,
                height: 41.0,
            },
            // A button layout on the left, such as `close,minimize,maximize:`.
            Footprint {
                left: 3.0 * 36.0 + 14.0,
                right: 0.0,
                height: 41.0,
            },
            // Windows: three square buttons centred in the header's height.
            Footprint {
                left: 0.0,
                right: 3.0 * 36.0 + 5.0,
                height: crate::theme::TOP_BAR_HEIGHT,
            },
        ];
        let wide = egui::vec2(1180.0, 780.0);
        let narrow = egui::vec2(480.0, 720.0);
        let pages = [
            ("chat", wide),
            ("info", wide),
            ("chat-search", wide),
            ("empty", wide),
            ("chat", narrow),
            ("info", narrow),
            ("empty", narrow),
            ("chat", egui::vec2(700.0, 600.0)),
            // The call window is a window of its own, never under the main
            // window's caption buttons.
            ("calls-link", wide),
            ("settings", wide),
            ("settings", narrow),
            ("calls", wide),
            ("calls-info", wide),
            ("calls-info", narrow),
            // The rail beside the list, and alone beside a hidden list.
            ("nosidebar", wide),
            ("settings,nosidebar", wide),
            ("empty,nosidebar", wide),
            ("calls,nosidebar", wide),
            ("archived", wide),
            ("archived,nosidebar", wide),
            ("locked-open", wide),
            ("app-lock", wide),
            ("login", wide),
            ("offline", wide),
            ("offline,empty", wide),
            ("offline,settings", wide),
            ("preview", wide),
            ("crop", wide),
            ("picture-marks", wide),
            ("picture-marks", narrow),
        ];
        for footprint in footprints {
            for (page, size) in pages {
                let mut app = self::app();
                apply_flags(&mut app, Some(page));
                let ctx = egui::Context::default();
                app.attach(&ctx);
                crate::theme::preview_titlebar(&ctx, footprint);
                render_sized(&mut app, &ctx, size);
                let under = widgets_under(&ctx, &caption_rects(footprint, size.x));
                assert!(
                    under.is_empty(),
                    "{page} at {size:?} with {footprint:?}: {under:?} under the caption buttons"
                );
            }
        }
        // Without the room, the chat header's own buttons stand where the
        // caption buttons go: the check above sees them.
        let mut app = self::app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render_sized(&mut app, &ctx, wide);
        assert!(!widgets_under(&ctx, &caption_rects(footprints[0], wide.x)).is_empty());
    }

    /// Closing the chat while a clip plays must leave its controls clear of
    /// the caption buttons, even without a chat header above the voice bar.
    #[test]
    #[cfg_attr(
        target_os = "macos",
        ignore = "macOS has the traffic lights, never the drawn caption buttons"
    )]
    fn the_voice_bar_without_a_chat_keeps_clear_of_caption_buttons() {
        for footprint in [
            fastframe_titlebar::Footprint {
                left: 0.0,
                right: 113.0,
                height: crate::theme::TOP_BAR_HEIGHT,
            },
            fastframe_titlebar::Footprint {
                left: 122.0,
                right: 0.0,
                height: 41.0,
            },
        ] {
            for page in ["empty", "empty,nosidebar", "offline,empty"] {
                let mut app = self::app();
                let chat = app.open_chat.clone().unwrap();
                app.player.hold_paused("clip");
                app.play_clip_from(&chat);
                apply_flags(&mut app, Some(page));
                let ctx = egui::Context::default();
                app.attach(&ctx);
                crate::theme::preview_titlebar(&ctx, footprint);
                let size = egui::vec2(700.0, 600.0);
                render_sized(&mut app, &ctx, size);
                assert!(app.voice_elsewhere().is_some());
                let under = widgets_under(&ctx, &caption_rects(footprint, size.x));
                assert!(under.is_empty(), "{page} with {footprint:?}: {under:?}");
            }
        }
    }

    /// A header shares the caption row only at a corner it reaches: beside
    /// the buttons when its content fits, under them otherwise, and not at
    /// all below the row or away from the edge.
    #[test]
    fn a_header_makes_room_only_at_the_corner_it_reaches() {
        use crate::ui::{CaptionRoom, caption_room};
        let ctx = egui::Context::default();
        crate::theme::preview_titlebar(
            &ctx,
            fastframe_titlebar::Footprint {
                left: 50.0,
                right: 122.0,
                height: 41.0,
            },
        );
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1000.0, 700.0),
                )),
                ..Default::default()
            },
            |ui| {
                let ctx = ui.ctx();
                let rect = |x0: f32, y0: f32, x1: f32| {
                    egui::Rect::from_min_max(egui::pos2(x0, y0), egui::pos2(x1, y0 + 44.0))
                };
                // The conversation header, 14 points in from the right edge.
                assert_eq!(
                    caption_room(ctx, rect(334.0, 8.0, 986.0), 320.0),
                    CaptionRoom {
                        left: 0.0,
                        right: 108.0,
                        top: 0.0
                    }
                );
                // The chat list at the left, with the left-hand buttons.
                assert_eq!(
                    caption_room(ctx, rect(14.0, 8.0, 306.0), 200.0),
                    CaptionRoom {
                        left: 36.0,
                        right: 0.0,
                        top: 0.0
                    }
                );
                // Too narrow for its content beside both ends: under them.
                assert_eq!(
                    caption_room(ctx, rect(14.0, 8.0, 986.0), 900.0),
                    CaptionRoom {
                        left: 0.0,
                        right: 0.0,
                        top: 33.0
                    }
                );
                // Below the caption row, or between the corners: nothing.
                assert_eq!(
                    caption_room(ctx, rect(334.0, 60.0, 986.0), 320.0),
                    CaptionRoom::default()
                );
                assert_eq!(
                    caption_room(ctx, rect(334.0, 8.0, 700.0), 320.0),
                    CaptionRoom::default()
                );
            },
        );
        output.textures_delta.clear();
    }

    /// The drawn title bar's room goes in full screen, where the buttons go.
    #[test]
    fn the_drawn_caption_buttons_take_no_room_in_full_screen() {
        let ctx = egui::Context::default();
        crate::theme::preview_titlebar(
            &ctx,
            fastframe_titlebar::Footprint {
                left: 0.0,
                right: 122.0,
                height: 41.0,
            },
        );
        assert!(crate::theme::drawn_titlebar(&ctx));
        assert!(crate::theme::chrome_in_headers(&ctx));
        let mut input = egui::RawInput::default();
        input
            .viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .fullscreen = Some(true);
        let mut output = ctx.run_ui(input, |ui| {
            assert_eq!(
                crate::theme::caption_footprint(ui.ctx()),
                fastframe_titlebar::Footprint::default()
            );
            let room = crate::ui::caption_room(ui.ctx(), ui.max_rect(), 0.0);
            assert_eq!(room, crate::ui::CaptionRoom::default());
        });
        output.textures_delta.clear();
    }

    #[test]
    fn macos_headers_fit_when_zoomed_with_and_without_the_sidebar() {
        for zoom in [0.6, 1.0, 2.0] {
            for page in [
                "chat",
                "nosidebar",
                "settings",
                "settings,nosidebar",
                "empty,nosidebar",
                "rail",
                "settings,rail",
                "empty,rail",
                "archived",
                "offline",
                "login",
            ] {
                let mut app = self::app();
                app.settings.zoom = zoom;
                apply_flags(&mut app, Some(page));
                let ctx = egui::Context::default();
                app.attach(&ctx);
                crate::theme::preview_macos(&ctx);
                render(&mut app, &ctx);
                assert!(
                    (crate::theme::traffic_light_inset(&ctx) * ctx.zoom_factor() - 84.0).abs()
                        < 0.01
                );
                let mut input = egui::RawInput::default();
                input
                    .viewports
                    .get_mut(&egui::ViewportId::ROOT)
                    .unwrap()
                    .fullscreen = Some(true);
                let mut output = ctx.run_ui(input, |ui| {
                    assert_eq!(crate::theme::traffic_light_inset(ui.ctx()), 0.0);
                    app.frame_ui(ui);
                });
                output.textures_delta.clear();
            }
        }
    }

    /// Runs one frame with input events.
    pub(super) fn frame_with(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>) {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 780.0),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            },
        );
        output.textures_delta.clear();
    }

    /// A chat of `count` short text messages, alternating sides from an
    /// outgoing first one, opened and drawn at its end.
    fn sweep_chat(count: u32) -> (App, egui::Context, String) {
        let mut app = app();
        let chat = sample_ids()[0].to_owned();
        app.conversations.get_mut(&chat).unwrap().messages = (0..count)
            .map(|i| {
                message(
                    &chat,
                    &format!("m{i:03}"),
                    i % 2 == 0,
                    1_700_000_000 + i64::from(i),
                    Content::text(format!("message number {i}")),
                )
            })
            .collect();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        (app, ctx, chat)
    }

    /// Runs a copy input and follow-up frame, collecting clipboard writes.
    fn copied_text(app: &mut App, ctx: &egui::Context, event: egui::Event) -> Vec<String> {
        let mut copied = Vec::new();
        for events in [vec![event], Vec::new()] {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 780.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
            copied.extend(
                output
                    .platform_output
                    .commands
                    .into_iter()
                    .filter_map(|command| match command {
                        egui::OutputCommand::CopyText(text) => Some(text),
                        _ => None,
                    }),
            );
        }
        copied
    }

    /// Exports only selected messages in chat order, including off-screen text.
    #[test]
    fn selected_messages_copy_in_chat_order_including_offscreen_text() {
        let (mut app, ctx, chat) = sweep_chat(400);
        let conversation = app.conversations.get_mut(&chat).unwrap();
        conversation.messages[1].content = Content::text("*First* 👨‍👩‍👧‍👦\nsecond line");
        conversation.messages[399].content = Content::text("Last café 🇹🇷");
        app.selection = Some((chat.clone(), vec!["m399".into(), "m001".into()]));
        render(&mut app, &ctx);
        assert!(
            ctx.data(|data| data.get_temp::<egui::Rect>(
                crate::ui::conversation::bubble_id(&chat, "m001").with("body")
            ))
            .is_none(),
            "the first selected message is outside the virtualized viewport"
        );
        let copied = copied_text(&mut app, &ctx, egui::Event::Copy);
        assert_eq!(copied.len(), 1, "one clipboard write per copy command");
        let text = &copied[0];
        assert!(text.starts_with('['), "uses transcript sharing headers");
        assert!(text.contains("First 👨‍👩‍👧‍👦\nsecond line\n["), "{text}");
        assert!(text.ends_with("Last café 🇹🇷"), "{text}");
        assert!(
            !text.contains("message number"),
            "unselected rows are excluded"
        );
        assert_eq!(selected_ids(&app), ["m399", "m001"], "copy keeps selection");
    }

    /// Copy belongs to egui when the selected IDs or conversation are gone;
    /// available messages consume native and raw shortcuts with one write.
    #[test]
    fn selected_messages_consume_copy_only_when_loaded_text_exists() {
        for missing in [None, Some("messages"), Some("conversation")] {
            for copy in [
                vec![egui::Event::Copy],
                vec![key(egui::Key::C, egui::Modifiers::COMMAND)],
                vec![key(egui::Key::C, egui::Modifiers::CTRL)],
                vec![
                    egui::Event::Copy,
                    key(egui::Key::C, egui::Modifiers::COMMAND),
                ],
            ] {
                let (mut app, ctx, chat) = sweep_chat(2);
                let id = if missing == Some("messages") {
                    "deleted-message"
                } else {
                    "m001"
                };
                app.selection = Some((chat.clone(), vec![id.into()]));
                if missing == Some("conversation") {
                    app.conversations.remove(&chat);
                }
                let mut events = copy;
                events.push(egui::Event::Text("unrelated input".into()));
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        events: events.clone(),
                        ..Default::default()
                    },
                    |ui| {
                        crate::ui::keys::handle(&mut app, ui.ctx());
                        ui.ctx().input(|input| {
                            if missing.is_some() {
                                assert_eq!(input.events, events, "{missing:?}");
                            } else {
                                assert_eq!(input.events, events[events.len() - 1..]);
                            }
                        });
                    },
                );
                output.textures_delta.clear();
                if missing.is_some() {
                    assert!(app.actions.is_empty(), "no selected text to copy");
                } else {
                    assert!(matches!(
                        app.actions.as_slice(),
                        [crate::model::Action::CopyText(text)]
                            if text.ends_with("message number 1")
                    ));
                }
            }
        }
    }

    /// Whole-message exports resolve mentions and retain captions and media labels.
    #[test]
    fn selected_messages_copy_mentions_captions_and_media_labels() {
        let mut app = app();
        let chat = sample_ids()[0].to_owned();
        let conversation = app.conversations.get_mut(&chat).unwrap();
        let doc = conversation
            .messages
            .iter_mut()
            .find(|m| m.id == "ada-doc")
            .unwrap();
        if let Content::Document { caption, .. } = &mut doc.content {
            *caption = Some("*Notes* for @12345 🎉".into());
        }
        doc.mentions = vec![crate::model::MentionRef {
            user: "12345".into(),
            id: chat.clone(),
        }];
        app.selection = Some((chat, vec!["ada-voice".into(), "ada-doc".into()]));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let copied = copied_text(&mut app, &ctx, egui::Event::Copy);
        assert_eq!(copied.len(), 1);
        assert!(
            copied[0].contains("[document: Notes on the Engine.pdf] Notes for @Ada Lovelace 🎉"),
            "{}",
            copied[0]
        );
        assert!(
            copied[0].ends_with("[voice message, 0:42]"),
            "{}",
            copied[0]
        );
    }

    /// Visible text-field selections retain their normal clipboard handling.
    #[test]
    fn selected_messages_leave_copy_available_to_focused_search_text() {
        let (mut app, ctx, chat) = sweep_chat(2);
        app.selection = Some((chat, vec!["m001".into()]));
        app.search = "Ada".into();
        app.actions.push(crate::model::Action::FocusSearch);
        render(&mut app, &ctx);
        assert!(ctx.text_edit_focused());
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::A, egui::Modifiers::COMMAND)],
        );
        let copied = copied_text(&mut app, &ctx, egui::Event::Copy);
        assert_eq!(copied, ["Ada"], "copy belongs to the focused text field");
    }

    /// Dialogs and another chat must not export selected messages.
    #[test]
    fn selected_messages_do_not_copy_through_dialogs_or_other_chats() {
        let (mut app, ctx, chat) = sweep_chat(2);
        app.selection = Some((chat, vec!["m001".into()]));
        app.dialog = Some(crate::model::Dialog::Shortcuts);
        render(&mut app, &ctx);
        assert!(copied_text(&mut app, &ctx, egui::Event::Copy).is_empty());
        app.dialog = None;
        app.selection = Some(("another-chat".into(), vec!["m001".into()]));
        render(&mut app, &ctx);
        assert!(copied_text(&mut app, &ctx, egui::Event::Copy).is_empty());
    }

    /// Pasted transcript text in other messages must not add duplicate headers.
    #[test]
    fn selected_messages_copy_does_not_annotate_a_transcript_twice() {
        let (mut app, ctx, chat) = sweep_chat(4);
        let name = app.display_name(&chat);
        let first = format!("[{}] {name}: first", crate::util::copy_stamp(1_700_000_000));
        let second = format!(
            "[{}] {name}: second",
            crate::util::copy_stamp(1_700_000_001)
        );
        // Unselected messages contain a previously pasted transcript. The
        // text-selection annotator must not mistake our export for their text.
        app.conversations.get_mut(&chat).unwrap().messages = [
            Content::text("first"),
            Content::text("second"),
            Content::text(&first),
            Content::text(&second),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, content)| {
            message(
                &chat,
                &format!("m{i:03}"),
                false,
                1_700_000_000 + i as i64,
                content,
            )
        })
        .collect();
        app.selection = Some((chat, vec!["m000".into(), "m001".into()]));
        render(&mut app, &ctx);
        assert_eq!(
            copied_text(&mut app, &ctx, egui::Event::Copy),
            [format!("{first}\n{second}")]
        );
    }

    /// A newly hidden composer's stale focus must not delay copying the selection.
    #[test]
    fn selected_messages_copy_immediately_after_hiding_a_focused_composer() {
        let (mut app, ctx, _) = sweep_chat(2);
        app.composer = "unsent draft".into();
        app.actions.push(crate::model::Action::FocusComposer);
        render(&mut app, &ctx);
        assert!(ctx.text_edit_focused());
        app.actions
            .push(crate::model::Action::SelectMessage("m001".into()));
        let copied = copied_text(&mut app, &ctx, egui::Event::Copy);
        assert_eq!(copied.len(), 1, "a hidden composer must not swallow Copy");
        assert!(copied[0].ends_with("message number 1"));
        assert_eq!(app.composer, "unsent draft");
    }

    /// New chat with hundreds of contacts draws the rows near the view only,
    /// in name order, and a skipped row lets go of the first-match scroll it
    /// was given, so the same search again brings that match back into view.
    #[test]
    fn new_chat_draws_only_the_rows_near_view() {
        let mut app = app();
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        app.attach(&ctx);
        apply_flags(&mut app, Some("new-chat"));
        render(&mut app, &ctx);
        let id = |index: usize| format!("4915{index:08}@s.whatsapp.net");
        for index in 0..300 {
            app.contacts.insert(
                id(index),
                crate::model::Contact {
                    id: id(index),
                    full_name: Some(format!("Abe {index:03}")),
                    ..Default::default()
                },
            );
        }
        let revealed = crate::ui::chats::revealed_row_id();
        ctx.data_mut(|data| data.insert_temp(revealed, id(299)));
        for _ in 0..8 {
            render(&mut app, &ctx);
        }
        // The rows drawn, top to bottom by where they are on screen: the
        // tree's own order comes from a hash map.
        // A tall window, so the whole list is on screen: AccessKit names only
        // what is.
        // A clock, so the wheel's smooth scroll plays out.
        let clock = std::cell::Cell::new(10.0);
        let tall = || {
            clock.set(clock.get() + 0.2);
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 1400.0),
                )),
                time: Some(clock.get()),
                ..Default::default()
            }
        };
        // Buttons whose label starts with `prefix`, top to bottom.
        let buttons = |app: &mut App, prefix: &str| {
            ctx.run_ui(tall(), |ui| app.frame_ui(ui))
                .textures_delta
                .clear();
            // Turned on again, AccessKit sends the whole tree, not changes.
            ctx.enable_accesskit();
            let mut output = ctx.run_ui(tall(), |ui| app.frame_ui(ui));
            output.textures_delta.clear();
            let scale = ctx.pixels_per_point() as f64;
            let mut rows: Vec<(String, f32)> = output
                .platform_output
                .accesskit_update
                .expect("accessibility tree")
                .nodes
                .iter()
                .filter_map(|(_, node)| {
                    let label = node.label()?.to_owned();
                    let bounds = node.bounds()?;
                    (node.role() == egui::accesskit::Role::Button && label.starts_with(prefix))
                        .then(|| (label, ((bounds.y0 + bounds.y1) / 2.0 / scale) as f32))
                })
                .collect();
            rows.sort_by(|a, b| a.1.total_cmp(&b.1));
            rows.dedup_by(|a, b| a.0 == b.0);
            rows
        };
        let rows = |app: &mut App| buttons(app, "Abe ");
        let drawn = rows(&mut app);
        assert!(!drawn.is_empty(), "rows in view are drawn");
        assert!(drawn.len() < 100, "{} of 300 rows drawn", drawn.len());
        assert!(!drawn.iter().any(|(label, _)| label.starts_with("Abe 299")));
        let labels: Vec<_> = drawn.iter().map(|(label, _)| label.clone()).collect();
        let mut sorted = labels.clone();
        sorted.sort();
        assert_eq!(labels, sorted, "in name order on screen");
        // Every row keeps one pitch, so the rows skipped above a drawn one
        // took exactly their room.
        let pitch = drawn[1].1 - drawn[0].1;
        for pair in drawn.windows(2) {
            assert!(((pair[1].1 - pair[0].1) - pitch).abs() < 0.5, "{pair:?}");
        }
        assert!(
            labels[0].starts_with("Abe 000"),
            "the list starts at its top"
        );
        // The list, headed by our own row, shows 420 points; a row
        // whose centre is at `y` is wholly inside it, or it is clipped, laid
        // out near view but not seen.
        let list_top = drawn[0].1 - 1.5 * pitch;
        let in_view =
            |y: f32| y - pitch / 2.0 >= list_top - 1.0 && y + pitch / 2.0 <= list_top + 420.0 + 1.0;
        assert_eq!(
            ctx.data(|data| data.get_temp::<String>(revealed)),
            None,
            "a skipped row lets go of its scroll"
        );
        // Frames in the tall window, so the list scrolls in the layout the
        // rows are read from.
        let step = |app: &mut App, events: Vec<egui::Event>| {
            for events in [events, Vec::new(), Vec::new()] {
                let mut output =
                    ctx.run_ui(egui::RawInput { events, ..tall() }, |ui| app.frame_ui(ui));
                output.textures_delta.clear();
            }
        };
        // Tab walks down past the rows in view: the next row is drawn, so
        // focus reaches it, and the list scrolls it into view.
        let target = "Abe 030";
        let mut reached = false;
        for _ in 0..50 {
            step(
                &mut app,
                vec![egui::Event::Key {
                    key: egui::Key::Tab,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }],
            );
            if focused_label(&mut app, &ctx).is_some_and(|label| label.starts_with(target)) {
                reached = true;
                break;
            }
        }
        assert!(reached, "Tab reaches {target}");
        let at = rows(&mut app)
            .into_iter()
            .find(|(label, _)| label.starts_with(target))
            .map(|(_, y)| y)
            .expect("the focused row is drawn");
        assert!(in_view(at), "{target} scrolled into view at {at}");

        // A broad search, scrolled far down, cleared and typed again, shows
        // its first match again.
        let search = |app: &mut App, text: &str| {
            app.new_chat_search = text.into();
            step(app, Vec::new());
        };
        search(&mut app, "Abe 2");
        // Tab walks far down the matches, scrolling the first out of view.
        let tab = |app: &mut App| {
            step(
                app,
                vec![egui::Event::Key {
                    key: egui::Key::Tab,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }],
            );
        };
        let far = "Abe 215";
        let mut reached = false;
        for _ in 0..60 {
            tab(&mut app);
            if focused_label(&mut app, &ctx).is_some_and(|label| label.starts_with(far)) {
                reached = true;
                break;
            }
        }
        assert!(reached, "Tab reaches {far}");
        let first_in_view = |rows: &[(String, f32)]| {
            rows.iter()
                .find(|(label, _)| label.starts_with("Abe 200"))
                .is_some_and(|(_, y)| in_view(*y))
        };
        assert!(
            !first_in_view(&rows(&mut app)),
            "Tab scrolls the first match out of view"
        );
        search(&mut app, "");
        search(&mut app, "Abe 2");
        assert!(
            first_in_view(&rows(&mut app)),
            "the repeated search shows its first match again"
        );

        // A search still finds a far row, highlighted and drawn.
        search(&mut app, "Abe 299");
        assert!(
            rows(&mut app)
                .iter()
                .any(|(label, _)| label.starts_with("Abe 299"))
        );
    }

    /// Lets an eased key scroll's animation settle: tests advance time by the
    /// predicted ~1/60s per frame, and the animation lasts up to 0.3s.
    fn settle_key_scroll(app: &mut App, ctx: &egui::Context) {
        for _ in 0..10 {
            render(app, ctx);
        }
    }

    /// Resting the pointer on a chat row's cut-short preview shows the whole
    /// last message, sender first in a group; a preview that already fits
    /// shows nothing more, and neither does a row showing typing or a row
    /// whose menu is open.
    #[test]
    fn hovering_a_cut_short_preview_shows_the_whole_last_message() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let group = SAMPLES[4].id;
        let direct = SAMPLES[2].id;
        // The sample has someone typing here, which the row shows instead.
        let typing = SAMPLES[1].id;
        let long = "The venue moved to the courtyard because the hall is being painted, \
                    bring a jacket since it gets cold after sunset and the tail marker";
        let sender = "4930111222333@s.whatsapp.net";
        for chat in app.chats.iter_mut() {
            if chat.id == group || chat.id == typing {
                chat.last = Some(crate::model::LastMessage {
                    kind: None,
                    missed_call: false,
                    from_me: false,
                    sender: sender.into(),
                    sender_name: Some("Linus Example".into()),
                    summary: long.into(),
                    full: long.into(),
                    status: Delivery::Read,
                });
            } else if chat.id == direct {
                chat.last = Some(crate::model::LastMessage {
                    kind: None,
                    missed_call: false,
                    from_me: false,
                    sender: direct.into(),
                    sender_name: None,
                    summary: "Short one".into(),
                    full: "Short one".into(),
                    status: Delivery::Read,
                });
            }
        }
        let name = app.display_name_or(sender, Some("Linus Example"));
        let prefix = crate::ui::chats::sender_prefix(name.split_whitespace().next().unwrap());
        render(&mut app, &ctx);
        let long_area = ctx
            .read_response(crate::ui::chats::preview_id(group))
            .expect("a cut-short preview registers its hover area")
            .rect;
        assert!(
            ctx.read_response(crate::ui::chats::preview_id(direct))
                .is_none(),
            "a preview that fits registers none"
        );
        assert!(
            ctx.read_response(crate::ui::chats::preview_id(typing))
                .is_none(),
            "a row showing typing offers no tooltip"
        );
        // Rests the pointer on the preview line of `chat` past the tooltip
        // delay and returns every text painted in the last frame.
        let clock = std::cell::Cell::new(10.0);
        let rest_on = |app: &mut App, chat: &str| -> Vec<String> {
            let index = |id: &str| app.chats.iter().position(|row| row.id == id).unwrap();
            let offset = (index(chat) as f32 - index(group) as f32) * crate::theme::ROW_HEIGHT;
            let pos = long_area.left_center() + egui::vec2(20.0, offset);
            let mut shapes = Vec::new();
            for step in 0..6 {
                clock.set(clock.get() + 0.3);
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1180.0, 780.0),
                        )),
                        time: Some(clock.get()),
                        events: if step == 0 {
                            vec![egui::Event::PointerMoved(pos)]
                        } else {
                            Vec::new()
                        },
                        ..Default::default()
                    },
                    |ui| {
                        let ctx = ui.ctx().clone();
                        app.background_frame(&ctx);
                        app.frame_ui(ui);
                    },
                );
                output.textures_delta.clear();
                shapes = output.shapes;
            }
            shapes
                .into_iter()
                .filter_map(|clipped| match clipped.shape {
                    egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                    _ => None,
                })
                .collect()
        };

        // A galley keeps its whole text however much of it shows, so the
        // row's own preview counts once and the tooltip adds a second.
        let count = |texts: &[String], needle: &str| {
            texts.iter().filter(|text| text.contains(needle)).count()
        };
        let texts = rest_on(&mut app, group);
        assert!(
            texts
                .iter()
                .any(|text| text.starts_with(&prefix) && text.contains("tail marker")),
            "the tooltip shows the whole message after the group sender: {texts:?}"
        );

        let texts = rest_on(&mut app, direct);
        assert_eq!(
            count(&texts, "Short one"),
            1,
            "a preview that fits shows no tooltip"
        );
        assert_eq!(
            count(&texts, "tail marker"),
            1,
            "only the group row shows it"
        );

        app.open_chat_menu = Some(group.into());
        let texts = rest_on(&mut app, group);
        assert_eq!(
            count(&texts, "tail marker"),
            1,
            "an open menu hides the tooltip"
        );
    }

    /// A chat row runs the last message's lines together, so a short first
    /// line reads on into the next and ends in an ellipsis, in either script.
    #[test]
    fn a_chat_preview_runs_the_message_lines_together() {
        fn texts(shape: &egui::Shape, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(text) => out.push(text.galley.text().to_owned()),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| texts(shape, out)),
                _ => {}
            }
        }
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let english = "Hi there\nYour class is at six,\n\nplease come ten minutes early";
        let hebrew = "שלום\nהאימון מחר בשש בערב,\n\nנא להגיע עשר דקות לפני";
        for (chat, full) in [(SAMPLES[2].id, english), (SAMPLES[3].id, hebrew)] {
            let chat = app.chats.iter_mut().find(|row| row.id == chat).unwrap();
            chat.last = Some(crate::model::LastMessage {
                kind: None,
                missed_call: false,
                from_me: false,
                sender: chat.id.clone(),
                sender_name: None,
                summary: full.lines().next().unwrap().into(),
                full: full.into(),
                status: Delivery::Read,
            });
        }
        let mut shapes = Vec::new();
        for _ in 0..3 {
            shapes = frame_sized(&mut app, &ctx, 780.0, Vec::new());
        }
        let mut drawn = Vec::new();
        for clipped in &shapes {
            texts(&clipped.shape, &mut drawn);
        }
        assert!(
            drawn
                .iter()
                .any(|text| text.starts_with("Hi there Your class is at six,")),
            "the second line follows the first: {drawn:?}"
        );
        assert!(
            drawn
                .iter()
                .any(|text| text.starts_with("שלום האימון") && text.ends_with('…')),
            "a right-to-left row reads on and ends in an ellipsis: {drawn:?}"
        );
    }

    fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    /// A starred row is dated when its message was sent, not when it was
    /// starred, as on the phone (#882).
    #[test]
    fn starred_rows_show_the_message_date() {
        fn texts(shape: &egui::Shape, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(text) => out.push(text.galley.text().to_owned()),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| texts(shape, out)),
                _ => {}
            }
        }
        let mut app = app();
        apply_flags(&mut app, Some("starred"));
        let sent = jiff::Timestamp::now().as_second() - 40 * 86_400;
        let starred = sent + 20 * 86_400;
        let entry = app.starred.first_mut().expect("a starred sample");
        entry.message.timestamp = sent;
        entry.starred_at = starred;
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let mut shapes = Vec::new();
        for _ in 0..3 {
            shapes = frame_sized(&mut app, &ctx, 780.0, Vec::new());
        }
        let mut drawn = Vec::new();
        for clipped in &shapes {
            texts(&clipped.shape, &mut drawn);
        }
        assert!(drawn.contains(&crate::util::moment_stamp(app.locale, sent)));
        assert!(!drawn.contains(&crate::util::moment_stamp(app.locale, starred)));
    }

    /// The panel says when a contact was last seen as the chat header does:
    /// with the day and the time, in the reader's language.
    #[test]
    fn the_panel_says_when_a_contact_was_last_seen_as_the_header_does() {
        fn texts(shape: &egui::Shape, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(text) => out.push(text.galley.text().to_owned()),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| texts(shape, out)),
                _ => {}
            }
        }
        let mut app = app();
        apply_flags(&mut app, Some("info"));
        let chat = app.open_chat.clone().expect("a chat");
        let seen = jiff::Timestamp::now().as_second() - 86_400;
        app.presence.insert(
            chat,
            crate::app::Presence {
                online: false,
                last_seen: Some(seen),
            },
        );
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let mut shapes = Vec::new();
        for _ in 0..3 {
            shapes = frame_sized(&mut app, &ctx, 780.0, Vec::new());
        }
        let mut drawn = Vec::new();
        for clipped in &shapes {
            texts(&clipped.shape, &mut drawn);
        }
        let line = crate::util::last_seen(app.locale, seen);
        assert_eq!(
            drawn.iter().filter(|text| **text == line).count(),
            2,
            "the header and the panel both say {line:?}"
        );
    }

    /// The info pages open the panel on the sample chat, listed from the
    /// sample's own messages: the overview, and each tab of the media view,
    /// with something to show on every one.
    #[test]
    fn info_pages_open_the_panel_on_each_view_with_content() {
        use crate::model::{InfoView, MediaTab};
        for (page, view) in [
            ("info", InfoView::Overview),
            ("info-media", InfoView::Media(MediaTab::Media)),
            ("info-docs", InfoView::Media(MediaTab::Docs)),
            ("info-links", InfoView::Media(MediaTab::Links)),
        ] {
            let mut app = app();
            apply_flags(&mut app, Some(page));
            let info = app
                .info
                .as_ref()
                .unwrap_or_else(|| panic!("{page} opens the panel"));
            assert_eq!(info.view, view, "{page}");
            assert_eq!(info.chat, app.open_chat.clone().expect("a chat"), "{page}");
            let listing = app.info_media.as_ref().expect("the sample is listed");
            assert!(listing.media.len() >= 3, "{page}: pictures and a video");
            assert!(
                listing
                    .media
                    .iter()
                    .any(|row| matches!(row.content, Content::Video { .. })),
                "{page}: a video"
            );
            assert!(!listing.docs.is_empty(), "{page}: a document");
            assert!(!listing.links.is_empty(), "{page}: a link");
            let ctx = egui::Context::default();
            app.attach(&ctx);
            render(&mut app, &ctx);
            assert_eq!(
                ctx.data(|data| data.get_temp::<bool>(crate::ui::info::docked_id())),
                Some(true),
                "{page}: the panel is drawn beside the chat"
            );
        }
        // The group has media of its own to show.
        let mut app = app();
        apply_flags(&mut app, Some("group-info"));
        let listing = app.info_media.as_ref().expect("the group is listed");
        assert!(!listing.media.is_empty(), "the group's photo");
    }

    /// The group dialog offers the pencil and the photo menu only when we may
    /// change the group's info, and not while a change is on its way.
    #[test]
    fn group_info_offers_editing_only_when_allowed() {
        use crate::ui::info::{group_name_button_id, group_photo_id};
        for (page, offered) in [
            ("group-info", true),
            ("group-info-locked", false),
            ("group-info-saving", false),
        ] {
            let mut app = app();
            let ctx = egui::Context::default();
            app.attach(&ctx);
            apply_flags(&mut app, Some(page));
            render(&mut app, &ctx);
            let drawn = |id| ctx.data(|data| data.get_temp::<egui::Rect>(id)).is_some();
            assert_eq!(drawn(group_name_button_id()), offered, "{page}: the pencil");
            assert_eq!(drawn(group_photo_id()), offered, "{page}: the photo menu");
        }
    }

    /// Known timers show their duration; an editable chat with no known timer
    /// offers the control without guessing that disappearing messages are off.
    #[test]
    fn chat_info_says_the_timer_without_guessing_unknown_values() {
        use crate::ui::dialogs::disappearing_timer_id;
        for (page, expected) in [
            (
                "disappearing,group-info",
                Some("Disappearing messages: 24 hours"),
            ),
            (
                "disappearing-direct,info",
                Some("Disappearing messages: 7 days"),
            ),
            ("disappearing-off,info", Some("Disappearing messages: Off")),
            ("group-info", Some("Disappearing messages")),
            ("info", Some("Disappearing messages")),
        ] {
            let mut app = app();
            let ctx = egui::Context::default();
            app.attach(&ctx);
            apply_flags(&mut app, Some(page));
            render(&mut app, &ctx);
            let drawn = ctx
                .data(|data| {
                    data.get_temp::<Option<crate::ui::dialogs::TimerRow>>(disappearing_timer_id())
                })
                .flatten();
            assert_eq!(
                drawn.as_ref().map(|row| row.text.as_str()),
                expected,
                "{page}: the timer row"
            );
            let Some(row) = drawn else { continue };
            // The row stays inside the dialog, whatever a translation measures.
            let width = ctx.content_rect().width();
            assert!(
                row.rect.width() <= width,
                "{page}: {} wider than the window",
                row.rect.width()
            );
            assert!(row.rect.height() > 0.0, "{page}: drawn with no height");
        }
    }

    /// A chat whose timer is not known draws no row, even in the same context
    /// that just drew one: the marker records each frame, so the last frame's
    /// row cannot be read back as this frame's.
    #[test]
    fn the_timer_row_does_not_outlive_its_chat() {
        use crate::ui::dialogs::disappearing_timer_id;
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        apply_flags(&mut app, Some("disappearing-off,info"));
        render(&mut app, &ctx);
        let drawn = |ctx: &egui::Context| {
            ctx.data(|data| {
                data.get_temp::<Option<crate::ui::dialogs::TimerRow>>(disappearing_timer_id())
            })
            .flatten()
        };
        assert_eq!(
            drawn(&ctx).map(|row| row.text),
            Some("Disappearing messages: Off".to_owned())
        );

        // The same panel, now a chat whose timer nobody has mentioned.
        app.open_chat = Some(SAMPLES[3].id.to_owned());
        info_sample(&mut app, SAMPLES[3].id, InfoView::Overview);
        render(&mut app, &ctx);

        assert!(
            drawn(&ctx).is_some_and(|row| row.text == "Disappearing messages"),
            "the next chat offers a timer without reusing the previous value"
        );
    }

    #[test]
    fn group_description_is_shown_in_group_info() {
        let mut app = app();
        apply_flags(&mut app, Some("group-info"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let mut shapes = Vec::new();
        for _ in 0..3 {
            shapes = frame_sized(&mut app, &ctx, 800.0, Vec::new());
        }
        fn has_heading(shape: &egui::Shape) -> bool {
            match shape {
                egui::Shape::Text(text) => text.galley.text() == "Description",
                egui::Shape::Vec(shapes) => shapes.iter().any(has_heading),
                _ => false,
            }
        }
        assert!(shapes.iter().any(|shape| has_heading(&shape.shape)));
    }

    #[test]
    fn group_description_layout_handles_absent_and_long_text_in_both_themes() {
        fn description_shape(shape: &egui::Shape) -> Option<&egui::epaint::TextShape> {
            match shape {
                egui::Shape::Text(text)
                    if text.galley.text().starts_with("Description fixture") =>
                {
                    Some(text)
                }
                egui::Shape::Vec(shapes) => shapes.iter().find_map(description_shape),
                _ => None,
            }
        }
        fn has_heading(shape: &egui::Shape) -> bool {
            match shape {
                egui::Shape::Text(text) => text.galley.text() == "Description",
                egui::Shape::Vec(shapes) => shapes.iter().any(has_heading),
                _ => false,
            }
        }
        let long = (0..40)
            .map(|line| format!("Description fixture line {line} 🦀"))
            .collect::<Vec<_>>()
            .join("\n");
        for page in ["group-info", "group-info,light"] {
            for (width, height) in [(1280.0, 800.0), (900.0, 600.0)] {
                for description in [
                    None,
                    Some(""),
                    Some("Description fixture first 🦀\nSecond line\nThird line"),
                    Some(long.as_str()),
                ] {
                    let mut app = app();
                    apply_flags(&mut app, Some(page));
                    app.chats
                        .iter_mut()
                        .find(|chat| chat.id == SAMPLES[1].id)
                        .unwrap()
                        .group_description = description.map(str::to_owned);
                    let ctx = egui::Context::default();
                    app.attach(&ctx);
                    let mut shapes = Vec::new();
                    for _ in 0..3 {
                        let mut output = ctx.run_ui(
                            egui::RawInput {
                                screen_rect: Some(egui::Rect::from_min_size(
                                    egui::Pos2::ZERO,
                                    egui::vec2(width, height),
                                )),
                                ..Default::default()
                            },
                            |ui| {
                                app.background_frame(ui.ctx());
                                app.frame_ui(ui);
                            },
                        );
                        shapes = std::mem::take(&mut output.shapes);
                        output.textures_delta.clear();
                    }
                    assert_eq!(
                        shapes.iter().any(|shape| has_heading(&shape.shape)),
                        description.is_some_and(|text| !text.is_empty()),
                        "{page}, {width}x{height}"
                    );
                    if description.is_some_and(|text| !text.is_empty()) {
                        fn footer(shape: &egui::Shape) -> Option<&egui::epaint::TextShape> {
                            match shape {
                                egui::Shape::Text(text) if text.galley.text() == "Archive" => {
                                    Some(text)
                                }
                                egui::Shape::Vec(shapes) => shapes.iter().find_map(footer),
                                _ => None,
                            }
                        }
                        let footer = shapes
                            .iter()
                            .find_map(|shape| footer(&shape.shape))
                            .expect("the panel actions are drawn");
                        assert!(
                            footer.pos.y >= 0.0
                                && footer.pos.y + footer.galley.rect.max.y <= height,
                            "the panel actions stay on screen: {page}, {width}x{height}"
                        );
                        let (clipped, text) = shapes
                            .iter()
                            .find_map(|clipped| {
                                description_shape(&clipped.shape).map(|text| (clipped, text))
                            })
                            .expect("the description is drawn");
                        if description == Some(long.as_str()) {
                            assert!(
                                text.galley.text().contains("line 39"),
                                "all lines remain available to scroll"
                            );
                            assert!(text.galley.rows.len() >= 40);
                        }
                        assert!(
                            clipped.clip_rect.height() <= 121.0,
                            "description scroll area stays bounded"
                        );
                        assert!(
                            clipped.clip_rect.min.y >= 0.0 && clipped.clip_rect.max.y <= height
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn group_description_can_be_selected_and_copied_with_line_breaks_and_emoji() {
        let mut app = app();
        apply_flags(&mut app, Some("group-info"));
        let description = "Description fixture 🦀\nSecond line";
        app.chats
            .iter_mut()
            .find(|chat| chat.id == SAMPLES[1].id)
            .unwrap()
            .group_description = Some(description.into());
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let draw = |app: &mut App, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1280.0, 800.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    app.background_frame(ui.ctx());
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
            output
        };
        let mut output = draw(&mut app, Vec::new());
        for _ in 0..2 {
            output = draw(&mut app, Vec::new());
        }
        fn find(shape: &egui::Shape) -> Option<&egui::epaint::TextShape> {
            match shape {
                egui::Shape::Text(text)
                    if text.galley.text().starts_with("Description fixture") =>
                {
                    Some(text)
                }
                egui::Shape::Vec(shapes) => shapes.iter().find_map(find),
                _ => None,
            }
        }
        let text = output
            .shapes
            .iter()
            .find_map(|shape| find(&shape.shape))
            .expect("description label");
        let start = text.pos
            + text
                .galley
                .rows
                .first()
                .unwrap()
                .rect()
                .left_center()
                .to_vec2()
            + egui::vec2(1.0, 0.0);
        let end = text.pos
            + text
                .galley
                .rows
                .last()
                .unwrap()
                .rect()
                .right_center()
                .to_vec2()
            + egui::vec2(4.0, 0.0);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        draw(
            &mut app,
            vec![egui::Event::PointerMoved(start), button(start, true)],
        );
        draw(&mut app, vec![egui::Event::PointerMoved(end)]);
        draw(&mut app, vec![button(end, false)]);
        let copied = draw(&mut app, vec![egui::Event::Copy]);
        assert!(copied.platform_output.commands.iter().any(
            |command| matches!(command, egui::OutputCommand::CopyText(text) if text == description)
        ));
    }

    /// A web address in a group's description opens when clicked (#1105).
    #[test]
    fn links_in_a_group_description_open() {
        let mut app = app();
        apply_flags(&mut app, Some("group-info"));
        app.chats
            .iter_mut()
            .find(|chat| chat.id == SAMPLES[1].id)
            .unwrap()
            .group_description = Some("Description fixture https://example.com/sheet".into());
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let draw = |app: &mut App, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1280.0, 800.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    app.background_frame(ui.ctx());
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
            output
        };
        let mut output = draw(&mut app, Vec::new());
        for _ in 0..2 {
            output = draw(&mut app, Vec::new());
        }
        fn find(shape: &egui::Shape) -> Option<&egui::epaint::TextShape> {
            match shape {
                egui::Shape::Text(text)
                    if text.galley.text().starts_with("Description fixture") =>
                {
                    Some(text)
                }
                egui::Shape::Vec(shapes) => shapes.iter().find_map(find),
                _ => None,
            }
        }
        let text = output
            .shapes
            .iter()
            .find_map(|shape| find(&shape.shape))
            .expect("description label");
        let row = text.galley.rows.first().unwrap().rect();
        // The address ends the line: its last characters are the link.
        let on_link = text.pos + row.right_center().to_vec2() - egui::vec2(6.0, 0.0);
        let opened = |output: &egui::FullOutput| {
            output.platform_output.commands.iter().any(|command| {
                matches!(command, egui::OutputCommand::OpenUrl(open) if open.url == "https://example.com/sheet")
            })
        };
        let button = |pressed| egui::Event::PointerButton {
            pos: on_link,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        draw(
            &mut app,
            vec![egui::Event::PointerMoved(on_link), button(true)],
        );
        let released = draw(&mut app, vec![button(false)]);
        let after = draw(&mut app, Vec::new());
        assert!(opened(&released) || opened(&after));
    }

    /// The pencil opens the name editor; Enter renames the group on WhatsApp,
    /// an unchanged name sends nothing, and Escape cancels without closing the
    /// dialog. The photo opens its menu.
    #[test]
    fn a_group_is_renamed_from_its_info_dialog() {
        use crate::backend::Command;
        use crate::ui::info::{group_name_button_id, group_photo_id};
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.backend.record_demo_commands();
        apply_flags(&mut app, Some("group-info"));
        render(&mut app, &ctx);
        let group = SAMPLES[1].id;
        let click = |app: &mut App, id: egui::Id| {
            let pos = ctx
                .data(|data| data.get_temp::<egui::Rect>(id))
                .expect("the control is on screen")
                .center();
            let press = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame_with(app, &ctx, vec![egui::Event::PointerMoved(pos), press(true)]);
            frame_with(app, &ctx, vec![press(false)]);
            render(app, &ctx);
        };
        let enter = |app: &mut App| {
            frame_with(
                app,
                &ctx,
                vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
            );
            render(app, &ctx);
            app.backend.take_demo_commands()
        };

        click(&mut app, group_name_button_id());
        assert_eq!(app.group_name_edit.as_deref(), Some("Rust Berlin"));
        // Unchanged: the editor closes and nothing is sent.
        let sent = enter(&mut app);
        assert!(app.group_name_edit.is_none());
        assert!(
            !sent
                .iter()
                .any(|command| matches!(command, Command::SetGroupName { .. })),
            "an unchanged name is not sent"
        );

        click(&mut app, group_name_button_id());
        app.group_name_edit = Some("  Rust Berlin meetups ".into());
        render(&mut app, &ctx);
        let sent = enter(&mut app);
        assert!(
            sent.iter().any(|command| matches!(command,
                Command::SetGroupName { chat, name }
                    if chat == group && name == "Rust Berlin meetups")),
            "Enter renames the group, trimmed"
        );
        assert!(app.group_name_edit.is_none());
        assert_eq!(
            app.chat(group).map(|chat| chat.name.as_str()),
            Some("Rust Berlin"),
            "the name waits for WhatsApp to accept it"
        );

        click(&mut app, group_name_button_id());
        assert!(app.group_name_edit.is_some());
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Escape, egui::Modifiers::NONE)],
        );
        render(&mut app, &ctx);
        assert!(app.group_name_edit.is_none(), "Escape cancels the rename");
        assert!(app.info.is_some(), "and keeps the panel");

        click(&mut app, group_photo_id());
        assert!(egui::Popup::is_any_open(&ctx), "the photo opens its menu");
        app.actions
            .push(crate::model::Action::RemoveGroupPicture(group.into()));
        render(&mut app, &ctx);
        assert!(
            app.backend
                .take_demo_commands()
                .iter()
                .any(|command| matches!(
                    command,
                    Command::SetGroupPicture { chat, jpeg: None } if chat == group
                )),
            "Remove photo asks WhatsApp to remove it"
        );
    }

    /// The photo of a group we can edit opens a menu, whose first row shows
    /// the photo in the viewer (#1451). A group without one has nothing to view.
    #[test]
    fn a_group_photo_can_be_viewed_from_its_menu() {
        for with_photo in [true, false] {
            let mut app = app();
            let ctx = egui::Context::default();
            app.attach(&ctx);
            apply_flags(&mut app, Some("group-info"));
            let group = SAMPLES[1].id;
            if !with_photo {
                app.avatars.insert(group.into(), None);
                app.avatars_full.insert(group.into(), None);
            }
            let photo = app.avatar_full(group).or_else(|| app.avatar(group));
            assert_eq!(photo.is_some(), with_photo);
            let size = (1180.0, 780.0);
            info_frame(&mut app, &ctx, size, Vec::new());
            let pos = ctx
                .data(|data| data.get_temp::<egui::Rect>(crate::ui::info::group_photo_id()))
                .expect("the photo is on screen")
                .center();
            info_click(&mut app, &ctx, size, pos);
            info_frame(&mut app, &ctx, size, Vec::new());
            let shapes = info_frame(&mut app, &ctx, size, Vec::new());
            assert!(drawn_text(&shapes).contains(&"Change photo".to_owned()));
            let view = shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == "View photo" => {
                    Some(text.visual_bounding_rect().center())
                }
                _ => None,
            });
            assert_eq!(view.is_some(), with_photo);
            if let Some(view) = view {
                info_click(&mut app, &ctx, size, view);
                let shown = app.image_preview.as_ref().expect("the viewer opens");
                assert_eq!(shown.path(), photo.as_deref());
                assert!(shown.stands_alone(), "it belongs to no message");
            }
        }
    }

    /// A failure notice in an audio message's player stays inside the bubble
    /// instead of widening it past its settled card width.
    #[test]
    fn a_failed_audio_message_keeps_its_bubble_width() {
        // The note's column is as wide as the row, so only the audio file,
        // which keeps room for its music badge, could grow. Check both.
        for note in [true, false] {
            let width = |state: crate::model::MediaState| {
                let mut app = app();
                let ctx = egui::Context::default();
                app.attach(&ctx);
                let chat = sample_ids()[0].to_owned();
                let mut clip = media("audio/ogg; codecs=opus", 12_000, None, None);
                clip.state = state;
                app.conversations.get_mut(&chat).unwrap().messages = vec![message(
                    &chat,
                    "voice-failed",
                    false,
                    100,
                    Content::Audio {
                        media: clip,
                        seconds: Some(5),
                        voice_note: note,
                        waveform: demo_waveform(),
                    },
                )];
                render(&mut app, &ctx);
                let rect = ctx
                    .data(|data| {
                        data.get_temp::<egui::Rect>(
                            crate::ui::conversation::bubble_id(&chat, "voice-failed").with("rect"),
                        )
                    })
                    .expect("the audio message is on screen");
                let viewport = app
                    .selection_view
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .expect("the message viewport is on screen");
                assert!(
                    rect.right() <= viewport.right(),
                    "note={note}: the bubble ends at {} past the view's {}",
                    rect.right(),
                    viewport.right()
                );
                rect.width()
            };
            let idle = width(crate::model::MediaState::Idle);
            let failed = width(crate::model::MediaState::Failed(
                "Timed out waiting for the media server to answer after 30 seconds".into(),
            ));
            assert!(
                (failed - idle).abs() < 0.5,
                "note={note}: a failure notice widened the bubble from {idle} to {failed}"
            );
        }
    }

    #[test]
    fn the_speed_chip_cycles_and_the_menu_offers_every_speed() {
        for extended in [true, false] {
            speed_chip_and_menu(extended);
        }
    }

    /// Extended speeds cycle on to 3x and list seven in the menu; without
    /// them, only WhatsApp's 1x, 1.5x and 2x.
    fn speed_chip_and_menu(extended: bool) {
        let mut app = app();
        app.settings.extended_voice_speeds = extended;
        let ctx = egui::Context::default();
        app.attach(&ctx);
        // The speed row only appears for a downloaded clip, so give the open
        // sample chat one voice message that carries a media path.
        let chat = sample_ids()[0].to_owned();
        let mut clip = media("audio/ogg; codecs=opus", 12_000, None, None);
        clip.path = Some(std::path::PathBuf::from("demo/voice.ogg"));
        app.conversations.get_mut(&chat).unwrap().messages = vec![message(
            &chat,
            "voice-speed",
            false,
            100,
            Content::Audio {
                media: clip,
                seconds: Some(5),
                voice_note: true,
                waveform: demo_waveform(),
            },
        )];
        render(&mut app, &ctx);
        let click = |app: &mut App, id: egui::Id, button: egui::PointerButton| {
            let pos = ctx
                .data(|data| data.get_temp::<egui::Rect>(id))
                .expect("the speed control is on screen")
                .center();
            let press = |pressed| egui::Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame_with(app, &ctx, vec![egui::Event::PointerMoved(pos), press(true)]);
            frame_with(app, &ctx, vec![press(false)]);
            // Draw once more so a menu opened by the click is laid out.
            frame_with(app, &ctx, Vec::new());
        };
        let chip = crate::ui::conversation::speed_chip_id(&chat, "voice-speed");
        // The chip cycles 1x, 1.5x, and 2x, as on the phone, then 2.5x and 3x
        // with extended speeds.
        let cycle: &[f32] = if extended {
            &[1.5, 2.0, 2.5, 3.0, 1.0]
        } else {
            &[1.5, 2.0, 1.0]
        };
        for &expected in cycle {
            click(&mut app, chip, egui::PointerButton::Primary);
            assert_eq!(app.player.speed(), expected);
            assert_eq!(app.settings.voice_speed, expected);
        }
        // Right-clicking it opens the message menu, which lists every speed.
        for &option in crate::audio::speeds(extended).iter().rev() {
            click(&mut app, chip, egui::PointerButton::Secondary);
            let choice = crate::ui::conversation::speed_button_id(&chat, "voice-speed", option);
            click(&mut app, choice, egui::PointerButton::Primary);
            assert_eq!(
                app.settings.voice_speed, option,
                "choosing {option}x from the menu reaches App and settings"
            );
        }
    }

    /// A refused voice message waits above its own chat's composer, where
    /// Enter in the empty composer sends it again and the strip's X discards
    /// it; other chats neither show nor send it.
    #[test]
    fn a_refused_voice_message_is_offered_only_in_its_chat() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.backend.record_demo_commands();
        let own = SAMPLES[0].id.to_owned();
        let other = SAMPLES[2].id.to_owned();
        let clip = vec![0.25; crate::voice::RATE as usize * 6];
        app.actions.push(crate::model::Action::OpenChat(other));
        render(&mut app, &ctx);
        app.unsent_voice = Some((own.clone(), clip.clone()));
        let discard = |ctx: &egui::Context| {
            ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::unique("unsent-voice-discard")))
        };
        let enter = |app: &mut App| {
            app.focus_composer = true;
            render(app, &ctx);
            frame_with(
                app,
                &ctx,
                vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
            );
            render(app, &ctx);
            app.backend.take_demo_commands()
        };
        let sent = enter(&mut app);
        assert!(
            !sent
                .iter()
                .any(|command| matches!(command, crate::backend::Command::SendVoice { .. })),
            "another chat does not send the clip"
        );
        assert!(discard(&ctx).is_none(), "another chat does not show it");
        assert!(app.unsent_voice.is_some());
        app.actions
            .push(crate::model::Action::OpenChat(own.clone()));
        render(&mut app, &ctx);
        assert!(
            discard(&ctx).is_some(),
            "its own chat shows the unsent clip"
        );
        let sent = enter(&mut app);
        assert!(
            sent.iter().any(|command| matches!(command,
                crate::backend::Command::SendVoice { chat, samples, .. }
                    if *chat == own && samples.len() == clip.len())),
            "Enter sends the clip again"
        );
        assert!(app.unsent_voice.is_none());
        // The strip's X discards a clip without sending it.
        app.unsent_voice = Some((own, clip));
        render(&mut app, &ctx);
        let pos = discard(&ctx).unwrap().center();
        let click = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame_with(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(pos), click(true)],
        );
        frame_with(&mut app, &ctx, vec![click(false)]);
        render(&mut app, &ctx);
        assert!(app.unsent_voice.is_none());
        assert!(
            !app.backend
                .take_demo_commands()
                .iter()
                .any(|command| matches!(command, crate::backend::Command::SendVoice { .. }))
        );
    }

    #[test]
    fn enter_sends_and_shift_enter_breaks_the_line() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.focus_composer = true;
        render(&mut app, &ctx);
        frame_with(&mut app, &ctx, vec![egui::Event::Text("hello".into())]);
        assert_eq!(app.composer, "hello");
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Enter, egui::Modifiers::SHIFT)],
        );
        assert_eq!(app.composer, "hello\n", "Shift+Enter adds a line");
        frame_with(&mut app, &ctx, vec![egui::Event::Text("there".into())]);
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
        );
        assert_eq!(app.composer, "", "Enter sends");
    }

    /// Puts a picture on the fixture clipboard, never the system one.
    fn fixture_clipboard_picture(ctx: &egui::Context) {
        ctx.data_mut(|data| {
            data.insert_temp(
                egui::Id::unique("fixture-clipboard-image"),
                (2_usize, 2_usize, vec![200_u8; 16]),
            );
        });
    }

    /// Whether the fixture clipboard still holds its picture, so nothing read
    /// it.
    fn fixture_picture_waiting(ctx: &egui::Context) -> bool {
        ctx.data(|data| {
            data.get_temp::<(usize, usize, Vec<u8>)>(egui::Id::unique("fixture-clipboard-image"))
                .is_some()
        })
    }

    fn shift_insert_press() -> egui::Event {
        key(egui::Key::Insert, egui::Modifiers::SHIFT)
    }

    /// A clipboard picture with no text pastes, as it does on Ctrl+V (#1615).
    #[test]
    fn shift_insert_stages_the_clipboard_picture() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.focus_composer = true;
        render(&mut app, &ctx);
        fixture_clipboard_picture(&ctx);
        frame_with(&mut app, &ctx, vec![shift_insert_press()]);
        assert!(
            matches!(
                app.pending.as_slice(),
                [crate::app::Staged {
                    item: crate::app::Pending::Picture { .. },
                    ..
                }]
            ),
            "the picture stages"
        );
        assert!(app.composer.is_empty(), "a picture stages no text");
        assert!(!fixture_picture_waiting(&ctx), "the picture was read");
    }

    /// A browser offers a picture and its source URL: the picture stages and
    /// the text beside it is dropped, as on Ctrl+V (#1615).
    #[test]
    fn shift_insert_stages_the_picture_and_drops_the_text_beside_it() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.focus_composer = true;
        render(&mut app, &ctx);
        fixture_clipboard_picture(&ctx);
        ctx.data_mut(|data| {
            data.insert_temp(
                egui::Id::unique("fixture-clipboard-text"),
                "https://example.org/picture.png".to_owned(),
            );
        });
        frame_with(&mut app, &ctx, vec![shift_insert_press()]);
        assert!(
            matches!(
                app.pending.as_slice(),
                [crate::app::Staged {
                    item: crate::app::Pending::Picture { .. },
                    ..
                }]
            ),
            "the picture wins over its text"
        );
        assert!(app.composer.is_empty(), "the source URL is not pasted");
    }

    /// Copied files stage with their names left off the draft (#1615).
    #[test]
    fn shift_insert_stages_copied_files() {
        let mut app = app();
        let (photo, _) = sample_files(&app);
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.focus_composer = true;
        render(&mut app, &ctx);
        ctx.data_mut(|data| {
            data.insert_temp(
                egui::Id::unique("fixture-clipboard-files"),
                vec![photo.clone()],
            );
            data.insert_temp(
                egui::Id::unique("fixture-clipboard-text"),
                "photo.webp".to_owned(),
            );
        });
        frame_with(&mut app, &ctx, vec![shift_insert_press()]);
        assert_eq!(app.pending.len(), 1, "one copied file, one attachment");
        assert!(
            matches!(&app.pending[0].item, crate::app::Pending::File(path) if *path == photo),
            "the file stages"
        );
        assert!(app.composer.is_empty(), "the file name is not pasted");
    }

    /// Holding the keys down repeats the press, and only the first paste
    /// counts, as on Ctrl+V (#1615).
    #[test]
    fn a_held_shift_insert_stages_one_picture() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.focus_composer = true;
        render(&mut app, &ctx);
        // egui marks every press of a key that never went up as a repeat.
        for _ in 0..3 {
            fixture_clipboard_picture(&ctx);
            frame_with(&mut app, &ctx, vec![shift_insert_press()]);
        }
        assert_eq!(app.pending.len(), 1, "one press, one attachment");
        assert!(fixture_picture_waiting(&ctx), "a repeat reads no clipboard");
        let release = egui::Event::Key {
            key: egui::Key::Insert,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: egui::Modifiers::SHIFT,
        };
        frame_with(&mut app, &ctx, vec![release]);
        fixture_clipboard_picture(&ctx);
        frame_with(&mut app, &ctx, vec![shift_insert_press()]);
        assert_eq!(app.pending.len(), 2, "a new press pastes again");
    }

    /// Holding the keys with only text on the clipboard keeps pasting it, as
    /// Ctrl+V does (#1615).
    #[test]
    fn a_held_shift_insert_repeats_text() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.focus_composer = true;
        render(&mut app, &ctx);
        for _ in 0..3 {
            ctx.data_mut(|data| {
                data.insert_temp(egui::Id::unique("fixture-clipboard-text"), "a".to_owned());
            });
            frame_with(&mut app, &ctx, vec![shift_insert_press()]);
        }
        assert_eq!(app.composer, "aaa");
        assert!(app.pending.is_empty());
    }

    /// Text fields other than the composer keep their text-only paste (#1615).
    #[test]
    fn shift_insert_in_the_search_field_stages_nothing() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::K, egui::Modifiers::COMMAND)],
        );
        render(&mut app, &ctx);
        assert!(ctx.memory(|memory| memory.has_focus(egui::Id::unique("chat-search"))));
        fixture_clipboard_picture(&ctx);
        ctx.data_mut(|data| {
            data.insert_temp(egui::Id::unique("fixture-clipboard-text"), "ada".to_owned());
        });
        frame_with(&mut app, &ctx, vec![shift_insert_press()]);
        assert_eq!(app.search, "ada", "the search field gets the text");
        assert!(app.pending.is_empty(), "the search field stages nothing");
        assert!(fixture_picture_waiting(&ctx), "the picture is never read");
    }

    /// With no chat to send to, a pasted picture goes nowhere (#1615).
    #[test]
    fn shift_insert_without_a_chat_to_send_to_stages_nothing() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let open = app.open_chat.clone().expect("the demo opens a chat");
        app.chats
            .iter_mut()
            .find(|chat| chat.id == open)
            .expect("the open chat is in the list")
            .read_only = true;
        app.focus_composer = true;
        render(&mut app, &ctx);
        fixture_clipboard_picture(&ctx);
        frame_with(&mut app, &ctx, vec![shift_insert_press()]);
        assert!(app.pending.is_empty(), "a read-only chat stages nothing");
        assert!(fixture_picture_waiting(&ctx), "the clipboard is not read");
    }

    #[test]
    fn clicking_empty_conversation_space_returns_focus_to_the_composer() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = app.open_chat.clone().expect("the demo opens a chat");
        let conversation = app.conversations.get_mut(&chat).unwrap();
        conversation.messages.clear();
        conversation.complete = true;
        conversation.phone_exhausted = true;
        app.focus_composer = true;
        render(&mut app, &ctx);
        assert!(ctx.memory(|memory| memory.has_focus(egui::Id::unique("composer-text"))));

        let viewport = app
            .selection_view
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .expect("the message viewport is on screen");
        let at = viewport.center();
        let pointer = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame_with(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(at), pointer(true), pointer(false)],
        );
        render(&mut app, &ctx);

        assert!(ctx.memory(|memory| memory.has_focus(egui::Id::unique("composer-text"))));
    }

    /// Most empty space in a chat is the strip beside a bubble, which takes
    /// clicks before the background does; a click there refocuses too.
    #[test]
    fn clicking_beside_a_message_returns_focus_to_the_composer() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = app.open_chat.clone().expect("the demo opens a chat");
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let viewport = app
            .selection_view
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .expect("the message viewport is on screen");
        let bubble = app.conversations[&chat]
            .messages
            .iter()
            .rev()
            .find_map(|message| {
                let id = crate::ui::conversation::bubble_id(&chat, &message.id).with("rect");
                let rect = ctx.data(|data| data.get_temp::<egui::Rect>(id))?;
                (viewport.contains_rect(rect) && rect.right() < viewport.right() - 60.0)
                    .then_some(rect)
            })
            .expect("an incoming bubble with room beside it");
        let composer = egui::Id::unique("composer-text");
        ctx.memory_mut(|memory| memory.surrender_focus(composer));
        render(&mut app, &ctx);
        assert!(!ctx.memory(|memory| memory.has_focus(composer)));

        let at = egui::pos2(viewport.right() - 20.0, bubble.center().y);
        let pointer = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame_with(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(at), pointer(true), pointer(false)],
        );
        render(&mut app, &ctx);
        assert!(ctx.memory(|memory| memory.has_focus(composer)));
    }

    /// A focused message field stays focused through a click on the chat's
    /// empty space: it is never drawn unfocused for a frame, which blinks.
    #[test]
    fn clicking_beside_a_message_keeps_the_composer_focused_throughout() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = app.open_chat.clone().expect("the demo opens a chat");
        app.focus_composer = true;
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let composer = egui::Id::unique("composer-text");
        assert!(ctx.memory(|memory| memory.has_focus(composer)));
        let viewport = app
            .selection_view
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .expect("the message viewport is on screen");
        let bubble = app.conversations[&chat]
            .messages
            .iter()
            .rev()
            .find_map(|message| {
                let id = crate::ui::conversation::bubble_id(&chat, &message.id).with("rect");
                let rect = ctx.data(|data| data.get_temp::<egui::Rect>(id))?;
                (viewport.contains_rect(rect) && rect.right() < viewport.right() - 60.0)
                    .then_some(rect)
            })
            .expect("an incoming bubble with room beside it");
        let at = egui::pos2(viewport.right() - 20.0, bubble.center().y);
        let pointer = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame_with(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(at), pointer(true)],
        );
        assert!(ctx.memory(|memory| memory.has_focus(composer)), "pressed");
        frame_with(&mut app, &ctx, vec![pointer(false)]);
        assert!(
            ctx.memory(|memory| memory.has_focus(composer)),
            "the frame of the click shows the field focused"
        );
    }

    /// The sender's name above a group message opens that sender's panel,
    /// whether or not the message quotes another.
    #[test]
    fn clicking_a_group_senders_name_opens_their_panel() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let group = SAMPLES[1].id.to_owned();
        app.actions
            .push(crate::model::Action::OpenChat(group.clone()));
        for _ in 0..3 {
            render(&mut app, &ctx);
        }
        assert_eq!(app.open_chat.as_deref(), Some(group.as_str()));
        let viewport = app
            .selection_view
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .expect("the message viewport is on screen");
        let senders: Vec<(String, String)> = app.conversations[&group]
            .messages
            .iter()
            .filter(|message| !message.from_me)
            .map(|message| (message.id.clone(), message.sender.clone()))
            .collect();
        assert!(senders.len() >= 3, "a group with several incoming messages");
        let mut failed = Vec::new();
        let mut checked = 0;
        for (id, sender) in senders {
            app.dialog = None;
            app.actions.push(crate::model::Action::ScrollTo(id.clone()));
            for _ in 0..3 {
                render(&mut app, &ctx);
            }
            let name = crate::ui::conversation::sender_name_id(&group, &id);
            let Some(rect) = ctx
                .read_response(name)
                .map(|response| response.rect)
                .filter(|rect| viewport.contains_rect(*rect))
            else {
                continue;
            };
            let at = rect.center();
            let pointer = |pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame_with(
                &mut app,
                &ctx,
                vec![egui::Event::PointerMoved(at), pointer(true), pointer(false)],
            );
            render(&mut app, &ctx);
            checked += 1;
            if app.info.as_ref().map(|info| info.chat.as_str()) != Some(sender.as_str()) {
                failed.push(id);
            }
        }
        assert!(checked >= 3, "several sender names were clicked: {checked}");
        assert!(failed.is_empty(), "no panel opened for {failed:?}");
    }

    /// Our time or ticks open "Message info"; an incoming time opens nothing.
    #[test]
    fn clicking_the_time_or_ticks_opens_message_info() {
        // A fresh app per click: a dialog just closed still covers the next frame.
        fn click_footer(from_me: bool, inset: f32) -> (String, String, Option<Dialog>) {
            let mut app = app();
            let ctx = egui::Context::default();
            app.attach(&ctx);
            let chat = app.open_chat.clone().expect("the demo opens a chat");
            render(&mut app, &ctx);
            render(&mut app, &ctx);
            let viewport = app
                .selection_view
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .expect("the message viewport is on screen");
            let (id, footer) = app.conversations[&chat]
                .messages
                .iter()
                .rev()
                .filter(|message| message.from_me == from_me)
                .filter(|message| {
                    !from_me
                        || matches!(
                            message.status,
                            Delivery::Delivered | Delivery::Read | Delivery::Played
                        )
                })
                .find_map(|message| {
                    let id = crate::ui::conversation::footer_id(&chat, &message.id);
                    let rect = ctx.data(|data| data.get_temp::<egui::Rect>(id))?;
                    viewport
                        .contains_rect(rect)
                        .then(|| (message.id.clone(), rect))
                })
                .expect("a message with its footer on screen");
            let at = egui::pos2(footer.right() - inset, footer.center().y);
            frame_with(
                &mut app,
                &ctx,
                vec![
                    egui::Event::PointerMoved(at),
                    primary(at, true),
                    primary(at, false),
                ],
            );
            render(&mut app, &ctx);
            (chat, id, app.dialog)
        }

        let (_, _, dialog) = click_footer(false, 7.5);
        assert!(dialog.is_none(), "an incoming time is not a button");

        for (part, inset) in [("ticks", 7.5), ("time", 25.0)] {
            let (chat, id, dialog) = click_footer(true, inset);
            assert!(
                matches!(
                    &dialog,
                    Some(Dialog::MessageInfo { chat: shown, message }) if *shown == chat && *message == id
                ),
                "the {part} open that message's info: {dialog:?}"
            );
        }
    }

    #[test]
    fn clear_call_log_button_confirms_before_changing_the_calls_list() {
        let mut app = app();
        app.settings.rail_layout = true;
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        app.attach(&ctx);
        apply_flags(&mut app, Some("calls"));
        app.backend.record_demo_commands();

        let open_dialog = |app: &mut App| {
            click_review_button(app, &ctx, "Clear call history");
            assert!(matches!(
                app.dialog,
                Some(crate::model::Dialog::ConfirmClearCallLog(_))
            ));
            assert!(
                !app.backend
                    .take_demo_commands()
                    .iter()
                    .any(|command| matches!(command, crate::backend::Command::ClearCallLog { .. }))
            );
        };

        open_dialog(&mut app);
        click_review_button(&mut app, &ctx, "Cancel");
        assert!(app.dialog.is_none() && !app.call_log.is_empty());
        assert!(
            !app.backend
                .take_demo_commands()
                .iter()
                .any(|command| matches!(command, crate::backend::Command::ClearCallLog { .. }))
        );

        open_dialog(&mut app);
        click_review_button(&mut app, &ctx, "Clear");
        assert!(app.dialog.is_none());
        assert_eq!(
            app.backend
                .take_demo_commands()
                .iter()
                .filter(|command| matches!(command, crate::backend::Command::ClearCallLog { .. }))
                .count(),
            1
        );
    }

    /// New contact with a blank name messages a formatted number without
    /// saving it, and refuses a number that formatting cannot explain.
    #[test]
    fn new_contact_messages_a_formatted_number_left_unnamed() {
        let mut app = app();
        app.backend.record_demo_commands();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.actions
            .push(crate::model::Action::ShowDialog(Dialog::NewContact));
        render(&mut app, &ctx);
        app.backend.take_demo_commands();
        let submit = |app: &mut App, phone: &str| {
            app.new_contact_phone = phone.into();
            ctx.memory_mut(|memory| memory.request_focus(egui::Id::unique("new-contact-phone")));
            render(app, &ctx);
            frame_with(
                app,
                &ctx,
                vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
            );
            app.backend.take_demo_commands()
        };
        for refused in ["123", "+1 555 123 4567 ext. 89", "+1 (555 123-4567"] {
            assert!(
                !submit(&mut app, refused)
                    .iter()
                    .any(|command| matches!(command, crate::backend::Command::NewContact { .. })),
                "{refused}"
            );
        }
        assert!(
            submit(&mut app, "+1 (555) 123-4567")
                .iter()
                .any(|command| matches!(command,
            crate::backend::Command::NewContact { phone, full_name, first_name, .. }
                if phone == "15551234567" && full_name.is_none() && first_name.is_none()))
        );
        assert!(app.new_contact_pending);
    }

    #[test]
    fn the_send_shortcut_submits_newly_staged_images_and_files_before_message_controls() {
        for image in [false, true] {
            for enter_sends in [false, true] {
                let mut app = app();
                app.settings.enter_sends = enter_sends;
                app.backend.record_demo_commands();
                let ctx = egui::Context::default();
                app.attach(&ctx);
                render(&mut app, &ctx);
                app.backend.take_demo_commands();
                ctx.memory_mut(|memory| memory.request_focus(egui::Id::unique("fixture-message")));
                if image {
                    ctx.data_mut(|data| {
                        data.insert_temp(
                            egui::Id::unique("fixture-clipboard-image"),
                            (2_usize, 2_usize, vec![200_u8; 16]),
                        )
                    });
                } else {
                    let (photo, _) = sample_files(&app);
                    ctx.data_mut(|data| {
                        data.insert_temp(egui::Id::unique("fixture-clipboard-files"), vec![photo])
                    });
                }
                let modifiers = if enter_sends {
                    egui::Modifiers::NONE
                } else {
                    egui::Modifiers::COMMAND
                };
                app.actions
                    .push(crate::model::Action::Open(crate::model::Page::Settings));
                // Bypass background_frame and stage through the real clipboard path.
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1180.0, 780.0),
                        )),
                        events: vec![
                            egui::Event::ModifiersChanged(egui::Modifiers::COMMAND),
                            egui::Event::Key {
                                key: egui::Key::V,
                                physical_key: None,
                                pressed: false,
                                repeat: false,
                                modifiers: egui::Modifiers::COMMAND,
                            },
                            key(egui::Key::Enter, modifiers),
                        ],
                        ..Default::default()
                    },
                    |ui| app.frame_ui(ui),
                );
                output.textures_delta.clear();
                let commands = app.backend.take_demo_commands();
                assert!(
                    commands.iter().any(|command| matches!(
                        command,
                        crate::backend::Command::SendImage { .. }
                            | crate::backend::Command::SendFiles { .. }
                    )),
                    "image={image}, enter_sends={enter_sends}"
                );
                assert!(app.pending.is_empty());
                assert!(app.image_preview.is_none());
            }
        }
    }

    #[test]
    fn a_jump_to_an_album_member_reaches_the_group_and_finishes() {
        let mut app = app();
        media_album_sample(&mut app, true);
        let chat = app.open_chat.clone().unwrap();
        let conversation = app.conversations.get_mut(&chat).unwrap();
        let album = std::mem::take(&mut conversation.messages);
        let at = album[0].timestamp;
        let rows = |after: bool| {
            let chat = &chat;
            (0..80).map(move |index| {
                message(
                    chat,
                    &format!("album-context-{after}-{index}"),
                    false,
                    at + if after { 100 + index } else { -100 + index },
                    Content::text(format!("Surrounding history {index}")),
                )
            })
        };
        conversation.messages = rows(false).chain(album).chain(rows(true)).collect();
        conversation.complete = true;
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        app.actions.push(crate::model::Action::OpenMessage {
            chat,
            message: "album-2".into(),
        });
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        assert!(
            app.scroll_anchor.is_none(),
            "a member jump resolves at its album row"
        );
        let shapes = frame_sized(&mut app, &ctx, 780.0, Vec::new());
        assert!(
            shapes
                .iter()
                .any(|shape| matches!(&shape.shape, egui::Shape::Text(text)
            if text.galley.text().contains("Weekend references")
                && shape.clip_rect.contains(text.pos + egui::vec2(1.0, 1.0))))
        );
    }

    /// A right-click on one album tile opens the menu for that member, so
    /// Reply quotes the picture under the pointer rather than the first.
    #[test]
    fn the_menu_of_an_album_tile_acts_on_that_member() {
        let mut app = app();
        media_album_sample(&mut app, true);
        let chat = app.open_chat.clone().unwrap();
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let tile = ctx
            .data(|data| {
                data.get_temp::<egui::Rect>(crate::ui::conversation::album_tile_id(
                    &chat, "album-2",
                ))
            })
            .expect("the third member's tile was drawn");
        let press = |pressed| egui::Event::PointerButton {
            pos: tile.center(),
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame_with(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(tile.center()), press(true)],
        );
        frame_with(&mut app, &ctx, vec![press(false)]);
        let popup = crate::ui::conversation::bubble_id(&chat, "album-0").with("popup");
        assert!(
            egui::Popup::is_id_open(&ctx, popup),
            "the album's menu opened"
        );
        let reply = accessible_nodes(&mut app, &ctx, Vec::new())
            .into_iter()
            .find(|(label, _, _)| label == "Reply")
            .expect("the menu offers Reply")
            .2;
        for pressed in [true, false] {
            frame_with(
                &mut app,
                &ctx,
                vec![
                    egui::Event::PointerMoved(reply),
                    egui::Event::PointerButton {
                        pos: reply,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
        }
        render(&mut app, &ctx);
        assert_eq!(app.reply_to.as_deref(), Some("album-2"));
    }

    /// Our own albums lay their tiles out in reading order even though an
    /// own bubble lays out from the right.
    #[test]
    fn our_album_tiles_keep_reading_order() {
        let mut app = app();
        media_album_sample(&mut app, true);
        let chat = app.open_chat.clone().unwrap();
        for row in &mut app.conversations.get_mut(&chat).unwrap().messages {
            row.from_me = true;
            row.status = crate::model::Delivery::Read;
        }
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let tile = |id: &str| {
            ctx.data(|data| {
                data.get_temp::<egui::Rect>(crate::ui::conversation::album_tile_id(&chat, id))
            })
            .expect("the tile was drawn")
        };
        assert!(tile("album-0").left() < tile("album-1").left());
        assert!(tile("album-2").left() < tile("album-3").left());
        assert!(tile("album-1").bottom() <= tile("album-2").top());
    }

    /// A reaction to a later member shows under the album row, which
    /// otherwise carried only the first member's reactions.
    #[test]
    fn album_rows_show_every_members_reactions() {
        let mut app = app();
        media_album_sample(&mut app, true);
        let chat = app.open_chat.clone().unwrap();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let bare = app.conversations[&chat].rows["album-0"].height;
        app.conversations.get_mut(&chat).unwrap().messages[2]
            .reactions
            .push(Reaction {
                sender: "fixture@s.whatsapp.net".into(),
                from_me: false,
                emoji: "👍".into(),
            });
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        assert!(app.conversations[&chat].rows["album-0"].height > bare);
    }

    /// Checks that grouped album members remain independently selectable and actionable.
    #[test]
    fn selecting_messages_keeps_every_album_member_individually_accessible() {
        let mut app = app();
        media_album_sample(&mut app, true);
        let chat = app.open_chat.clone().unwrap();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        assert_eq!(app.conversations[&chat].rows["album-1"].height, 0.0);
        app.selection = Some((chat.clone(), vec!["album-1".into()]));
        render(&mut app, &ctx);
        for index in 0..4 {
            assert!(app.conversations[&chat].rows[&format!("album-{index}")].height > 0.0);
        }
    }

    #[test]
    fn album_tiles_name_each_download_state_for_screen_readers() {
        for video in [false, true] {
            let mut app = app();
            media_album_sample(&mut app, true);
            let chat = app.open_chat.clone().unwrap();
            let rows = &mut app.conversations.get_mut(&chat).unwrap().messages;
            for (index, row) in rows.iter_mut().enumerate() {
                let mut media = row.content.media().unwrap().clone();
                media.state = match index {
                    1 => crate::model::MediaState::Downloading,
                    2 => crate::model::MediaState::Failed("Synthetic download error".into()),
                    _ => crate::model::MediaState::Idle,
                };
                if index == 3 {
                    // A synthetic local path exercises the Open label without real media.
                    media.path = Some(std::path::PathBuf::from("synthetic-album-file"));
                }
                row.content = if video {
                    Content::Video {
                        caption: None,
                        media,
                        seconds: Some(1),
                        gif: false,
                        note: false,
                    }
                } else {
                    Content::Image {
                        motion: None,
                        caption: None,
                        media,
                    }
                };
                row.thumbnail = None;
            }
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            app.attach(&ctx);
            render(&mut app, &ctx);
            let nodes = accessible_nodes(&mut app, &ctx, Vec::new());
            let kind = if video { "Video" } else { "Photo" };
            for state in [
                "Download",
                "Downloading",
                "Failed: Synthetic download error",
                "Open",
            ] {
                let label = format!("{kind}, {state}");
                assert!(
                    nodes
                        .iter()
                        .any(|(name, role, _)| name == &label
                            && *role == egui::accesskit::Role::Button),
                    "{label}"
                );
            }
        }
    }

    /// Earlier outgoing failures stay visible even when the album's final member was sent.
    #[test]
    fn albums_show_each_members_delivery_failure() {
        for flags in ["media-album-failed", "media-album-failed,light"] {
            let mut app = app();
            apply_flags(&mut app, Some(flags));
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            app.attach(&ctx);
            render(&mut app, &ctx);
            let shapes = frame_sized(&mut app, &ctx, 560.0, Vec::new());
            assert!(
                shapes
                    .iter()
                    .any(|shape| matches!(&shape.shape, egui::Shape::Text(text)
                if text.galley.text() == "Not sent"))
            );
            let chat = app.open_chat.as_deref().unwrap();
            assert!(ctx.data(|data| {
                data.get_temp::<egui::Rect>(crate::ui::conversation::footer_id(chat, "album-1"))
                    .is_some()
            }));
            let nodes = accessible_nodes(&mut app, &ctx, Vec::new());
            assert!(
                nodes
                    .iter()
                    .any(|(label, _, _)| label.contains("will not retry it"))
            );
        }
    }

    /// Quotes on later album members remain visible alongside partial-download actions.
    #[test]
    fn partially_downloaded_albums_keep_member_quotes() {
        let mut app = app();
        apply_flags(&mut app, Some("media-album-partial"));
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let nodes = accessible_nodes(&mut app, &ctx, Vec::new());
        assert!(nodes.iter().any(|(label, _, _)| label == "Save all…"));
        assert!(nodes.iter().any(|(label, _, _)| label == "Download all"));
        let shapes = frame_sized(&mut app, &ctx, 780.0, Vec::new());
        assert!(
            shapes
                .iter()
                .any(|shape| matches!(&shape.shape, egui::Shape::Text(text)
            if text.galley.text().contains("A reference for the album")))
        );
    }

    /// Both local-date dividers and both grouped rows survive an album spanning midnight.
    #[test]
    fn albums_crossing_midnight_keep_both_date_dividers() {
        for light in [false, true] {
            let mut app = app();
            apply_flags(
                &mut app,
                Some(if light {
                    "media-album-midnight,light"
                } else {
                    "media-album-midnight"
                }),
            );
            let chat = app.open_chat.clone().unwrap();
            let messages = &app.conversations[&chat].messages;
            let expected = [messages[0].timestamp, messages[2].timestamp]
                .map(|timestamp| crate::util::day_label(app.locale, timestamp));
            let ctx = egui::Context::default();
            app.attach(&ctx);
            render(&mut app, &ctx);
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 780.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
            let mut labels = std::collections::HashSet::new();
            /// Collects painted labels, including date chips drawn directly by the painter.
            fn visit(shape: &egui::epaint::Shape, labels: &mut std::collections::HashSet<String>) {
                match shape {
                    egui::epaint::Shape::Vec(shapes) => {
                        for shape in shapes {
                            visit(shape, labels);
                        }
                    }
                    egui::epaint::Shape::Text(text) => {
                        labels.insert(text.galley.job.text.clone());
                    }
                    _ => {}
                }
            }
            for shape in &output.shapes {
                visit(&shape.shape, &mut labels);
            }
            for date in expected {
                assert!(labels.contains(&date), "missing {date}: {labels:?}");
            }
            let rows = &app.conversations[&chat].rows;
            assert!(rows["album-0"].height > 0.0);
            assert_eq!(rows["album-1"].height, 0.0);
            assert!(rows["album-2"].height > 0.0);
            assert_eq!(rows["album-3"].height, 0.0);
        }
    }

    /// The composer keeps its draft while the preview is open: Enter does not
    /// send it, and Tab and Enter reach the preview's own controls instead.
    #[test]
    fn the_image_preview_owns_the_keyboard() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.focus_composer = true;
        render(&mut app, &ctx);
        frame_with(&mut app, &ctx, vec![egui::Event::Text("draft".into())]);
        assert_eq!(app.composer, "draft");

        let (photo, _) = sample_files(&app);
        app.actions.push(crate::model::Action::PreviewImage {
            card: None,
            path: photo.clone(),
            chat: crate::demo::SAMPLES[0].id.to_owned(),
            message: "ada-photo".to_owned(),
        });
        // Enter in the very frame the preview opens, before egui knows about
        // the modal layer.
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
        );
        render(&mut app, &ctx);
        assert_eq!(app.composer, "draft", "Enter must not send the draft");
        assert!(app.image_preview.is_some());
        // The controls appear once the picture has loaded, off the thread.
        wait_for_picture(&mut app, &ctx, &photo);

        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Tab, egui::Modifiers::NONE)],
        );
        render(&mut app, &ctx);
        let focused = ctx
            .memory(|memory| memory.focused())
            .and_then(|id| ctx.read_response(id))
            .expect("Tab focuses a preview control");
        assert_eq!(focused.layer_id.id, egui::Id::unique("image-preview"));

        // The first control is Close; Enter activates it.
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
        );
        render(&mut app, &ctx);
        assert!(app.image_preview.is_none(), "Enter activates Close");
        assert_eq!(app.composer, "draft");
    }

    #[test]
    fn preview_arrows_browse_photos_without_touching_the_draft() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        apply_flags(&mut app, Some("preview"));
        app.composer = "unsent draft".into();
        render(&mut app, &ctx);
        let initial = app
            .image_preview
            .as_ref()
            .unwrap()
            .path()
            .map(std::path::Path::to_owned);
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::ArrowRight, egui::Modifiers::NONE)],
        );
        assert_ne!(
            app.image_preview
                .as_ref()
                .unwrap()
                .path()
                .map(std::path::Path::to_owned),
            initial
        );
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::ArrowLeft, egui::Modifiers::NONE)],
        );
        assert_eq!(
            app.image_preview
                .as_ref()
                .unwrap()
                .path()
                .map(std::path::Path::to_owned),
            initial
        );
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Escape, egui::Modifiers::NONE)],
        );
        assert!(app.image_preview.is_none());
        assert_eq!(app.composer, "unsent draft");
    }

    /// A sticker shown large offers the favorite toggle that matches its
    /// state, and a click on the sticker itself closes it.
    #[test]
    fn a_large_sticker_toggles_its_favorite_and_closes_on_click() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        apply_flags(&mut app, Some("sticker-view"));
        app.backend.record_demo_commands();
        render(&mut app, &ctx);
        let received = app.sticker_view.as_ref().expect("open").path().to_owned();
        let click = |app: &mut App, pos: egui::Pos2| {
            let press = |pressed| egui::Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: egui::Modifiers::NONE,
            };
            frame_with(app, &ctx, vec![egui::Event::PointerMoved(pos), press(true)]);
            frame_with(app, &ctx, vec![press(false)]);
            render(app, &ctx);
        };
        let button = || {
            ctx.data(|data| {
                data.get_temp::<egui::Rect>(crate::ui::image_preview::sticker_favorite_id())
            })
            .expect("the favorite button is drawn")
        };

        click(&mut app, button().center());
        let commands = app.backend.take_demo_commands();
        assert!(
            commands.iter().any(
                |command| matches!(command, crate::backend::Command::SaveSticker { path } if *path == received)
            ),
            "{commands:?}"
        );

        // Once the favorite copy arrives, the same button removes it.
        let copy = app.dirs.media_cache_dir().join(format!(
            "{}.webp",
            crate::backend::sticker_store::content_hash(&std::fs::read(&received).unwrap())
        ));
        app.stickers_saved.push(copy.clone());
        render(&mut app, &ctx);
        click(&mut app, button().center());
        let commands = app.backend.take_demo_commands();
        assert!(
            commands.iter().any(
                |command| matches!(command, crate::backend::Command::ForgetSticker { path } if *path == copy)
            ),
            "{commands:?}"
        );
        assert!(app.sticker_view.is_some(), "the buttons leave it open");

        let above = button().center_top() - egui::vec2(0.0, 120.0);
        click(&mut app, above);
        assert!(
            app.sticker_view.is_none(),
            "a click on the sticker closes it"
        );
    }

    /// The demo app with the sender of its account's events, and the open
    /// chat's sticker moved to the bottom, where it is drawn, with its file
    /// at `file`.
    fn unreadable_sticker(
        file: &str,
        animated: bool,
    ) -> (
        App,
        egui::Context,
        std::sync::mpsc::Sender<crate::backend::Event>,
        std::path::PathBuf,
        tempfile::TempDir,
    ) {
        let root = tempfile::Builder::new()
            .prefix("zapfast-demo-")
            .tempdir()
            .unwrap();
        let (mut app, events) = App::headless(AppDirs::under(root.path()), Settings::default());
        populate(&mut app);
        app.settings.auto_download_image = true;
        app.settings.auto_download_animated_sticker = true;
        let path = app.dirs.media_cache_dir().join(file);
        let chat = app.open_chat.clone().unwrap();
        let messages = &mut app.conversations.get_mut(&chat).unwrap().messages;
        let at = messages
            .iter()
            .position(|row| row.id == "ada-sticker")
            .expect("the sample has a sticker");
        let mut row = messages.remove(at);
        row.timestamp = messages.last().map_or(0, |last| last.timestamp) + 1;
        if let Content::Sticker {
            media,
            animated: flag,
        } = &mut row.content
        {
            media.path = Some(path.clone());
            *flag = animated;
        }
        messages.push(row);
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.backend.record_demo_commands();
        (app, ctx, events, path, root)
    }

    fn sticker_media(app: &App) -> crate::model::Media {
        let chat = app.open_chat.clone().unwrap();
        app.conversations[&chat]
            .messages
            .iter()
            .find(|row| row.id == "ada-sticker")
            .and_then(|row| row.content.media().cloned())
            .expect("the sticker is loaded")
    }

    /// Renders until `done`, collecting the sticker's download commands as
    /// one marker for each request.
    fn render_until(
        app: &mut App,
        ctx: &egui::Context,
        downloads: &mut Vec<()>,
        done: impl Fn(&App, &[()]) -> bool,
    ) -> bool {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            render(app, ctx);
            downloads.extend(
                app.backend
                    .take_demo_commands()
                    .iter()
                    .filter_map(|command| match command {
                        crate::backend::Command::Download { message, .. }
                            if message == "ada-sticker" =>
                        {
                            Some(())
                        }
                        _ => None,
                    }),
            );
            if done(app, downloads) {
                return true;
            }
            if std::time::Instant::now() > deadline {
                return false;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    /// A sticker whose file was deleted is forgotten and downloads again on
    /// its own, instead of staying a blank placeholder (#603).
    #[test]
    fn a_sticker_whose_file_is_gone_downloads_again() {
        for animated in [true, false] {
            let (mut app, ctx, _events, _path, _root) = unreadable_sticker("gone.webp", animated);
            let mut downloads = Vec::new();
            assert!(
                render_until(&mut app, &ctx, &mut downloads, |_, downloads| {
                    !downloads.is_empty()
                }),
                "animated: {animated}: the sticker downloads again"
            );
            assert_eq!(downloads, [()], "animated: {animated}");
            let media = sticker_media(&app);
            assert_eq!(media.path, None, "animated: {animated}");
            assert!(
                matches!(media.state, crate::model::MediaState::Downloading),
                "animated: {animated}: {:?}",
                media.state
            );
        }
    }

    /// A sticker whose file does not decode shows the failed state and
    /// downloads again only when clicked: a fresh copy that still does not
    /// decode stays failed rather than downloading forever, and one that
    /// decodes is drawn, not answered with the earlier failure (#603).
    #[test]
    fn a_sticker_that_does_not_decode_retries_only_when_clicked() {
        for animated in [true, false] {
            let (mut app, ctx, events, path, _root) = unreadable_sticker("broken.webp", animated);
            std::fs::write(&path, b"not a sticker").unwrap();
            let chat = app.open_chat.clone().unwrap();
            let failed = |app: &App, _: &[()]| {
                matches!(
                    sticker_media(app).state,
                    crate::model::MediaState::Failed(_)
                )
            };
            let click = |app: &mut App, downloads: &mut Vec<()>| {
                let pos = ctx
                    .read_response(crate::ui::conversation::bubble_id(&chat, "ada-sticker"))
                    .expect("the sticker is drawn")
                    .rect
                    .center();
                for pressed in [true, false] {
                    frame_with(
                        app,
                        &ctx,
                        vec![
                            egui::Event::PointerMoved(pos),
                            egui::Event::PointerButton {
                                pos,
                                pressed,
                                button: egui::PointerButton::Primary,
                                modifiers: egui::Modifiers::NONE,
                            },
                        ],
                    );
                }
                assert!(
                    render_until(app, &ctx, downloads, |_, downloads| !downloads.is_empty()),
                    "animated: {animated}: the click downloads it again"
                );
                assert_eq!(*downloads, [()], "animated: {animated}");
                assert!(app.sticker_view.is_none(), "the click is not a preview");
                downloads.clear();
            };
            let arrives = |events: &std::sync::mpsc::Sender<crate::backend::Event>| {
                events
                    .send(crate::backend::Event::Media {
                        card: None,
                        chat: chat.clone(),
                        message: "ada-sticker".into(),
                        result: Ok(path.clone()),
                    })
                    .unwrap();
            };
            let mut downloads = Vec::new();
            for attempt in 0..2 {
                assert!(
                    render_until(&mut app, &ctx, &mut downloads, failed),
                    "animated: {animated}, attempt {attempt}: the bubble shows the failure"
                );
                assert_eq!(sticker_media(&app).path, None);
                // Settled: no download starts by itself.
                let settled = std::time::Instant::now() + std::time::Duration::from_millis(200);
                render_until(&mut app, &ctx, &mut downloads, |_, _| {
                    std::time::Instant::now() > settled
                });
                assert!(
                    downloads.is_empty(),
                    "animated: {animated}, attempt {attempt}: no automatic download"
                );
                click(&mut app, &mut downloads);
                if attempt == 0 {
                    // The same file arrives again, and still does not decode.
                    arrives(&events);
                }
            }
            // This time a good copy arrives under the same name.
            let mut encoder = webp_animation::Encoder::new((16, 16)).unwrap();
            for (index, shade) in [40, 200].into_iter().enumerate() {
                let frame = image::RgbaImage::from_pixel(16, 16, image::Rgba([shade, 0, 0, 255]));
                encoder.add_frame(&frame, index as i32 * 100).unwrap();
            }
            std::fs::write(&path, &*encoder.finalize(200).unwrap()).unwrap();
            arrives(&events);
            let shown = std::time::Instant::now() + std::time::Duration::from_millis(500);
            render_until(&mut app, &ctx, &mut downloads, |app, _| {
                sticker_media(app).path.is_none() || std::time::Instant::now() > shown
            });
            let media = sticker_media(&app);
            assert_eq!(media.path.as_ref(), Some(&path), "animated: {animated}");
            assert!(
                matches!(media.state, crate::model::MediaState::Idle),
                "animated: {animated}: {:?}",
                media.state
            );
            assert!(downloads.is_empty());
        }
    }

    /// The viewer steps through an animated sticker's frames on its own.
    #[test]
    fn an_animated_sticker_plays_in_the_viewer() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        animated_sticker_sample(&mut app);
        app.picker = None;
        let path = app.stickers[0].clone();
        render(&mut app, &ctx);
        app.actions
            .push(crate::model::Action::PreviewSticker(path.clone()));
        let drawn = |app: &mut App| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 780.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
            output
                .shapes
                .iter()
                .map(|clipped| clipped.shape.texture_id())
                .collect::<std::collections::HashSet<_>>()
        };
        let first = drawn(&mut app);
        assert!(app.sticker_view.as_ref().expect("open").animated());
        let mut seen = std::collections::HashSet::new();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while seen.len() < 3 && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(30));
            seen.extend(drawn(&mut app).difference(&first).copied());
        }
        assert!(
            seen.len() >= 3,
            "the viewer showed {} new frames",
            seen.len()
        );
    }

    /// Escape closes a large sticker without reaching the chat behind it.
    #[test]
    fn escape_closes_a_large_sticker() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        apply_flags(&mut app, Some("sticker-view"));
        render(&mut app, &ctx);
        assert!(app.sticker_view.is_some());
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Escape, egui::Modifiers::NONE)],
        );
        render(&mut app, &ctx);
        assert!(app.sticker_view.is_none());
        assert!(app.open_chat.is_some(), "the chat stays open");
    }

    /// "Show in the chat" closes the viewer and brings the message it was
    /// showing into view. Closing alone left the chat where it was, so after
    /// stepping back through the album the message the button names stayed out
    /// of sight.
    #[test]
    fn showing_the_previewed_message_in_the_chat_scrolls_to_it() {
        use egui::accesskit::Role;
        let mut app = app();
        // The demo page that opens the viewer over the sample chat's album:
        // the header's message actions only exist when the viewer has an item.
        apply_flags(&mut app, Some("preview"));
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        app.attach(&ctx);
        render(&mut app, &ctx);
        assert!(app.image_preview.is_some(), "the viewer is open");
        assert!(
            !app.viewer_media.is_empty(),
            "the album the actions belong to is loaded"
        );

        let at = accessible_nodes(&mut app, &ctx, Vec::new())
            .into_iter()
            .find(|(label, role, _)| label == "Show in the chat" && *role == Role::Button)
            .map(|(_, _, centre)| centre)
            .expect("the viewer offers Show in the chat");
        let press = |pressed| egui::Event::PointerButton {
            pos: at,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        frame_with(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(at), press(true)],
        );
        frame_with(&mut app, &ctx, vec![press(false)]);
        render(&mut app, &ctx);

        assert!(app.image_preview.is_none(), "the viewer closes");
        // The anchor itself is consumed by the frame that scrolls to it, so
        // the highlight is what still names the message here.
        let highlight = app
            .jump_highlight
            .as_ref()
            .expect("the chat is brought to the message the viewer was showing");
        assert_eq!(highlight.message, "preview-1");
        assert_eq!(highlight.chat, crate::demo::SAMPLES[0].id);
    }

    /// Ctrl++ zooms the picture, not the whole interface, including when the
    /// layout needs Shift to type the plus.
    #[test]
    fn zoom_shortcuts_zoom_the_previewed_image_only() {
        let mut app = app();
        let ctx = egui::Context::default();
        let fitted = open_sample_preview(&mut app, &ctx);
        let interface_zoom = ctx.zoom_factor();

        let ctrl_shift = egui::Modifiers {
            ctrl: true,
            shift: true,
            command: !cfg!(target_os = "macos"),
            ..Default::default()
        };
        frame_with(&mut app, &ctx, vec![key(egui::Key::Equals, ctrl_shift)]);
        render(&mut app, &ctx);
        let first = app.image_preview.as_ref().unwrap().zoom();
        assert!(
            (first - fitted * 1.25).abs() < 1e-4,
            "zooms from the fitted size"
        );
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Plus, egui::Modifiers::COMMAND)],
        );
        render(&mut app, &ctx);
        assert!((app.image_preview.as_ref().unwrap().zoom() - first * 1.25).abs() < 1e-4);
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Num0, egui::Modifiers::COMMAND)],
        );
        render(&mut app, &ctx);
        assert!(app.image_preview.as_ref().unwrap().is_fit());
        assert_eq!(ctx.zoom_factor(), interface_zoom);
    }

    /// In a narrow window a long image name stays clear of the preview's
    /// buttons: cut before the first of them, it rests at its start, scrolls
    /// to its end, rests, and scrolls back.
    #[test]
    fn a_long_image_name_scrolls_beside_the_preview_buttons() {
        long_image_name_scrolls(
            "holiday_photo_from_the_beach_with_everyone_at_sunset.jpg",
            false,
        );
    }

    /// A right-to-left name begins at its right edge, so it rests there first
    /// and scrolls towards its end on the left.
    #[test]
    fn a_long_right_to_left_image_name_starts_at_its_right_edge() {
        long_image_name_scrolls("תמונה_מהחופשה_בים_עם_כל_המשפחה_בשקיעה_הארוכה.jpg", true);
    }

    fn long_image_name_scrolls(name: &str, rtl: bool) {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let (photo, _) = sample_files(&app);
        let long = photo.with_file_name(name);
        std::fs::copy(&photo, &long).unwrap();
        // A chat with no name, so the viewer's title is the file's name. The
        // viewer shows the open chat's media and closes when it is left.
        app.open_chat = Some("unknown@s.whatsapp.net".into());
        app.actions.push(crate::model::Action::PreviewImage {
            card: None,
            path: long,
            chat: "unknown@s.whatsapp.net".into(),
            message: "long-name".into(),
        });
        let mut narrow = |time: f64| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(360.0, 640.0),
                    )),
                    time: Some(time),
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
            output.shapes
        };
        // Where a text was painted, its width, and the rect it was clipped to.
        let find = |shapes: &[egui::epaint::ClippedShape], text: &str| {
            shapes
                .iter()
                .find_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(shape) if shape.galley.job.text == text => {
                        Some((shape.pos.x, shape.galley.size().x, clipped.clip_rect))
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("{text} was not painted"))
        };
        narrow(0.0);
        let shapes = narrow(0.0);
        let (x, width, clip) = find(&shapes, name);
        let (fit, _, _) = find(&shapes, "Fit");
        assert!(clip.right() < fit, "the name runs under the buttons");
        assert!(
            width > clip.width(),
            "the name should not fit in 360 points"
        );
        // Where the name's start and end show when the line rests at either.
        let (start, finish) = (clip.left(), clip.right() - width);
        let (start, finish) = if rtl {
            (finish, start)
        } else {
            (start, finish)
        };
        assert!((x - start).abs() < 0.5, "the name starts at its start");

        let travel = f64::from(width - clip.width()) / 40.0;
        assert_eq!(find(&narrow(2.9), name).0, x, "it rests three seconds");
        let (end, _, end_clip) = find(&narrow(3.0 + travel + 1.0), name);
        assert!(
            (end - finish).abs() < 0.5,
            "the name's end shows at the far edge"
        );
        assert_eq!(end_clip, clip, "the name stays inside its room");
        assert_eq!(find(&narrow(3.0 + travel + 2.9), name).0, end);
        let (back, _, _) = find(&narrow(2.0 * (3.0 + travel) + 0.5), name);
        assert_eq!(back, x, "and it scrolls back to its start");
    }

    #[test]
    fn enter_retries_a_failed_gif_page_without_clearing_results() {
        for (next, query, expected_offset, retained) in [
            (Some(24), " cats ", 24, 6),
            (None, "cats", 0, 0),
            (Some(24), "dogs", 0, 0),
        ] {
            let mut app = app();
            app.backend.record_demo_commands();
            let ctx = egui::Context::default();
            app.attach(&ctx);
            apply_flags(&mut app, Some("gifs-more"));
            app.gif_query = "cats".into();
            app.picker_search = query.into();
            app.gif_next_offset = next;
            app.gif_error = Some(crate::model::GifError {
                message: "Page failed".into(),
                bad_key: false,
            });
            render(&mut app, &ctx);
            ctx.memory_mut(|memory| memory.request_focus(egui::Id::unique("gif-search")));
            frame_sized(
                &mut app,
                &ctx,
                780.0,
                vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
            );
            assert_eq!(
                app.gif_results.len(),
                retained,
                "query={query}, next={next:?}"
            );
            assert!(
                app.backend
                    .take_demo_commands()
                    .iter()
                    .any(|command| matches!(command,
                crate::backend::Command::SearchGifs { offset, query: sent, .. }
                    if *offset == expected_offset && sent == query.trim()))
            );
        }
    }

    /// A rejected key replaced in Settings searches again when the GIF tab
    /// opens, instead of showing the old key's error; the same key does not.
    #[test]
    fn a_giphy_key_replaced_in_settings_drops_the_old_error() {
        for replaced in [false, true] {
            let mut app = app();
            app.backend.record_demo_commands();
            let ctx = egui::Context::default();
            app.attach(&ctx);
            render(&mut app, &ctx);
            app.settings.giphy_key = "rejected-offline-demo".into();
            app.actions
                .push(crate::model::Action::SearchGifs("cats".into()));
            render(&mut app, &ctx);
            app.gif_results.clear();
            app.gif_pending = false;
            app.gif_error = Some(crate::model::GifError {
                message: "Key rejected".into(),
                bad_key: true,
            });
            app.backend.take_demo_commands();
            if replaced {
                app.settings.giphy_key = "corrected-offline-demo".into();
            }
            app.actions.push(crate::model::Action::TogglePicker(
                crate::model::PickerTab::Gifs,
            ));
            render(&mut app, &ctx);
            render(&mut app, &ctx);
            let searched: Vec<_> = app
                .backend
                .take_demo_commands()
                .into_iter()
                .filter_map(|command| match command {
                    crate::backend::Command::SearchGifs { query, key, .. } => Some((query, key)),
                    _ => None,
                })
                .collect();
            if replaced {
                let expected = ("cats".to_owned(), "corrected-offline-demo".to_owned());
                assert_eq!(searched, [expected]);
                assert!(app.gif_error.is_none());
            } else {
                assert_eq!(searched, []);
                assert!(app.gif_error.is_some());
            }
        }
    }

    #[test]
    fn a_later_gif_key_error_keeps_results_and_retries_the_same_page() {
        let mut app = app();
        app.backend.record_demo_commands();
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        app.attach(&ctx);
        apply_flags(&mut app, Some("gifs-more"));
        app.gif_error = Some(crate::model::GifError {
            message: "Key rejected".into(),
            bad_key: true,
        });
        for _ in 0..3 {
            render(&mut app, &ctx);
        }
        assert_eq!(app.gif_results.len(), 6);
        app.settings.giphy_key = "corrected-offline-demo".into();
        let viewport = ctx
            .data(|data| data.get_temp::<egui::Rect>(egui::Id::unique("gif-grid-test-viewport")))
            .unwrap();
        frame_sized(
            &mut app,
            &ctx,
            780.0,
            vec![
                egui::Event::PointerMoved(viewport.center()),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -1000.0),
                    modifiers: egui::Modifiers::NONE,
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                },
            ],
        );
        // End the synthetic touchpad gesture before locating its button.
        // The fork keeps momentum across frames until it is stopped.
        app.scrolling.stop();
        render(&mut app, &ctx);
        let nodes = accessible_nodes(&mut app, &ctx, vec![]);
        let retry = nodes
            .iter()
            .find(|(label, _, _)| label == "Retry")
            .expect("Retry stays visible with the key prompt")
            .2;
        assert!(viewport.contains(retry), "Retry is inside the GIF viewport");
        frame_sized(
            &mut app,
            &ctx,
            780.0,
            vec![egui::Event::PointerMoved(retry)],
        );
        frame_sized(&mut app, &ctx, 780.0, vec![primary(retry, true)]);
        frame_sized(&mut app, &ctx, 780.0, vec![primary(retry, false)]);
        assert_eq!(app.gif_results.len(), 6);
        assert!(app.backend.take_demo_commands().iter().any(|command| matches!(command,
            crate::backend::Command::SearchGifs { offset: 24, key, .. } if key == "corrected-offline-demo")));
    }

    /// The GIF tab is the only caller of its animation cache, so closing the
    /// picker has to empty it: no sweep would run for it again.
    #[test]
    fn closing_the_picker_releases_the_gif_animations() {
        let scope = crate::ui::picker::gif_animations();
        let held = |ctx: &egui::Context, seed| crate::animation::resident(ctx, scope, seed);
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        apply_flags(&mut app, Some("gifs"));
        app.picker = Some(crate::model::PickerTab::Gifs);
        render(&mut app, &ctx);
        let before = held(&ctx, Some(std::path::Path::new("tile.webp")));
        render(&mut app, &ctx);
        assert_eq!(held(&ctx, None), before, "an open tab keeps its tiles");
        app.picker = None;
        render(&mut app, &ctx);
        assert_eq!(held(&ctx, None), 0);
    }

    #[test]
    fn preview_navigation_overlays_the_photo_on_hover() {
        fn controls(shapes: &[egui::epaint::ClippedShape]) -> Vec<egui::Rect> {
            fn collect(shape: &egui::Shape, out: &mut Vec<egui::Rect>) {
                match shape {
                    egui::Shape::Circle(circle) if (circle.radius - 20.0).abs() < 1.1 => {
                        out.push(egui::Rect::from_center_size(
                            circle.center,
                            egui::Vec2::splat(40.0),
                        ));
                    }
                    egui::Shape::Vec(shapes) => {
                        for shape in shapes {
                            collect(shape, out);
                        }
                    }
                    _ => {}
                }
            }
            let mut out = Vec::new();
            for clipped in shapes {
                collect(&clipped.shape, &mut out);
            }
            out
        }
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        apply_flags(&mut app, Some("preview"));
        render(&mut app, &ctx);
        let paths: Vec<_> = app.conversations[app.open_chat.as_ref().unwrap()]
            .messages
            .iter()
            .filter_map(|message| message.content.media()?.path.as_ref())
            .map(|path| crate::util::image_uri(path))
            .collect();
        for _ in 0..200 {
            render(&mut app, &ctx);
            let ready = paths.iter().all(|uri| {
                matches!(
                    ctx.try_load_texture(
                        uri,
                        egui::TextureOptions::default(),
                        egui::SizeHint::default()
                    ),
                    Ok(egui::load::TexturePoll::Ready { .. })
                )
            });
            if ready {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        render(&mut app, &ctx);
        app.composer = "unsent draft".into();
        let picture = preview_frame(&mut app, &ctx, vec![]);
        let initial = app
            .image_preview
            .as_ref()
            .unwrap()
            .path()
            .map(std::path::Path::to_owned);
        let hidden = frame_sized(
            &mut app,
            &ctx,
            780.0,
            vec![egui::Event::PointerMoved(egui::pos2(5.0, 5.0))],
        );
        assert!(
            controls(&hidden).is_empty(),
            "outside the modal hides the arrows"
        );
        let beside = egui::pos2(picture.left() - 5.0, picture.center().y);
        let hidden = frame_sized(
            &mut app,
            &ctx,
            780.0,
            vec![egui::Event::PointerMoved(beside)],
        );
        assert!(
            controls(&hidden).is_empty(),
            "beside the photo hides the arrows"
        );
        frame_sized(
            &mut app,
            &ctx,
            780.0,
            vec![egui::Event::PointerMoved(picture.center())],
        );
        let shown = frame_sized(&mut app, &ctx, 780.0, vec![]);
        let buttons = controls(&shown);
        assert_eq!(buttons.len(), 2);
        assert!(
            buttons.iter().all(|button| picture.contains_rect(*button)),
            "the arrows sit on the photo"
        );
        assert!(buttons[0].center().x < picture.center().x);
        assert!(buttons[1].center().x > picture.center().x);

        let next = buttons[1].center();
        frame_sized(&mut app, &ctx, 780.0, vec![egui::Event::PointerMoved(next)]);
        let hovered = frame_sized(&mut app, &ctx, 780.0, vec![]);
        assert_eq!(
            controls(&hovered).len(),
            2,
            "hovering an arrow keeps it visible"
        );
        frame_sized(&mut app, &ctx, 780.0, vec![primary(next, true)]);
        frame_sized(&mut app, &ctx, 780.0, vec![primary(next, false)]);
        assert_ne!(
            app.image_preview
                .as_ref()
                .unwrap()
                .path()
                .map(std::path::Path::to_owned),
            initial
        );
        assert!(app.image_preview.as_ref().unwrap().is_fit());
        let other = preview_frame(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(picture.center())],
        );
        let shown = frame_sized(&mut app, &ctx, 780.0, vec![]);
        let buttons = controls(&shown);
        assert_eq!(buttons.len(), 2);
        assert!(
            buttons.iter().all(|button| other.contains_rect(*button)),
            "the arrows follow the photo on screen"
        );
        let previous = buttons[0].center();
        frame_sized(
            &mut app,
            &ctx,
            780.0,
            vec![egui::Event::PointerMoved(previous)],
        );
        frame_sized(&mut app, &ctx, 780.0, vec![primary(previous, true)]);
        frame_sized(&mut app, &ctx, 780.0, vec![primary(previous, false)]);
        assert_eq!(
            app.image_preview
                .as_ref()
                .unwrap()
                .path()
                .map(std::path::Path::to_owned),
            initial
        );
        assert_eq!(app.composer, "unsent draft");
        app.actions.push(crate::model::Action::ImageActualSize);
        preview_frame(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(picture.center())],
        );
        let zoomed = frame_sized(&mut app, &ctx, 780.0, vec![]);
        assert_eq!(
            controls(&zoomed).len(),
            2,
            "a zoomed photo keeps its arrows"
        );
        let gone = frame_sized(&mut app, &ctx, 780.0, vec![egui::Event::PointerGone]);
        assert!(
            controls(&gone).is_empty(),
            "leaving the window hides the arrows"
        );
    }

    /// Opens the sample photo in the preview and waits for it to decode, so
    /// input meets a settled, fitted picture. Returns the fitted scale.
    fn open_sample_preview(app: &mut App, ctx: &egui::Context) -> f32 {
        app.attach(ctx);
        render(app, ctx);
        let (photo, _) = sample_files(app);
        open_preview_of(app, ctx, photo)
    }

    /// [`open_sample_preview`] with another picture in the sample's place.
    fn open_preview_of(app: &mut App, ctx: &egui::Context, photo: std::path::PathBuf) -> f32 {
        let uri = crate::util::image_uri(&photo);
        app.actions.push(crate::model::Action::PreviewImage {
            card: None,
            path: photo,
            chat: crate::demo::SAMPLES[0].id.to_owned(),
            message: "ada-photo".to_owned(),
        });
        for _ in 0..200 {
            render(app, ctx);
            if matches!(
                ctx.try_load_texture(
                    &uri,
                    crate::ui::image_preview::VIEWER_TEXTURE_OPTIONS,
                    egui::SizeHint::default(),
                ),
                Ok(egui::load::TexturePoll::Ready { .. })
            ) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        render(app, ctx);
        app.image_preview.as_ref().unwrap().scale()
    }

    /// Renders until egui has loaded `photo`, which it decodes off the
    /// thread: until then the preview shows a spinner and none of its
    /// controls, so a test that presses a key sooner fails at random.
    fn wait_for_picture(app: &mut App, ctx: &egui::Context, photo: &std::path::Path) {
        let uri = crate::util::image_uri(photo);
        for _ in 0..200 {
            render(app, ctx);
            if matches!(
                ctx.try_load_texture(
                    &uri,
                    egui::TextureOptions::default(),
                    egui::SizeHint::default(),
                ),
                Ok(egui::load::TexturePoll::Ready { .. })
            ) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        render(app, ctx);
    }

    /// Runs one frame and returns where the preview drew its picture.
    fn preview_frame(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>) -> egui::Rect {
        picture_rect(&frame_sized(app, ctx, 780.0, events))
    }

    /// The largest textured shape: the chat behind shows the same file smaller.
    fn picture_rect(shapes: &[egui::epaint::ClippedShape]) -> egui::Rect {
        shapes
            .iter()
            .filter(|clipped| clipped.shape.texture_id() != egui::TextureId::default())
            .map(|clipped| clipped.shape.visual_bounding_rect())
            .max_by(|a, b| a.area().total_cmp(&b.area()))
            .expect("the preview draws its picture")
    }

    /// Moves the pointer to `pos` and turns the wheel with `modifiers` held;
    /// egui smooths the notch over several frames, so this runs until it has
    /// all arrived.
    fn wheel_at(
        app: &mut App,
        ctx: &egui::Context,
        pos: egui::Pos2,
        unit: egui::MouseWheelUnit,
        delta: f32,
        modifiers: egui::Modifiers,
    ) {
        preview_frame(
            app,
            ctx,
            vec![
                egui::Event::ModifiersChanged(modifiers),
                egui::Event::PointerMoved(pos),
                egui::Event::MouseWheel {
                    unit,
                    delta: egui::vec2(0.0, delta),
                    modifiers,
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                },
            ],
        );
        for _ in 0..40 {
            preview_frame(app, ctx, vec![]);
        }
    }

    fn primary(pos: egui::Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    fn double_click_at(app: &mut App, ctx: &egui::Context, pos: egui::Pos2) {
        preview_frame(
            app,
            ctx,
            vec![egui::Event::PointerMoved(pos), primary(pos, true)],
        );
        preview_frame(app, ctx, vec![primary(pos, false)]);
        preview_frame(app, ctx, vec![primary(pos, true)]);
        preview_frame(app, ctx, vec![primary(pos, false)]);
        render(app, ctx);
    }

    /// One notch of the mouse wheel zooms like the + button and the opposite
    /// notch undoes it, also with Ctrl/Cmd held, which egui turns into its own
    /// steeper zoom curve. The interface keeps its own zoom.
    #[test]
    fn a_wheel_notch_zooms_the_previewed_image_like_the_zoom_buttons() {
        let mut app = app();
        let ctx = egui::Context::default();
        let fitted = open_sample_preview(&mut app, &ctx);
        let interface_zoom = ctx.zoom_factor();
        let picture = preview_frame(&mut app, &ctx, vec![]);
        for modifiers in [egui::Modifiers::NONE, egui::Modifiers::COMMAND] {
            for (notch, expected) in [(1.0, fitted * 1.25), (-1.0, fitted)] {
                wheel_at(
                    &mut app,
                    &ctx,
                    picture.center(),
                    egui::MouseWheelUnit::Line,
                    notch,
                    modifiers,
                );
                let scale = app.image_preview.as_ref().unwrap().scale();
                assert!(
                    (scale - expected).abs() < 1e-4,
                    "{modifiers:?} notch {notch}: {scale}, not {expected}"
                );
            }
        }
        assert_eq!(ctx.zoom_factor(), interface_zoom);
    }

    /// egui keeps zooming a Ctrl/Cmd+wheel notch after the key comes up, so
    /// letting go early must still leave exactly one step.
    #[test]
    fn releasing_ctrl_mid_notch_still_zooms_one_step() {
        let mut app = app();
        let ctx = egui::Context::default();
        let fitted = open_sample_preview(&mut app, &ctx);
        let centre = preview_frame(&mut app, &ctx, vec![]).center();
        preview_frame(
            &mut app,
            &ctx,
            vec![
                egui::Event::ModifiersChanged(egui::Modifiers::COMMAND),
                egui::Event::PointerMoved(centre),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Line,
                    delta: egui::vec2(0.0, 1.0),
                    modifiers: egui::Modifiers::COMMAND,
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                },
            ],
        );
        for _ in 0..3 {
            preview_frame(&mut app, &ctx, vec![]);
        }
        preview_frame(
            &mut app,
            &ctx,
            vec![egui::Event::ModifiersChanged(egui::Modifiers::NONE)],
        );
        for _ in 0..40 {
            preview_frame(&mut app, &ctx, vec![]);
        }
        let scale = app.image_preview.as_ref().unwrap().scale();
        assert!(
            (scale - fitted * 1.25).abs() < 1e-4,
            "{scale}, not {}",
            fitted * 1.25
        );
    }

    /// A pinch follows the fingers, even with Ctrl/Cmd held.
    #[test]
    fn a_pinch_zooms_the_previewed_image_by_its_own_factor() {
        let mut app = app();
        let ctx = egui::Context::default();
        let fitted = open_sample_preview(&mut app, &ctx);
        let centre = preview_frame(&mut app, &ctx, vec![]).center();
        preview_frame(
            &mut app,
            &ctx,
            vec![
                egui::Event::ModifiersChanged(egui::Modifiers::COMMAND),
                egui::Event::PointerMoved(centre),
                egui::Event::Zoom(1.2),
            ],
        );
        let scale = app.image_preview.as_ref().unwrap().scale();
        assert!(
            (scale - fitted * 1.2).abs() < 1e-4,
            "{scale}, not {}",
            fitted * 1.2
        );
    }

    /// macOS and Wayland report trackpad scrolling in points; a two-finger
    /// scroll moves a picture larger than the area.
    #[test]
    fn a_trackpad_scroll_moves_the_previewed_image_instead_of_zooming() {
        let mut app = app();
        let ctx = egui::Context::default();
        open_sample_preview(&mut app, &ctx);
        app.actions.push(crate::model::Action::ImageActualSize);
        render(&mut app, &ctx);
        let before = preview_frame(&mut app, &ctx, vec![]);
        wheel_at(
            &mut app,
            &ctx,
            before.center(),
            egui::MouseWheelUnit::Point,
            -60.0,
            egui::Modifiers::NONE,
        );
        let after = preview_frame(&mut app, &ctx, vec![]);
        assert!(
            before.top() - after.top() > 30.0,
            "{before:?} did not scroll to {after:?}"
        );
        let preview = app.image_preview.as_ref().unwrap();
        assert!(!preview.is_fit());
        assert_eq!(preview.zoom(), 1.0);
    }

    /// Zooming with the wheel keeps the picture point under the pointer in
    /// place, as laid out on screen.
    #[test]
    fn wheel_zoom_keeps_the_pointed_at_pixel_under_the_pointer() {
        let mut app = app();
        let ctx = egui::Context::default();
        open_sample_preview(&mut app, &ctx);
        // A fitted picture fills the area's height, centred: its centre is
        // the area's.
        let pointer = preview_frame(&mut app, &ctx, vec![]).center() + egui::vec2(-200.0, -150.0);
        // Larger than the area both ways, so each axis can scroll.
        app.actions.push(crate::model::Action::ImageActualSize);
        app.actions.push(crate::model::Action::ZoomImageIn);
        render(&mut app, &ctx);
        let before = preview_frame(&mut app, &ctx, vec![]);
        let spot = (pointer - before.min) / before.size();
        wheel_at(
            &mut app,
            &ctx,
            pointer,
            egui::MouseWheelUnit::Line,
            1.0,
            egui::Modifiers::NONE,
        );
        let after = preview_frame(&mut app, &ctx, vec![]);
        assert!(after.width() > before.width() * 1.2, "the wheel zoomed");
        let drift = after.min + spot * after.size() - pointer;
        assert!(drift.length() < 1.5, "the pixel drifted by {drift:?}");
    }

    /// A picture larger than the area follows a mouse drag.
    #[test]
    fn dragging_moves_a_zoomed_picture() {
        let mut app = app();
        let ctx = egui::Context::default();
        open_sample_preview(&mut app, &ctx);
        let start = preview_frame(&mut app, &ctx, vec![]).center();
        app.actions.push(crate::model::Action::ImageActualSize);
        render(&mut app, &ctx);
        let before = preview_frame(&mut app, &ctx, vec![]);
        preview_frame(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(start), primary(start, true)],
        );
        let end = start - egui::vec2(0.0, 150.0);
        for step in 1..=10 {
            let pos = start - egui::vec2(0.0, 15.0 * step as f32);
            preview_frame(&mut app, &ctx, vec![egui::Event::PointerMoved(pos)]);
        }
        preview_frame(&mut app, &ctx, vec![primary(end, false)]);
        let after = preview_frame(&mut app, &ctx, vec![]);
        assert!(
            before.top() - after.top() > 100.0,
            "{before:?} did not follow the drag to {after:?}"
        );
    }

    /// Double-clicking switches between fitting and the original size, as
    /// the header's Fit/% control does.
    #[test]
    fn double_clicking_the_picture_toggles_fit_and_original_size() {
        let mut app = app();
        let ctx = egui::Context::default();
        open_sample_preview(&mut app, &ctx);
        let centre = preview_frame(&mut app, &ctx, vec![]).center();
        double_click_at(&mut app, &ctx, centre);
        let preview = app.image_preview.as_ref().unwrap();
        assert!(!preview.is_fit());
        assert_eq!(preview.zoom(), 1.0);
        // Frames are 1/60 s apart: wait out egui's triple-click window
        // (twice the double-click delay) so the next two clicks are a
        // double click of their own.
        for _ in 0..14 {
            render(&mut app, &ctx);
        }
        double_click_at(&mut app, &ctx, centre);
        assert!(app.image_preview.as_ref().unwrap().is_fit());
    }

    /// Zooming out goes back to the size the window fits the picture at now,
    /// not to the one it had when it was opened.
    #[test]
    fn zooming_out_stops_at_the_size_the_resized_window_fits() {
        let mut app = app();
        let ctx = egui::Context::default();
        let fit = open_sample_preview(&mut app, &ctx);
        let settle = |app: &mut App, height: f32| {
            for _ in 0..2 {
                frame_sized(app, &ctx, height, Vec::new());
            }
        };
        // A shorter window leaves the zoomed picture as it is, and fits it
        // smaller once zoomed all the way out.
        app.actions.push(crate::model::Action::ZoomImageIn);
        settle(&mut app, 780.0);
        settle(&mut app, 500.0);
        let zoomed = app.image_preview.as_ref().unwrap().scale();
        assert!(zoomed > fit);
        for _ in 0..8 {
            app.actions.push(crate::model::Action::ZoomImageOut);
            settle(&mut app, 500.0);
        }
        let preview = app.image_preview.as_ref().unwrap();
        assert!(preview.is_fit());
        assert!(preview.scale() < fit);
        // Enlarged again, zooming out never makes the picture larger.
        app.actions.push(crate::model::Action::ZoomImageIn);
        settle(&mut app, 500.0);
        settle(&mut app, 780.0);
        let before = app.image_preview.as_ref().unwrap().scale();
        app.actions.push(crate::model::Action::ZoomImageOut);
        settle(&mut app, 780.0);
        assert!(app.image_preview.as_ref().unwrap().scale() <= before);
    }

    /// The original size opens with the double-clicked point in the middle
    /// of the area rather than wherever the top left lands.
    #[test]
    fn double_click_centres_the_clicked_point_at_original_size() {
        let mut app = app();
        let ctx = egui::Context::default();
        open_sample_preview(&mut app, &ctx);
        // Fitted, the picture spans the area's height, centred.
        let fitted = preview_frame(&mut app, &ctx, vec![]);
        let spot = egui::vec2(0.5, 0.4);
        double_click_at(&mut app, &ctx, fitted.min + spot * fitted.size());
        let actual = preview_frame(&mut app, &ctx, vec![]);
        let clicked = actual.min + spot * actual.size();
        assert!(
            (clicked - fitted.center()).length() < 1.5,
            "{clicked:?} is not the centre {:?}",
            fitted.center()
        );
    }

    #[test]
    fn colon_starts_emoji_autocomplete_in_the_composer() {
        let mut app = app();
        app.settings.emoji_shortcuts = true;
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);

        frame_with(&mut app, &ctx, vec![egui::Event::Text(":".into())]);
        render(&mut app, &ctx);

        assert_eq!(app.composer, ":");
        assert_eq!(app.emoji_start, Some(0));
        assert_eq!(app.picker, None);
        assert!(ctx.memory(|memory| memory.has_focus(egui::Id::unique("composer-text"))));
    }

    #[test]
    fn one_letter_after_a_colon_sends_as_an_emoticon() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);

        frame_with(&mut app, &ctx, vec![egui::Event::Text(":".into())]);
        frame_with(&mut app, &ctx, vec![egui::Event::Text("D".into())]);
        render(&mut app, &ctx);
        assert_eq!(app.composer, ":D");
        assert!(!app.emoji_suggestions_open(), "no suggestions on screen");
        let chat = app.open_chat.clone().expect("a chat is open");
        app.backend.take_demo_commands();

        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
        );
        let sent: Vec<_> = app
            .backend
            .take_demo_commands()
            .into_iter()
            .filter_map(|command| match command {
                crate::backend::Command::SendText { chat, text, .. } => Some((chat, text)),
                _ => None,
            })
            .collect();
        assert_eq!(sent, [(chat, ":D".to_owned())], "Enter sends :D as typed");
        assert!(app.composer.is_empty());
        assert!(app.emoji_start.is_none());
    }

    #[test]
    fn a_second_letter_after_a_colon_brings_suggestions_back() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);

        app.settings.emoji_shortcuts = true;
        frame_with(&mut app, &ctx, vec![egui::Event::Text(":".into())]);
        frame_with(&mut app, &ctx, vec![egui::Event::Text("g".into())]);
        frame_with(&mut app, &ctx, vec![egui::Event::Text("r".into())]);
        render(&mut app, &ctx);
        assert!(app.emoji_suggestions_open(), "`:gr` shows suggestions");
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
        );
        render(&mut app, &ctx);

        assert!(
            crate::emoji::lookup(&app.composer).is_some(),
            "Enter replaced `:gr` with one emoji, got {:?}",
            app.composer
        );
        assert_eq!(app.settings.recent_emoji.first(), Some(&app.composer));
    }

    #[test]
    fn emoji_autocomplete_selects_with_the_keyboard() {
        let mut app = app();
        app.settings.emoji_shortcuts = true;
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);

        frame_with(&mut app, &ctx, vec![egui::Event::Text(":".into())]);
        frame_with(&mut app, &ctx, vec![egui::Event::Text("gri".into())]);
        render(&mut app, &ctx);
        assert_eq!(app.composer, ":gri");
        assert_eq!(app.emoji_selected, 0, "a new query selects its first match");
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::ArrowDown, egui::Modifiers::NONE)],
        );
        assert_eq!(app.emoji_selected, 1);
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
        );
        render(&mut app, &ctx);

        assert!(!app.composer.is_empty() && !app.composer.contains(':'));
        assert!(app.emoji_start.is_none());
        assert_eq!(app.picker, None);
        assert_eq!(app.settings.recent_emoji.first(), Some(&app.composer));
        assert!(ctx.memory(|memory| memory.has_focus(egui::Id::unique("composer-text"))));
    }

    #[test]
    fn enter_keeps_its_normal_behavior_when_no_emoji_matches() {
        let mut app = app();
        app.settings.emoji_shortcuts = true;
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);

        frame_with(&mut app, &ctx, vec![egui::Event::Text(":".into())]);
        frame_with(
            &mut app,
            &ctx,
            vec![egui::Event::Text("notarealemojiquery".into())],
        );
        render(&mut app, &ctx);
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
        );

        assert!(app.composer.is_empty(), "Enter sends the literal text");
        assert!(app.emoji_start.is_none());
    }

    #[test]
    fn escape_dismisses_emoji_autocomplete_without_changing_text() {
        let mut app = app();
        app.settings.emoji_shortcuts = true;
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);

        frame_with(&mut app, &ctx, vec![egui::Event::Text(":".into())]);
        frame_with(&mut app, &ctx, vec![egui::Event::Text("gri".into())]);
        render(&mut app, &ctx);
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Escape, egui::Modifiers::NONE)],
        );
        render(&mut app, &ctx);

        assert_eq!(app.composer, ":gri");
        assert!(app.emoji_start.is_none());
        assert!(ctx.memory(|memory| memory.has_focus(egui::Id::unique("composer-text"))));
    }

    #[test]
    fn space_ends_emoji_autocomplete_as_literal_text() {
        let mut app = app();
        app.settings.emoji_shortcuts = true;
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);

        frame_with(&mut app, &ctx, vec![egui::Event::Text(":".into())]);
        frame_with(&mut app, &ctx, vec![egui::Event::Text("gri".into())]);
        frame_with(&mut app, &ctx, vec![egui::Event::Text(" ".into())]);

        assert_eq!(app.composer, ":gri ");
        assert!(app.emoji_start.is_none());
    }

    #[test]
    fn configured_send_shortcut_bypasses_emoji_autocomplete() {
        let mut app = app();
        app.settings.emoji_shortcuts = true;
        let ctx = egui::Context::default();
        app.settings.enter_sends = false;
        app.attach(&ctx);
        render(&mut app, &ctx);

        frame_with(&mut app, &ctx, vec![egui::Event::Text(":".into())]);
        frame_with(&mut app, &ctx, vec![egui::Event::Text("gri".into())]);
        render(&mut app, &ctx);
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Enter, egui::Modifiers::COMMAND)],
        );

        assert!(app.composer.is_empty(), "Ctrl+Enter still sends");
        assert!(app.emoji_start.is_none());
    }

    #[test]
    fn escape_returns_from_search_to_the_composer() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);

        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::K, egui::Modifiers::COMMAND)],
        );
        render(&mut app, &ctx);
        assert!(ctx.memory(|memory| memory.has_focus(egui::Id::unique("chat-search"))));

        frame_with(&mut app, &ctx, vec![egui::Event::Text("ada".into())]);
        assert_eq!(app.search, "ada");
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Escape, egui::Modifiers::NONE)],
        );
        render(&mut app, &ctx);

        assert!(app.search.is_empty());
        assert!(ctx.memory(|memory| memory.has_focus(egui::Id::unique("composer-text"))));
    }

    #[test]
    fn arrows_pick_a_chat_search_result_and_enter_opens_it_for_typing() {
        let mut app = app();
        let mut first = Chat::new(
            "491700009001@s.whatsapp.net".into(),
            "Forsaken Alpha".into(),
        );
        first.last_activity = 2_000_000_000;
        let mut second = Chat::new("491700009002@s.whatsapp.net".into(), "Forsaken Beta".into());
        second.last_activity = first.last_activity - 1;
        app.chats.extend([first, second]);
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::K, egui::Modifiers::COMMAND)],
        );
        render(&mut app, &ctx);
        frame_with(&mut app, &ctx, vec![egui::Event::Text("Forsaken".into())]);
        assert_eq!(app.search, "Forsaken");

        let matches: Vec<_> = app
            .visible_chats()
            .into_iter()
            .map(|chat| chat.id.clone())
            .collect();
        assert_eq!(matches.len(), 2, "only the two fixtures match");
        // Shift+↓ keeps selecting text in the field.
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::ArrowDown, egui::Modifiers::SHIFT)],
        );
        assert_eq!(app.search_selected, None);

        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::ArrowDown, egui::Modifiers::NONE)],
        );
        assert_eq!(app.search_selected.as_ref(), matches.first());
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::ArrowDown, egui::Modifiers::NONE)],
        );
        assert_eq!(app.search_selected.as_ref(), matches.get(1));

        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
        );
        render(&mut app, &ctx);

        assert_eq!(app.open_chat.as_ref(), matches.get(1));
        assert!(app.search.is_empty());
        assert!(ctx.memory(|memory| memory.has_focus(egui::Id::unique("composer-text"))));
    }

    #[test]
    fn at_sign_selects_a_group_member_without_leaving_the_composer() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.actions
            .push(crate::model::Action::OpenChat(SAMPLES[1].id.into()));
        render(&mut app, &ctx);

        frame_with(&mut app, &ctx, vec![egui::Event::Text("@".into())]);
        frame_with(&mut app, &ctx, vec![egui::Event::Text("mi".into())]);
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
        );

        assert_eq!(app.composer, "@Mira ");
        assert!(app.mention_start.is_none());
        assert!(ctx.memory(|memory| memory.has_focus(egui::Id::unique("composer-text"))));
    }

    #[test]
    fn right_click_anywhere_on_a_message_opens_its_menu() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        for _ in 0..3 {
            render(&mut app, &ctx);
        }
        let chat = sample_ids()[0].to_owned();
        // Test right-click through an inner link-preview response.
        let id = crate::ui::conversation::bubble_id(&chat, "ada-link");
        let rect = ctx
            .read_response(id)
            .expect("the link message is on screen")
            .rect;
        let on_card = rect.left_top() + egui::vec2(rect.width() / 2.0, 40.0);
        let button = |pressed| egui::Event::PointerButton {
            pos: on_card,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame_with(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(on_card), button(true)],
        );
        frame_with(&mut app, &ctx, vec![button(false)]);
        let popup = id.with("popup");
        assert!(
            egui::Popup::is_id_open(&ctx, popup),
            "a right-click on the preview card opens the message menu"
        );
        render(&mut app, &ctx);
        assert!(egui::Popup::is_id_open(&ctx, popup), "and it stays open");
    }

    /// #240: a right-click in the empty strip beside a bubble opens that
    /// message's menu, on either side of the chat.
    #[test]
    fn right_click_beside_a_message_opens_its_menu() {
        let chat = sample_ids()[0].to_owned();
        for (message, own) in [("ada-voice", false), ("ada-doc", true)] {
            let mut app = app();
            let ctx = egui::Context::default();
            app.attach(&ctx);
            for _ in 0..3 {
                render(&mut app, &ctx);
            }
            let id = crate::ui::conversation::bubble_id(&chat, message);
            let rect = ctx
                .data(|data| data.get_temp::<egui::Rect>(id.with("rect")))
                .unwrap_or_else(|| panic!("{message} is on screen"));
            let beside = if own {
                egui::pos2(rect.left() - 60.0, rect.center().y)
            } else {
                egui::pos2(rect.right() + 60.0, rect.center().y)
            };
            let button = |pressed| egui::Event::PointerButton {
                pos: beside,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame_with(
                &mut app,
                &ctx,
                vec![egui::Event::PointerMoved(beside), button(true)],
            );
            frame_with(&mut app, &ctx, vec![button(false)]);
            render(&mut app, &ctx);
            assert!(
                egui::Popup::is_id_open(&ctx, id.with("popup")),
                "a right-click beside {message} opens its menu"
            );
        }
    }

    /// #983: a right-click on the conversation's empty space offers Close
    /// chat, while a right-click on a message keeps opening that message's
    /// own menu.
    #[test]
    fn right_click_on_the_empty_conversation_space_closes_the_chat() {
        let click =
            |app: &mut App, ctx: &egui::Context, pos: egui::Pos2, button: egui::PointerButton| {
                let event = |pressed| egui::Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                };
                frame_with(app, ctx, vec![egui::Event::PointerMoved(pos), event(true)]);
                frame_with(app, ctx, vec![event(false)]);
            };
        {
            let mut app = app();
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            app.attach(&ctx);
            // A sparse chat leaves empty background above its first message.
            app.actions
                .push(crate::model::Action::OpenChat(sample_ids()[3].to_owned()));
            render(&mut app, &ctx);
            let viewport = app
                .selection_view
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .expect("the message viewport is on screen");
            // The sample chat sits at the bottom, so the space above its
            // first message is empty conversation background.
            let empty = egui::pos2(viewport.center().x, viewport.top() + 40.0);
            click(&mut app, &ctx, empty, egui::PointerButton::Secondary);
            let nodes = accessible_nodes(&mut app, &ctx, Vec::new());
            let close = nodes
                .iter()
                .find(|(label, role, _)| {
                    label == "Close chat" && *role == egui::accesskit::Role::Button
                })
                .unwrap_or_else(|| {
                    panic!("the empty conversation space offers Close chat: {nodes:?}")
                })
                .2;
            let menu = ctx
                .memory(|memory| {
                    memory.area_rect(crate::ui::conversation::background_menu_id(
                        app.open_chat.as_deref().expect("a chat is open"),
                    ))
                })
                .expect("the menu is on screen");
            assert!(
                menu.width() < 250.0,
                "the menu fits its one item, not the whole conversation: {menu:?}"
            );
            click(&mut app, &ctx, close, egui::PointerButton::Primary);
            assert!(
                app.open_chat.is_none(),
                "Close chat closes the conversation"
            );
        }

        // A right-click on a message still opens the message's own menu,
        // including in the empty strip beside its bubble; the background
        // menu stays away from the whole row.
        for beside_bubble in [false, true] {
            let mut message_app = app();
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            message_app.attach(&ctx);
            message_app
                .actions
                .push(crate::model::Action::OpenChat(sample_ids()[3].to_owned()));
            render(&mut message_app, &ctx);
            let chat = message_app.open_chat.clone().unwrap();
            let id = crate::ui::conversation::bubble_id(&chat, &format!("{chat}-0"));
            let rect = ctx
                .data(|data| data.get_temp::<egui::Rect>(id.with("rect")))
                .expect("the first message is on screen");
            let own = message_app.conversations[&chat]
                .message(&format!("{chat}-0"))
                .is_some_and(|message| message.from_me);
            let viewport = message_app
                .selection_view
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .expect("the message viewport is on screen");
            let pos = if beside_bubble {
                if own {
                    egui::pos2(viewport.left() + 5.0, rect.center().y)
                } else {
                    egui::pos2(viewport.right() - 5.0, rect.center().y)
                }
            } else {
                rect.center()
            };
            if beside_bubble {
                // The background menu is already open, as it is after a
                // right-click on the empty space above the messages.
                let empty = egui::pos2(viewport.center().x, viewport.top() + 40.0);
                click(
                    &mut message_app,
                    &ctx,
                    empty,
                    egui::PointerButton::Secondary,
                );
                assert!(
                    egui::Popup::is_id_open(
                        &ctx,
                        crate::ui::conversation::background_menu_id(&chat)
                    ),
                    "the empty conversation space opens the background menu"
                );
            }
            click(&mut message_app, &ctx, pos, egui::PointerButton::Secondary);
            assert!(
                !egui::Popup::is_id_open(&ctx, crate::ui::conversation::background_menu_id(&chat)),
                "beside={beside_bubble}: the background's Close chat menu stays closed"
            );
            assert!(
                egui::Popup::is_id_open(&ctx, id.with("popup")),
                "beside={beside_bubble}: the message's own menu opened"
            );
            let nodes = accessible_nodes(&mut message_app, &ctx, Vec::new());
            assert!(
                nodes.iter().all(|(label, _, _)| label != "Close chat"),
                "beside={beside_bubble}: a right-click on a message row does not open the background menu: {nodes:?}"
            );
        }
    }

    /// A scroll jump leaves the rects of the rows it skipped at their old
    /// screen positions. A click in that unused space belongs to the
    /// background, not to a row that is no longer drawn.
    #[test]
    fn a_skipped_message_does_not_keep_its_old_space_from_the_background_menu() {
        let mut app = app();
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        app.attach(&ctx);
        let chat = long_chat(&mut app, 400);
        render(&mut app, &ctx);
        let viewport = app
            .selection_view
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .expect("the message viewport is on screen");
        // One large wheel jump from the end to the start of the history.
        frame_with(
            &mut app,
            &ctx,
            vec![
                egui::Event::PointerMoved(viewport.center()),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, 100_000.0),
                    modifiers: egui::Modifiers::NONE,
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                },
            ],
        );
        app.scrolling.stop();
        render(&mut app, &ctx);
        frame_with(
            &mut app,
            &ctx,
            vec![
                egui::Event::PointerMoved(viewport.center()),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -100_000.0),
                    modifiers: egui::Modifiers::NONE,
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                },
            ],
        );
        app.scrolling.stop();
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let bubble =
            |index: usize| crate::ui::conversation::bubble_id(&chat, &format!("long-{index}"));
        let shown = |rect: egui::Rect| {
            egui::Rect::from_x_y_ranges(viewport.x_range(), rect.y_range()).intersect(viewport)
        };
        // A row drawn in this pass stores a body rect; a skipped row lost its
        // body but keeps the old bubble rect the background hit test reads.
        let rendered: Vec<(egui::Id, egui::Rect)> = (0..400)
            .filter_map(|index| {
                let id = bubble(index);
                ctx.data(|data| data.get_temp::<egui::Rect>(id.with("body")))?;
                let rect = ctx.data(|data| data.get_temp::<egui::Rect>(id.with("rect")))?;
                Some((id, rect))
            })
            .collect();
        assert!(!rendered.is_empty(), "the end of the history is on screen");
        let empty = (0..400)
            .filter(|index| {
                ctx.data(|data| data.get_temp::<egui::Rect>(bubble(*index).with("body")))
                    .is_none()
            })
            .find_map(|index| {
                let stale =
                    ctx.data(|data| data.get_temp::<egui::Rect>(bubble(index).with("rect")))?;
                let stale = shown(stale);
                if stale.height() < 1.0 {
                    return None;
                }
                let mut y = stale.top();
                while y <= stale.bottom() {
                    let pos = egui::pos2(viewport.center().x, y);
                    if !rendered.iter().any(|(_, rect)| shown(*rect).contains(pos)) {
                        return Some(pos);
                    }
                    y += 1.0;
                }
                None
            })
            .expect("a skipped row's old rect overlaps empty space");
        let click =
            |app: &mut App, ctx: &egui::Context, pos: egui::Pos2, button: egui::PointerButton| {
                let event = |pressed| egui::Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                };
                frame_with(app, ctx, vec![egui::Event::PointerMoved(pos), event(true)]);
                frame_with(app, ctx, vec![event(false)]);
            };
        click(&mut app, &ctx, empty, egui::PointerButton::Secondary);
        assert!(
            egui::Popup::is_id_open(&ctx, crate::ui::conversation::background_menu_id(&chat)),
            "a skipped row's stale rect does not keep the background menu away"
        );
        let nodes = accessible_nodes(&mut app, &ctx, Vec::new());
        assert!(
            nodes
                .iter()
                .any(|(label, role, _)| label == "Close chat"
                    && *role == egui::accesskit::Role::Button),
            "the unused space still offers Close chat: {nodes:?}"
        );
        // A row that is drawn owns its right-click as before.
        let (id, rect) = rendered.last().copied().expect("a drawn row");
        click(
            &mut app,
            &ctx,
            rect.center(),
            egui::PointerButton::Secondary,
        );
        assert!(
            egui::Popup::is_id_open(&ctx, id.with("popup")),
            "a drawn row still opens its own menu"
        );
        assert!(
            !egui::Popup::is_id_open(&ctx, crate::ui::conversation::background_menu_id(&chat)),
            "the background menu makes way for the row's menu"
        );
    }

    #[test]
    fn ctrl_click_selects_messages_and_shift_click_takes_the_ones_between() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        for _ in 0..3 {
            render(&mut app, &ctx);
        }
        let chat = sample_ids()[0].to_owned();
        // A click in the bubble's margin, beside its time: the text and
        // media inside take clicks for themselves.
        let click = |app: &mut App, message: &str, modifiers: egui::Modifiers| {
            let id = crate::ui::conversation::bubble_id(&chat, message);
            let rect = ctx
                .data(|data| data.get_temp::<egui::Rect>(id.with("rect")))
                .unwrap_or_else(|| panic!("{message} is on screen"));
            let pos = rect.right_bottom() - egui::vec2(5.0, 2.0);
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers,
            };
            frame_with(
                app,
                &ctx,
                vec![
                    egui::Event::ModifiersChanged(modifiers),
                    egui::Event::PointerMoved(pos),
                    button(true),
                ],
            );
            frame_with(app, &ctx, vec![button(false)]);
            frame_with(
                app,
                &ctx,
                vec![egui::Event::ModifiersChanged(egui::Modifiers::NONE)],
            );
        };
        let selected = |app: &App| app.selection.as_ref().map(|(_, ids)| ids.clone());
        click(&mut app, "ada-doc", egui::Modifiers::NONE);
        assert_eq!(selected(&app), None, "a plain click selects nothing");
        click(&mut app, "ada-doc", egui::Modifiers::COMMAND);
        assert_eq!(selected(&app), Some(vec!["ada-doc".to_owned()]));
        click(&mut app, "ada-reply", egui::Modifiers::SHIFT);
        assert_eq!(
            selected(&app),
            Some(
                ["ada-doc", "ada-voice", "you-voice", "ada-reply"]
                    .map(str::to_owned)
                    .to_vec()
            ),
            "Shift-click takes every message between"
        );
        click(&mut app, "ada-voice", egui::Modifiers::NONE);
        assert_eq!(
            selected(&app),
            Some(
                ["ada-doc", "you-voice", "ada-reply"]
                    .map(str::to_owned)
                    .to_vec()
            ),
            "a click while selecting leaves one out"
        );
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Escape, egui::Modifiers::NONE)],
        );
        frame_with(&mut app, &ctx, Vec::new());
        assert_eq!(selected(&app), None, "Escape ends the selection");
        assert_eq!(app.open_chat, Some(chat), "and leaves the chat open");
    }

    fn finger(phase: egui::TouchPhase, pos: egui::Pos2) -> Vec<egui::Event> {
        let mut events = vec![egui::Event::Touch {
            device_id: egui::TouchDeviceId(1),
            id: egui::TouchId(1),
            phase,
            pos,
            force: None,
        }];
        match phase {
            egui::TouchPhase::Start => {
                events.extend([egui::Event::PointerMoved(pos), primary(pos, true)]);
            }
            egui::TouchPhase::Move => events.push(egui::Event::PointerMoved(pos)),
            egui::TouchPhase::End | egui::TouchPhase::Cancel => {
                events.extend([primary(pos, false), egui::Event::PointerGone]);
            }
        }
        events
    }

    fn text_selected(ctx: &egui::Context) -> bool {
        ctx.plugin_opt::<egui::text_selection::LabelSelectionState>()
            .is_some_and(|plugin| plugin.lock().has_selection())
    }

    /// #425: a finger dragged over messages scrolls them, wherever it lands.
    /// It selects neither text nor messages, even from the first touch.
    #[test]
    fn a_finger_scrolls_the_conversation_instead_of_selecting() {
        for (part, selecting) in [("body", false), ("beside", false), ("body", true)] {
            let (mut app, ctx, chat) = sweep_chat(60);
            if selecting {
                app.actions
                    .push(crate::model::Action::SelectMessage("m059".into()));
                render(&mut app, &ctx);
                render(&mut app, &ctx);
            }
            let offset = |ctx: &egui::Context| {
                let id = crate::ui::conversation::scroll_metrics_id(&chat);
                ctx.data(|data| data.get_temp::<(f32, f32)>(id))
                    .expect("the list is drawn")
                    .0
            };
            let selected = selected_ids(&app);
            let from = if part == "body" {
                drawn_rect(&ctx, &chat, "m053", "body").center()
            } else {
                let bubble = drawn_rect(&ctx, &chat, "m053", "rect");
                egui::pos2(bubble.right() + 120.0, bubble.center().y)
            };
            let before = offset(&ctx);
            frame_with(&mut app, &ctx, finger(egui::TouchPhase::Start, from));
            for step in 1..=6 {
                let at = from + egui::vec2(0.0, step as f32 * 20.0);
                frame_with(&mut app, &ctx, finger(egui::TouchPhase::Move, at));
                assert!(!text_selected(&ctx), "{part}: no text is selected");
            }
            let dragged = before - offset(&ctx);
            assert!(
                (80.0..=140.0).contains(&dragged),
                "{part}, selecting {selecting}: the list follows the finger, moved {dragged}"
            );
            let at = from + egui::vec2(0.0, 120.0);
            frame_with(&mut app, &ctx, finger(egui::TouchPhase::End, at));
            render(&mut app, &ctx);
            assert!(!text_selected(&ctx));
            assert_eq!(selected_ids(&app), selected, "{part}: no message is swept");
            assert!(offset(&ctx) < before - 60.0, "the view stays where it went");
        }
    }

    /// #425: holding a finger on a message opens its menu, which is where a
    /// touchscreen, with no pointer to hover, finds the reactions. The menu
    /// stays when the finger lifts.
    #[test]
    fn holding_a_finger_on_a_message_opens_its_menu() {
        for part in ["body", "beside"] {
            let (mut app, ctx, chat) = sweep_chat(8);
            let clock = std::cell::Cell::new(10.0);
            let step = |app: &mut App, seconds: f64, events: Vec<egui::Event>| {
                clock.set(clock.get() + seconds);
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1180.0, 780.0),
                        )),
                        time: Some(clock.get()),
                        events,
                        ..Default::default()
                    },
                    |ui| app.frame_ui(ui),
                );
                output.textures_delta.clear();
            };
            let at = if part == "body" {
                drawn_rect(&ctx, &chat, "m003", "body").center()
            } else {
                let bubble = drawn_rect(&ctx, &chat, "m003", "rect");
                egui::pos2(bubble.right() + 120.0, bubble.center().y)
            };
            step(&mut app, 0.1, finger(egui::TouchPhase::Start, at));
            step(&mut app, 0.1, vec![]);
            assert!(!egui::Popup::is_any_open(&ctx), "{part}: a tap opens none");
            step(&mut app, 1.5, vec![]);
            step(&mut app, 0.1, vec![]);
            assert!(egui::Popup::is_any_open(&ctx), "{part}: the menu opens");
            step(&mut app, 0.1, finger(egui::TouchPhase::End, at));
            step(&mut app, 0.1, vec![]);
            assert!(egui::Popup::is_any_open(&ctx), "{part}: the menu stays");
            assert!(!text_selected(&ctx));
            assert!(selected_ids(&app).is_empty());
        }
    }

    /// #241: while selecting, a click on a message's text or beside its
    /// bubble adds it, not only a click on the bubble's padding.
    #[test]
    fn while_selecting_a_click_on_the_text_or_beside_it_selects() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        for _ in 0..3 {
            render(&mut app, &ctx);
        }
        let chat = sample_ids()[0].to_owned();
        app.actions
            .push(crate::model::Action::SelectMessage("ada-doc".into()));
        render(&mut app, &ctx);
        let rect = |message: &str, part: &str| {
            let id = crate::ui::conversation::bubble_id(&chat, message).with(part);
            ctx.data(|data| data.get_temp::<egui::Rect>(id))
                .unwrap_or_else(|| panic!("{message} is on screen"))
        };
        let click = |app: &mut App, pos: egui::Pos2| {
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame_with(
                app,
                &ctx,
                vec![egui::Event::PointerMoved(pos), button(true)],
            );
            frame_with(app, &ctx, vec![button(false)]);
            render(app, &ctx);
        };
        let selected = |app: &App| {
            app.selection
                .as_ref()
                .map(|(_, ids)| ids.clone())
                .unwrap_or_default()
        };
        // The middle of the text, where the body takes clicks and drags.
        click(&mut app, rect("ada-reply", "body").center());
        assert_eq!(selected(&app), ["ada-doc", "ada-reply"], "the text selects");
        // The empty strip to the right of an incoming bubble.
        let voice = rect("ada-voice", "rect");
        click(&mut app, egui::pos2(voice.right() + 60.0, voice.center().y));
        assert_eq!(
            selected(&app),
            ["ada-doc", "ada-voice", "ada-reply"],
            "the strip beside the bubble selects"
        );
        // And a second click on the text leaves the message out again.
        click(&mut app, rect("ada-reply", "body").center());
        assert_eq!(selected(&app), ["ada-doc", "ada-voice"]);
    }

    fn selected_ids(app: &App) -> Vec<String> {
        app.selection
            .as_ref()
            .map(|(_, ids)| ids.clone())
            .unwrap_or_default()
    }

    /// A drag along a clip's waveform or track seeks once, where it ends. It
    /// used to fall through to the strip beneath and sweep messages (#246).
    #[test]
    fn a_drag_along_an_audio_clip_seeks_instead_of_selecting_messages() {
        for from_me in [false, true] {
            for (id, kind) in [
                ("audio-original", "voice-waveform"),
                ("audio-file", "audio-track"),
            ] {
                let mut app = app();
                apply_flags(&mut app, Some("audio-types"));
                let chat = app.open_chat.clone().unwrap();
                // No such file: the player only has to be asked for it.
                let path = app.account().dirs.media_cache_dir().join("missing.ogg");
                for row in &mut app.conversations.get_mut(&chat).unwrap().messages {
                    row.from_me = from_me;
                    if let Content::Audio { media, .. } = &mut row.content {
                        media.path = Some(path.clone());
                    }
                }
                let ctx = egui::Context::default();
                app.attach(&ctx);
                for _ in 0..4 {
                    render(&mut app, &ctx);
                }
                let track = drawn_rect(&ctx, &chat, id, kind);
                let at = |fraction: f32| {
                    egui::pos2(track.left() + fraction * track.width(), track.center().y)
                };
                // Back along the clip, leaving its height on the way.
                let end = at(0.25) + egui::vec2(0.0, 120.0);
                frame_with(
                    &mut app,
                    &ctx,
                    vec![egui::Event::PointerMoved(at(0.75)), primary(at(0.75), true)],
                );
                for pos in [at(0.5), end, end] {
                    frame_with(&mut app, &ctx, vec![egui::Event::PointerMoved(pos)]);
                    assert_eq!(
                        app.player.decoding_start(),
                        None,
                        "{id}: not before release"
                    );
                }
                frame_with(&mut app, &ctx, vec![primary(end, false)]);
                let start = app.player.decoding_start().expect("the release seeks");
                assert!((start - 0.25).abs() < 0.01, "{id}: sought to {start}");
                render(&mut app, &ctx);
                assert!(app.selection.is_none(), "{id}: no message is selected");
            }
        }
    }

    /// While selecting, as in WhatsApp Web, every row has a check box in a
    /// column on the left, the whole width of the row picks it, and the
    /// selection stays open with nothing in it.
    #[test]
    fn while_selecting_every_row_has_a_check_box_on_the_left() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        for _ in 0..3 {
            render(&mut app, &ctx);
        }
        let chat = sample_ids()[0].to_owned();
        let check = |message: &str| {
            let id = crate::ui::conversation::bubble_id(&chat, message).with("check");
            ctx.data(|data| data.get_temp::<egui::Rect>(id))
        };
        assert!(
            check("ada-reply").is_none(),
            "no check boxes outside a selection"
        );
        app.actions.push(crate::model::Action::StartSelection);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        assert_eq!(app.selection, Some((chat.clone(), Vec::new())));
        let rect = |message: &str| {
            let id = crate::ui::conversation::bubble_id(&chat, message).with("rect");
            ctx.data(|data| data.get_temp::<egui::Rect>(id))
                .unwrap_or_else(|| panic!("{message} is on screen"))
        };
        for (message, own) in [
            ("ada-voice", false),
            ("you-voice", true),
            ("ada-reply", false),
        ] {
            let boxed = check(message).unwrap_or_else(|| panic!("{message} has a check box"));
            let bubble = rect(message);
            assert!(
                boxed.right() < bubble.left(),
                "{message}'s check box sits left of its bubble"
            );
            assert!(bubble.y_range().contains(boxed.center().y));
            if own {
                assert!(
                    bubble.right() > rect("ada-voice").right() + 50.0,
                    "an own bubble stays on the right"
                );
            }
        }
        let click = |app: &mut App, pos: egui::Pos2| {
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame_with(
                app,
                &ctx,
                vec![egui::Event::PointerMoved(pos), button(true)],
            );
            frame_with(app, &ctx, vec![button(false)]);
            render(app, &ctx);
        };
        click(&mut app, check("ada-voice").unwrap().center());
        assert_eq!(selected_ids(&app), ["ada-voice"], "the check box picks");
        // The view's margin, left of the check box.
        let margin = check("ada-reply").unwrap().left_center() - egui::vec2(10.0, 0.0);
        click(&mut app, margin);
        assert_eq!(
            selected_ids(&app),
            ["ada-voice", "ada-reply"],
            "the margin picks too"
        );
        click(&mut app, check("ada-voice").unwrap().center());
        click(&mut app, check("ada-reply").unwrap().center());
        assert_eq!(
            app.selection,
            Some((chat.clone(), Vec::new())),
            "unticking every message keeps selecting"
        );
    }

    #[test]
    fn message_checkboxes_describe_the_message_and_checked_state() {
        let mut app = app();
        let chat = sample_ids()[0].to_owned();
        let conversation = app.conversations.get_mut(&chat).unwrap();
        conversation
            .messages
            .retain(|row| matches!(row.id.as_str(), "ada-voice" | "you-voice" | "ada-reply"));
        app.selection = Some((chat.clone(), vec!["ada-voice".into()]));
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        app.attach(&ctx);
        for _ in 0..3 {
            render(&mut app, &ctx);
        }
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 780.0),
                )),
                ..Default::default()
            },
            |ui| app.frame_ui(ui),
        );
        output.textures_delta.clear();
        let tree = output.platform_output.accesskit_update.unwrap();
        let boxes: Vec<_> = tree
            .nodes
            .iter()
            .filter(|(_, node)| node.role() == egui::accesskit::Role::CheckBox)
            .map(|(_, node)| node)
            .collect();
        assert_eq!(boxes.len(), 3);
        let labels: std::collections::HashSet<_> =
            boxes.iter().map(|node| node.label().unwrap()).collect();
        assert_eq!(labels.len(), 3, "each message has a distinct label");
        for row in &app.conversations[&chat].messages {
            let node = boxes
                .iter()
                .find(|node| node.label().unwrap().contains(&row.content.summary()))
                .expect("label identifies the message content");
            let label = node.label().unwrap();
            let sender = if row.from_me {
                "You".to_owned()
            } else {
                app.display_name_or(&row.sender, row.sender_name.as_deref())
            };
            assert!(label.contains(&sender), "label identifies the sender");
            assert!(label.contains(&crate::util::moment_stamp(app.locale, row.timestamp)));
            assert_eq!(
                node.toggled(),
                Some(if row.id == "ada-voice" {
                    egui::accesskit::Toggled::True
                } else {
                    egui::accesskit::Toggled::False
                })
            );
        }
    }

    #[test]
    fn ineligible_messages_have_neither_selection_boxes_nor_menu_actions() {
        for content in [
            Content::REVOKED,
            Content::PhoneOnly {
                view_once: true,
                live_location: false,
                once: None,
            },
            Content::Unsupported {
                what: "Test".into(),
            },
            Content::Poll {
                question: "Lunch?".into(),
                options: vec!["Yes".into(), "No".into()],
                state: Default::default(),
            },
            Content::Interactive {
                text: "Choose an option".into(),
                card: None,
            },
            Content::text("A selectable message"),
        ] {
            // Polls and interactive messages can be selected, to delete,
            // copy or save them, but not forwarded.
            let forwardable = matches!(content, Content::Text { .. });
            let selectable = crate::app::can_select(&content);
            let mut app = app();
            let chat = sample_ids()[0].to_owned();
            let conversation = app.conversations.get_mut(&chat).unwrap();
            conversation.messages.retain(|row| row.id == "ada-reply");
            conversation.messages[0].content = content;
            app.selection = Some((chat.clone(), Vec::new()));
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            app.attach(&ctx);
            for _ in 0..3 {
                render(&mut app, &ctx);
            }
            let check = crate::ui::conversation::bubble_id(&chat, "ada-reply").with("check");
            assert_eq!(
                ctx.data(|data| data.get_temp::<egui::Rect>(check).is_some()),
                selectable
            );
            let pick = crate::ui::conversation::bubble_id(&chat, "ada-reply").with("pick");
            assert_eq!(
                ctx.read_response(pick).unwrap().sense,
                if selectable {
                    egui::Sense::click()
                } else {
                    egui::Sense::hover()
                },
                "only a visible checkbox can receive focus"
            );
            app.selection = None;
            render(&mut app, &ctx);
            app.open_message_menu = Some("ada-reply".into());
            render(&mut app, &ctx);
            let nodes = accessible_nodes(&mut app, &ctx, Vec::new());
            assert!(nodes.iter().any(|(label, _, _)| label == "Copy message ID"));
            for (action, eligible) in [("Select", selectable), ("Forward", forwardable)] {
                assert_eq!(
                    nodes.iter().any(|(label, _, _)| label == action),
                    eligible,
                    "only eligible messages offer {action}"
                );
            }
        }
    }

    #[test]
    fn message_checkboxes_reveal_keyboard_focus_and_outline_the_box() {
        let mut app = app();
        let chat = sample_ids()[0].to_owned();
        let conversation = app.conversations.get_mut(&chat).unwrap();
        let timestamp = conversation.messages.last().unwrap().timestamp;
        conversation.messages = (0..12)
            .map(|index| {
                message(
                    &chat,
                    &format!("focus-{index}"),
                    false,
                    timestamp + index,
                    Content::text("A short message for keyboard selection"),
                )
            })
            .collect();
        app.selection = Some((chat.clone(), Vec::new()));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        for _ in 0..3 {
            frame_sized(&mut app, &ctx, 360.0, Vec::new());
        }
        frame_sized(&mut app, &ctx, 360.0, tab());
        let (message, pick) = app.conversations[&chat]
            .messages
            .iter()
            .find_map(|row| {
                let id = crate::ui::conversation::bubble_id(&chat, &row.id).with("pick");
                ctx.read_response(id)
                    .filter(|response| {
                        response.interact_rect.is_positive()
                            && response.interact_rect.y_range() != response.rect.y_range()
                    })
                    .map(|response| (row.id.clone(), response))
            })
            .expect("a partially clipped message checkbox is laid out");
        // Request focus inside the pass, as keyboard and accessibility
        // events do, so egui reports gained_focus to the scroll area.
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 360.0),
                )),
                ..Default::default()
            },
            |ui| {
                pick.request_focus();
                app.background_frame(ui.ctx());
                app.frame_ui(ui);
            },
        );
        output.textures_delta.clear();
        for _ in 0..3 {
            frame_sized(&mut app, &ctx, 360.0, Vec::new());
        }
        assert_eq!(ctx.memory(|memory| memory.focused()), Some(pick.id));
        assert!(
            !app.scroll_to_bottom,
            "keyboard focus releases the bottom pin"
        );
        let focused = ctx.read_response(pick.id).unwrap();
        assert_eq!(focused.interact_rect.y_range(), focused.rect.y_range());
        let check = ctx
            .data(|data| {
                data.get_temp::<egui::Rect>(
                    crate::ui::conversation::bubble_id(&chat, &message).with("check"),
                )
            })
            .unwrap();
        let outline = ring(&ctx).expect("keyboard focus is visible");
        assert!(outline.contains_rect(check));
        assert!(outline.width() < check.width() + 12.0);
        let mut next_message = None;
        for _ in 0..50 {
            frame_sized(&mut app, &ctx, 360.0, tab());
            frame_sized(&mut app, &ctx, 360.0, Vec::new());
            let focused = ctx.memory(|memory| memory.focused());
            next_message = app.conversations[&chat].messages.iter().find_map(|row| {
                let id = crate::ui::conversation::bubble_id(&chat, &row.id).with("pick");
                (focused == Some(id) && row.id != message).then(|| row.id.clone())
            });
            if next_message.is_some() {
                break;
            }
        }
        let next_message = next_message.expect("Tab reaches another message checkbox");
        frame_sized(
            &mut app,
            &ctx,
            360.0,
            vec![key(egui::Key::Space, egui::Modifiers::NONE)],
        );
        assert_eq!(selected_ids(&app), [next_message]);
    }

    /// Where every copy of a label landed in the last frame.
    fn painted_label_centers(ctx: &egui::Context, needle: &str) -> Vec<egui::Pos2> {
        let mut found = Vec::new();
        let layers: Vec<_> = ctx.memory(|memory| memory.layer_ids().collect());
        for layer in layers {
            let transform = ctx.layer_transform_to_global(layer).unwrap_or_default();
            ctx.graphics(|graphics| {
                if let Some(list) = graphics.get(layer) {
                    for clipped in list.all_entries() {
                        if let egui::Shape::Text(text) = &clipped.shape
                            && text.galley.text() == needle
                        {
                            let rect = egui::Rect::from_min_size(text.pos, text.galley.size());
                            found.push(transform * rect.center());
                        }
                    }
                }
            });
        }
        found
    }

    /// Where a label landed in the last frame, read from the shapes egui
    /// still holds for this pass.
    fn painted_label_center(ctx: &egui::Context, needle: &str) -> Option<egui::Pos2> {
        let mut found = None;
        let layers: Vec<_> = ctx.memory(|memory| memory.layer_ids().collect());
        for layer in layers {
            let transform = ctx.layer_transform_to_global(layer).unwrap_or_default();
            ctx.graphics(|graphics| {
                if let Some(list) = graphics.get(layer) {
                    for clipped in list.all_entries() {
                        if let egui::Shape::Text(text) = &clipped.shape
                            && text.galley.text() == needle
                        {
                            let rect = egui::Rect::from_min_size(text.pos, text.galley.size());
                            found = Some(transform * rect.center());
                        }
                    }
                }
            });
        }
        found
    }

    /// The pinned page shows each pin's notice beside the message it names,
    /// rather than every notice together at the end of the transcript.
    #[test]
    fn the_pinned_page_spreads_its_notices_over_the_transcript() {
        let mut app = app();
        apply_flags(&mut app, Some("pinned"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let mut notices = Vec::new();
        for _ in 0..3 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 780.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                    notices = painted_label_centers(&ctx, "You pinned a message");
                },
            );
            output.textures_delta.clear();
        }
        let mut ys: Vec<f32> = notices.iter().map(|pos| pos.y).collect();
        ys.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        assert!(
            ys.len() >= 2,
            "the page shows the notices of the pins on screen: {ys:?}"
        );
        assert!(
            ys[ys.len() - 1] - ys[0] > 40.0,
            "each notice sits with its own message, not beside the others: {ys:?}"
        );
    }

    #[test]
    fn the_bubble_menu_stars_the_message() {
        let mut app = app();
        app.backend.record_demo_commands();
        apply_flags(&mut app, Some("react-menu"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let mut pos = None;
        for _ in 0..3 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 2400.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                    pos = painted_label_center(&ctx, "Star");
                },
            );
            output.textures_delta.clear();
        }
        let pos = pos.expect("Star is on the bubble menu");
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame_sized(
            &mut app,
            &ctx,
            2400.0,
            vec![egui::Event::PointerMoved(pos), button(true)],
        );
        frame_sized(&mut app, &ctx, 2400.0, vec![button(false)]);
        let chat = sample_ids()[0].to_owned();
        let commands = app.backend.take_demo_commands();
        assert!(
            commands.iter().any(|command| matches!(
                command,
                crate::backend::Command::SetStar {
                    chat: starred_chat,
                    message: starred_message,
                    starred: true,
                } if starred_chat == &chat && starred_message == "ada-link"
            )),
            "the bubble menu sends SetStar for that message: {commands:?}"
        );
    }

    /// One frame with AccessKit on; returns (label, role, centre) per node.
    fn accessible_nodes(
        app: &mut App,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
    ) -> Vec<(String, egui::accesskit::Role, egui::Pos2)> {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1180.0, 780.0));
        accessible_nodes_in(app, ctx, screen, events)
    }

    fn accessible_nodes_in(
        app: &mut App,
        ctx: &egui::Context,
        screen: egui::Rect,
        events: Vec<egui::Event>,
    ) -> Vec<(String, egui::accesskit::Role, egui::Pos2)> {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            },
        );
        output.textures_delta.clear();
        let scale = ctx.pixels_per_point() as f64;
        output
            .platform_output
            .accesskit_update
            .map(|tree| {
                tree.nodes
                    .iter()
                    .filter_map(|(_, node)| {
                        let label = node.label().or_else(|| node.value())?.to_owned();
                        let bounds = node.bounds()?;
                        let centre = egui::pos2(
                            ((bounds.x0 + bounds.x1) / 2.0 / scale) as f32,
                            ((bounds.y0 + bounds.y1) / 2.0 / scale) as f32,
                        );
                        Some((label, node.role(), centre))
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// As in WhatsApp, our sticker still on its way offers no Star, Pin,
    /// Forward or Delete for everyone, and offers them once it is sent.
    #[test]
    fn an_uploading_sticker_menu_waits_to_offer_what_needs_it_sent() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut app = app();
        apply_flags(&mut app, Some("sticker-uploading-menu"));
        app.attach(&ctx);
        let offers = |app: &mut App, label: &str| {
            render(app, &ctx);
            accessible_nodes(app, &ctx, Vec::new())
                .iter()
                .any(|(name, _, _)| name == label)
        };
        assert!(offers(&mut app, "Delete for me"), "the menu is open");
        for label in ["Star", "Pin message", "Forward", "Delete for everyone"] {
            assert!(!offers(&mut app, label), "{label}");
        }

        let sticker = app
            .conversations
            .get_mut(SAMPLES[0].id)
            .and_then(|chat| chat.message_mut("ada-sticker"))
            .expect("sticker");
        sticker.status = Delivery::Sent;
        sticker.timestamp = crate::util::now();
        for label in ["Star", "Pin message", "Forward", "Delete for everyone"] {
            assert!(offers(&mut app, label), "{label}");
        }
    }

    /// The menu lists actions only: sent, delivery, and read times open from
    /// "Message info", and the message id is copied by a row that says so.
    #[test]
    fn message_menu_lists_actions_only() {
        use egui::accesskit::Role;
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut app = app();
        apply_flags(&mut app, Some("react-menu"));
        app.attach(&ctx);
        render(&mut app, &ctx);
        let nodes = accessible_nodes(&mut app, &ctx, Vec::new());
        let find = |prefix: &str| {
            nodes
                .iter()
                .find(|(label, _, _)| label.starts_with(prefix))
                .unwrap_or_else(|| panic!("no {prefix} row"))
                .clone()
        };
        for status in ["Sent ", "Delivered ", "Read "] {
            assert!(
                nodes.iter().all(|(label, _, _)| !label.starts_with(status)),
                "the menu has no {status}row"
            );
        }
        assert_eq!(find("Message info").1, Role::Button);
        let (_, role, copy) = find("Copy message ID");
        assert_eq!(role, Role::Button);

        let click = |app: &mut App, pos: egui::Pos2| {
            let press = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            accessible_nodes(app, &ctx, vec![egui::Event::PointerMoved(pos), press(true)]);
            accessible_nodes(app, &ctx, vec![press(false)]);
        };
        click(&mut app, copy);
        assert!(app.toasts.iter().any(|toast| toast.message == "Copied"));
    }

    #[test]
    fn history_fidelity_message_menu_requests_before_the_chosen_message() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut app = app();
        apply_flags(&mut app, Some("react-menu"));
        app.attach(&ctx);
        app.backend.record_demo_commands();
        render(&mut app, &ctx);
        let nodes = accessible_nodes(&mut app, &ctx, Vec::new());
        let (_, _, pos) = nodes
            .into_iter()
            .find(|(label, _, _)| label == "Reload earlier messages")
            .expect("reload action");
        let press = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        accessible_nodes(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(pos), press(true)],
        );
        accessible_nodes(&mut app, &ctx, vec![press(false)]);
        let commands = app.backend.take_demo_commands();
        assert!(commands.iter().any(|command| matches!(command,
            crate::backend::Command::ReloadHistory { chat, message }
            if Some(chat) == app.open_chat.as_ref() && message == "ada-link")));
        assert!(app.conversations[app.open_chat.as_ref().unwrap()].fetching_phone);
    }

    /// The keyboard's menu opens an invitation's preview, as its card's View
    /// invite does, and offers nothing once the invitation expired.
    #[test]
    fn the_keyboard_menu_views_a_group_invitation() {
        for (expires_in, offered) in [(86_400, true), (-60, false)] {
            let mut app = app();
            let chat = sample_ids()[0].to_owned();
            app.conversations.get_mut(&chat).unwrap().messages = vec![message(
                &chat,
                "invitation",
                false,
                crate::util::now(),
                Content::GroupInvitation {
                    name: Some("Weekend walkers".into()),
                    caption: Some("Bring *warm* clothes.".into()),
                    expires: Some(crate::util::now() + expires_in),
                    missing_join_fields: false,
                },
            )];
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            app.attach(&ctx);
            render(&mut app, &ctx);
            app.backend.record_demo_commands();
            ctx.data_mut(|data| data.insert_temp(crate::theme::keyboard_focus_id(), true));
            app.open_message_menu = Some("invitation".into());
            render(&mut app, &ctx);
            let entries = accessible_nodes(&mut app, &ctx, Vec::new())
                .into_iter()
                .filter(|(label, role, _)| {
                    label == "View invite" && *role == egui::accesskit::Role::Button
                })
                .collect::<Vec<_>>();
            assert_eq!(!entries.is_empty(), offered);
            if let Some((_, _, at)) = entries.last() {
                frame_with(
                    &mut app,
                    &ctx,
                    vec![egui::Event::PointerMoved(*at), primary(*at, true)],
                );
                frame_with(&mut app, &ctx, vec![primary(*at, false)]);
                assert_eq!(app.dialog, Some(Dialog::JoinGroup));
            }
        }
    }

    /// Activate a named review control through real pointer events.
    fn click_review_button(app: &mut App, ctx: &egui::Context, label: &str) {
        let at = accessible_nodes(app, ctx, Vec::new())
            .into_iter()
            .find(|(text, role, _)| text == label && *role == egui::accesskit::Role::Button)
            .unwrap_or_else(|| panic!("missing {label}"))
            .2;
        frame_sized(app, ctx, 780.0, vec![egui::Event::PointerMoved(at)]);
        for pressed in [true, false] {
            frame_sized(
                app,
                ctx,
                780.0,
                vec![egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                }],
            );
        }
        render(app, ctx);
    }

    /// One frame with a key press, then `render`'s frames to settle.
    pub(super) fn press_key(
        app: &mut App,
        ctx: &egui::Context,
        key: egui::Key,
        modifiers: egui::Modifiers,
    ) {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 780.0),
                )),
                events: vec![egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers,
                }],
                ..Default::default()
            },
            |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            },
        );
        output.textures_delta.clear();
        render(app, ctx);
    }

    /// One frame in which `key` is let go of.
    pub(super) fn release_key(app: &mut App, ctx: &egui::Context, key: egui::Key) {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 780.0),
                )),
                events: vec![egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: false,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }],
                ..Default::default()
            },
            |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            },
        );
        output.textures_delta.clear();
    }

    /// Every text a frame of `page` paints, with where it painted it.
    fn painted_texts(page: &str) -> (egui::Context, Vec<(String, egui::Rect)>) {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        apply_flags(&mut app, Some(page));
        render(&mut app, &ctx);
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 780.0),
                )),
                ..Default::default()
            },
            |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            },
        );
        // Headless tests apply font-atlas updates themselves.
        output.textures_delta.clear();
        fn texts(shape: &egui::Shape, out: &mut Vec<(String, egui::Rect)>) {
            match shape {
                egui::Shape::Text(text) => out.push((
                    text.galley.text().to_owned(),
                    text.galley.rect.translate(text.pos.to_vec2()),
                )),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| texts(shape, out)),
                _ => {}
            }
        }
        let mut drawn = Vec::new();
        for clipped in &output.shapes {
            texts(&clipped.shape, &mut drawn);
        }
        (ctx, drawn)
    }

    /// The label of the node with keyboard focus, as a screen reader gets it.
    fn focused_label(app: &mut App, ctx: &egui::Context) -> Option<String> {
        let tree = tree_after(app, ctx, None);
        node(&tree, tree.focus).and_then(|node| node.label().map(str::to_owned))
    }

    fn drawn_rect(ctx: &egui::Context, chat: &str, message: &str, part: &str) -> egui::Rect {
        let id = crate::ui::conversation::bubble_id(chat, message).with(part);
        ctx.data(|data| data.get_temp::<egui::Rect>(id))
            .unwrap_or_else(|| panic!("{message} is on screen"))
    }

    fn tree_after(
        app: &mut App,
        ctx: &egui::Context,
        key: Option<egui::Key>,
    ) -> egui::accesskit::TreeUpdate {
        if let Some(key) = key {
            press_key(app, ctx, key, egui::Modifiers::NONE);
        }
        ctx.enable_accesskit();
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 780.0),
                )),
                ..Default::default()
            },
            |ui| app.frame_ui(ui),
        );
        output.textures_delta.clear();
        output
            .platform_output
            .accesskit_update
            .expect("accessibility tree")
    }

    fn node(
        tree: &egui::accesskit::TreeUpdate,
        id: egui::accesskit::NodeId,
    ) -> Option<egui::accesskit::Node> {
        tree.nodes
            .iter()
            .find(|(found, _)| *found == id)
            .map(|(_, node)| node.clone())
    }

    fn long_chat(app: &mut App, count: usize) -> String {
        let chat = app.open_chat.clone().unwrap();
        let conversation = app.conversations.get_mut(&chat).unwrap();
        let template = conversation.messages.last().unwrap().clone();
        conversation.messages = (0..count)
            .map(|index| crate::model::Message {
                id: format!("long-{index}"),
                timestamp: template.timestamp - (count - index) as i64 * 60,
                content: crate::model::Content::text(format!("Fixture line {index}")),
                ..template.clone()
            })
            .collect();
        chat
    }

    /// Picking a contact only asks: Escape goes back to the search as it
    /// was, a held Enter does not answer, and Enter on Send, which has the
    /// focus, sends once to the chat the dialog was opened for.
    #[test]
    fn a_picked_contact_is_sent_only_once_confirmed() {
        let mut app = app();
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let chat = app.open_chat.clone().unwrap();
        app.actions
            .push(crate::model::Action::ShowDialog(Dialog::SendContact(
                chat.clone(),
            )));
        render(&mut app, &ctx);
        app.send_contact_search = "grace".into();
        app.backend.record_demo_commands();
        let sent = |app: &mut App| {
            app.backend
                .take_demo_commands()
                .into_iter()
                .filter_map(|command| match command {
                    crate::backend::Command::SendContact { chat, contact, .. } => {
                        Some((chat, contact))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let enter = |app: &mut App| {
            press_key(app, &ctx, egui::Key::Enter, egui::Modifiers::NONE);
            render(app, &ctx);
        };
        for confirm in [false, true] {
            render(&mut app, &ctx);
            for _ in 0..12 {
                if focused_label(&mut app, &ctx).is_some_and(|label| label.starts_with("Grace")) {
                    break;
                }
                press_key(&mut app, &ctx, egui::Key::Tab, egui::Modifiers::NONE);
                release_key(&mut app, &ctx, egui::Key::Tab);
            }
            // Enter picks, and its repeats while held answer nothing.
            enter(&mut app);
            assert_eq!(app.send_contact_picked.as_deref(), Some(SAMPLES[2].id));
            assert_eq!(focused_label(&mut app, &ctx).as_deref(), Some("Send"));
            enter(&mut app);
            assert!(sent(&mut app).is_empty(), "picking alone sends nothing");
            release_key(&mut app, &ctx, egui::Key::Enter);
            if confirm {
                enter(&mut app);
                enter(&mut app);
            } else {
                press_key(&mut app, &ctx, egui::Key::Escape, egui::Modifiers::NONE);
                release_key(&mut app, &ctx, egui::Key::Escape);
                assert_eq!(app.dialog, Some(Dialog::SendContact(chat.clone())));
                assert_eq!(app.send_contact_picked, None);
                assert_eq!(app.send_contact_search, "grace");
                assert!(sent(&mut app).is_empty(), "Escape sends nothing");
            }
        }
        assert_eq!(sent(&mut app), [(chat, SAMPLES[2].id.to_owned())]);
        assert_eq!(app.dialog, None);
    }

    /// Opening the log hands it to the worker, which waits to see it open or
    /// shows it in its folder, instead of the fire-and-forget attachment path
    /// that opened nothing on Linux desktops without a handler for it.
    #[test]
    fn opening_the_log_goes_through_the_checked_opener() {
        let ctx = egui::Context::default();
        let mut app = app();
        app.attach(&ctx);
        app.backend.record_demo_commands();
        let log = app.dirs.log_file();
        app.actions.push(crate::model::Action::OpenLog(log.clone()));
        render(&mut app, &ctx);
        assert!(
            app.backend
                .take_demo_commands()
                .iter()
                .any(|command| matches!(
                    command,
                    crate::backend::Command::OpenLog(path) if path == &log
                ))
        );
    }

    /// A downloaded image's menu copies the picture itself, as the preview
    /// does; one that is not downloaded yet offers no copy.
    #[test]
    fn the_menu_of_a_downloaded_image_copies_it() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let chat = sample_ids()[0].to_owned();
        for downloaded in [true, false] {
            let mut app = app();
            // A real file: a path whose file is gone downloads again instead.
            let (path, _) = sample_files(&app);
            app.attach(&ctx);
            app.backend.record_demo_commands();
            let mut photo = media("image/jpeg", 120_000, Some(800), Some(600));
            photo.path = downloaded.then(|| path.clone());
            app.conversations.get_mut(&chat).unwrap().messages = vec![message(
                &chat,
                "copy-photo",
                false,
                100,
                Content::Image {
                    motion: None,
                    caption: None,
                    media: photo,
                },
            )];
            app.open_message_menu = Some("copy-photo".into());
            render(&mut app, &ctx);
            let nodes = accessible_nodes(&mut app, &ctx, Vec::new());
            let copy = nodes
                .iter()
                .find(|(label, _, _)| label == "Copy image")
                .map(|(_, _, pos)| *pos);
            assert_eq!(
                copy.is_some(),
                downloaded,
                "Copy image only when downloaded"
            );
            let Some(pos) = copy else { continue };
            let press = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            accessible_nodes(
                &mut app,
                &ctx,
                vec![egui::Event::PointerMoved(pos), press(true)],
            );
            accessible_nodes(&mut app, &ctx, vec![press(false)]);
            assert!(
                app.backend
                    .take_demo_commands()
                    .iter()
                    .any(|command| matches!(
                        command,
                        crate::backend::Command::PrepareClipboardImage(copied) if copied == &path
                    )),
                "the image goes to the clipboard"
            );
        }
    }

    /// An own text that failed to go out, as when the connection dropped,
    /// can be sent again from its menu; a delivered one cannot.
    #[test]
    fn a_failed_text_can_be_sent_again_from_its_menu() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let chat = sample_ids()[0].to_owned();
        for failed in [true, false] {
            let mut app = app();
            app.attach(&ctx);
            app.backend.record_demo_commands();
            let mut text = message(&chat, "unsent-text", true, 100, Content::text("hello"));
            text.status = if failed {
                crate::model::Delivery::Failed
            } else {
                crate::model::Delivery::Delivered
            };
            app.conversations.get_mut(&chat).unwrap().messages = vec![text];
            app.open_message_menu = Some("unsent-text".into());
            render(&mut app, &ctx);
            let nodes = accessible_nodes(&mut app, &ctx, Vec::new());
            let again = nodes
                .iter()
                .find(|(label, _, _)| label == "Send again")
                .map(|(_, _, pos)| *pos);
            assert_eq!(again.is_some(), failed, "Send again only when it failed");
            let Some(pos) = again else { continue };
            let press = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            accessible_nodes(
                &mut app,
                &ctx,
                vec![egui::Event::PointerMoved(pos), press(true)],
            );
            accessible_nodes(&mut app, &ctx, vec![press(false)]);
            assert!(
                app.backend.take_demo_commands().iter().any(|command| matches!(
                    command,
                    crate::backend::Command::RetrySend { message, .. } if message == "unsent-text"
                )),
                "the text goes again"
            );
        }
    }

    /// A click on a failed message's "not sent" status sends it again, as
    /// its menu does; while selecting, the click picks the message instead.
    #[test]
    fn a_click_on_not_sent_sends_the_message_again() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let chat = sample_ids()[0].to_owned();
        let hint = "This message could not be sent. Click to send it again.";
        for selecting in [false, true] {
            let mut app = app();
            app.attach(&ctx);
            app.backend.record_demo_commands();
            let mut text = message(&chat, "unsent-text", true, 100, Content::text("hello"));
            text.status = crate::model::Delivery::Failed;
            app.conversations.get_mut(&chat).unwrap().messages = vec![text];
            if selecting {
                app.selection = Some((chat.clone(), vec!["unsent-text".into()]));
            }
            render(&mut app, &ctx);
            let nodes = accessible_nodes(&mut app, &ctx, Vec::new());
            let status = nodes
                .iter()
                .find(|(label, _, _)| label == hint)
                .map(|(_, _, pos)| *pos);
            assert_eq!(
                status.is_some(),
                !selecting,
                "clickable only outside selection"
            );
            let Some(pos) = status else { continue };
            let press = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            accessible_nodes(
                &mut app,
                &ctx,
                vec![egui::Event::PointerMoved(pos), press(true)],
            );
            accessible_nodes(&mut app, &ctx, vec![press(false)]);
            assert!(
                app.backend.take_demo_commands().iter().any(|command| matches!(
                    command,
                    crate::backend::Command::RetrySend { message, .. } if message == "unsent-text"
                )),
                "the text goes again"
            );
        }
    }

    #[test]
    fn enter_submits_the_locked_chat_code_and_keeps_wrong_codes_locked() {
        for code in ["wrong-code", "demo-code"] {
            let mut app = app();
            apply_flags(&mut app, Some("locked-prompt"));
            let ctx = egui::Context::default();
            app.attach(&ctx);
            render(&mut app, &ctx);
            frame_with(&mut app, &ctx, vec![egui::Event::Text(code.into())]);
            assert_eq!(app.chat_lock_entry, code);
            frame_with(
                &mut app,
                &ctx,
                vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
            );
            assert_eq!(app.locked_folder, code == "demo-code");
            assert_eq!(app.dialog.is_none(), code == "demo-code");
        }
    }

    #[test]
    fn enter_creates_a_lock_code_only_when_confirmation_matches() {
        for confirmation in ["different", "fixture-code"] {
            let mut app = app();
            apply_flags(&mut app, Some("locked-setup"));
            let ctx = egui::Context::default();
            app.attach(&ctx);
            render(&mut app, &ctx);
            frame_with(
                &mut app,
                &ctx,
                vec![egui::Event::Text("fixture-code".into())],
            );
            frame_with(
                &mut app,
                &ctx,
                vec![key(egui::Key::Tab, egui::Modifiers::NONE)],
            );
            frame_with(&mut app, &ctx, vec![egui::Event::Text(confirmation.into())]);
            assert_eq!(app.chat_lock_confirm, confirmation);
            frame_with(
                &mut app,
                &ctx,
                vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
            );
            assert_eq!(app.locked_folder, confirmation == "fixture-code");
            assert_eq!(
                app.settings.verifies_chat_lock_code("fixture-code"),
                confirmation == "fixture-code"
            );
        }
    }

    #[test]
    fn an_open_context_menu_outlines_its_message_without_a_reaction_picker() {
        let mut app = app();
        apply_flags(&mut app, Some("react-menu"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let shapes = frame_sized(&mut app, &ctx, 780.0, Vec::new());
        let id = crate::ui::conversation::bubble_id(sample_ids()[0], "ada-link");
        let target = ctx
            .data(|data| data.get_temp::<egui::Rect>(id.with("rect")))
            .unwrap()
            .expand(2.0);
        let accent = app.palette.accent;
        let outline_count = |shapes: &[egui::epaint::ClippedShape]| {
            shapes
                .iter()
                .filter(|shape| {
                    matches!(&shape.shape, egui::Shape::Rect(rect)
                if rect.rect == target && rect.stroke.color == accent
                    && rect.stroke.width == crate::theme::FOCUS_STROKE_WIDTH
                    && rect.stroke_kind == egui::StrokeKind::Outside)
                })
                .count()
        };
        assert!(app.reaction_target.is_none());
        assert_eq!(outline_count(&shapes), 1);
        app.open_message_menu = None;
        egui::Popup::close_id(&ctx, id.with("popup"));
        let shapes = frame_sized(&mut app, &ctx, 780.0, Vec::new());
        assert_eq!(outline_count(&shapes), 0);
    }

    #[test]
    fn a_demo_flag_keeps_the_reaction_menu_open() {
        let mut app = app();
        apply_flags(&mut app, Some("react-menu"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let chat = sample_ids()[0].to_owned();
        let popup = crate::ui::conversation::bubble_id(&chat, "ada-link").with("popup");
        assert!(
            egui::Popup::is_id_open(&ctx, popup),
            "react-menu opens the message context menu"
        );
    }

    #[test]
    fn the_emoji_tabs_follow_the_category_scrolled_into_view() {
        let mut app = app();
        apply_flags(&mut app, Some("picker"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let shown = |ctx: &egui::Context| {
            ctx.data(|data| {
                data.get_temp::<Option<&'static str>>(egui::Id::unique((
                    "emoji-visible",
                    "emoji-grid",
                )))
            })
            .flatten()
        };
        for category in ["Animals & Nature", "Flags", "People & Body"] {
            app.emoji_jump = Some(category);
            render(&mut app, &ctx);
            assert_eq!(shown(&ctx), Some(category), "scrolled to {category}");
        }
    }

    #[test]
    fn a_reaction_picker_choice_uses_the_same_react_path() {
        let mut app = app();
        app.backend.record_demo_commands();
        apply_flags(&mut app, Some("react-picker"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        assert!(app.reaction_target.is_some());

        let chat = sample_ids()[0].to_owned();
        let current = app
            .conversations
            .get(&chat)
            .and_then(|conversation| conversation.message("ada-link"))
            .and_then(crate::ui::conversation::own_reaction);
        let emoji = crate::ui::conversation::reaction_choice(current, "🦀");
        assert_eq!(emoji, "🦀");
        app.actions.push(crate::model::Action::React {
            chat,
            message: "ada-link".into(),
            emoji,
        });
        render(&mut app, &ctx);
        assert!(app.reaction_target.is_none());
        let commands = app.backend.take_demo_commands();
        assert!(commands.iter().any(|command| matches!(
            command,
            crate::backend::Command::React { emoji, .. } if emoji == "🦀"
        )));
    }

    /// Clicks the published hover control and checks it opens the picker for
    /// exactly that message without leaking into reply or the context menu.
    #[test]
    fn clicking_the_hover_reaction_control_opens_the_picker_for_that_message() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        for _ in 0..3 {
            render(&mut app, &ctx);
        }
        let chat = sample_ids()[0].to_owned();
        let message = "ada-link";
        assert!(app.reaction_target.is_none());

        let id = crate::ui::conversation::bubble_id(&chat, message);
        let affordance = ctx
            .data(|data| data.get_temp::<egui::Rect>(id.with("react-rect")))
            .expect("the hover control publishes its rect");
        let bubble = ctx
            .data(|data| data.get_temp::<egui::Rect>(id.with("rect")))
            .expect("the bubble publishes its rect");

        // The control sits beside the bubble, never over its text or link, so
        // it cannot swallow link clicks or text selection.
        assert!(
            !affordance.intersects(bubble),
            "the control {affordance:?} overlaps the bubble {bubble:?}"
        );
        let body = ctx.data(|data| data.get_temp::<egui::Rect>(id.with("body")));
        assert!(
            body.is_none_or(|body| !affordance.intersects(body)),
            "the control {affordance:?} covers the message body"
        );

        // Hover the message, then click the published control.
        let pos = affordance.center();
        let press = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame_with(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(bubble.center())],
        );
        frame_with(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(pos), press(true)],
        );
        frame_with(&mut app, &ctx, vec![press(false)]);
        assert_eq!(
            app.reaction_target,
            Some((chat.clone(), message.to_owned())),
            "the hover control opens the picker for this exact message"
        );
        assert!(
            app.open_message_menu.is_none(),
            "the click opens the picker, not the context menu"
        );
        for _ in 0..3 {
            render(&mut app, &ctx);
        }
        assert!(
            !egui::Popup::is_id_open(&ctx, id.with("popup")),
            "the context menu stays closed beside a picker opened from hover"
        );
        assert!(app.reaction_target.is_some(), "the picker stays open");
        assert!(app.reply_to.is_none(), "the click does not start a reply");
    }

    /// The hover control is beside the bubble, so double-click reply and the
    /// right-click context menu keep working while it is registered.
    #[test]
    fn the_hover_reaction_control_leaves_reply_and_the_menu_alone() {
        let mut app = app();
        let chat = sample_ids()[0].to_owned();
        app.conversations.get_mut(&chat).unwrap().messages = vec![message(
            &chat,
            "text",
            false,
            100,
            Content::text("Double-click me"),
        )];
        let ctx = egui::Context::default();
        app.attach(&ctx);
        for _ in 0..3 {
            render(&mut app, &ctx);
        }

        let id = crate::ui::conversation::bubble_id(&chat, "text");
        let affordance = ctx
            .data(|data| data.get_temp::<egui::Rect>(id.with("react-rect")))
            .expect("the hover control publishes its rect");
        let bubble = ctx
            .data(|data| data.get_temp::<egui::Rect>(id.with("rect")))
            .expect("the bubble publishes its rect");
        assert!(
            !affordance.intersects(bubble),
            "the control {affordance:?} overlaps the bubble {bubble:?}"
        );

        // A double-click on the bubble padding still replies, not reacts.
        let pad = bubble.left_center() + egui::vec2(4.0, 0.0);
        let press = |pressed| egui::Event::PointerButton {
            pos: pad,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for events in [
            vec![egui::Event::PointerMoved(pad), press(true)],
            vec![press(false)],
            vec![press(true)],
            vec![press(false)],
            vec![],
        ] {
            frame_with(&mut app, &ctx, events);
        }
        assert_eq!(
            app.reply_to.as_deref(),
            Some("text"),
            "double-click reply keeps working beside the control"
        );
        assert!(app.reaction_target.is_none(), "a double-click never reacts");

        // A right-click on the bubble still opens the context menu, not the
        // picker. The reply bar made the view shorter, and the chat, which
        // sits at the bottom of the view, moved up with it.
        let bubble = ctx
            .data(|data| data.get_temp::<egui::Rect>(id.with("rect")))
            .expect("the bubble publishes its rect");
        let press = |pressed| egui::Event::PointerButton {
            pos: bubble.center(),
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame_with(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(bubble.center()), press(true)],
        );
        frame_with(&mut app, &ctx, vec![press(false)]);
        assert!(
            egui::Popup::is_id_open(&ctx, id.with("popup")),
            "a right-click on the bubble still opens the context menu"
        );
        assert!(
            app.reaction_target.is_none(),
            "the context menu does not open the reaction picker"
        );
    }

    /// A message scrolled up under the chat header is hidden there, so a
    /// right-click on the header does not open that message's menu.
    #[test]
    fn right_click_on_the_header_does_not_reach_a_message_under_it() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let viewport = app
            .selection_view
            .lock()
            .unwrap()
            .expect("the transcript was drawn");
        let chat = app.open_chat.clone().expect("a chat is open");
        let (id, bubble) = app.conversations[&chat]
            .messages
            .iter()
            .map(|message| crate::ui::conversation::bubble_id(&chat, &message.id))
            .find_map(|id| {
                let rect = ctx.data(|data| data.get_temp::<egui::Rect>(id.with("rect")))?;
                (rect.top() < viewport.top() - 8.0 && rect.bottom() > viewport.top() + 8.0)
                    .then_some((id, rect))
            })
            .expect("a message runs under the header");
        let right_click = |app: &mut App, pos: egui::Pos2| {
            let press = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame_with(app, &ctx, vec![egui::Event::PointerMoved(pos), press(true)]);
            frame_with(app, &ctx, vec![press(false)]);
            frame_with(app, &ctx, Vec::new());
        };
        let hidden = egui::pos2(bubble.center().x, viewport.top() - 4.0);
        assert!(bubble.contains(hidden));
        right_click(&mut app, hidden);
        assert!(
            !egui::Popup::is_id_open(&ctx, id.with("popup")),
            "the header's right-click opened the hidden message's menu"
        );

        // The visible part of the same message still opens it.
        right_click(
            &mut app,
            egui::pos2(bubble.center().x, viewport.top() + 4.0),
        );
        assert!(
            egui::Popup::is_id_open(&ctx, id.with("popup")),
            "a right-click on the visible part opens the menu"
        );
    }

    /// A location in our own bubble keeps one width from frame to frame
    /// instead of flickering, and stays a card rather than spanning the chat.
    #[test]
    fn our_location_cards_hold_still() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        apply_flags(&mut app, Some("live"));
        let id = crate::ui::conversation::bubble_id(sample_ids()[0], "ada-location-now");
        let rect =
            |ctx: &egui::Context| ctx.data(|data| data.get_temp::<egui::Rect>(id.with("rect")));
        for _ in 0..3 {
            render(&mut app, &ctx);
        }
        let first = rect(&ctx).expect("the location bubble was drawn");
        for _ in 0..4 {
            render(&mut app, &ctx);
            assert_eq!(rect(&ctx), Some(first), "the bubble moved between frames");
        }
        assert!(first.width() < 360.0, "the card spans {}", first.width());
    }

    #[test]
    fn switching_chats_closes_the_reaction_picker() {
        let mut app = app();
        apply_flags(&mut app, Some("react-picker"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        assert!(app.reaction_target.is_some());
        assert_eq!(app.open_chat.as_deref(), Some(sample_ids()[0]));

        app.actions
            .push(crate::model::Action::OpenChat(sample_ids()[1].into()));
        render(&mut app, &ctx);

        assert_eq!(app.open_chat.as_deref(), Some(sample_ids()[1]));
        assert!(
            app.reaction_target.is_none(),
            "switching chats must drop the previous reaction target"
        );
        assert!(app.reaction_anchor.is_none());
    }

    #[test]
    fn reaction_picker_keeps_its_menu_and_target_visible_and_freezes_the_chat() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        apply_flags(&mut app, Some("react-picker"));
        for _ in 0..3 {
            render(&mut app, &ctx);
        }
        let id = crate::ui::conversation::bubble_id(sample_ids()[0], "ada-link");
        let menu = ctx
            .data(|data| data.get_temp::<egui::Rect>(id.with("menu-rect")))
            .unwrap();
        let picker = ctx
            .data(|data| data.get_temp::<egui::Rect>(egui::Id::unique("reaction-picker-rect")))
            .unwrap();
        assert!(egui::Popup::is_id_open(&ctx, id.with("popup")));
        assert!(
            !menu.intersects(picker),
            "menu {menu:?} overlaps picker {picker:?}"
        );
        let before = ctx
            .data(|data| data.get_temp::<egui::Rect>(id.with("rect")))
            .unwrap();
        assert!(before.intersects(ctx.content_rect()), "target is visible");
        frame_with(
            &mut app,
            &ctx,
            vec![
                egui::Event::PointerMoved(egui::pos2(1150.0, 400.0)),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    delta: egui::vec2(0.0, 180.0),
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        render(&mut app, &ctx);
        let after = ctx
            .data(|data| data.get_temp::<egui::Rect>(id.with("rect")))
            .unwrap();
        assert_eq!(before, after, "wheel does not move the target conversation");
        frame_with(
            &mut app,
            &ctx,
            vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        render(&mut app, &ctx);
        assert!(app.reaction_target.is_none());
        assert!(!egui::Popup::is_id_open(&ctx, id.with("popup")));
    }

    #[test]
    fn opening_settings_does_not_write_account_privacy() {
        let mut app = app();
        app.backend.record_demo_commands();
        apply_flags(&mut app, Some("settings"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let commands = app.backend.take_demo_commands();
        assert!(
            !commands.iter().any(|command| matches!(
                command,
                crate::backend::Command::SetAccountPrivacy { .. }
            )),
            "opening Settings must not write privacy"
        );
    }

    #[test]
    fn set_account_privacy_enqueues_the_phone_write() {
        let mut app = app();
        app.backend.record_demo_commands();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.actions.push(crate::model::Action::SetAccountPrivacy {
            kind: crate::privacy::PrivacyKind::Profile,
            choice: crate::privacy::PrivacyChoice::Nobody,
        });
        render(&mut app, &ctx);
        let commands = app.backend.take_demo_commands();
        assert!(
            commands.iter().any(|command| matches!(
                command,
                crate::backend::Command::SetAccountPrivacy {
                    kind: crate::privacy::PrivacyKind::Profile,
                    choice: crate::privacy::PrivacyChoice::Nobody,
                }
            )),
            "picking a value writes it to the phone"
        );
        // A second pick waits for the first, and an Except list is never
        // written from here.
        for choice in [
            crate::privacy::PrivacyChoice::Everyone,
            crate::privacy::PrivacyChoice::Except,
        ] {
            app.actions.push(crate::model::Action::SetAccountPrivacy {
                kind: crate::privacy::PrivacyKind::Profile,
                choice,
            });
        }
        app.actions.push(crate::model::Action::SetAccountPrivacy {
            kind: crate::privacy::PrivacyKind::About,
            choice: crate::privacy::PrivacyChoice::Except,
        });
        render(&mut app, &ctx);
        assert!(
            !app.backend
                .take_demo_commands()
                .iter()
                .any(|command| matches!(
                    command,
                    crate::backend::Command::SetAccountPrivacy { .. }
                )),
            "nothing else is written"
        );
    }

    #[test]
    fn opening_settings_reads_account_privacy_again() {
        let mut app = app();
        app.backend.record_demo_commands();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.actions
            .push(crate::model::Action::Open(crate::model::Page::Settings));
        render(&mut app, &ctx);
        assert!(
            app.backend
                .take_demo_commands()
                .iter()
                .any(|command| matches!(command, crate::backend::Command::FetchAccountPrivacy))
        );
    }

    /// The gear opens settings, and a second click on it closes them again,
    /// landing back on the chat that was open. No close button is added.
    #[test]
    fn a_second_click_on_the_settings_button_closes_settings() {
        use crate::ui::focus::Stop;
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let chat = app.open_chat.clone().expect("a chat is open to start");
        // The macOS header carries neither the avatar nor the gear: Settings
        // lives in the menu bar there, and a headless test draws no menu bar.
        // The toggle is the same action everywhere, so macOS drives it through
        // the action and the clicks are exercised where the buttons exist.
        if crate::theme::macos_chrome(&ctx) {
            for expected in [crate::model::Page::Settings, crate::model::Page::Chats] {
                app.actions.push(crate::model::Action::ToggleSettings);
                frame_sized(&mut app, &ctx, 780.0, Vec::new());
                assert_eq!(app.page, expected, "the action toggles the page");
            }
            assert_eq!(
                app.open_chat.as_deref(),
                Some(chat.as_str()),
                "closing settings lands back on the chat that was open"
            );
            return;
        }
        let gear = |ctx: &egui::Context| {
            let id = crate::ui::focus::stops(ctx)
                .into_iter()
                .find(|(stop, _)| *stop == Stop::Settings)
                .map(|(_, id)| id)
                .expect("the settings button is drawn");
            ctx.read_response(id).expect("it publishes its rect").rect
        };
        let click = |app: &mut App, ctx: &egui::Context, rect: egui::Rect| {
            let pos = rect.center();
            for pressed in [true, false] {
                frame_sized(
                    app,
                    ctx,
                    780.0,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                );
            }
        };
        click(&mut app, &ctx, gear(&ctx));
        assert_eq!(
            app.page,
            crate::model::Page::Settings,
            "the first click opens settings"
        );
        click(&mut app, &ctx, gear(&ctx));
        assert_eq!(
            app.page,
            crate::model::Page::Chats,
            "the second click closes settings"
        );
        assert_eq!(
            app.open_chat.as_deref(),
            Some(chat.as_str()),
            "closing settings lands back on the chat that was open"
        );
    }

    /// The rail's Chats button leaves the archive for the chat list.
    #[test]
    fn the_rail_leaves_the_archive_for_the_chat_list() {
        use crate::ui::focus::Stop;
        let mut app = app();
        app.settings.rail_layout = true;
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        app.actions.push(crate::model::Action::ShowArchived(true));
        for _ in 0..3 {
            frame_sized(&mut app, &ctx, 780.0, Vec::new());
        }
        assert!(app.show_archived);
        let id = crate::ui::focus::stops(&ctx)
            .into_iter()
            .find(|(stop, _)| *stop == Stop::Chats)
            .map(|(_, id)| id)
            .expect("the rail's Chats button is drawn");
        let pos = ctx
            .read_response(id)
            .expect("it publishes its rect")
            .rect
            .center();
        for pressed in [true, false] {
            frame_sized(
                &mut app,
                &ctx,
                780.0,
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
        }
        frame_sized(&mut app, &ctx, 780.0, Vec::new());
        assert!(!app.show_archived, "Chats closes the archive");
        assert_eq!(
            app.page,
            crate::model::Page::Chats,
            "and does not open Settings"
        );
    }

    /// Dragging a file over the window shows the card in the middle of the
    /// chat history, not of the whole window.
    #[test]
    fn the_drop_card_is_centred_on_the_history() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let hovered = egui::HoveredFile {
            path: Some("/tmp/photo.png".into()),
            ..Default::default()
        };
        for _ in 0..3 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 780.0),
                    )),
                    hovered_files: vec![hovered.clone()],
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
        }
        assert!(app.dropping);
        let card = egui::containers::AreaState::load(&ctx, egui::Id::unique("drop-target"))
            .expect("the card is shown")
            .rect();
        assert!(
            card.center().x > 1180.0 / 2.0 + 40.0,
            "the history is right of the chat list, so its middle is right of the window's: {card:?}"
        );
    }

    #[derive(Debug)]
    struct DroppedPhoto;

    impl egui::DroppedFile for DroppedPhoto {
        fn path(&self) -> &std::path::Path {
            std::path::Path::new("/tmp/photo.png")
        }

        fn bytes(&self) -> Result<Vec<u8>, String> {
            Err("not read in a test".into())
        }
    }

    /// Files held over a chat of the list for a moment open it; a drop on the
    /// history then stages them for that chat, and the card is only shown over
    /// the history.
    #[test]
    fn files_held_over_a_chat_open_it_and_a_drop_on_the_history_sends_there() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let first = app.open_chat.clone().expect("a chat is open");
        let target = app
            .visible_chats()
            .iter()
            .map(|chat| chat.id.clone())
            .find(|id| *id != first)
            .expect("the sample has other chats");
        let row = ctx
            .data(|data| data.get_temp::<egui::Rect>(crate::ui::chats::chat_row_id(&target)))
            .expect("the row is on screen")
            .center();
        let hovered = egui::HoveredFile {
            path: Some("/tmp/photo.png".into()),
            ..Default::default()
        };
        let drag =
            |app: &mut App, time: f64, pos: egui::Pos2, dropped: Vec<egui::DroppedFileHandle>| {
                let hovering = dropped.is_empty();
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1180.0, 780.0),
                        )),
                        time: Some(time),
                        events: vec![egui::Event::PointerMoved(pos)],
                        hovered_files: if hovering {
                            vec![hovered.clone()]
                        } else {
                            Vec::new()
                        },
                        dropped_files: dropped,
                        ..Default::default()
                    },
                    |ui| {
                        let ctx = ui.ctx().clone();
                        app.background_frame(&ctx);
                        app.frame_ui(ui);
                    },
                );
                output.textures_delta.clear();
            };
        drag(&mut app, 10.0, row, Vec::new());
        drag(&mut app, 10.1, row, Vec::new());
        assert_eq!(
            app.open_chat.as_deref(),
            Some(first.as_str()),
            "a moment is not yet enough"
        );
        assert!(!app.drag_over_history(), "the files are over the list");
        for step in 0..4 {
            drag(&mut app, 10.3 + step as f64 * 0.1, row, Vec::new());
        }
        assert_eq!(
            app.open_chat.as_deref(),
            Some(target.as_str()),
            "resting on a chat opens it"
        );
        let history = app.history_rect.expect("the history is drawn");
        drag(&mut app, 11.0, history.center(), Vec::new());
        drag(&mut app, 11.1, history.center(), Vec::new());
        assert!(app.drag_over_history());
        assert_eq!(app.open_chat.as_deref(), Some(target.as_str()));
        drag(
            &mut app,
            11.2,
            history.center(),
            vec![std::sync::Arc::new(DroppedPhoto)],
        );
        drag(&mut app, 11.3, history.center(), vec![]);
        assert!(
            app.pending
                .iter()
                .any(|staged| matches!(staged.item, crate::app::Pending::File(_))),
            "the drop staged the file for the chat that was opened"
        );
    }

    /// With messages selected the bar has three icons and no text: forward,
    /// copy and delete, each with its tooltip, and copying gives the text of
    /// the selected messages in chat order.
    #[test]
    fn the_selection_bar_has_forward_copy_and_delete_icons() {
        let mut app = app();
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let chat = app.open_chat.clone().expect("a chat is open");
        let texts: Vec<String> = app.conversations[&chat]
            .messages
            .iter()
            .filter(|message| matches!(message.content, crate::model::Content::Text { .. }))
            .take(2)
            .map(|message| message.id.clone())
            .collect();
        assert_eq!(texts.len(), 2, "the sample has text messages");
        for id in texts.iter().rev() {
            app.actions
                .push(crate::model::Action::SelectMessage(id.clone()));
        }
        let mut labels = Vec::new();
        let mut shapes = Vec::new();
        for _ in 0..3 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 780.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
            shapes = output.shapes.clone();
            labels = output
                .platform_output
                .accesskit_update
                .expect("accessibility tree")
                .nodes
                .iter()
                .filter_map(|(_, node)| node.label().map(str::to_owned))
                .collect();
        }
        // The strip is solid: a filled rectangle in the panel colour along
        // the bottom edge, where the composer's own strip is transparent.
        let panel = app.palette.panel;
        assert!(
            shapes.iter().any(|clipped| matches!(
                &clipped.shape,
                egui::Shape::Rect(rect)
                    if rect.fill == panel
                        && rect.rect.bottom() >= 779.0
                        && rect.rect.width() > 500.0
            )),
            "the selection bar has a solid background"
        );
        for tooltip in ["Forward", "Copy", "Delete", "Cancel selection"] {
            assert!(
                labels.contains(&tooltip.to_owned()),
                "the bar has {tooltip}: {labels:?}"
            );
        }
        assert!(
            !labels.contains(&"Forward…".to_owned()),
            "the text button is gone"
        );
        let both = crate::ui::conversation::selection_text(&app, &chat, &texts);
        let lines: Vec<&str> = both.lines().collect();
        assert!(lines.len() >= 2, "a line per message: {both:?}");
        assert!(
            lines[0].starts_with('['),
            "headed like a copy across messages"
        );
        let one = crate::ui::conversation::selection_text(&app, &chat, &texts[..1]);
        assert!(
            !one.starts_with('['),
            "one message copies as it is: {one:?}"
        );
        assert!(both.contains(&one), "{both:?} holds {one:?}");
    }

    /// While Settings are showing, both header buttons say what a click does
    /// now: a screen reader reads the label, not the accent colour.
    #[test]
    fn the_settings_button_says_it_closes_settings() {
        let mut app = app();
        let ctx = egui::Context::default();
        // The macOS header has no settings button: the app menu holds them.
        if crate::theme::macos_chrome(&ctx) {
            return;
        }
        ctx.enable_accesskit();
        app.attach(&ctx);
        let labels = |app: &mut App, ctx: &egui::Context| -> Vec<String> {
            let mut labels = Vec::new();
            for _ in 0..3 {
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1180.0, 780.0),
                        )),
                        ..Default::default()
                    },
                    |ui| {
                        let ctx = ui.ctx().clone();
                        app.background_frame(&ctx);
                        app.frame_ui(ui);
                    },
                );
                output.textures_delta.clear();
                labels = output
                    .platform_output
                    .accesskit_update
                    .expect("accessibility tree")
                    .nodes
                    .iter()
                    .filter_map(|(_, node)| node.label().map(str::to_owned))
                    .collect();
            }
            labels
        };
        let closed = labels(&mut app, &ctx);
        assert!(
            closed.contains(&"Switch account".to_owned()),
            "the avatar opens the account switcher: {closed:?}"
        );
        assert!(
            closed.contains(&"Settings (Ctrl+,)".to_owned()),
            "the gear opens settings: {closed:?}"
        );
        app.actions
            .push(crate::model::Action::Open(crate::model::Page::Settings));
        let open = labels(&mut app, &ctx);
        assert!(
            open.contains(&"Close settings (Ctrl+,)".to_owned()),
            "the gear says it closes settings: {open:?}"
        );
    }

    /// Our avatar opens the accounts and "Add account", nothing else: the
    /// settings have their own button beside it. With one number that is how
    /// a second one is added.
    #[test]
    fn the_switcher_lists_only_accounts_and_adding_one() {
        let mut app = app();
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        app.attach(&ctx);
        app.account_menu = true;
        let mut labels = Vec::new();
        for _ in 0..3 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 780.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
            labels = output
                .platform_output
                .accesskit_update
                .expect("accessibility tree")
                .nodes
                .iter()
                .filter_map(|(_, node)| node.label().map(str::to_owned))
                .collect();
        }
        assert!(labels.contains(&"Add account".to_owned()), "{labels:?}");
        let name = app.account().display_label(app.locale);
        assert!(
            labels.iter().any(|label| label.starts_with(&name)),
            "the one account is listed: {labels:?}"
        );
        for gone in ["Profile and settings", "Close settings"] {
            assert!(!labels.contains(&gone.to_owned()), "{gone}: {labels:?}");
        }
    }

    #[test]
    fn account_privacy_fetch_fills_the_rows() {
        let mut app = app();
        app.account_privacy = crate::privacy::Snapshot::default();
        app.account_privacy.apply_fetch(
            vec![(
                crate::privacy::PrivacyKind::LastSeen,
                crate::privacy::PrivacyChoice::Nobody,
            )],
            false,
        );
        assert_eq!(
            app.account_privacy
                .get(crate::privacy::PrivacyKind::LastSeen),
            Some(crate::privacy::PrivacyChoice::Nobody)
        );
        assert!(app.account_privacy.loaded);
    }

    #[test]
    fn picking_the_current_reaction_from_the_picker_clears_it() {
        let mut app = app();
        apply_flags(&mut app, Some("react-custom"));
        let chat = sample_ids()[0].to_owned();
        let current = app
            .conversations
            .get(&chat)
            .and_then(|conversation| conversation.message("ada-link"))
            .and_then(crate::ui::conversation::own_reaction);
        assert_eq!(current, Some("🦀"));
        assert_eq!(crate::ui::conversation::reaction_choice(current, "🦀"), "");
        assert_eq!(
            crate::ui::conversation::reaction_choice(current, "🎉"),
            "🎉"
        );
    }

    #[test]
    fn another_users_trophy_reaction_is_on_the_group_photo() {
        let mut app = app();
        apply_flags(&mut app, Some("react-other"));
        assert_eq!(app.open_chat.as_deref(), Some(sample_ids()[1]));
        let photo = app
            .conversations
            .get(sample_ids()[1])
            .and_then(|conversation| conversation.message("group-photo"))
            .expect("group photo");
        assert!(
            photo
                .reactions
                .iter()
                .any(|reaction| !reaction.from_me && reaction.emoji == "🏆"),
            "Mira's trophy should sit on the group photo"
        );
    }

    #[test]
    fn the_favorites_chip_lists_favorites() {
        use crate::model::ChatFilter;
        let mut app = app();
        // Every chip has to be on screen to be clicked, and the row scrolls
        // once the sidebar is too narrow for all of them.
        app.settings.sidebar_width = 520.0;
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        // Clicking the chip's own rect, so a translated label does not matter.
        let click = |app: &mut App, filter: ChatFilter| {
            let rect = ctx
                .data(|data| data.get_temp::<egui::Rect>(crate::ui::chats::filter_chip_id(filter)))
                .expect("the chip is on screen");
            let pos = rect.center();
            let press = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame_with(app, &ctx, vec![egui::Event::PointerMoved(pos), press(true)]);
            frame_with(app, &ctx, vec![press(false)]);
            render(app, &ctx);
        };
        click(&mut app, ChatFilter::Favorites);
        assert_eq!(app.chat_filter, ChatFilter::Favorites);
        let favorites = app.visible_chats();
        assert!(!favorites.is_empty(), "the sample has a favorite");
        assert!(favorites.iter().all(|chat| chat.favorite));
        let favorite = favorites[0].clone();
        // The mark itself comes off the menu, and the chip follows it.
        let mark = app.chat(&favorite.id).expect("the chat").favorite;
        app.actions.push(crate::model::Action::SetFavorite(
            favorite.id.clone(),
            !mark,
        ));
        render(&mut app, &ctx);
        assert!(!app.chat(&favorite.id).expect("the chat").favorite);
        assert!(
            app.visible_chats().iter().all(|chat| chat.favorite),
            "an unmarked chat leaves the chip"
        );
    }

    #[test]
    fn a_filter_chip_narrows_the_chat_list_and_a_second_click_clears_it() {
        use crate::model::ChatFilter;
        let mut app = app();
        // Every chip has to be on screen to be clicked, and the row scrolls
        // once the sidebar is too narrow for all of them.
        app.settings.sidebar_width = 520.0;
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let everything = app.visible_chats().len();
        let click = |app: &mut App, filter| {
            let rect = ctx
                .data(|data| data.get_temp::<egui::Rect>(crate::ui::chats::filter_chip_id(filter)))
                .expect("the chip is on screen");
            let pos = rect.center();
            let press = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame_with(app, &ctx, vec![egui::Event::PointerMoved(pos), press(true)]);
            frame_with(app, &ctx, vec![press(false)]);
            render(app, &ctx);
        };
        click(&mut app, ChatFilter::Groups);
        assert_eq!(app.chat_filter, ChatFilter::Groups);
        let groups = app.visible_chats();
        assert!(!groups.is_empty() && groups.len() < everything);
        assert!(groups.iter().all(|chat| chat.is_group()));
        click(&mut app, ChatFilter::Groups);
        assert_eq!(app.chat_filter, ChatFilter::All);
        assert_eq!(app.visible_chats().len(), everything);
    }

    #[test]
    fn a_chat_clicked_in_the_unread_list_stays_there_once_read() {
        use crate::model::ChatFilter;
        let mut app = app();
        app.chats
            .iter_mut()
            .find(|chat| chat.name == "Grace Hopper")
            .expect("sample chat")
            .unread = 1;
        app.chat_filter = ChatFilter::Unread;
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let listed: Vec<String> = app
            .visible_chats()
            .iter()
            .map(|chat| chat.id.clone())
            .collect();
        assert!(listed.len() >= 2, "the sample has several unread chats");
        for id in &listed {
            let rect = ctx
                .data(|data| data.get_temp::<egui::Rect>(crate::ui::chats::chat_row_id(id)))
                .expect("the row is on screen");
            let pos = rect.center();
            let press = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame_with(
                &mut app,
                &ctx,
                vec![egui::Event::PointerMoved(pos), press(true)],
            );
            frame_with(&mut app, &ctx, vec![press(false)]);
            assert_eq!(app.open_chat.as_deref(), Some(id.as_str()));
            // The headless window may not read the chat; read it here.
            for chat in &mut app.chats {
                if chat.id == *id {
                    chat.unread = 0;
                }
            }
            render(&mut app, &ctx);
        }
        let after: Vec<String> = app
            .visible_chats()
            .iter()
            .map(|chat| chat.id.clone())
            .collect();
        assert_eq!(after, listed, "every opened chat is still listed");
    }

    /// Alt+Up/Down and Ctrl+Shift+[ ] switch chats while the question is up.
    /// Confirming afterwards must still delete in the chat the message came
    /// from, not in whichever chat is open by then (upstream #275).
    #[test]
    fn a_message_deletion_confirmed_after_switching_chats_stays_in_its_chat() {
        let own_chat = SAMPLES[0].id;
        for (page, message, everyone) in [
            ("delete-message", "ada-emoji", true),
            ("delete-message-mine", "ada-format", false),
        ] {
            let mut app = app();
            let (backend, mut commands) = crate::backend::Backend::recording();
            app.backend = backend;
            apply_flags(&mut app, Some(page));
            app.open_chat = Some(SAMPLES[1].id.to_owned());
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            app.attach(&ctx);
            render(&mut app, &ctx);

            let pos = accessible_nodes(&mut app, &ctx, Vec::new())
                .into_iter()
                .find(|(label, role, _)| {
                    label == if everyone { "Delete" } else { "OK" }
                        && *role == egui::accesskit::Role::Button
                })
                .map(|(_, _, centre)| centre)
                .expect("the confirm button is on screen");
            let press = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame_with(
                &mut app,
                &ctx,
                vec![egui::Event::PointerMoved(pos), press(true)],
            );
            frame_with(&mut app, &ctx, vec![press(false)]);

            let sent: Vec<(String, String)> = std::iter::from_fn(|| commands.try_recv().ok())
                .filter_map(|command| match command {
                    crate::backend::Command::Revoke { chat, id }
                    | crate::backend::Command::DeleteForMe { chat, id, .. } => Some((chat, id)),
                    _ => None,
                })
                .collect();
            assert_eq!(
                sent,
                [(own_chat.to_owned(), message.to_owned())],
                "{page}: the deletion goes to the message's own chat"
            );
            if everyone {
                assert!(
                    matches!(
                        app.conversations[own_chat]
                            .message(message)
                            .map(|message| &message.content),
                        Some(crate::model::Content::Revoked { .. })
                    ),
                    "{page}: the message is revoked in its own chat"
                );
            }
        }
    }

    /// Deleting for me with several messages selected removes every one.
    #[test]
    fn confirming_the_deletion_of_selected_messages_deletes_them_all() {
        let mut app = app();
        let (backend, mut commands) = crate::backend::Backend::recording();
        app.backend = backend;
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let chat = SAMPLES[0].id.to_owned();
        let ids = vec!["ada-format".to_owned(), "ada-emoji".to_owned()];
        app.selection = Some((chat.clone(), ids.clone()));
        app.dialog = Some(crate::model::Dialog::ConfirmDeleteMessage {
            chat: chat.clone(),
            messages: ids.clone(),
            for_everyone: false,
            on_phone: true,
        });
        render(&mut app, &ctx);
        let pos = accessible_nodes(&mut app, &ctx, Vec::new())
            .into_iter()
            .find(|(label, role, _)| label == "OK" && *role == egui::accesskit::Role::Button)
            .map(|(_, _, centre)| centre)
            .expect("the confirm button is on screen");
        let press = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame_with(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(pos), press(true)],
        );
        frame_with(&mut app, &ctx, vec![press(false)]);
        let deleted: Vec<String> = std::iter::from_fn(|| commands.try_recv().ok())
            .filter_map(|command| match command {
                crate::backend::Command::DeleteForMe { id, .. } => Some(id),
                _ => None,
            })
            .collect();
        assert_eq!(deleted, ids);
        assert!(app.selection.is_none(), "the selection is spent");
        assert!(app.dialog.is_none());
    }

    /// Opening the dialog must not delete anything on its own. A synchronized
    /// deletion waits for the phone before removing the local message.
    #[test]
    fn confirming_a_message_deletion_uses_the_chosen_scope() {
        for (page, message, expected_everyone) in [
            ("delete-message", "ada-emoji", true),
            ("delete-message-mine", "ada-format", false),
        ] {
            let mut app = app();
            apply_flags(&mut app, Some(page));
            assert_eq!(
                app.dialog,
                Some(crate::model::Dialog::ConfirmDeleteMessage {
                    chat: SAMPLES[0].id.to_owned(),
                    messages: vec![message.to_owned()],
                    for_everyone: expected_everyone,
                    on_phone: !expected_everyone,
                })
            );
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            app.attach(&ctx);
            render(&mut app, &ctx);
            // Laying the dialog out must not delete the message.
            assert!(
                app.conversations
                    .values()
                    .any(|conversation| conversation.message(message).is_some()),
                "{page}: the message survives an open dialog"
            );

            let pos = accessible_nodes(&mut app, &ctx, Vec::new())
                .into_iter()
                .find(|(label, role, _)| {
                    label == if expected_everyone { "Delete" } else { "OK" }
                        && *role == egui::accesskit::Role::Button
                })
                .map(|(_, _, centre)| centre)
                .expect("the confirm button is on screen");
            let press = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame_with(
                &mut app,
                &ctx,
                vec![egui::Event::PointerMoved(pos), press(true)],
            );
            frame_with(&mut app, &ctx, vec![press(false)]);

            assert!(app.dialog.is_none(), "{page}: the dialog closes");
            let row = app
                .conversations
                .values()
                .find_map(|conversation| conversation.message(message));
            if expected_everyone {
                assert!(
                    matches!(
                        row.map(|message| &message.content),
                        Some(crate::model::Content::Revoked { .. })
                    ),
                    "{page}: a revoked message stays as a tombstone"
                );
            } else {
                assert!(
                    row.is_some(),
                    "{page}: deletion awaits the phone before removing the row"
                );
            }
        }
    }

    /// The confirmation opens over the sticker picker; answering it must not
    /// count as a click outside the picker.
    #[test]
    fn confirming_a_pack_removal_keeps_the_picker_open() {
        let mut app = app();
        // Without the chat list the picker sits left of the centred dialog.
        apply_flags(&mut app, Some("remove-pack,nosidebar"));
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        app.attach(&ctx);
        render(&mut app, &ctx);
        assert!(app.picker.is_some(), "the picker is open under the dialog");
        let pos = accessible_nodes(&mut app, &ctx, Vec::new())
            .into_iter()
            .find(|(label, role, _)| label == "Remove" && *role == egui::accesskit::Role::Button)
            .map(|(_, _, centre)| centre)
            .expect("the confirm button is on screen");
        let picker = ctx
            .memory(|memory| memory.area_rect(egui::Id::unique("picker")))
            .expect("the picker is laid out");
        assert!(
            !picker.contains(pos),
            "the button must lie outside the picker for this test to mean anything"
        );
        let press = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame_with(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(pos), press(true)],
        );
        frame_with(&mut app, &ctx, vec![press(false)]);
        assert!(app.dialog.is_none(), "the dialog closes");
        assert_eq!(
            app.picker,
            Some(crate::model::PickerTab::Stickers),
            "the picker stays open"
        );
    }

    #[test]
    fn errors_stay_until_dismissed_while_info_fades() {
        let mut app = app();
        app.toast("Copied");
        app.toast_error("Could not open the folder: permission denied");
        let long_ago = std::time::Instant::now() - std::time::Duration::from_secs(60);
        for toast in &mut app.toasts {
            toast.created = long_ago;
        }
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let kinds: Vec<_> = app.toasts.iter().map(|toast| toast.kind.clone()).collect();
        assert_eq!(kinds, [crate::model::ToastKind::Error]);

        let rect = ctx
            .data(|data| data.get_temp::<egui::Rect>(crate::ui::toast_close_id(0)))
            .expect("the error has a close button");
        let pos = rect.center();
        let press = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame_with(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(pos), press(true)],
        );
        frame_with(&mut app, &ctx, vec![press(false)]);
        assert!(app.toasts.is_empty(), "the close button dismisses it");
    }

    #[test]
    fn repeated_errors_neither_stack_nor_pile_up() {
        let mut app = app();
        app.toast_error("Offline");
        app.toast_error("Offline");
        assert_eq!(app.toasts.len(), 1, "a repeat replaces the earlier copy");
        for index in 0..5 {
            app.toast_error(format!("Failure {index}"));
        }
        let messages: Vec<_> = app
            .toasts
            .iter()
            .map(|toast| toast.message.as_str())
            .collect();
        assert_eq!(messages, ["Failure 2", "Failure 3", "Failure 4"]);
        for index in 0..8 {
            app.toast(format!("Information {index}"));
        }
        let errors: Vec<_> = app
            .toasts
            .iter()
            .filter(|toast| toast.kind == crate::model::ToastKind::Error)
            .map(|toast| toast.message.as_str())
            .collect();
        assert_eq!(errors, ["Failure 2", "Failure 3", "Failure 4"]);
    }

    #[test]
    fn toasts_leave_the_composer_uncovered() {
        let mut app = app();
        apply_flags(&mut app, Some("toasts"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let composer = ctx
            .data(|data| data.get_temp::<egui::Rect>(crate::ui::composer_rect_id()))
            .expect("a chat is open");
        let toasts = ctx
            .memory(|memory| memory.area_rect(egui::Id::unique("toasts")))
            .expect("toasts are shown");
        assert!(
            toasts.bottom() <= composer.top(),
            "toasts {toasts:?} overlap the composer {composer:?}"
        );
    }

    #[test]
    fn toast_text_and_buttons_share_a_vertical_center() {
        for message in [
            "This message is not stored on this computer",
            "A longer synthetic error with enough words to wrap onto several lines without pushing the buttons out of alignment 🙂",
        ] {
            let mut app = app();
            app.toast_error(message);
            let ctx = egui::Context::default();
            app.attach(&ctx);
            for _ in 0..3 {
                render(&mut app, &ctx);
            }
            let id = crate::ui::toast_close_id(0);
            let (text, close) = ctx.data(|data| {
                (
                    data.get_temp::<egui::Rect>(id.with("text")).unwrap(),
                    data.get_temp::<egui::Rect>(id).unwrap(),
                )
            });
            assert!(
                (text.center().y - close.center().y).abs() < 1.0,
                "text {text:?}, close {close:?}"
            );
        }
    }

    #[test]
    fn bubble_hit_rects_follow_the_layout() {
        // Ensure the right-click rect follows messages after initial scrolling.
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = sample_ids()[0].to_owned();
        let id = crate::ui::conversation::bubble_id(&chat, "ada-link");
        for _ in 0..3 {
            render(&mut app, &ctx);
        }
        let settled = ctx.read_response(id).expect("on screen").rect;
        assert!(
            settled.top() >= 0.0 && settled.bottom() <= 780.0,
            "the last message's hit rect is where it is drawn: {settled:?}"
        );
    }

    #[test]
    fn an_opened_chat_stays_at_its_end_until_the_reader_scrolls() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        for _ in 0..3 {
            render(&mut app, &ctx);
        }
        assert!(app.at_bottom, "opens at the end");
        // Keep the view pinned when content grows after opening.
        let chat = sample_ids()[0].to_owned();
        let when = crate::util::now();
        let tall = message(
            &chat,
            "late-tall",
            false,
            when,
            Content::text("a\nb\nc\nd\ne\nf\ng\nh\ni\nj\nk\nl"),
        );
        app.conversations
            .get_mut(&chat)
            .expect("open chat")
            .messages
            .push(tall);
        for _ in 0..3 {
            render(&mut app, &ctx);
        }
        assert!(app.at_bottom, "still at the end after content grew");
        assert!(app.scroll_to_bottom, "and still pinned");
        // Wheel input releases automatic bottom pinning.
        frame_with(
            &mut app,
            &ctx,
            vec![
                egui::Event::PointerMoved(egui::pos2(800.0, 400.0)),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, 300.0),
                    modifiers: egui::Modifiers::NONE,
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                },
            ],
        );
        assert!(!app.scroll_to_bottom, "a wheel releases the pin");
    }

    #[test]
    fn page_keys_scroll_the_open_chat_and_jump_to_its_ends() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = sample_ids()[0].to_owned();
        let when = crate::util::now();
        let conversation = app.conversations.get_mut(&chat).expect("open chat");
        for n in 0..60 {
            conversation.messages.push(message(
                &chat,
                &format!("page-key-{n}"),
                n % 2 == 0,
                when - (60 - n),
                Content::text(format!("Line {n}")),
            ));
        }
        render(&mut app, &ctx);
        assert!(app.at_bottom, "opens at the end");
        // PgUp scrolls up by about a page and releases the pin to the end.
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::PageUp, egui::Modifiers::NONE)],
        );
        settle_key_scroll(&mut app, &ctx);
        assert!(!app.at_bottom, "PgUp leaves the end");
        assert!(!app.scroll_to_bottom, "PgUp releases the pin");
        // PgDn pages back down by the same amount.
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::PageDown, egui::Modifiers::NONE)],
        );
        settle_key_scroll(&mut app, &ctx);
        assert!(app.at_bottom, "PgDn returns to the end it paged from");
        // Home reaches the top of the loaded history.
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Home, egui::Modifiers::NONE)],
        );
        settle_key_scroll(&mut app, &ctx);
        assert!(!app.at_bottom, "Home leaves the end");
        // End returns to the newest message.
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::End, egui::Modifiers::NONE)],
        );
        settle_key_scroll(&mut app, &ctx);
        assert!(app.at_bottom, "End reaches the newest message");
        // With text in the focused composer, Home moves the text cursor
        // instead of scrolling.
        app.composer = "draft".into();
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Home, egui::Modifiers::NONE)],
        );
        settle_key_scroll(&mut app, &ctx);
        assert!(app.at_bottom, "Home in a non-empty composer did not scroll");
        assert_eq!(app.composer, "draft", "the composer text is unchanged");
        // Ctrl+End there moves the text cursor to the end of the last line,
        // as Ctrl+Home moves it to the start, instead of jumping to the
        // newest message.
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::PageUp, egui::Modifiers::NONE)],
        );
        settle_key_scroll(&mut app, &ctx);
        assert!(!app.at_bottom, "PgUp leaves the end from the composer");
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::End, egui::Modifiers::COMMAND)],
        );
        settle_key_scroll(&mut app, &ctx);
        assert!(
            !app.at_bottom,
            "Ctrl+End in a non-empty composer did not scroll"
        );
    }

    /// Pushes `count` short synthetic messages onto the open sample chat so
    /// its message list needs several pages to scroll through.
    fn lengthen_chat(app: &mut App, chat: &str, count: i32, prefix: &str) {
        let when = crate::util::now();
        let conversation = app.conversations.get_mut(chat).expect("open chat");
        for n in 0..count {
            conversation.messages.push(message(
                chat,
                &format!("{prefix}-{n}"),
                n % 2 == 0,
                when - i64::from(count - n),
                Content::text(format!("Line {n}")),
            ));
        }
        // In time order, as the app keeps them: the sample's newest message
        // is younger than the first lines, and around midnight one out of
        // place draws date lines that go once a message arrives.
        conversation
            .messages
            .sort_by_key(|message| message.timestamp);
    }

    /// Goes to the top and back to the end, so every row has been measured.
    /// A page step also carries the offset along with rows above the
    /// viewport that grow when first measured, so exact offset checks need
    /// them measured first.
    fn measure_all_rows(app: &mut App, ctx: &egui::Context) {
        for end in [egui::Key::Home, egui::Key::End] {
            frame_with(app, ctx, vec![key(end, egui::Modifiers::NONE)]);
            settle_key_scroll(app, ctx);
        }
    }

    /// The open chat's message list scroll offset and viewport height, as
    /// stashed by `conversation::scroll_metrics_id`.
    fn scroll_metrics(ctx: &egui::Context, chat: &str) -> (f32, f32) {
        ctx.data(|data| data.get_temp(crate::ui::conversation::scroll_metrics_id(&chat.to_owned())))
            .expect("the message list has drawn")
    }

    /// Inserts a voted poll at `index`, whose "Show votes" button is a real
    /// focusable control inside its bubble's rect (a message bubble itself
    /// uses `Sense::CLICK`, which egui never focuses).
    fn insert_poll_message(app: &mut App, chat: &str, index: usize, id: &str, when: i64) {
        let conversation = app.conversations.get_mut(chat).expect("open chat");
        let poll = message(
            chat,
            id,
            false,
            when,
            Content::Poll {
                question: "Pizza tonight?".into(),
                options: vec!["Yes".into(), "No".into()],
                state: crate::model::PollState {
                    voters: 1,
                    ..Default::default()
                },
            },
        );
        conversation.messages.insert(index, poll);
    }

    /// Gives a poll's "Show votes" button keyboard focus, the way real Tab
    /// navigation does (see `track_keyboard_focus` in `ui/mod.rs`).
    fn focus_bubble(ctx: &egui::Context, chat: &str, message_id: &str) {
        let target = crate::ui::conversation::bubble_id(chat, message_id).with("poll-results");
        ctx.data_mut(|data| data.insert_temp(crate::theme::keyboard_focus_id(), true));
        ctx.memory_mut(|memory| memory.request_focus(target));
    }

    #[test]
    fn ctrl_end_reaches_the_bottom_despite_a_focused_message_bubble() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = sample_ids()[0].to_owned();
        lengthen_chat(&mut app, &chat, 25, "bubble-focus");
        insert_poll_message(
            &mut app,
            &chat,
            20,
            "bubble-focus-poll",
            crate::util::now() - 5,
        );
        render(&mut app, &ctx);
        assert!(app.at_bottom, "opens at the end");
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::PageUp, egui::Modifiers::NONE)],
        );
        settle_key_scroll(&mut app, &ctx);
        assert!(!app.at_bottom, "set up off the end");
        // A message bubble keeps keyboard focus, as it would while reading
        // older messages after Tab navigation.
        focus_bubble(&ctx, &chat, "bubble-focus-poll");
        render(&mut app, &ctx);
        // Ctrl+End is explicit: it must still reach the bottom.
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::End, egui::Modifiers::COMMAND)],
        );
        settle_key_scroll(&mut app, &ctx);
        assert!(
            app.at_bottom,
            "Ctrl+End reached the end despite the focused bubble"
        );
    }

    #[test]
    fn plain_end_animates_to_the_bottom_despite_a_focused_message_bubble() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = sample_ids()[0].to_owned();
        lengthen_chat(&mut app, &chat, 25, "end-focus");
        insert_poll_message(
            &mut app,
            &chat,
            20,
            "end-focus-poll",
            crate::util::now() - 5,
        );
        render(&mut app, &ctx);
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::PageUp, egui::Modifiers::NONE)],
        );
        settle_key_scroll(&mut app, &ctx);
        assert!(!app.at_bottom, "set up off the end");
        focus_bubble(&ctx, &chat, "end-focus-poll");
        render(&mut app, &ctx);
        // End does not depend on the keyboard-navigation guard at all, so it
        // reaches the bottom despite the focused bubble, eased rather than
        // instant.
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::End, egui::Modifiers::NONE)],
        );
        render(&mut app, &ctx);
        assert!(!app.at_bottom, "End eases rather than jumping instantly");
        settle_key_scroll(&mut app, &ctx);
        assert!(
            app.at_bottom,
            "End reached the end despite the focused bubble"
        );
    }

    #[test]
    fn home_reaches_the_top_exactly_and_pgup_moves_about_a_page() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = sample_ids()[0].to_owned();
        lengthen_chat(&mut app, &chat, 60, "home-exact");
        render(&mut app, &ctx);
        measure_all_rows(&mut app, &ctx);
        let (before, viewport_height) = scroll_metrics(&ctx, &chat);
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::PageUp, egui::Modifiers::NONE)],
        );
        settle_key_scroll(&mut app, &ctx);
        let (after_page_up, _) = scroll_metrics(&ctx, &chat);
        let moved = before - after_page_up;
        assert!(
            (moved - viewport_height * 0.9).abs() < 2.0,
            "PgUp moved {moved}, expected about {} of a {viewport_height} viewport",
            viewport_height * 0.9
        );
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Home, egui::Modifiers::NONE)],
        );
        settle_key_scroll(&mut app, &ctx);
        let (after_home, _) = scroll_metrics(&ctx, &chat);
        assert!(
            after_home.abs() < 0.5,
            "Home settled at {after_home}, not the top"
        );
    }

    #[test]
    fn pgup_eases_toward_its_target_instead_of_jumping() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = sample_ids()[0].to_owned();
        lengthen_chat(&mut app, &chat, 60, "pgup-anim");
        render(&mut app, &ctx);
        measure_all_rows(&mut app, &ctx);
        let (before, viewport_height) = scroll_metrics(&ctx, &chat);
        let target = before - viewport_height * 0.9;
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::PageUp, egui::Modifiers::NONE)],
        );
        render(&mut app, &ctx);
        let (soon, _) = scroll_metrics(&ctx, &chat);
        assert!(
            soon < before && soon > target,
            "PgUp jumped straight to {soon} instead of easing from {before} toward {target}"
        );
        settle_key_scroll(&mut app, &ctx);
        let (settled, _) = scroll_metrics(&ctx, &chat);
        assert!(
            (settled - target).abs() < 2.0,
            "PgUp settled at {settled}, expected about {target}"
        );
    }

    #[test]
    fn a_wheel_event_stops_an_in_flight_key_scroll_animation() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = sample_ids()[0].to_owned();
        lengthen_chat(&mut app, &chat, 60, "wheel-stop");
        render(&mut app, &ctx);
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::PageUp, egui::Modifiers::NONE)],
        );
        render(&mut app, &ctx);
        // A wheel event interrupts the in-flight animation.
        frame_with(
            &mut app,
            &ctx,
            vec![
                egui::Event::PointerMoved(egui::pos2(800.0, 400.0)),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -300.0),
                    modifiers: egui::Modifiers::NONE,
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                },
            ],
        );
        let (after_wheel, _) = scroll_metrics(&ctx, &chat);
        // The wheel turns down, against PgUp. egui eases a wheel turn over a
        // few frames, so the offset may keep moving down; a PgUp animation
        // still in flight would pull it back up toward its target instead.
        settle_key_scroll(&mut app, &ctx);
        let (later, _) = scroll_metrics(&ctx, &chat);
        assert!(
            later >= after_wheel - 2.0,
            "the PgUp animation kept pulling up ({after_wheel} -> {later}) after the wheel event"
        );
    }

    #[test]
    fn ctrl_end_during_a_pgup_animation_still_reaches_the_bottom() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = sample_ids()[0].to_owned();
        lengthen_chat(&mut app, &chat, 60, "redirect");
        render(&mut app, &ctx);
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::PageUp, egui::Modifiers::NONE)],
        );
        // Partway through the eased eighteen or so frames: enough progress to
        // leave the end, but the PgUp animation is still under way.
        for _ in 0..3 {
            render(&mut app, &ctx);
        }
        assert!(!app.at_bottom, "PgUp is under way");
        // An instant jump requested while the PgUp animation is in flight
        // must still land exactly at the end, not be pulled back toward the
        // PgUp target by the animation still in progress.
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::End, egui::Modifiers::COMMAND)],
        );
        settle_key_scroll(&mut app, &ctx);
        assert!(
            app.at_bottom,
            "Ctrl+End during the PgUp animation still reaches the end"
        );
    }

    /// Presses a plain key, then lets one more frame run so the key scroll
    /// it queued starts and moves part of the way.
    fn press_and_step(app: &mut App, ctx: &egui::Context, key_pressed: egui::Key) {
        frame_with(app, ctx, vec![key(key_pressed, egui::Modifiers::NONE)]);
        render(app, ctx);
    }

    #[test]
    fn home_during_an_end_animation_reaches_the_top_exactly() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = sample_ids()[0].to_owned();
        lengthen_chat(&mut app, &chat, 60, "end-home");
        render(&mut app, &ctx);
        press_and_step(&mut app, &ctx, egui::Key::PageUp);
        settle_key_scroll(&mut app, &ctx);
        press_and_step(&mut app, &ctx, egui::Key::End);
        press_and_step(&mut app, &ctx, egui::Key::Home);
        settle_key_scroll(&mut app, &ctx);
        let (offset, _) = scroll_metrics(&ctx, &chat);
        assert!(offset.abs() < 0.5, "Home settled at {offset}, not the top");
    }

    #[test]
    fn home_during_a_pgdn_animation_reaches_the_top_exactly() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = sample_ids()[0].to_owned();
        lengthen_chat(&mut app, &chat, 60, "pgdn-home");
        render(&mut app, &ctx);
        for _ in 0..2 {
            press_and_step(&mut app, &ctx, egui::Key::PageUp);
            settle_key_scroll(&mut app, &ctx);
        }
        press_and_step(&mut app, &ctx, egui::Key::PageDown);
        press_and_step(&mut app, &ctx, egui::Key::Home);
        settle_key_scroll(&mut app, &ctx);
        let (offset, _) = scroll_metrics(&ctx, &chat);
        assert!(offset.abs() < 0.5, "Home settled at {offset}, not the top");
    }

    #[test]
    fn end_includes_a_message_that_arrives_during_its_animation() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = sample_ids()[0].to_owned();
        lengthen_chat(&mut app, &chat, 60, "end-arrival");
        render(&mut app, &ctx);
        for _ in 0..2 {
            press_and_step(&mut app, &ctx, egui::Key::PageUp);
            settle_key_scroll(&mut app, &ctx);
        }
        press_and_step(&mut app, &ctx, egui::Key::End);
        assert!(!app.at_bottom, "End is under way");
        let tall = (0..30)
            .map(|n| format!("Line {n}"))
            .collect::<Vec<_>>()
            .join("\n");
        app.conversations
            .get_mut(&chat)
            .expect("open chat")
            .messages
            .push(message(
                &chat,
                "end-arrival-tall",
                false,
                crate::util::now() + 1,
                Content::text(tall),
            ));
        settle_key_scroll(&mut app, &ctx);
        assert!(
            app.at_bottom,
            "End reached the bottom below the new message"
        );
        assert!(app.scroll_to_bottom, "End pins later messages to the end");
    }

    #[test]
    fn ctrl_end_during_a_pgup_animation_jumps_at_once() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = sample_ids()[0].to_owned();
        lengthen_chat(&mut app, &chat, 60, "ctrl-end-now");
        render(&mut app, &ctx);
        press_and_step(&mut app, &ctx, egui::Key::PageUp);
        render(&mut app, &ctx);
        assert!(!app.at_bottom, "PgUp is under way");
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::End, egui::Modifiers::COMMAND)],
        );
        frame_with(&mut app, &ctx, Vec::new());
        assert!(app.at_bottom, "Ctrl+End jumped to the end at once");
        let (jumped, _) = scroll_metrics(&ctx, &chat);
        for _ in 0..20 {
            frame_with(&mut app, &ctx, Vec::new());
            let (offset, _) = scroll_metrics(&ctx, &chat);
            assert!(
                offset >= jumped - 0.5 && app.at_bottom,
                "the PgUp animation pulled the view back up ({jumped} -> {offset})"
            );
        }
    }

    /// Runs one frame with input events at an explicit input time.
    fn frame_at(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>, time: f64) {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 780.0),
                )),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            },
        );
        output.textures_delta.clear();
    }

    /// Runs `frames` frames 1/60 s apart, each with `events`, and returns
    /// the message list offset after each.
    fn frames_at_60(
        app: &mut App,
        ctx: &egui::Context,
        chat: &str,
        time: &mut f64,
        frames: usize,
        events: &[egui::Event],
    ) -> Vec<f32> {
        (0..frames)
            .map(|_| {
                *time += 1.0 / 60.0;
                frame_at(app, ctx, events.to_vec(), *time);
                scroll_metrics(ctx, chat).0
            })
            .collect()
    }

    #[test]
    fn a_held_pgup_moves_on_every_frame_and_stops_after_release() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = sample_ids()[0].to_owned();
        lengthen_chat(&mut app, &chat, 400, "held-pgup");
        render(&mut app, &ctx);
        let mut time = ctx.input(|input| input.time);
        let held = [key(egui::Key::PageUp, egui::Modifiers::NONE)];
        // A first run measures the rows the held key passes, so the second
        // run's offsets carry no row-height compensation.
        frames_at_60(&mut app, &ctx, &chat, &mut time, 20, &held);
        frames_at_60(&mut app, &ctx, &chat, &mut time, 40, &[]);
        let end = [key(egui::Key::End, egui::Modifiers::NONE)];
        frames_at_60(&mut app, &ctx, &chat, &mut time, 1, &end);
        frames_at_60(&mut app, &ctx, &chat, &mut time, 40, &[]);
        assert!(app.at_bottom, "set up at the end");
        let (before, viewport_height) = scroll_metrics(&ctx, &chat);
        let offsets = frames_at_60(&mut app, &ctx, &chat, &mut time, 20, &held);
        // The first frame only queues the key; each later one moves.
        let mut previous = offsets[0];
        let mut stalled = 0;
        for (frame, &offset) in offsets.iter().enumerate().skip(1) {
            if offset < previous - 0.5 {
                stalled = 0;
            } else {
                stalled += 1;
                assert!(
                    stalled <= 1,
                    "a held PgUp paused at frame {frame}: {offsets:?}"
                );
            }
            previous = offset;
        }
        // After release it settles within the animation's longest duration.
        let released = frames_at_60(&mut app, &ctx, &chat, &mut time, 40, &[]);
        let settled = released[20];
        assert!(
            (released[39] - settled).abs() < 0.5,
            "still moving after release: {released:?}"
        );
        let expected = before - 20.0 * viewport_height * 0.9;
        assert!(
            (settled - expected).abs() < 3.0,
            "twenty PgUp presses settled at {settled}, expected about {expected}"
        );
    }

    #[test]
    fn a_wheel_turn_stops_home_before_its_next_step() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = sample_ids()[0].to_owned();
        lengthen_chat(&mut app, &chat, 400, "wheel-home");
        render(&mut app, &ctx);
        let mut time = ctx.input(|input| input.time);
        // A held PgUp to the top and End back measure every row, so the
        // offsets below carry no row-height compensation.
        let held = [key(egui::Key::PageUp, egui::Modifiers::NONE)];
        frames_at_60(&mut app, &ctx, &chat, &mut time, 80, &held);
        let end = [key(egui::Key::End, egui::Modifiers::NONE)];
        frames_at_60(&mut app, &ctx, &chat, &mut time, 1, &end);
        frames_at_60(&mut app, &ctx, &chat, &mut time, 40, &[]);
        assert!(app.at_bottom, "set up at the end");
        let home = [key(egui::Key::Home, egui::Modifiers::NONE)];
        frames_at_60(&mut app, &ctx, &chat, &mut time, 1, &home);
        let under_way = frames_at_60(&mut app, &ctx, &chat, &mut time, 3, &[]);
        let before = under_way[2];
        assert!(before > 5000.0, "Home is far from the top: {before}");
        let wheel = [
            egui::Event::PointerMoved(egui::pos2(800.0, 400.0)),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -300.0),
                modifiers: egui::Modifiers::NONE,
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
            },
        ];
        let turned = frames_at_60(&mut app, &ctx, &chat, &mut time, 1, &wheel)[0];
        // The wheel turns down, against Home: the offset may only grow.
        assert!(
            turned >= before - 0.5,
            "Home still stepped on the wheel's frame ({before} -> {turned})"
        );
        let later = frames_at_60(&mut app, &ctx, &chat, &mut time, 30, &[]);
        assert!(
            later.iter().all(|&offset| offset >= turned - 0.5),
            "Home kept stepping after the wheel: {later:?}"
        );
    }

    #[test]
    fn a_repeated_pgup_during_its_animation_adds_another_page() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = sample_ids()[0].to_owned();
        lengthen_chat(&mut app, &chat, 60, "pgup-repeat");
        render(&mut app, &ctx);
        measure_all_rows(&mut app, &ctx);
        let (before, viewport_height) = scroll_metrics(&ctx, &chat);
        press_and_step(&mut app, &ctx, egui::Key::PageUp);
        press_and_step(&mut app, &ctx, egui::Key::PageUp);
        settle_key_scroll(&mut app, &ctx);
        let (settled, _) = scroll_metrics(&ctx, &chat);
        let expected = before - viewport_height * 1.8;
        assert!(
            (settled - expected).abs() < 2.0,
            "two PgUp presses settled at {settled}, expected about {expected}"
        );
    }

    /// Take photo opens the camera over the window, never a real one in the
    /// demo: Enter takes the photo into the cropper, and Escape closes the
    /// camera without one.
    #[test]
    fn enter_takes_the_photo_and_escape_closes_the_camera() {
        for (pressed, staged) in [(egui::Key::Enter, true), (egui::Key::Escape, false)] {
            let mut app = app();
            let ctx = egui::Context::default();
            app.attach(&ctx);
            render(&mut app, &ctx);
            app.actions.push(crate::model::Action::OpenCamera);
            render(&mut app, &ctx);
            assert!(app.camera.is_some(), "the camera opens");
            render(&mut app, &ctx);
            frame_with(&mut app, &ctx, vec![key(pressed, egui::Modifiers::NONE)]);
            render(&mut app, &ctx);
            assert!(app.camera.is_none(), "{pressed:?} closes the camera");
            assert_eq!(app.pending.len(), usize::from(staged));
            assert_eq!(app.picture_edit.is_some(), staged);
        }
    }

    /// The camera covers the window: a picture pasted there is not staged
    /// behind it, where the photo would join it unseen.
    #[test]
    fn a_paste_under_the_camera_stages_nothing() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.camera_chat = app.camera_target();
        app.camera = Some(crate::camera::Viewfinder::showing(
            egui::ColorImage::filled([4, 2], egui::Color32::RED),
        ));
        render(&mut app, &ctx);
        ctx.data_mut(|data| {
            data.insert_temp(
                egui::Id::unique("fixture-clipboard-image"),
                (2_usize, 2_usize, vec![200_u8; 16]),
            )
        });
        let v = egui::Event::Key {
            key: egui::Key::V,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        };
        frame_with(
            &mut app,
            &ctx,
            vec![egui::Event::ModifiersChanged(egui::Modifiers::COMMAND), v],
        );
        assert!(app.camera.is_some(), "the camera stays open");
        assert!(app.pending.is_empty(), "nothing staged behind the camera");
    }

    /// Platforms deliver only the Ctrl+V release for a picture paste, and a
    /// quick tap lets go of Ctrl before V (#494). A typed V is never a paste.
    #[test]
    fn a_picture_paste_is_seen_on_the_key_release() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let picture = || {
            ctx.data_mut(|data| {
                data.insert_temp(
                    egui::Id::unique("fixture-clipboard-image"),
                    (2_usize, 2_usize, vec![200_u8; 16]),
                )
            })
        };
        let v = |pressed, modifiers| egui::Event::Key {
            key: egui::Key::V,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        let command = egui::Event::ModifiersChanged(egui::Modifiers::COMMAND);
        let none = egui::Event::ModifiersChanged(egui::Modifiers::NONE);
        // Ctrl held until V goes up; egui-winit swallowed the press.
        picture();
        frame_with(&mut app, &ctx, vec![command.clone()]);
        frame_with(
            &mut app,
            &ctx,
            vec![v(false, egui::Modifiers::COMMAND), none.clone()],
        );
        assert_eq!(app.pending.len(), 1, "a held Ctrl+V");
        // A quick tap: Ctrl comes up first, all within one frame.
        picture();
        frame_with(
            &mut app,
            &ctx,
            vec![
                command.clone(),
                none.clone(),
                v(false, egui::Modifiers::NONE),
            ],
        );
        assert_eq!(app.pending.len(), 2, "a quick tap releasing Ctrl first");
        // The same tap spread over frames.
        picture();
        frame_with(&mut app, &ctx, vec![command]);
        frame_with(&mut app, &ctx, vec![none]);
        frame_with(&mut app, &ctx, vec![v(false, egui::Modifiers::NONE)]);
        assert_eq!(app.pending.len(), 3, "a tap across frames");
        // Typing V reaches us as a press, and its release is no paste.
        picture();
        frame_with(&mut app, &ctx, vec![v(true, egui::Modifiers::NONE)]);
        frame_with(&mut app, &ctx, vec![v(false, egui::Modifiers::NONE)]);
        assert_eq!(app.pending.len(), 3, "a plain V is typing");
    }

    #[test]
    fn switching_chats_cannot_send_another_chats_pasted_images_on_enter() {
        use crate::model::Action;
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.backend.record_demo_commands();
        let first = SAMPLES[0].id.to_owned();
        let second = SAMPLES[1].id.to_owned();
        for color in [40, 80] {
            app.actions.push(Action::PasteImage {
                width: 2,
                height: 2,
                rgba: vec![color; 16],
            });
        }
        render(&mut app, &ctx);
        app.composer = "Pictures for the first chat".into();
        app.actions.push(Action::OpenChat(second));
        render(&mut app, &ctx);
        assert!(app.pending.is_empty());
        assert!(app.composer.is_empty());
        app.backend.take_demo_commands();
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
        );
        assert!(
            !app.backend
                .take_demo_commands()
                .iter()
                .any(|command| matches!(
                    command,
                    crate::backend::Command::SendImage { .. }
                        | crate::backend::Command::SendFiles { .. }
                        | crate::backend::Command::SendText { .. }
                ))
        );
        app.actions.push(Action::OpenChat(first.clone()));
        render(&mut app, &ctx);
        assert_eq!(app.pending.len(), 2);
        assert_eq!(app.composer, "Pictures for the first chat");
        app.backend.take_demo_commands();
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
        );
        let commands = app.backend.take_demo_commands();
        let images: Vec<_> = commands
            .iter()
            .filter_map(|command| match command {
                crate::backend::Command::SendImage { chat, caption, .. } => Some((chat, caption)),
                _ => None,
            })
            .collect();
        assert_eq!(images.len(), 2);
        assert!(images.iter().all(|(chat, _)| *chat == &first));
        assert_eq!(images[0].1.as_deref(), Some("Pictures for the first chat"));
        assert!(images[1].1.is_none());
        assert!(app.pending.is_empty());
    }

    #[test]
    fn a_pasted_picture_waits_for_its_caption() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let chat = sample_ids()[0].to_owned();
        let before = app.conversations[&chat].messages.len();
        app.actions.push(crate::model::Action::PasteImage {
            width: 2,
            height: 2,
            rgba: vec![200; 16],
        });
        render(&mut app, &ctx);
        assert_eq!(app.pending.len(), 1, "staged, not sent");
        assert_eq!(app.conversations[&chat].messages.len(), before);
        app.actions.push(crate::model::Action::SendPending {
            account: app.account().id.clone(),
            chat: chat.clone(),
            caption: "look".into(),
            mentions: Vec::new(),
        });
        render(&mut app, &ctx);
        assert!(app.pending.is_empty(), "sent with the caption");
    }

    #[test]
    fn widths_probe() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let chat = sample_ids()[0].to_owned();
        for id in ["ada-doc", "you-voice", "ada-reply", "ada-link", "ada-photo"] {
            let key = crate::ui::conversation::bubble_id(&chat, id).with("rect");
            if let Some(rect) = ctx.data(|data| data.get_temp::<egui::Rect>(key)) {
                eprintln!(
                    "{id}: {:.0} wide, {:.0}..{:.0}",
                    rect.width(),
                    rect.left(),
                    rect.right()
                );
            }
            let card = crate::ui::conversation::bubble_id(&chat, id).with("card");
            if let Some(rect) = ctx.data(|data| data.get_temp::<egui::Rect>(card)) {
                eprintln!(
                    "  card: {:.0} wide, {:.0}..{:.0}",
                    rect.width(),
                    rect.left(),
                    rect.right()
                );
            }
            for kind in ["quote", "preview"] {
                let key = crate::ui::conversation::bubble_id(&chat, id).with(kind);
                if let Some(rect) = ctx.data(|data| data.get_temp::<egui::Rect>(key)) {
                    eprintln!(
                        "  {kind}: {:.0} wide, {:.0}..{:.0}",
                        rect.width(),
                        rect.left(),
                        rect.right()
                    );
                }
            }
            let body = crate::ui::conversation::bubble_id(&chat, id).with("body");
            if let Some(rect) = ctx.data(|data| data.get_temp::<egui::Rect>(body)) {
                eprintln!(
                    "  body: {:.0} wide, {:.0}..{:.0}",
                    rect.width(),
                    rect.left(),
                    rect.right()
                );
            }
        }
    }

    /// A finished sweep goes to the primary selection, where the platform
    /// has one, and leaves the clipboard alone until the reader copies.
    #[test]
    fn a_finished_sweep_leaves_the_clipboard_alone() {
        if !crate::transcript::HAS_PRIMARY_SELECTION {
            return;
        }
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let chat = sample_ids()[0].to_owned();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1180.0, 780.0));
        let rect = ["ada-format", "ada-link", "ada-reply", "ada-tall"]
            .iter()
            .find_map(|id| {
                let key = crate::ui::conversation::bubble_id(&chat, id).with("body");
                ctx.data(|data| data.get_temp::<egui::Rect>(key))
                    .filter(|rect| screen.contains_rect(*rect))
            })
            .expect("a text body on screen");
        let from = egui::pos2(rect.left() + 2.0, rect.center().y);
        let to = egui::pos2(rect.center().x, rect.center().y);
        let press = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for events in [
            vec![egui::Event::PointerMoved(from), press(from, true)],
            vec![egui::Event::PointerMoved(to)],
            vec![press(to, false)],
            vec![],
            vec![],
        ] {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            });
            output.textures_delta.clear();
            assert!(
                !output
                    .platform_output
                    .commands
                    .iter()
                    .any(|command| matches!(command, egui::OutputCommand::CopyText(_))),
                "the clipboard changed without a copy"
            );
        }
    }

    /// Message text can be selected and copied.
    #[test]
    fn message_text_can_be_swept_and_copied() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let chat = sample_ids()[0].to_owned();
        // Use a currently visible message body.
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1180.0, 780.0));
        let rect = ["ada-format", "ada-link", "ada-reply", "ada-tall"]
            .iter()
            .find_map(|id| {
                let key = crate::ui::conversation::bubble_id(&chat, id).with("body");
                ctx.data(|data| data.get_temp::<egui::Rect>(key))
                    .filter(|rect| screen.contains_rect(*rect))
            })
            .expect("a text body on screen");
        let from = egui::pos2(rect.left() + 2.0, rect.center().y);
        let to = egui::pos2(rect.center().x, rect.center().y);
        let press = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut copied = None;
        for events in [
            vec![egui::Event::PointerMoved(from), press(from, true)],
            vec![egui::Event::PointerMoved(to)],
            vec![press(to, false)],
            vec![egui::Event::Copy],
            vec![],
        ] {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            });
            output.textures_delta.clear();
            for command in output.platform_output.commands {
                if let egui::OutputCommand::CopyText(text) = command {
                    copied = Some(text);
                }
            }
        }
        let copied = copied.expect("the sweep put text on the clipboard");
        assert!(!copied.trim().is_empty(), "{copied:?}");
    }

    /// Seeding a selection turns on full layout for the virtualized row
    /// list, renumbering every positional widget id under the pressed row.
    /// The press's own row must stay addressable or egui drops the
    /// selection it just created.
    #[test]
    fn message_text_selects_with_virtualized_rows() {
        let mut app = app();
        let chat = sample_ids()[0].to_owned();
        // A history taller than the nearby-row margin puts the earliest
        // messages in placeholder rows, so the first selection flips the
        // layout mode while the drag is already under way.
        app.conversations.get_mut(&chat).unwrap().messages = (0..400)
            .map(|i| {
                message(
                    &chat,
                    &format!("m{i:03}"),
                    i % 3 == 0,
                    1_700_000_000 + i64::from(i),
                    Content::text(format!("message number {i}")),
                )
            })
            .collect();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        // The end-pinned list shows the newest message: press it, sweep
        // across the text, and copy the result.
        let key = crate::ui::conversation::bubble_id(&chat, "m399").with("body");
        let body = ctx
            .data(|data| data.get_temp::<egui::Rect>(key))
            .expect("the newest message is on screen");
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1180.0, 780.0));
        assert!(screen.contains_rect(body), "m399 body on screen: {body:?}");
        let from = egui::pos2(body.left() + 2.0, body.center().y);
        let to = egui::pos2(body.center().x, body.center().y);
        let press = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut copied = None;
        for events in [
            vec![egui::Event::PointerMoved(from), press(from, true)],
            vec![egui::Event::PointerMoved(to)],
            vec![egui::Event::PointerMoved(to)],
            vec![press(to, false)],
            vec![egui::Event::Copy],
            vec![],
        ] {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            });
            output.textures_delta.clear();
            for command in output.platform_output.commands {
                if let egui::OutputCommand::CopyText(text) = command {
                    copied = Some(text);
                }
            }
        }
        let copied = copied.expect("the sweep put text on the clipboard");
        // Half the bubble, half the line: the sweep ends where the pointer
        // stopped.
        let line = "message number 399";
        assert!(
            !copied.is_empty() && copied.len() < line.len() && line.starts_with(&copied),
            "{copied:?}"
        );
        // The sweep stays inside one short line. A selection that silently
        // re-anchors to another row copies every row it lands across.
        assert!(!copied.contains('\n'), "{copied:?}");
    }

    /// A sweep across messages in a long history copies each of them (#269),
    /// and a row the list stopped laying out keeps no body rect, so the
    /// selection tests never aim at where it used to be.
    #[test]
    fn a_copy_across_messages_survives_rows_skipped_above() {
        let mut app = app();
        let chat = sample_ids()[0].to_owned();
        app.conversations.get_mut(&chat).unwrap().messages = (0..400)
            .map(|i| {
                message(
                    &chat,
                    &format!("m{i:03}"),
                    i % 3 == 0,
                    1_700_000_000 + i64::from(i),
                    Content::text(format!("message number {i}")),
                )
            })
            .collect();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        // The rows near the end settle over the first frames of a long chat's
        // first showing; the sweep starts once they have.
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let body = |id: &str| {
            let key = crate::ui::conversation::bubble_id(&chat, id).with("body");
            ctx.data(|data| data.get_temp::<egui::Rect>(key))
        };
        assert!(body("m000").is_none(), "{:?}", body("m000"));
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1180.0, 780.0));
        let first = body("m397").expect("m397 on screen");
        let last = body("m399").expect("m399 on screen");
        assert!(screen.contains_rect(first) && screen.contains_rect(last));
        let from = egui::pos2(first.left() + 2.0, first.center().y);
        // Reach the last line's end so the assertion identifies message 399,
        // instead of relying on a prefix shared with messages 397 and 398.
        let to = last.right_bottom() - egui::vec2(1.0, 5.0);
        let press = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut copied = None;
        for events in [
            vec![egui::Event::PointerMoved(from), press(from, true)],
            vec![egui::Event::PointerMoved(to)],
            vec![egui::Event::PointerMoved(to)],
            vec![press(to, false)],
            vec![egui::Event::Copy],
            vec![],
        ] {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            });
            output.textures_delta.clear();
            for command in output.platform_output.commands {
                if let egui::OutputCommand::CopyText(text) = command {
                    copied = Some(text);
                }
            }
        }
        let copied = copied.expect("the sweep put text on the clipboard");
        for number in ["number 397", "number 398", "number 399"] {
            assert!(copied.contains(number), "{number}: {copied:?}");
        }
        assert_eq!(copied.matches("] ").count(), 3, "{copied:?}");
    }

    #[test]
    fn message_text_selection_starts_in_the_bubble_padding() {
        let mut app = app();
        let chat = sample_ids()[0].to_owned();
        app.conversations.get_mut(&chat).unwrap().messages = vec![message(
            &chat,
            "padding-target",
            false,
            1_700_000_000,
            Content::text("A forgiving selection target"),
        )];
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);

        let id = crate::ui::conversation::bubble_id(&chat, "padding-target");
        let body = ctx
            .data(|data| data.get_temp::<egui::Rect>(id.with("body")))
            .expect("the message body is on screen");
        let target = ctx
            .read_response(id.with("body-text"))
            .expect("the selection target is on screen")
            .rect;
        let bubble = ctx
            .data(|data| data.get_temp::<egui::Rect>(id.with("rect")))
            .expect("the message bubble is on screen");
        assert!(target.contains(bubble.center()));
        let from = egui::pos2(target.right() - 2.0, target.bottom() - 2.0);
        let to = body.center();
        assert!(target.contains(from));
        assert!(
            !body.contains(from),
            "the sweep starts outside the text: {from:?}"
        );

        let press = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1180.0, 780.0));
        let mut copied = None;
        for events in [
            vec![egui::Event::PointerMoved(from), press(from, true)],
            vec![egui::Event::PointerMoved(to)],
            vec![press(to, false)],
            vec![egui::Event::Copy],
            vec![],
        ] {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            });
            output.textures_delta.clear();
            for command in output.platform_output.commands {
                if let egui::OutputCommand::CopyText(text) = command {
                    copied = Some(text);
                }
            }
        }

        let copied = copied.expect("a sweep from the padding copies text");
        assert!(!copied.trim().is_empty(), "{copied:?}");
        assert!("A forgiving selection target".contains(copied.trim()));
    }

    /// Link navigation uses the painted text bounds, while padding remains
    /// available for selection and reply without opening a browser.
    #[test]
    fn expanded_selection_padding_does_not_activate_message_links() {
        let mut app = app();
        let chat = SAMPLES[0].id.to_owned();
        let row = message(
            &chat,
            "link-padding",
            false,
            1_700_000_000,
            Content::text("https://example.com/"),
        );
        app.conversations.get_mut(&chat).unwrap().messages = vec![row];
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.backend.record_demo_commands();
        for _ in 0..4 {
            render(&mut app, &ctx);
        }
        let id = crate::ui::conversation::bubble_id(&chat, "link-padding");
        let body = ctx
            .data(|data| data.get_temp::<egui::Rect>(id.with("body")))
            .unwrap();
        let bubble = ctx
            .data(|data| data.get_temp::<egui::Rect>(id.with("rect")))
            .unwrap();
        let padding = egui::pos2(bubble.left() + 2.0, body.center().y);
        assert!(!body.contains(padding));
        let press = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut opened = Vec::new();
        for pos in [padding, body.center()] {
            for events in [
                vec![egui::Event::PointerMoved(pos), press(pos, true)],
                vec![press(pos, false)],
            ] {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 780.0),
                    )),
                    events,
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| {
                    app.background_frame(ui.ctx());
                    app.frame_ui(ui);
                });
                output.textures_delta.clear();
                for command in output.platform_output.commands {
                    if let egui::OutputCommand::OpenUrl(url) = command {
                        opened.push(url.url);
                    }
                }
            }
            if pos == padding {
                assert!(opened.is_empty(), "padding cannot open the link");
            }
        }
        assert_eq!(
            opened,
            ["https://example.com/"],
            "the painted link still opens"
        );
    }

    #[test]
    fn expanded_text_selection_preserves_quote_and_preview_clicks() {
        for kind in ["quote", "preview"] {
            let mut app = app();
            let chat = sample_ids()[0].to_owned();
            let mut row = message(
                &chat,
                "cards",
                false,
                1_700_000_001,
                Content::Text {
                    text: "Text below a card".into(),
                    preview: (kind == "preview").then(|| LinkPreview {
                        url: "https://example.com/selection-fixture".into(),
                        title: Some("Fixture preview".into()),
                        description: None,
                    }),
                },
            );
            if kind == "quote" {
                row.quoted = Some(Quoted {
                    chat: None,
                    id: "original".into(),
                    sender: chat.clone(),
                    sender_name: Some("Fixture".into()),
                    summary: "Original text".into(),
                    mentions: Vec::new(),
                });
            }
            app.conversations.get_mut(&chat).unwrap().messages = vec![
                message(
                    &chat,
                    "original",
                    false,
                    1_700_000_000,
                    Content::text("Original text"),
                ),
                row,
            ];
            let ctx = egui::Context::default();
            app.attach(&ctx);
            for _ in 0..3 {
                render(&mut app, &ctx);
            }
            let id = crate::ui::conversation::bubble_id(&chat, "cards");
            let card = ctx
                .data(|data| data.get_temp::<egui::Rect>(id.with(kind)))
                .unwrap();
            let target = ctx.read_response(id.with("body-text")).unwrap().rect;
            assert!(
                !target.contains(card.center()),
                "{kind}: {target:?} overlaps {card:?}"
            );
            let pos = card.center();
            let mut opened = Vec::new();
            for pressed in [true, false] {
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1180.0, 780.0),
                        )),
                        events: vec![
                            egui::Event::PointerMoved(pos),
                            egui::Event::PointerButton {
                                pos,
                                button: egui::PointerButton::Primary,
                                pressed,
                                modifiers: egui::Modifiers::NONE,
                            },
                        ],
                        ..Default::default()
                    },
                    |ui| {
                        let ctx = ui.ctx().clone();
                        app.background_frame(&ctx);
                        app.frame_ui(ui);
                    },
                );
                output.textures_delta.clear();
                opened.extend(
                    output.platform_output.commands.into_iter().filter_map(
                        |command| match command {
                            egui::OutputCommand::OpenUrl(url) => Some(url.url),
                            _ => None,
                        },
                    ),
                );
            }
            if kind == "quote" {
                assert_eq!(app.scroll_anchor.as_deref(), Some("original"));
            } else {
                assert_eq!(opened, ["https://example.com/selection-fixture"]);
            }
        }
    }

    #[test]
    fn a_drag_selects_short_messages_on_opposite_sides_of_the_chat() {
        let mut app = app();
        let chat = sample_ids()[0].to_owned();
        app.conversations.get_mut(&chat).unwrap().messages = vec![
            message(&chat, "left", false, 100, Content::text("Left first")),
            message(&chat, "right", true, 200, Content::text("Right second")),
            message(&chat, "last", false, 300, Content::text("Left last")),
        ];
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let body = |id| {
            ctx.data(|data| {
                data.get_temp::<egui::Rect>(
                    crate::ui::conversation::bubble_id(&chat, id).with("body"),
                )
            })
            .unwrap()
        };
        let left = body("left");
        let right = body("right");
        assert!(
            left.right() < right.left(),
            "the bubbles must not overlap horizontally"
        );
        let from = egui::pos2(left.left() + 1.0, left.center().y);
        let below = egui::pos2(750.0, 1100.0);
        let press = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut copied = String::new();
        for events in [
            vec![egui::Event::PointerMoved(from), press(from, true)],
            vec![egui::Event::PointerMoved(below), egui::Event::PointerGone],
            vec![egui::Event::PointerMoved(below)],
            vec![press(below, false)],
            vec![egui::Event::Copy],
            vec![],
        ] {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 780.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    app.background_frame(&ui.ctx().clone());
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
            for command in output.platform_output.commands {
                if let egui::OutputCommand::CopyText(text) = command {
                    copied = text;
                }
            }
        }
        assert_eq!(copied.matches("] ").count(), 3, "{copied:?}");
        for text in ["Left first", "Right second", "Left last"] {
            assert!(copied.contains(text), "{copied:?}");
        }
    }

    /// Opens a chat with one text and one deleted message, double-clicks the
    /// point chosen from the named bubble's rect and its body, and returns the
    /// message being replied to.
    fn reply_after_double_click(
        id: &str,
        point: impl Fn(egui::Rect, Option<egui::Rect>) -> egui::Pos2,
    ) -> Option<String> {
        let mut app = app();
        let chat = sample_ids()[0].to_owned();
        app.conversations.get_mut(&chat).unwrap().messages = vec![
            message(&chat, "text", false, 100, Content::text("Double-click me")),
            message(&chat, "gone", false, 200, Content::REVOKED),
        ];
        let ctx = egui::Context::default();
        app.attach(&ctx);
        for _ in 0..3 {
            render(&mut app, &ctx);
        }
        let key = crate::ui::conversation::bubble_id(&chat, id);
        let rect = ctx
            .data(|data| data.get_temp::<egui::Rect>(key.with("rect")))
            .expect("the bubble is on screen");
        let body = ctx.data(|data| data.get_temp::<egui::Rect>(key.with("body")));
        let pos = point(rect, body);
        let press = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for events in [
            vec![egui::Event::PointerMoved(pos), press(true)],
            vec![press(false)],
            vec![press(true)],
            vec![press(false)],
            vec![],
        ] {
            frame_with(&mut app, &ctx, events);
        }
        app.reply_to.map(|target| target.id)
    }

    #[test]
    fn a_double_click_on_the_bubble_padding_replies() {
        let reply =
            reply_after_double_click("text", |rect, _| rect.left_center() + egui::vec2(4.0, 0.0));
        assert_eq!(reply.as_deref(), Some("text"));
    }

    #[test]
    fn a_double_click_beside_the_bubble_replies() {
        let reply = reply_after_double_click("text", |rect, _| {
            rect.right_center() + egui::vec2(120.0, 0.0)
        });
        assert_eq!(reply.as_deref(), Some("text"));
    }

    #[test]
    fn a_double_click_on_the_text_selects_the_word_without_replying() {
        let reply = reply_after_double_click("text", |_, body| {
            let body = body.expect("a text body");
            body.left_center() + egui::vec2(12.0, 0.0)
        });
        assert_eq!(reply, None);
    }

    #[test]
    fn a_double_click_on_a_deleted_message_does_not_reply() {
        let reply = reply_after_double_click("gone", |rect, _| {
            rect.right_center() + egui::vec2(120.0, 0.0)
        });
        assert_eq!(reply, None);
    }

    /// Selection continues and scrolls after the pointer leaves the window.
    #[test]
    fn a_drag_out_of_the_window_keeps_selecting() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let chat = sample_ids()[0].to_owned();
        // Scroll away from the end before extending the selection.
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1180.0, 780.0));
        let ids: Vec<String> = app.conversations[&chat]
            .messages
            .iter()
            .map(|message| message.id.clone())
            .collect();
        let body_of = |ctx: &egui::Context, id: &str| {
            let key = crate::ui::conversation::bubble_id(&chat, id).with("body");
            ctx.data(|data| data.get_temp::<egui::Rect>(key))
                .filter(|rect| screen.contains_rect(*rect))
        };
        let sweepable = |content: &crate::model::Content| -> Option<String> {
            match content {
                crate::model::Content::Text { text, .. } => Some(crate::markup::plain(text, &[])),
                crate::model::Content::Image {
                    caption: Some(caption),
                    ..
                } => Some(crate::markup::plain(caption, &[])),
                _ => None,
            }
        };
        let (start, start_text) = ids
            .iter()
            .find_map(|id| {
                let rect = body_of(&ctx, id)?;
                let text = sweepable(&app.conversations[&chat].message(id)?.content)?;
                Some((rect, text))
            })
            .expect("a swept text body on screen");
        let from = egui::pos2(start.left() + 4.0, start.center().y);
        let press = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        // Simulate leaving the window with a PointerGone event.
        let centre = app
            .selection_view
            .lock()
            .expect("the view rect")
            .expect("the conversation was drawn")
            .center()
            .x;
        let below = egui::pos2(centre, 1100.0);
        let mut frames: Vec<Vec<egui::Event>> = vec![
            vec![egui::Event::PointerMoved(from), press(from, true)],
            vec![egui::Event::PointerMoved(below), egui::Event::PointerGone],
        ];
        frames.extend((0..14).map(|_| vec![egui::Event::PointerMoved(below)]));
        frames.push(vec![press(below, false)]);
        frames.push(vec![egui::Event::Copy]);
        frames.push(vec![]);
        let mut copied = None;
        for events in frames {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            });
            output.textures_delta.clear();
            for command in output.platform_output.commands {
                if let egui::OutputCommand::CopyText(text) = command {
                    copied = Some(text);
                }
            }
        }
        let copied = copied.expect("the drag still put text on the clipboard");
        assert!(
            copied.matches("] ").count() >= 2,
            "the selection should span messages: {copied:?}"
        );
        // The copied text must include the off-screen selection start.
        let opening: String = start_text.chars().take(12).collect();
        assert!(
            copied.contains(opening.trim_end()),
            "the scrolled-away start should be copied: {copied:?}"
        );
    }

    /// Dragging near the top scrolls up from a bottom-pinned list.
    #[test]
    fn a_held_drag_at_the_top_edge_scrolls_the_list_up() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let chat = sample_ids()[0].to_owned();
        let ids: Vec<String> = app.conversations[&chat]
            .messages
            .iter()
            .map(|message| message.id.clone())
            .collect();
        let rect_of = |ctx: &egui::Context, id: &str| {
            let key = crate::ui::conversation::bubble_id(&chat, id).with("rect");
            ctx.data(|data| data.get_temp::<egui::Rect>(key))
        };
        let before: Vec<(String, f32)> = ids
            .iter()
            .filter_map(|id| rect_of(&ctx, id).map(|rect| (id.clone(), rect.top())))
            .collect();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1180.0, 780.0));
        // Use the frame's stored message-view rect because platform insets vary.
        let view = app
            .selection_view
            .lock()
            .expect("the view rect")
            .expect("the conversation was drawn");
        // Press lower down, then drag into the top edge, as when selecting.
        let start = egui::pos2(view.center().x, view.top() + 80.0);
        let hold = egui::pos2(view.center().x, view.top() + 10.0);
        let press = egui::Event::PointerButton {
            pos: start,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        };
        let mut frames: Vec<Vec<egui::Event>> = vec![vec![egui::Event::PointerMoved(start), press]];
        frames.extend((0..12).map(|_| vec![egui::Event::PointerMoved(hold)]));
        for events in frames {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            });
            output.textures_delta.clear();
        }
        let moved = before
            .iter()
            .filter_map(|(id, top)| rect_of(&ctx, id).map(|rect| rect.top() - top))
            .fold(f32::MIN, f32::max);
        assert!(
            moved > 20.0,
            "the list should have scrolled up; best {moved}"
        );
        assert!(!app.scroll_to_bottom, "heading up releases the pin");
    }

    /// A click held still near the top edge does not scroll.
    #[test]
    fn a_click_held_at_the_top_edge_does_not_scroll() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let chat = sample_ids()[0].to_owned();
        let ids: Vec<String> = app.conversations[&chat]
            .messages
            .iter()
            .map(|message| message.id.clone())
            .collect();
        let rect_of = |ctx: &egui::Context, id: &str| {
            let key = crate::ui::conversation::bubble_id(&chat, id).with("rect");
            ctx.data(|data| data.get_temp::<egui::Rect>(key))
        };
        let before: Vec<(String, f32)> = ids
            .iter()
            .filter_map(|id| rect_of(&ctx, id).map(|rect| (id.clone(), rect.top())))
            .collect();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1180.0, 780.0));
        // Use the frame's stored message-view rect because platform insets vary.
        let view = app
            .selection_view
            .lock()
            .expect("the view rect")
            .expect("the conversation was drawn");
        let start = egui::pos2(view.center().x, view.top() + 10.0);
        let hold = egui::pos2(view.center().x, view.top() + 10.0);
        let press = egui::Event::PointerButton {
            pos: start,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        };
        let mut frames: Vec<Vec<egui::Event>> = vec![vec![egui::Event::PointerMoved(start), press]];
        frames.extend((0..12).map(|_| vec![egui::Event::PointerMoved(hold)]));
        for events in frames {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            });
            output.textures_delta.clear();
        }
        let moved = before
            .iter()
            .filter_map(|(id, top)| rect_of(&ctx, id).map(|rect| rect.top() - top))
            .fold(f32::MIN, f32::max);
        assert!(
            moved.abs() < 1.0,
            "a still click should not scroll; moved {moved}"
        );
    }

    /// Selection scrolls only near a view edge.
    #[test]
    fn a_drag_at_the_edge_scrolls_and_in_the_middle_does_not() {
        use crate::ui::conversation::edge_scroll;
        assert_eq!(edge_scroll(300.0, 100.0, 700.0), 0.0);
        assert!(edge_scroll(110.0, 100.0, 700.0) < 0.0, "near the top: up");
        assert!(
            edge_scroll(690.0, 100.0, 700.0) > 0.0,
            "near the bottom: down"
        );
        assert!(
            edge_scroll(105.0, 100.0, 700.0) < edge_scroll(130.0, 100.0, 700.0),
            "closer pulls harder"
        );
        assert_eq!(
            edge_scroll(-500.0, 100.0, 700.0),
            edge_scroll(20.0, 100.0, 700.0),
            "the pull tops out past the edge"
        );
    }

    /// Multi-message copies include WhatsApp-style timestamps and senders.
    #[test]
    fn a_copy_across_messages_names_each_writer() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        // Let asynchronous sample-image decoding finish before dragging.
        std::thread::sleep(std::time::Duration::from_millis(300));
        render(&mut app, &ctx);
        let chat = sample_ids()[0].to_owned();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1180.0, 780.0));
        let ids: Vec<String> = app.conversations[&chat]
            .messages
            .iter()
            .map(|message| message.id.clone())
            .collect();
        let mut bodies: Vec<egui::Rect> = ids
            .iter()
            .filter_map(|id| {
                let key = crate::ui::conversation::bubble_id(&chat, id).with("body");
                ctx.data(|data| data.get_temp::<egui::Rect>(key))
                    .filter(|rect| screen.contains_rect(*rect))
            })
            .collect();
        bodies.sort_by(|a, b| a.top().total_cmp(&b.top()));
        assert!(bodies.len() >= 2, "two text bodies on screen");
        let from = egui::pos2(bodies[0].left() + 2.0, bodies[0].center().y);
        let to = bodies[1].center();
        let press = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut copied = None;
        for events in [
            vec![egui::Event::PointerMoved(from), press(from, true)],
            vec![egui::Event::PointerMoved(to)],
            vec![press(to, false)],
            vec![egui::Event::Copy],
            vec![],
        ] {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            });
            output.textures_delta.clear();
            for command in output.platform_output.commands {
                if let egui::OutputCommand::CopyText(text) = command {
                    copied = Some(text);
                }
            }
        }
        let copied = copied.expect("the sweep put text on the clipboard");
        assert!(copied.starts_with('['), "{copied:?}");
        assert!(copied.matches("] ").count() >= 2, "{copied:?}");
        assert!(copied.lines().count() >= 2, "{copied:?}");
    }

    /// A failed message must say so in words, to screen readers as well as on
    /// screen, not only with a red icon.
    #[test]
    fn a_failed_message_is_labelled_for_screen_readers() {
        let mut app = app();
        apply_flags(&mut app, Some("failed"));
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 780.0),
                )),
                ..Default::default()
            },
            |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            },
        );
        output.textures_delta.clear();
        let tree = output
            .platform_output
            .accesskit_update
            .expect("accessibility tree");
        let hints = tree
            .nodes
            .iter()
            .filter(|(_, node)| {
                node.label()
                    .or_else(|| node.value())
                    .is_some_and(|label| label.starts_with("This message could not be sent"))
            })
            .count();
        assert_eq!(hints, 1, "exactly the failed message carries the hint");
    }

    /// Every control the line under the header draws is reachable without a
    /// pointer: the row opens its message and the pin beside it steps to the
    /// next pin, and both are labelled buttons.
    #[test]
    fn the_pinned_line_is_one_button_that_names_its_place() {
        let mut app = app();
        apply_flags(&mut app, Some("pinned"));
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 780.0),
                )),
                ..Default::default()
            },
            |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            },
        );
        output.textures_delta.clear();
        let tree = output
            .platform_output
            .accesskit_update
            .expect("accessibility tree");
        let labels: Vec<&str> = tree
            .nodes
            .iter()
            .filter_map(|(_, node)| node.label())
            .collect();
        let lines: Vec<&&str> = labels
            .iter()
            .filter(|label| label.starts_with("Pinned message "))
            .collect();
        assert_eq!(lines.len(), 1, "one line for all the pins: {labels:?}");
        assert!(
            lines[0].starts_with("Pinned message 1 of 3: "),
            "it names the newest pin and the count: {lines:?}"
        );
    }

    /// Voice controls keep their width and order in right-aligned bubbles.
    #[test]
    fn an_own_voice_message_keeps_its_bubble_narrow() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let chat = sample_ids()[0].to_owned();
        let id = crate::ui::conversation::bubble_id(&chat, "you-voice").with("rect");
        let rect = ctx
            .data(|data| data.get_temp::<egui::Rect>(id))
            .expect("the bubble was drawn");
        assert!(
            (240.0..=345.0).contains(&rect.width()),
            "{} wide",
            rect.width()
        );
    }

    /// Whether AccessKit reports the button with this label as disabled.
    fn button_disabled(app: &mut App, ctx: &egui::Context, label: &str) -> bool {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 780.0),
                )),
                ..Default::default()
            },
            |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            },
        );
        output.textures_delta.clear();
        let tree = output
            .platform_output
            .accesskit_update
            .expect("accessibility tree");
        tree.nodes
            .iter()
            // The composer field is also labelled "Message"; match buttons only.
            .find(|(_, node)| {
                node.role() == egui::accesskit::Role::Button && node.label() == Some(label)
            })
            .unwrap_or_else(|| panic!("no {label} button"))
            .1
            .is_disabled()
    }

    /// A button that cannot act yet must say so, on screen and to screen
    /// readers, instead of looking like any other button and ignoring clicks.
    #[test]
    fn number_dialogs_disable_their_actions_until_the_number_is_complete() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();

        let mut app = app();
        apply_flags(&mut app, Some("phone"));
        app.attach(&ctx);
        render(&mut app, &ctx);
        assert!(button_disabled(&mut app, &ctx, "Get a code"));
        app.pair_phone = "15551234567".into();
        render(&mut app, &ctx);
        assert!(!button_disabled(&mut app, &ctx, "Get a code"));

        let mut app = self::app();
        apply_flags(&mut app, Some("new-contact"));
        app.attach(&ctx);
        render(&mut app, &ctx);
        assert!(button_disabled(&mut app, &ctx, "Message"));
        assert!(button_disabled(&mut app, &ctx, "Save contact"));
        assert!(!button_disabled(&mut app, &ctx, "Cancel"));
        app.new_contact_phone = "15551234567".into();
        render(&mut app, &ctx);
        assert!(!button_disabled(&mut app, &ctx, "Message"));
        assert!(!button_disabled(&mut app, &ctx, "Save contact"));
    }

    #[test]
    fn muting_a_chat_takes_effect_at_once() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let chat = sample_ids()[0].to_owned();
        let now = crate::util::now();
        assert!(!app.chat(&chat).expect("chat").muted(now));
        app.actions
            .push(crate::model::Action::SetMuted(chat.clone(), Some(0)));
        render(&mut app, &ctx);
        assert!(app.chat(&chat).expect("chat").muted(now));
        app.actions
            .push(crate::model::Action::SetMuted(chat.clone(), None));
        render(&mut app, &ctx);
        assert!(!app.chat(&chat).expect("chat").muted(now));
    }

    #[test]
    fn editing_puts_the_text_back_and_escape_stops() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let chat = sample_ids()[0].to_owned();
        let own = app
            .conversations
            .get(&chat)
            .and_then(|conversation| {
                conversation.messages.iter().rev().find(|message| {
                    message.from_me && matches!(message.content, Content::Text { .. })
                })
            })
            .map(|message| message.id.clone())
            .expect("an own text message");
        app.actions.push(crate::model::Action::Edit(own.clone()));
        render(&mut app, &ctx);
        assert_eq!(app.editing.as_deref(), Some(own.as_str()));
        assert!(!app.composer.is_empty());
        let composer_id = egui::Id::unique("composer-text");
        let cursor = egui::TextEdit::load_state(&ctx, composer_id)
            .and_then(|state| state.cursor.char_range())
            .map(|range| range.primary.index.0);
        assert_eq!(cursor, Some(app.composer.chars().count()));
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Escape, egui::Modifiers::NONE)],
        );
        assert!(app.editing.is_none());
        assert!(app.composer.is_empty());
        let cursor = egui::TextEdit::load_state(&ctx, composer_id)
            .and_then(|state| state.cursor.char_range())
            .map(|range| range.primary.index.0);
        assert_eq!(cursor, Some(0));
    }

    #[test]
    fn arrow_up_in_an_empty_composer_edits_the_previous_own_message() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let chat = sample_ids()[0].to_owned();
        let expected = app
            .conversations
            .get(&chat)
            .and_then(|conversation| {
                conversation.messages.iter().rev().find_map(|message| {
                    match (&message.from_me, &message.content) {
                        (true, Content::Text { text, .. }) => {
                            Some((message.id.clone(), text.clone()))
                        }
                        _ => None,
                    }
                })
            })
            .expect("an own text message");
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::ArrowUp, egui::Modifiers::COMMAND)],
        );
        assert_eq!(app.editing.as_deref(), Some(expected.0.as_str()));
        assert_eq!(app.composer, expected.1);
        let composer_id = egui::Id::unique("composer-text");
        let cursor = egui::TextEdit::load_state(&ctx, composer_id)
            .and_then(|state| state.cursor.char_range())
            .map(|range| range.primary.index.0);
        assert_eq!(cursor, Some(app.composer.chars().count()));
    }

    #[test]
    fn arrow_up_leaves_a_non_empty_composer_alone() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        frame_with(&mut app, &ctx, vec![egui::Event::Text("draft".into())]);
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::ArrowUp, egui::Modifiers::COMMAND)],
        );
        assert!(app.editing.is_none());
        assert_eq!(app.composer, "draft");
    }

    #[test]
    fn brackets_are_text_in_the_composer_and_switch_chats_with_ctrl_shift() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let open = app.open_chat.clone().expect("the demo opens a chat");
        // Plain and shifted brackets are text for the focused composer.
        frame_with(
            &mut app,
            &ctx,
            vec![
                key(egui::Key::CloseBracket, egui::Modifiers::NONE),
                egui::Event::Text("]".into()),
                key(egui::Key::CloseCurlyBracket, egui::Modifiers::SHIFT),
                egui::Event::Text("}".into()),
            ],
        );
        assert_eq!(app.composer, "]}");
        assert_eq!(app.open_chat.as_deref(), Some(open.as_str()));
        // With Ctrl+Shift the same key steps to the next chat and the input
        // keeps the focus, as Alt+Down does.
        let next = {
            let visible = app.visible_chats();
            let at = visible
                .iter()
                .position(|chat| chat.id == open)
                .expect("the open chat is listed");
            visible[(at + 1) % visible.len()].id.clone()
        };
        frame_with(
            &mut app,
            &ctx,
            vec![key(
                egui::Key::CloseCurlyBracket,
                egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            )],
        );
        assert_eq!(app.open_chat.as_deref(), Some(next.as_str()));
        render(&mut app, &ctx);
        assert!(ctx.memory(|memory| memory.has_focus(egui::Id::unique("composer-text"))));
    }

    /// In Family, which we run, the open menu is on a member's message that
    /// we may delete for everyone.
    #[test]
    fn the_admin_message_menu_page_opens_on_a_deletable_member_message() {
        let mut app = app();
        apply_flags(&mut app, Some("group-admin-message-menu"));
        let id = app.open_message_menu.clone().expect("a menu");
        let message = app.conversations[FAMILY].message(&id).unwrap();
        assert!(!message.from_me);
        assert!(app.can_revoke(message));
    }

    /// Checks that the group context menu opens the sender draft without dispatching a message.
    #[test]
    fn the_group_menu_opens_a_private_reply_without_sending() {
        for light in [false, true] {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let mut app = app();
            apply_flags(
                &mut app,
                Some(if light {
                    "private-reply-menu,light"
                } else {
                    "private-reply-menu"
                }),
            );
            app.attach(&ctx);
            render(&mut app, &ctx);
            app.backend.record_demo_commands();
            let original = app
                .conversations
                .get(SAMPLES[1].id)
                .unwrap()
                .message("group-photo")
                .unwrap()
                .clone();
            let nodes = accessible_nodes(&mut app, &ctx, Vec::new());
            let (_, _, position) = nodes
                .iter()
                .find(|(label, _, _)| label == "Reply privately")
                .expect("the group menu offers private replies");
            let position = *position;
            let press = |pressed| egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            accessible_nodes(
                &mut app,
                &ctx,
                vec![egui::Event::PointerMoved(position), press(true)],
            );
            accessible_nodes(&mut app, &ctx, vec![press(false)]);
            render(&mut app, &ctx);
            assert_eq!(app.open_chat.as_deref(), Some(original.sender.as_str()));
            assert_eq!(
                app.reply_to.as_ref().unwrap().chat.as_deref(),
                Some(SAMPLES[1].id)
            );
            assert!(
                ctx.data(
                    |data| data.get_temp::<egui::Rect>(crate::ui::conversation::reply_strip_id())
                )
                .is_some(),
                "the source-group quote remains visible in the DM"
            );
            assert!(
                !app.backend
                    .take_demo_commands()
                    .iter()
                    .any(|command| matches!(command, crate::backend::Command::SendText { .. })),
                "opening the private reply sends nothing"
            );
        }
    }
    /// Checks that evicting a source page keeps the private quote target rather than silently clearing it.
    #[test]
    fn a_private_reply_keeps_its_quote_when_the_source_page_is_missing() {
        let ctx = egui::Context::default();
        let mut app = app();
        apply_flags(&mut app, Some("private-reply"));
        app.attach(&ctx);
        render(&mut app, &ctx);
        let target = app.reply_to.clone().unwrap();
        app.conversations.remove(target.chat.as_ref().unwrap());
        render(&mut app, &ctx);
        assert_eq!(app.reply_to, Some(target));
    }

    /// A locked group's cached quote must not appear in the direct-chat composer.
    #[test]
    fn a_private_reply_hides_cached_locked_source_content() {
        for theme in [
            "private-reply-locked-source",
            "private-reply-locked-source,light",
        ] {
            let ctx = egui::Context::default();
            let mut app = app();
            apply_flags(&mut app, Some(theme));
            let target = app.reply_to.clone().unwrap();
            let source = target.chat.as_ref().unwrap();
            let original = app
                .conversations
                .get_mut(source)
                .unwrap()
                .messages
                .iter_mut()
                .find(|message| message.id == target.id)
                .unwrap();
            original.content = Content::text("Hidden source fixture sentinel");
            original.sender_name = Some("Hidden sender fixture sentinel".into());
            app.attach(&ctx);
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 780.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
            let mut stack: Vec<_> = output.shapes.iter().map(|shape| &shape.shape).collect();
            let mut texts = Vec::new();
            while let Some(shape) = stack.pop() {
                match shape {
                    egui::Shape::Text(text) => texts.push(text.galley.text().to_owned()),
                    egui::Shape::Vec(shapes) => stack.extend(shapes),
                    _ => {}
                }
            }
            assert!(
                texts
                    .iter()
                    .any(|text| text == "Original group message unavailable"),
                "{texts:?}"
            );
            assert!(!texts.iter().any(|text| text.contains("fixture sentinel")));
            assert_eq!(app.reply_to, Some(target));
        }
    }
    /// Private quotes open existing source groups and ignore locally deleted sources.
    #[test]
    fn a_private_quote_returns_to_its_source_group() {
        for source_present in [true, false] {
            let ctx = egui::Context::default();
            let mut app = app();
            let group = SAMPLES[1].id;
            let original = app
                .conversations
                .get(group)
                .unwrap()
                .message("group-photo")
                .unwrap()
                .clone();
            let chat = original.sender.clone();
            let mut reply = message(
                &chat,
                "private-reply",
                true,
                original.timestamp + 1,
                Content::text("See you there"),
            );
            reply.quoted = Some(Quoted {
                chat: Some(group.into()),
                id: original.id,
                sender: original.sender,
                sender_name: original.sender_name,
                summary: original.content.summary(),
                mentions: original.mentions,
            });
            app.chats.push(Chat::new(chat.clone(), "Tom".into()));
            app.conversations.insert(
                chat.clone(),
                crate::app::Conversation {
                    messages: vec![reply],
                    requested: true,
                    complete: true,
                    ..Default::default()
                },
            );
            app.open_chat = Some(chat.clone());
            if !source_present {
                app.chats.retain(|known| known.id != group);
                app.conversations.remove(group);
            }
            app.attach(&ctx);
            render(&mut app, &ctx);
            let rect = ctx
                .data(|data| {
                    data.get_temp::<egui::Rect>(
                        crate::ui::conversation::bubble_id(&chat, "private-reply").with("quote"),
                    )
                })
                .expect("the private quote is drawn");
            let pos = rect.center();
            for pressed in [true, false] {
                accessible_nodes(
                    &mut app,
                    &ctx,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                );
            }
            assert_eq!(
                app.open_chat.as_deref(),
                Some(if source_present { group } else { &chat })
            );
            if source_present {
                assert_eq!(app.scroll_anchor.as_deref(), Some("group-photo"));
            }
        }
    }

    /// Long translated unavailable-quote labels leave Cancel visible and clickable.
    #[test]
    fn an_unavailable_private_quote_keeps_cancel_inside_a_narrow_composer() {
        for locale in [crate::i18n::Locale::English, crate::i18n::Locale::German] {
            for width in [260.0, 360.0] {
                let ctx = egui::Context::default();
                ctx.enable_accesskit();
                let mut app = app();
                apply_flags(&mut app, Some("private-reply-locked-source"));
                app.locale = locale;
                app.sidebar_visible = false;
                app.attach(&ctx);
                let mut cancel = None;
                let mut frame = |events| {
                    let mut output = ctx.run_ui(
                        egui::RawInput {
                            screen_rect: Some(egui::Rect::from_min_size(
                                egui::Pos2::ZERO,
                                egui::vec2(width, 780.0),
                            )),
                            events,
                            ..Default::default()
                        },
                        |ui| {
                            let ctx = ui.ctx().clone();
                            app.background_frame(&ctx);
                            app.frame_ui(ui);
                        },
                    );
                    output.textures_delta.clear();
                    if let Some(tree) = output.platform_output.accesskit_update {
                        for (_, node) in tree.nodes {
                            if node.label() == Some("Cancel reply (Esc)")
                                && let Some(bounds) = node.bounds()
                            {
                                let scale = ctx.pixels_per_point() as f64;
                                cancel = Some(egui::Rect::from_min_max(
                                    egui::pos2(
                                        (bounds.x0 / scale) as f32,
                                        (bounds.y0 / scale) as f32,
                                    ),
                                    egui::pos2(
                                        (bounds.x1 / scale) as f32,
                                        (bounds.y1 / scale) as f32,
                                    ),
                                ));
                            }
                        }
                    }
                    cancel
                };
                frame(vec![]);
                let cancel = frame(vec![]).expect("the unavailable quote exposes Cancel");
                let strip = ctx
                    .data(|data| {
                        data.get_temp::<egui::Rect>(crate::ui::conversation::reply_strip_id())
                    })
                    .unwrap();
                assert!(
                    strip.contains_rect(cancel),
                    "{locale:?}: {strip:?} {cancel:?}"
                );
                assert!(cancel.left() >= 0.0 && cancel.right() <= width);
                for pressed in [true, false] {
                    frame(vec![
                        egui::Event::PointerMoved(cancel.center()),
                        egui::Event::PointerButton {
                            pos: cancel.center(),
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ]);
                }
                assert!(app.reply_to.is_none());
            }
        }
    }

    #[test]
    fn numbered_shortcuts_clear_the_arrow_selection_in_search_results() {
        let mut app = app();
        let mut first = Chat::new("search-fixture-1@g.us".into(), "Search fixture one".into());
        first.last_activity = 2_000_000_000;
        let mut second = Chat::new("search-fixture-2@g.us".into(), "Search fixture two".into());
        second.last_activity = first.last_activity - 1;
        app.chats.extend([first, second]);
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::K, egui::Modifiers::COMMAND)],
        );
        render(&mut app, &ctx);
        frame_with(
            &mut app,
            &ctx,
            vec![egui::Event::Text("Search fixture".into())],
        );
        let matches: Vec<_> = app
            .visible_chats()
            .into_iter()
            .map(|chat| chat.id.clone())
            .collect();
        assert_eq!(matches.len(), 2);
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::ArrowDown, egui::Modifiers::NONE)],
        );
        assert_eq!(app.search_selected.as_ref(), matches.first());
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Num2, egui::Modifiers::COMMAND)],
        );
        render(&mut app, &ctx);
        assert_eq!(app.open_chat.as_ref(), matches.get(1));
        assert!(app.search_selected.is_none());
        assert_eq!(app.search, "Search fixture");
        assert!(ctx.memory(|memory| memory.has_focus(egui::Id::unique("composer-text"))));
    }

    #[test]
    fn numbered_shortcuts_switch_chats_keep_drafts_and_focus_the_composer() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let original = app.open_chat.clone().unwrap();
        assert_eq!(app.visible_chats()[0].id, original);
        frame_with(
            &mut app,
            &ctx,
            vec![egui::Event::Text("unsent draft".into())],
        );
        let target = app.visible_chats()[1].id.clone();
        assert_ne!(target, original);
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Num2, egui::Modifiers::COMMAND)],
        );
        assert_eq!(app.open_chat.as_ref(), Some(&target));
        render(&mut app, &ctx);
        assert!(ctx.memory(|memory| memory.has_focus(egui::Id::unique("composer-text"))));
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Num1, egui::Modifiers::COMMAND)],
        );
        assert_eq!(app.open_chat.as_ref(), Some(&original));
        assert_eq!(app.composer, "unsent draft");
    }

    #[test]
    fn a_quote_names_the_people_its_text_mentions() {
        let mut app = app();
        apply_flags(&mut app, Some("quotes"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let mut shapes = Vec::new();
        for _ in 0..3 {
            shapes = frame_sized(&mut app, &ctx, 780.0, Vec::new());
        }
        let quote = app.conversations[SAMPLES[1].id]
            .messages
            .iter()
            .find(|row| row.id == "quote-own")
            .and_then(|row| row.quoted.clone())
            .expect("a quote");
        let mention = quote.mentions.first().expect("the quote mentions Jonas");
        assert!(quote.summary.contains(&format!("@{}", mention.user)));
        let named = format!("@{} will do", app.mention_name(&mention.id));
        fn texts(shape: &egui::Shape, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(text) => out.push(text.galley.text().to_owned()),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| texts(shape, out)),
                _ => {}
            }
        }
        let mut drawn = Vec::new();
        for clipped in &shapes {
            texts(&clipped.shape, &mut drawn);
        }
        let quotes: Vec<_> = drawn
            .iter()
            .filter(|text| text.contains("will do"))
            .collect();
        assert!(
            quotes.iter().any(|text| text.starts_with(&named)),
            "{named:?} not among {quotes:?}"
        );
        assert!(
            quotes
                .iter()
                .all(|text| !text.contains(&format!("@{}", mention.user))),
            "a raw number is drawn: {quotes:?}"
        );
    }

    #[test]
    fn a_quote_bar_takes_the_quoted_senders_colour() {
        let mut app = app();
        apply_flags(&mut app, Some("quotes"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let mut shapes = Vec::new();
        for _ in 0..3 {
            shapes = frame_sized(&mut app, &ctx, 780.0, Vec::new());
        }
        let group = SAMPLES[1].id;
        let quoted = |id: &str| {
            app.conversations[group]
                .messages
                .iter()
                .find(|row| row.id == id)
                .and_then(|row| row.quoted.clone())
                .expect("a quote")
                .sender
        };
        let palette = app.palette;
        let bar = |sender: &str, bubble: egui::Color32| {
            crate::theme::readable_on(
                bubble,
                palette.sender(crate::util::hue(sender)),
                palette.text,
                3.0,
            )
        };
        let expected = [
            bar(&quoted("group-reply"), palette.bubble_in),
            bar(&quoted("quote-own"), palette.bubble_out),
        ];
        fn bars(shape: &egui::Shape, out: &mut Vec<egui::Color32>) {
            match shape {
                egui::Shape::Rect(rect) if (rect.rect.width() - 4.0).abs() < 0.01 => {
                    out.push(rect.fill)
                }
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| bars(shape, out)),
                _ => {}
            }
        }
        let mut drawn = Vec::new();
        for clipped in &shapes {
            bars(&clipped.shape, &mut drawn);
        }
        for colour in expected {
            assert!(drawn.contains(&colour), "{colour:?} not among {drawn:?}");
        }
    }

    #[test]
    fn a_message_reached_from_a_quote_flashes_across_the_view_then_fades() {
        fn rects(shape: &egui::Shape, out: &mut Vec<(egui::Rect, egui::Color32)>) {
            match shape {
                egui::Shape::Rect(rect) => out.push((rect.rect, rect.fill)),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| rects(shape, out)),
                _ => {}
            }
        }
        fn frame_at(
            app: &mut App,
            ctx: &egui::Context,
            time: f64,
        ) -> Vec<(egui::Rect, egui::Color32)> {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 780.0),
                    )),
                    time: Some(time),
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
            let mut out = Vec::new();
            for clipped in &output.shapes {
                rects(&clipped.shape, &mut out);
            }
            out
        }
        let mut app = app();
        apply_flags(&mut app, Some("quote-jump"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        for _ in 0..3 {
            frame_at(&mut app, &ctx, 10.0);
        }
        let since = app
            .jump_highlight
            .as_ref()
            .and_then(|jump| jump.since)
            .expect("the quoted message came into view");
        let band = app.palette.accent.gamma_multiply(0.22);
        let shown = frame_at(&mut app, &ctx, since + 0.5);
        let widest = shown
            .iter()
            .filter(|(_, fill)| *fill == band)
            .map(|(rect, _)| rect.width())
            .fold(0.0, f32::max);
        assert!(
            widest > 600.0,
            "the band spans the message view, not the bubble: {widest}"
        );
        frame_at(
            &mut app,
            &ctx,
            since + crate::app::JumpHighlight::DURATION + 0.1,
        );
        assert!(app.jump_highlight.is_none(), "the flash ends");
        let after = frame_at(
            &mut app,
            &ctx,
            since + crate::app::JumpHighlight::DURATION + 0.2,
        );
        assert!(!after.iter().any(|(_, fill)| *fill == band));
    }

    /// Runs one frame of the given height with these input events.
    /// The list's resize edge reaches into the transcript, whose selection
    /// leash once held a drag begun there inside it: the list only grew.
    #[test]
    fn dragging_the_chat_list_edge_left_narrows_it_in_the_full_window() {
        for zoom in [1.0_f32, 1.3] {
            let mut app = app();
            app.settings.sidebar_width = 420.0;
            app.settings.zoom = zoom;
            let ctx = egui::Context::default();
            app.attach(&ctx);
            render(&mut app, &ctx);
            for _ in 0..5 {
                frame_sized(&mut app, &ctx, 780.0, Vec::new());
            }
            let handle = ctx
                .read_response(crate::ui::chats::resize_handle_id(&ctx))
                .expect("the list has a resize handle");
            let start = handle.rect.center();
            let press = |pos, pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            let before = app.settings.sidebar_width;
            frame_sized(
                &mut app,
                &ctx,
                780.0,
                vec![egui::Event::PointerMoved(start)],
            );
            frame_sized(&mut app, &ctx, 780.0, vec![press(start, true)]);
            for step in 1..=8 {
                let pos = start - egui::vec2(10.0 * step as f32, 0.0);
                frame_sized(&mut app, &ctx, 780.0, vec![egui::Event::PointerMoved(pos)]);
            }
            let end = start - egui::vec2(80.0, 0.0);
            frame_sized(&mut app, &ctx, 780.0, vec![press(end, false)]);
            frame_sized(&mut app, &ctx, 780.0, Vec::new());
            assert!(
                app.settings.sidebar_width < before - 60.0,
                "at zoom {zoom}, dragging 80 points left kept the list at {} (was {before})",
                app.settings.sidebar_width
            );
        }
    }

    fn frame_sized(
        app: &mut App,
        ctx: &egui::Context,
        height: f32,
        events: Vec<egui::Event>,
    ) -> Vec<egui::epaint::ClippedShape> {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, height),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            },
        );
        output.textures_delta.clear();
        output.shapes
    }

    #[test]
    fn message_list_keys_navigate_and_reply_without_taking_composer_typing() {
        let mut app = app();
        app.typing.clear();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        for _ in 0..3 {
            frame_sized(&mut app, &ctx, 780.0, Vec::new());
        }
        let modifier = if cfg!(target_os = "macos") {
            egui::Modifiers::CTRL
        } else {
            egui::Modifiers::ALT
        };
        frame_sized(&mut app, &ctx, 780.0, vec![key(egui::Key::Num2, modifier)]);
        frame_sized(&mut app, &ctx, 780.0, Vec::new());
        let chat = app.open_chat.clone().unwrap();
        let list = crate::ui::message_keys::list_id(&chat);
        assert!(ctx.memory(|memory| memory.has_focus(list)));
        let messages = &app.conversations[&chat].messages;
        let starts = crate::ui::message_keys::rows(messages, false);
        let previous = messages[starts[starts.len() - 2]].id.clone();
        frame_sized(
            &mut app,
            &ctx,
            780.0,
            vec![key(egui::Key::ArrowUp, egui::Modifiers::NONE)],
        );
        frame_sized(&mut app, &ctx, 780.0, Vec::new());
        assert_eq!(app.message_cursor[&chat], previous);
        frame_sized(
            &mut app,
            &ctx,
            780.0,
            vec![key(egui::Key::R, egui::Modifiers::NONE)],
        );
        frame_sized(&mut app, &ctx, 780.0, Vec::new());
        assert_eq!(app.reply_to.as_deref(), Some(previous.as_str()));
        assert!(ctx.memory(|memory| memory.has_focus(egui::Id::unique("composer-text"))));
        app.reply_to = None;
        app.composer = "Synthetic draft".into();
        frame_sized(
            &mut app,
            &ctx,
            780.0,
            vec![key(egui::Key::R, egui::Modifiers::NONE)],
        );
        assert!(
            app.reply_to.is_none(),
            "typing R in the field must not reply"
        );
        assert_eq!(app.composer, "Synthetic draft");
    }

    #[test]
    fn message_keyboard_menu_opens_once_and_returns_focus_on_escape() {
        let mut app = app();
        app.typing.clear();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        for _ in 0..3 {
            frame_sized(&mut app, &ctx, 780.0, Vec::new());
        }
        let modifier = if cfg!(target_os = "macos") {
            egui::Modifiers::CTRL
        } else {
            egui::Modifiers::ALT
        };
        frame_sized(&mut app, &ctx, 780.0, vec![key(egui::Key::Num2, modifier)]);
        frame_sized(&mut app, &ctx, 780.0, Vec::new());
        frame_sized(
            &mut app,
            &ctx,
            780.0,
            vec![key(egui::Key::F10, egui::Modifiers::SHIFT)],
        );
        for _ in 0..3 {
            frame_sized(&mut app, &ctx, 780.0, Vec::new());
        }
        assert!(app.message_menu.is_none(), "the open request is consumed");
        assert!(egui::Popup::is_any_open(&ctx));
        let first = ctx.memory(|memory| memory.focused()).unwrap();
        frame_sized(
            &mut app,
            &ctx,
            780.0,
            vec![key(egui::Key::ArrowDown, egui::Modifiers::NONE)],
        );
        assert_ne!(ctx.memory(|memory| memory.focused()), Some(first));
        frame_sized(
            &mut app,
            &ctx,
            780.0,
            vec![key(egui::Key::Escape, egui::Modifiers::NONE)],
        );
        frame_sized(&mut app, &ctx, 780.0, Vec::new());
        assert!(!egui::Popup::is_any_open(&ctx));
        let chat = app.open_chat.clone().unwrap();
        assert!(ctx.memory(|memory| memory.has_focus(crate::ui::message_keys::list_id(&chat))));
    }

    fn tab() -> Vec<egui::Event> {
        vec![egui::Event::Key {
            key: egui::Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]
    }

    fn ring(ctx: &egui::Context) -> Option<egui::Rect> {
        ctx.data(|data| data.get_temp::<egui::Rect>(crate::ui::focus_ring_id()))
    }

    /// Tab outlines the focused control; a click hides the outline again.
    #[test]
    fn keyboard_focus_is_outlined_until_the_pointer_is_used() {
        let mut app = app();
        apply_flags(&mut app, Some("settings"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        assert_eq!(ring(&ctx), None, "no outline before any key");
        for _ in 0..3 {
            frame_sized(&mut app, &ctx, 780.0, tab());
            frame_sized(&mut app, &ctx, 780.0, Vec::new());
        }
        let focused = ctx
            .memory(|memory| memory.focused())
            .and_then(|id| ctx.read_response(id))
            .expect("Tab focuses a control");
        let outline = ring(&ctx).expect("the focused control is outlined");
        assert!(outline.contains_rect(focused.interact_rect));

        let pos = egui::pos2(900.0, 40.0);
        frame_sized(
            &mut app,
            &ctx,
            780.0,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        assert_eq!(ring(&ctx), None, "the pointer hides the outline");
    }

    /// A theme's `focus` colour draws the ring without touching its accent.
    #[test]
    fn the_composer_ring_uses_the_theme_focus_colour() {
        let mut app = app();
        let focus = egui::Color32::from_rgb(0x3c, 0x3c, 0x3c);
        let palette: crate::theme::Palette =
            fastframe_theme::parse_palette(r##"{"colors":{"focus":"#3c3c3c"}}"##).unwrap();
        app.settings.custom_theme = Some("focus.json".into());
        app.settings.custom_theme_cache = Some(crate::theme::CustomTheme {
            filename: "focus.json".into(),
            palette,
        });
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        ctx.memory_mut(|memory| memory.request_focus(egui::Id::unique("composer-text")));
        // While it is typed in the field keeps a quieter outline.
        ctx.data_mut(|data| data.insert_temp(crate::theme::keyboard_focus_id(), true));
        frame_sized(&mut app, &ctx, 780.0, Vec::new());
        let shapes = frame_sized(&mut app, &ctx, 780.0, Vec::new());
        let outline = ring(&ctx).expect("the focused composer is outlined");
        let strokes: Vec<_> = shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Rect(rect)
                    if rect.rect == outline
                        && rect.stroke.width == crate::theme::FOCUS_STROKE_WIDTH =>
                {
                    Some(rect.stroke.color)
                }
                _ => None,
            })
            .collect();
        assert_eq!(strokes, vec![focus]);
        assert_ne!(app.palette.accent, focus);
    }

    #[test]
    fn composer_focus_uses_the_whole_field_and_tab_uses_a_circular_record_ring() {
        let mut app = app();
        app.settings.show_shortcut_hints = true;
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let input = egui::Id::unique("composer-text");
        ctx.memory_mut(|memory| memory.request_focus(input));
        frame_sized(&mut app, &ctx, 780.0, Vec::new());
        let field = ctx
            .data(|data| data.get_temp::<crate::theme::FocusOutline>(input.with("focus-outline")))
            .unwrap();
        let text = ctx.read_response(input).unwrap();
        assert!(field.rect.contains_rect(text.rect));
        assert!(field.rect.width() > text.rect.width());
        assert_eq!(
            ring(&ctx),
            Some(field.rect),
            "input focus outlines the composer's rounded field"
        );
        assert_eq!(
            ctx.data(
                |data| data.get_temp::<egui::LayerId>(crate::ui::focus_ring_id().with("layer"))
            ),
            Some(text.layer_id)
        );
        frame_sized(&mut app, &ctx, 780.0, tab());
        frame_sized(&mut app, &ctx, 780.0, Vec::new());
        let focused = ctx.memory(|memory| memory.focused()).unwrap();
        let record = ctx
            .data(|data| data.get_temp::<crate::theme::FocusOutline>(focused.with("focus-outline")))
            .unwrap();
        assert!((record.radius * 2.0 - record.rect.width()).abs() < 0.01);
        assert_eq!(record.rect.width(), record.rect.height());
        assert_eq!(ring(&ctx), Some(record.rect));
        // Continue through the primary controls, never the message contents.
        for _ in 0..30 {
            frame_sized(&mut app, &ctx, 780.0, tab());
            for _ in 0..3 {
                frame_sized(&mut app, &ctx, 780.0, Vec::new());
            }
            if let Some(id) = ctx.memory(|memory| memory.focused()) {
                let response = ctx.read_response(id).expect("focused target is rendered");
                assert!(
                    ring(&ctx).is_some(),
                    "missing outline for {id:?}: {:?}",
                    response.rect
                );
                assert!(
                    response.interact_rect.is_positive(),
                    "focus is visible: {id:?} {:?} {:?}",
                    response.rect,
                    response.interact_rect
                );
            }
        }
    }

    #[test]
    fn filters_stay_on_one_line_and_locked_is_only_shown_when_needed() {
        use crate::ui::rail::{Destination, destination_id};
        let mut app = app();
        app.settings.rail_layout = true;
        for chat in &mut app.chats {
            chat.locked = false;
        }
        app.open_chat = None;
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        assert!(
            ctx.read_response(destination_id(Destination::Locked))
                .is_none(),
            "no locked chats: no Locked in the rail"
        );
        app.chats[0].locked = true;
        render(&mut app, &ctx);
        let locked = ctx
            .read_response(destination_id(Destination::Locked))
            .expect("Locked joins the rail's bottom group")
            .rect;
        let settings = ctx
            .read_response(destination_id(Destination::Settings))
            .unwrap()
            .rect;
        assert!(locked.bottom() <= settings.top());
        let chips: Vec<_> = crate::model::ChatFilter::EVERY
            .into_iter()
            .map(|filter| {
                ctx.data(|data| {
                    data.get_temp::<egui::Rect>(crate::ui::chats::filter_chip_id(filter))
                })
                .unwrap()
            })
            .collect();
        for rect in &chips {
            assert!((rect.top() - chips[0].top()).abs() < 0.1);
        }
    }

    #[test]
    fn tab_after_record_does_not_focus_a_group_sender_or_passive_message() {
        let mut app = app();
        let group = app
            .chats
            .iter()
            .find(|chat| chat.is_group())
            .unwrap()
            .id
            .clone();
        let sender = "15550000123@s.whatsapp.net";
        app.contacts.insert(
            sender.into(),
            Contact {
                id: sender.into(),
                full_name: Some("Alex Fixture".into()),
                first_name: None,
                push_name: None,
                saved: false,
            },
        );
        let mut row = message(
            &group,
            "plain-group-message",
            false,
            crate::util::now(),
            Content::text("A synthetic message"),
        );
        row.sender = sender.into();
        app.conversations.get_mut(&group).unwrap().messages = vec![row];
        app.open_chat = Some(group.clone());
        app.settings.show_shortcut_hints = false;
        app.focus_composer = true;
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let bubble = crate::ui::conversation::bubble_id(&group, "plain-group-message");
        assert!(!ctx.read_response(bubble).unwrap().sense.is_focusable());
        for _ in 0..2 {
            frame_sized(&mut app, &ctx, 780.0, tab());
            render(&mut app, &ctx);
        }
        assert_eq!(focused_stop(&ctx), Some(crate::ui::focus::Stop::Attach));
        assert!(ring(&ctx).is_some());
        frame_with(
            &mut app,
            &ctx,
            vec![egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        assert!(
            app.composer_tools_open,
            "Enter opens the composer tools menu"
        );
    }

    /// A draft sits as far below the field's top as above its bottom: the
    /// span from the capitals' top to the descenders' bottom centres on the
    /// plus and emoji buttons at every scale. Centring the line box left
    /// typed text two points high at 133%; centring the capitals alone left
    /// it low, since descenders reach further down than accents rise.
    #[test]
    fn the_composers_text_centres_on_its_controls_at_every_scale() {
        use crate::ui::focus::Stop;
        const DRAFT: &str = "Hy";
        for scale in [1.0_f32, 1.25, 1.333_333, 1.5, 2.0] {
            let mut app = app();
            app.composer = DRAFT.into();
            let ctx = egui::Context::default();
            app.attach(&ctx);
            let mut shapes = Vec::new();
            for _ in 0..4 {
                let mut input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 780.0),
                    )),
                    ..Default::default()
                };
                input
                    .viewports
                    .entry(egui::ViewportId::ROOT)
                    .or_default()
                    .native_pixels_per_point = Some(scale);
                let mut output = ctx.run_ui(input, |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                });
                output.textures_delta.clear();
                shapes = output.shapes;
            }
            assert!((ctx.pixels_per_point() - scale).abs() < 1e-4);
            let id = crate::ui::focus::stops(&ctx)
                .into_iter()
                .find(|(found, _)| *found == Stop::Attach)
                .map(|(_, id)| id)
                .expect("the plus is drawn");
            let control = ctx.read_response(id).unwrap().rect.center().y;
            let mut ink: Option<(f32, f32)> = None;
            let mut stack: Vec<&egui::Shape> =
                shapes.iter().map(|clipped| &clipped.shape).collect();
            while let Some(shape) = stack.pop() {
                match shape {
                    egui::Shape::Vec(shapes) => stack.extend(shapes.iter()),
                    egui::Shape::Text(text) if text.galley.text() == DRAFT => {
                        for row in &text.galley.rows {
                            for glyph in row
                                .glyphs
                                .iter()
                                .filter(|glyph| !glyph.uv_rect.is_nothing())
                            {
                                let top =
                                    text.pos.y + row.pos.y + glyph.pos.y + glyph.uv_rect.offset.y;
                                let bottom = top + glyph.uv_rect.size.y;
                                ink =
                                    Some(ink.map_or((top, bottom), |(t, b)| {
                                        (t.min(top), b.max(bottom))
                                    }));
                            }
                        }
                    }
                    _ => {}
                }
            }
            let (top, bottom) = ink.expect("the draft is painted");
            let middle = (top + bottom) / 2.0;
            // Within a physical pixel, plus rounding: snapping to the grid
            // may cost up to one, and macOS positions glyphs unhinted.
            assert!(
                (middle - control).abs() <= 1.0 / scale + 0.05,
                "at {scale}x the text centres on {middle}, the controls on {control}"
            );
        }
    }

    /// A chat link pasted into New chat or the search bar offers its chat,
    /// and Enter opens it with the link's text unsent in the composer.
    #[test]
    fn enter_on_a_pasted_chat_link_opens_its_chat() {
        const LINK: &str = "https://web.whatsapp.com/send?phone=15550100123&text=Hello%20there";
        const CHAT: &str = "15550100123@s.whatsapp.net";
        for (field, dialog) in [
            ("chat-search", None),
            ("new-chat-search", Some(Dialog::NewChat)),
        ] {
            let mut app = app();
            app.chats
                .push(crate::model::Chat::new(CHAT.into(), "Fixture".into()));
            if dialog.is_none() {
                app.search = LINK.into();
            } else {
                app.new_chat_search = LINK.into();
            }
            app.dialog = dialog;
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            app.attach(&ctx);
            for _ in 0..3 {
                frame_sized(&mut app, &ctx, 1180.0, Vec::new());
            }
            ctx.memory_mut(|memory| memory.request_focus(egui::Id::unique(field)));
            frame_sized(&mut app, &ctx, 1180.0, Vec::new());
            let enter = egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            };
            frame_sized(&mut app, &ctx, 1180.0, vec![enter]);
            for _ in 0..3 {
                frame_sized(&mut app, &ctx, 1180.0, Vec::new());
            }
            assert_eq!(app.open_chat.as_deref(), Some(CHAT), "{field}");
            assert_eq!(app.composer, "Hello there", "{field}");
            assert_eq!(app.dialog, None, "{field}");
        }
    }

    /// The locked folder's field takes its secret code, so a link pasted
    /// there while the folder still waits for the code opens nothing.
    #[test]
    fn enter_on_a_link_in_the_locked_folders_field_opens_nothing() {
        let mut app = app();
        app.settings.chat_lock_code_hash = Some("synthetic verifier".into());
        app.locked_folder = true;
        app.search = "https://wa.me/15550100123".into();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        assert!(app.locked_folder && !app.locked_folder_open());
        ctx.memory_mut(|memory| memory.request_focus(egui::Id::unique("chat-search")));
        render(&mut app, &ctx);
        let open = app.open_chat.clone();
        press_key(&mut app, &ctx, egui::Key::Enter, egui::Modifiers::NONE);
        for _ in 0..3 {
            render(&mut app, &ctx);
        }
        assert_eq!(app.open_chat, open);
    }

    /// The theme row links to the website's guide to writing a theme.
    #[test]
    fn the_theme_row_opens_the_guide_to_making_a_theme() {
        let mut app = app();
        app.page = crate::model::Page::Settings;
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let nodes = accessible_nodes(&mut app, &ctx, Vec::new());
        let pos = nodes
            .into_iter()
            .find(|(label, role, _)| {
                label == "How to make a theme" && *role == egui::accesskit::Role::Button
            })
            .map(|(_, _, centre)| centre)
            .expect("the guide button is on the Settings page");
        let mut opened = Vec::new();
        for pressed in [true, false] {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 780.0),
                    )),
                    events: vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
            opened.extend(
                output
                    .platform_output
                    .commands
                    .into_iter()
                    .filter_map(|command| match command {
                        egui::OutputCommand::OpenUrl(open) => Some(open.url),
                        _ => None,
                    }),
            );
        }
        assert_eq!(opened, ["https://zapfast.rocks/themes/"]);
    }

    /// The chat list is one clickable surface: each row starts where the one
    /// above ends, with no gap or rule between them.
    #[test]
    fn chat_rows_touch_with_no_gap_between_them() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let rects: Vec<egui::Rect> = app
            .visible_chats()
            .iter()
            .filter_map(|chat| {
                ctx.data(|data| {
                    data.get_temp::<egui::Rect>(crate::ui::chats::chat_row_id(&chat.id))
                })
            })
            .collect();
        assert!(rects.len() >= 3, "several rows are on screen");
        for pair in rects.windows(2) {
            assert!(
                (pair[1].top() - pair[0].bottom()).abs() < 0.01,
                "a gap between rows: {:?} then {:?}",
                pair[0],
                pair[1]
            );
        }
    }

    /// A reply strip sits right on the composer it belongs to.
    #[test]
    fn the_reply_strip_sits_close_above_the_composer() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let chat = app.open_chat.clone().expect("a chat is open");
        app.reply_to = app
            .conversations
            .get(&chat)
            .and_then(|conversation| conversation.messages.last())
            .map(|message| message.id.clone().into());
        for _ in 0..4 {
            frame_sized(&mut app, &ctx, 780.0, Vec::new());
        }
        let (strip, pill) = ctx.data(|data| {
            (
                data.get_temp::<egui::Rect>(crate::ui::conversation::reply_strip_id()),
                data.get_temp::<egui::Rect>(crate::ui::conversation::composer_pill_id()),
            )
        });
        let (strip, pill) = (
            strip.expect("the strip is drawn"),
            pill.expect("the composer"),
        );
        let gap = pill.top() - strip.bottom();
        assert!(
            (gap - crate::ui::conversation::STRIP_GAP).abs() < 0.5,
            "the strip ends {gap} above the composer"
        );
    }

    /// The text starts right after the plus and emoji pair, as close to the
    /// emoji as the emoji is to the plus, not a field's width away.
    #[test]
    fn the_composers_text_follows_the_emoji_button_closely() {
        use crate::ui::focus::Stop;
        for draft in ["", "A synthetic draft"] {
            let mut app = app();
            app.composer = draft.into();
            let ctx = egui::Context::default();
            app.attach(&ctx);
            for _ in 0..4 {
                frame_sized(&mut app, &ctx, 780.0, Vec::new());
            }
            let emoji = crate::ui::focus::stops(&ctx)
                .into_iter()
                .find(|(found, _)| *found == Stop::Emoji)
                .and_then(|(_, id)| ctx.read_response(id))
                .expect("the emoji button is drawn")
                .rect;
            let text = ctx
                .read_response(egui::Id::unique("composer-text"))
                .expect("the field is drawn")
                .rect;
            let gap = text.left() - emoji.right();
            assert!(
                (gap - crate::ui::conversation::COMPOSER_TEXT_GAP).abs() < 0.5,
                "{draft:?}: the text starts {gap} after the emoji button"
            );
        }
    }

    /// Plus, emoji, the first line of text and send or record share the
    /// rounded field's vertical centre; a longer draft keeps them on its
    /// last line.
    #[test]
    fn composer_controls_share_the_fields_vertical_centre() {
        use crate::ui::focus::Stop;
        let centre = |ctx: &egui::Context, stop: Stop| {
            let id = crate::ui::focus::stops(ctx)
                .into_iter()
                .find(|(found, _)| *found == stop)
                .map(|(_, id)| id)
                .unwrap_or_else(|| panic!("{stop:?} is drawn"));
            ctx.read_response(id).unwrap().rect.center().y
        };
        let measure = |app: &mut App, ctx: &egui::Context| {
            for _ in 0..3 {
                frame_sized(app, ctx, 780.0, Vec::new());
            }
            let pill = ctx
                .data(|data| {
                    data.get_temp::<egui::Rect>(crate::ui::conversation::composer_pill_id())
                })
                .expect("the composer is drawn");
            let text = ctx
                .read_response(egui::Id::unique("composer-text"))
                .unwrap()
                .rect;
            (
                pill,
                text,
                [Stop::Attach, Stop::Emoji, Stop::Send].map(|stop| centre(ctx, stop)),
            )
        };
        for (draft, hints) in [("", false), ("A synthetic draft", false), ("", true)] {
            let mut app = app();
            app.settings.show_shortcut_hints = hints;
            app.composer = draft.into();
            let ctx = egui::Context::default();
            app.attach(&ctx);
            render(&mut app, &ctx);
            let (pill, text, controls) = measure(&mut app, &ctx);
            let middle = pill.center().y;
            // The text's ink, not its line box, centres on the field: see
            // `the_composers_text_centres_on_its_controls_at_every_scale`.
            assert!(
                pill.contains_rect(text),
                "text {text:?} leaves the field {pill:?}"
            );
            for (stop, y) in [Stop::Attach, Stop::Emoji, Stop::Send].iter().zip(controls) {
                assert!(
                    (y - middle).abs() <= 1.0,
                    "{stop:?} {y} vs field {middle} ({draft:?})"
                );
            }
        }
        // Three lines: the controls stay centred on the last line.
        let mut app = app();
        app.composer = "one\ntwo\nthree".into();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let (pill, text, controls) = measure(&mut app, &ctx);
        // One line is 40pt tall; three clearly outgrow it.
        assert!(pill.height() > 70.0, "the field grew: {pill:?}");
        let line = text.height() / 3.0;
        let last = text.bottom() - line / 2.0;
        // The last line's ink centres on the controls, which puts its line box
        // up to a couple of points higher (Inter's box is roomier above).
        for (stop, y) in [Stop::Attach, Stop::Emoji, Stop::Send].iter().zip(controls) {
            assert!(
                (0.0..=2.5).contains(&(y - last)),
                "{stop:?} {y} vs last line {last}"
            );
        }
    }

    /// A keystroke that wraps the draft onto another line, or joins it back,
    /// shows the grown field in that same frame: sizing it from the frame
    /// before made the field and its text jump while typing.
    #[test]
    fn typing_never_shows_the_composer_a_frame_late() {
        for scale in [1.0_f32, 1.25, 1.5] {
            let mut app = app();
            app.focus_composer = true;
            let ctx = egui::Context::default();
            ctx.set_pixels_per_point(scale);
            app.attach(&ctx);
            render(&mut app, &ctx);
            for _ in 0..3 {
                frame_with(&mut app, &ctx, Vec::new());
            }
            let snap = |ctx: &egui::Context| {
                ctx.data(|data| {
                    (
                        data.get_temp::<egui::Rect>(crate::ui::conversation::composer_pill_id()),
                        data.get_temp::<egui::Rect>(crate::ui::conversation::composer_text_id()),
                    )
                })
            };
            let key = |key| egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            };
            let draft = "A synthetic line that keeps going until it wraps across the composer, with enough words after that to be sure it reaches a second row.";
            let mut events: Vec<egui::Event> = draft
                .chars()
                .map(|ch| egui::Event::Text(ch.to_string()))
                .collect();
            events.extend((0..draft.len()).map(|_| key(egui::Key::Backspace)));
            events.push(egui::Event::Text("one\ntwo\nthree".into()));
            let mut heights = std::collections::BTreeSet::new();
            for (index, event) in events.into_iter().enumerate() {
                frame_with(&mut app, &ctx, vec![event]);
                let typed = snap(&ctx);
                frame_with(&mut app, &ctx, Vec::new());
                let settled = snap(&ctx);
                let (Some(pill), Some(text)) = settled else {
                    panic!("the composer is drawn")
                };
                // The field, and where its text starts, must not move once
                // the keystroke has landed. (egui lays out the first
                // character typed into an empty field a frame late, so the
                // text's far corner is not compared.)
                let (Some(typed_pill), Some(typed_text)) = typed else {
                    panic!("the composer is drawn")
                };
                assert!(
                    (typed_pill.min - pill.min).length() < 0.5
                        && (typed_pill.max - pill.max).length() < 0.5
                        && (typed_text.min - text.min).length() < 0.5,
                    "event {index} at scale {scale}: {typed:?} then {settled:?}"
                );
                assert!(
                    pill.contains_rect(text),
                    "text {text:?} leaves the field {pill:?}"
                );
                heights.insert(pill.height() as u32);
            }
            assert!(
                heights.len() >= 3,
                "the draft wrapped and grew: {heights:?}"
            );
        }
    }

    /// The send button sits evenly in the field's rounded end: as far from
    /// its right edge as from its top and bottom.
    #[test]
    fn the_send_button_is_inset_evenly_in_the_field() {
        let mut app = app();
        app.composer = "A synthetic draft".into();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        for _ in 0..3 {
            frame_sized(&mut app, &ctx, 780.0, Vec::new());
        }
        let pill = ctx
            .data(|data| data.get_temp::<egui::Rect>(crate::ui::conversation::composer_pill_id()))
            .expect("the composer is drawn");
        let id = crate::ui::focus::stops(&ctx)
            .into_iter()
            .find(|(stop, _)| *stop == crate::ui::focus::Stop::Send)
            .map(|(_, id)| id)
            .expect("send is drawn");
        let send = ctx.read_response(id).unwrap().rect;
        let right = pill.right() - send.right();
        let bottom = pill.bottom() - send.bottom();
        assert!(
            (right - bottom).abs() <= 1.0,
            "send is {right} from the right and {bottom} from the bottom"
        );
        // The plus mirrors it in the left end, and emoji stays close by.
        let rect = |stop| {
            let id = crate::ui::focus::stops(&ctx)
                .into_iter()
                .find(|(found, _)| *found == stop)
                .map(|(_, id)| id)
                .unwrap_or_else(|| panic!("{stop:?} is drawn"));
            ctx.read_response(id).unwrap().rect
        };
        let plus = rect(crate::ui::focus::Stop::Attach);
        let emoji = rect(crate::ui::focus::Stop::Emoji);
        let left = plus.center().x - pill.left();
        let right = pill.right() - send.center().x;
        assert!(
            (left - right).abs() <= 1.0,
            "plus centre is {left} from the left, send's {right} from the right"
        );
        let apart = emoji.center().x - plus.center().x;
        assert!(apart <= 32.0, "plus and emoji are {apart} apart");
    }

    /// The recorder runs discard, time, waveform and send from left to right,
    /// with the waveform taking the space between.
    #[test]
    fn the_recorder_waveform_fills_the_field() {
        let mut app = app();
        app.recording = Some(crate::audio::Recorder::rehearsal());
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        for _ in 0..3 {
            frame_sized(&mut app, &ctx, 780.0, Vec::new());
        }
        let wave = ctx
            .data(|data| data.get_temp::<egui::Rect>(crate::ui::conversation::recording_wave_id()))
            .expect("the recorder is drawn");
        // The window is 1180 points wide; the old strip stopped at 150.
        assert!(
            wave.width() > 400.0,
            "the waveform is {} wide",
            wave.width()
        );
    }

    #[test]
    fn a_paused_recording_offers_playback_resume_and_send() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.recording = Some(crate::audio::Recorder::rehearsal());
        let labels = accessible_labels(&mut app, &ctx);
        for label in ["Discard", "Pause recording", "Send"] {
            assert!(
                labels.iter().any(|text| text == label),
                "{label} in {labels:?}"
            );
        }
        assert!(!labels.iter().any(|text| text == "Play recording"));
        app.recording = Some(crate::audio::Recorder::paused_rehearsal());
        let labels = accessible_labels(&mut app, &ctx);
        for label in ["Discard", "Play recording", "Resume recording", "Send"] {
            assert!(
                labels.iter().any(|text| text == label),
                "{label} in {labels:?}"
            );
        }
        assert!(!labels.iter().any(|text| text == "Pause recording"));
        // The whole take spreads across the field, between the controls.
        for _ in 0..3 {
            frame_sized(&mut app, &ctx, 780.0, Vec::new());
        }
        let wave = ctx
            .data(|data| data.get_temp::<egui::Rect>(crate::ui::conversation::recording_wave_id()))
            .expect("the paused recorder is drawn");
        assert!(
            wave.width() > 400.0,
            "the waveform is {} wide",
            wave.width()
        );
    }

    #[test]
    fn the_plus_menu_sends_files_takes_a_photo_or_creates_a_poll_and_closes() {
        let click = |app: &mut App, ctx: &egui::Context, pos: egui::Pos2| {
            let press = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame_with(app, ctx, vec![egui::Event::PointerMoved(pos), press(true)]);
            frame_with(app, ctx, vec![press(false)]);
            render(app, ctx);
        };
        let plus = |ctx: &egui::Context| {
            let id = crate::ui::focus::stops(ctx)
                .into_iter()
                .find(|(stop, _)| *stop == crate::ui::focus::Stop::Attach)
                .map(|(_, id)| id)
                .expect("the plus button is a tab stop");
            (id, ctx.read_response(id).unwrap().rect.center())
        };
        // Row 0 sends files, row 1 takes a photo, row 2 documents, row 3
        // sends a location, row 4 sends a contact, row 5 creates a poll.
        for row in [0.0, 1.0, 2.0, 3.0, 4.0, 5.0] {
            let mut app = app();
            app.settings.show_shortcut_hints = false;
            let chat = app.open_chat.clone().unwrap();
            app.backend.record_demo_commands();
            let ctx = egui::Context::default();
            app.attach(&ctx);
            render(&mut app, &ctx);
            let (id, center) = plus(&ctx);
            click(&mut app, &ctx, center);
            assert!(app.composer_tools_open, "the plus button opens the menu");
            let menu = ctx
                .memory(|memory| memory.area_rect(id.with("composer-tools")))
                .expect("the menu is shown");
            assert!(
                menu.bottom() <= center.y,
                "the menu opens above the composer"
            );
            let item = egui::pos2(
                menu.center().x,
                menu.top() + menu.height() * (1.0 + 2.0 * row) / 12.0,
            );
            click(&mut app, &ctx, item);
            assert!(
                !app.composer_tools_open,
                "choosing an entry closes the menu"
            );
            let commands = app.backend.take_demo_commands();
            let picked = commands.iter().find_map(|command| match command {
                crate::backend::Command::PickFiles {
                    chat: id,
                    documents,
                } if *id == chat => Some(*documents),
                _ => None,
            });
            if row == 0.0 {
                assert_eq!(picked, Some(false), "Send files opens the file picker");
                assert_eq!(app.dialog, None);
            } else if row == 1.0 {
                assert_eq!(picked, None);
                assert!(app.camera.is_some(), "Take photo opens the camera");
                assert_eq!(app.camera_chat, Some((app.account().id.clone(), chat)));
            } else if row == 2.0 {
                assert_eq!(picked, Some(true), "documents open the file picker");
                assert_eq!(app.dialog, None);
            } else if row == 3.0 {
                assert_eq!(picked, None);
                assert_eq!(app.dialog, Some(crate::model::Dialog::SendLocation(chat)));
            } else if row == 4.0 {
                assert_eq!(picked, None);
                assert_eq!(app.dialog, Some(crate::model::Dialog::SendContact(chat)));
            } else {
                assert_eq!(picked, None);
                assert_eq!(app.dialog, Some(crate::model::Dialog::CreatePoll(chat)));
            }
        }
    }

    #[test]
    fn the_plus_menu_closes_for_the_picker_and_is_hidden_while_editing() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.actions
            .push(crate::model::Action::SetComposerTools(true));
        render(&mut app, &ctx);
        assert!(app.composer_tools_open);
        app.actions.push(crate::model::Action::TogglePicker(
            crate::model::PickerTab::Emoji,
        ));
        render(&mut app, &ctx);
        assert!(!app.composer_tools_open, "the emoji picker closes the menu");
        assert!(app.picker.is_some());
        app.actions
            .push(crate::model::Action::SetComposerTools(true));
        render(&mut app, &ctx);
        assert!(app.picker.is_none(), "the menu closes the emoji picker");
        let own = app.conversations[app.open_chat.as_deref().unwrap()]
            .messages
            .iter()
            .rev()
            .find(|message| message.from_me && matches!(message.content, Content::Text { .. }))
            .map(|message| message.id.clone())
            .expect("an own text message to edit");
        assert!(app.composer_tools_open);
        app.actions.push(crate::model::Action::Edit(own));
        render(&mut app, &ctx);
        assert!(app.editing.is_some());
        assert!(!app.composer_tools_open, "editing closes the menu");
        assert!(
            !crate::ui::focus::stops(&ctx)
                .iter()
                .any(|(stop, _)| *stop == crate::ui::focus::Stop::Attach),
            "editing hides the plus button"
        );
    }

    /// Send saves an edit; files staged before it wait for the next message.
    #[test]
    fn an_edit_with_staged_files_submits_the_edit_and_keeps_the_files() {
        let mut app = app();
        let (backend, mut commands) = crate::backend::Backend::recording();
        app.backend = backend;
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let chat = sample_ids()[0].to_owned();
        let own = app.conversations[&chat]
            .messages
            .iter()
            .rev()
            .find(|message| message.from_me && matches!(message.content, Content::Text { .. }))
            .map(|message| message.id.clone())
            .expect("an own editable message");
        app.actions.push(crate::model::Action::SendFiles(vec![
            std::path::PathBuf::from("/synthetic/staged.png"),
        ]));
        render(&mut app, &ctx);
        assert_eq!(app.pending.len(), 1, "the file is staged before editing");
        app.actions.push(crate::model::Action::Edit(own.clone()));
        render(&mut app, &ctx);
        assert_eq!(app.editing.as_deref(), Some(own.as_str()));
        app.composer = "Updated text".into();
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
        );
        render(&mut app, &ctx);
        assert!(app.editing.is_none());
        assert_eq!(
            app.pending.len(),
            1,
            "the staged attachment stays queued after submitting the edit"
        );
        let sent: Vec<_> = std::iter::from_fn(|| commands.try_recv().ok()).collect();
        assert!(
            sent.iter().any(|cmd| matches!(
                cmd,
                crate::backend::Command::EditText { id, text, .. }
                    if id == &own && text == "Updated text"
            )),
            "expected EditText command, got {sent:?}"
        );
        assert!(
            !sent
                .iter()
                .any(|cmd| matches!(cmd, crate::backend::Command::SendFiles { .. })),
            "staged files must not be sent instead of the edit: {sent:?}"
        );
    }

    fn focused_stop(ctx: &egui::Context) -> Option<crate::ui::focus::Stop> {
        let focused = ctx.memory(|memory| memory.focused());
        crate::ui::focus::stops(ctx)
            .into_iter()
            .find(|(_, id)| Some(*id) == focused)
            .map(|(stop, _)| stop)
    }

    fn assert_single_focus_border(
        app: &App,
        ctx: &egui::Context,
        shapes: &[egui::epaint::ClippedShape],
    ) {
        let rect = ring(ctx).expect("a visible focus border at every stop");
        let outline = ctx.memory(|memory| memory.focused()).and_then(|id| {
            ctx.data(|data| data.get_temp::<crate::theme::FocusOutline>(id.with("focus-outline")))
        });
        let color = if outline.is_some_and(|outline| outline.fill == app.palette.accent) {
            app.palette.on_accent
        } else {
            app.palette.accent
        };
        fn borders(shape: &egui::Shape, rect: egui::Rect, accent: egui::Color32) -> usize {
            match shape {
                egui::Shape::Vec(shapes) => shapes
                    .iter()
                    .map(|shape| borders(shape, rect, accent))
                    .sum(),
                egui::Shape::Rect(shape)
                    if shape.stroke.color == accent
                        && shape.rect.intersects(rect)
                        && shape.stroke.width > 0.0 =>
                {
                    assert_eq!(shape.rect, rect, "no second inner or outer border");
                    assert_eq!(shape.stroke.width, 1.0, "every focus border is one point");
                    assert_eq!(shape.stroke_kind, egui::StrokeKind::Inside);
                    1
                }
                _ => 0,
            }
        }
        let mut count = 0;
        for shape in shapes {
            let found = borders(&shape.shape, rect, color);
            if found > 0 {
                assert!(
                    shape.clip_rect.contains_rect(rect),
                    "unclipped border: {rect:?} in {:?}, stop {:?}",
                    shape.clip_rect,
                    focused_stop(ctx)
                );
            }
            count += found;
        }
        assert_eq!(count, 1, "exactly one focus border");
    }

    #[test]
    fn main_tab_cycle_skips_rich_messages_and_chat_rows_in_both_directions() {
        use crate::ui::focus::Stop;
        for (hints, ready, macos) in [
            (false, false, false),
            (true, false, false),
            (false, true, false),
            (false, false, true),
        ] {
            let mut app = app();
            app.settings.rail_layout = true;
            app.settings.show_shortcut_hints = hints;
            // This tests navigation through a fixed transcript, not live
            // typing-indicator expiry while a slower CI runner draws it.
            app.typing.clear();
            if ready {
                app.composer = "A synthetic draft".into();
            }
            app.settings.sidebar_width = 280.0;
            // Keep all the sample images, replies and reactions, but render
            // them as group messages too, including clickable sender avatars.
            let direct = app.open_chat.clone().unwrap();
            let group = app
                .chats
                .iter()
                .find(|chat| chat.is_group())
                .unwrap()
                .id
                .clone();
            let messages = app.conversations[&direct].messages.clone();
            assert!(
                messages
                    .iter()
                    .any(|message| matches!(message.content, Content::Image { .. }))
            );
            assert!(messages.iter().any(|message| !message.reactions.is_empty()));
            assert!(messages.iter().any(|message| message.quoted.is_some()));
            app.conversations.get_mut(&group).unwrap().messages = messages;
            app.open_chat = Some(group.clone());
            app.focus_composer = true;
            let ctx = egui::Context::default();
            app.attach(&ctx);
            if macos {
                crate::theme::preview_macos(&ctx);
            }
            render(&mut app, &ctx);
            // Let media decoding and the initial bottom-scroll settle before
            // measuring whether keyboard navigation moves the transcript.
            for _ in 0..20 {
                frame_sized(&mut app, &ctx, 780.0, Vec::new());
            }
            // The same on macOS: the rail carries Settings there too, beside
            // the app menu.
            let expected = vec![
                Stop::Composer,
                Stop::Send,
                Stop::Attach,
                Stop::Emoji,
                Stop::Messages,
                Stop::ChatSearch,
                Stop::Chats,
                Stop::Calls,
                Stop::Updates,
                Stop::Communities,
                Stop::Starred,
                Stop::Archived,
                Stop::Locked,
                Stop::Settings,
                Stop::Profile,
                Stop::NewChat,
                Stop::Sidebar,
                Stop::Search,
                Stop::All,
                Stop::Unread,
                Stop::Private,
                Stop::Favorites,
                Stop::Groups,
                Stop::Channels,
            ];
            assert_eq!(
                crate::ui::focus::stops(&ctx)
                    .iter()
                    .map(|(stop, _)| *stop)
                    .collect::<Vec<_>>(),
                expected
            );
            let last = &app.conversations[&group].messages.last().unwrap().id;
            let bubble_rect = crate::ui::conversation::bubble_id(&group, last).with("rect");
            let initial_rect = ctx
                .data(|data| data.get_temp::<egui::Rect>(bubble_rect))
                .unwrap();
            for backwards in [false, true] {
                ctx.memory_mut(|memory| memory.request_focus(egui::Id::unique("composer-text")));
                for step in 1..=expected.len() * 2 {
                    let modifiers = if backwards {
                        egui::Modifiers::SHIFT
                    } else {
                        egui::Modifiers::NONE
                    };
                    frame_sized(&mut app, &ctx, 780.0, vec![key(egui::Key::Tab, modifiers)]);
                    let shapes = frame_sized(&mut app, &ctx, 780.0, Vec::new());
                    let index = if backwards {
                        (expected.len() - step % expected.len()) % expected.len()
                    } else {
                        step % expected.len()
                    };
                    assert_eq!(
                        focused_stop(&ctx),
                        Some(expected[index]),
                        "step {step}, backwards {backwards}"
                    );
                    assert_single_focus_border(&app, &ctx, &shapes);
                    assert_eq!(
                        ctx.data(|data| data.get_temp::<egui::Rect>(bubble_rect)),
                        Some(initial_rect),
                        "Tab never scrolls the conversation: step {step}, backwards {backwards}"
                    );
                }
            }
            // Pointer/accessibility focus on a chat row must not trap Tab
            // within the list. Both directions rejoin the primary cycle.
            let row = ctx
                .data(|data| {
                    data.get_temp::<egui::Id>(crate::ui::chats::chat_row_id(&direct).with("widget"))
                })
                .unwrap();
            assert!(ctx.read_response(row).unwrap().sense.is_focusable());
            for (modifiers, expected_stop) in [
                (egui::Modifiers::NONE, Stop::Composer),
                (egui::Modifiers::SHIFT, Stop::Channels),
            ] {
                ctx.memory_mut(|memory| memory.request_focus(row));
                frame_sized(&mut app, &ctx, 780.0, vec![key(egui::Key::Tab, modifiers)]);
                assert_eq!(focused_stop(&ctx), Some(expected_stop));
            }
        }
    }

    #[test]
    fn main_tab_cycle_tracks_hidden_and_read_only_controls() {
        use crate::ui::focus::Stop;
        for page in [
            "nosidebar",
            "rail",
            "empty",
            "channel",
            "search",
            "chat",
            "chat-search",
        ] {
            let mut app = app();
            app.settings.rail_layout = true;
            apply_flags(&mut app, Some(page));
            let ctx = egui::Context::default();
            app.attach(&ctx);
            render(&mut app, &ctx);
            let controls = crate::ui::focus::stops(&ctx);
            assert!(!controls.is_empty());
            assert_eq!(
                controls.iter().any(|(stop, _)| *stop == Stop::Composer),
                !matches!(page, "empty" | "channel")
            );
            assert_eq!(
                controls
                    .iter()
                    .filter(|(stop, _)| *stop == Stop::Sidebar)
                    .count(),
                1,
                "{page}: one button hides or shows the list"
            );
            if page == "nosidebar" {
                assert_eq!(
                    controls.iter().map(|(stop, _)| *stop).collect::<Vec<_>>(),
                    [
                        Stop::Composer,
                        Stop::Send,
                        Stop::Attach,
                        Stop::Emoji,
                        Stop::Messages,
                        Stop::ChatSearch,
                        Stop::Chats,
                        Stop::Calls,
                        Stop::Updates,
                        Stop::Communities,
                        Stop::Starred,
                        Stop::Archived,
                        Stop::Locked,
                        Stop::Settings,
                        Stop::Profile,
                        Stop::Sidebar
                    ]
                );
            }
            for backwards in [false, true] {
                ctx.memory_mut(|memory| memory.request_focus(controls[0].1));
                for step in 1..=controls.len() {
                    let modifiers = if backwards {
                        egui::Modifiers::SHIFT
                    } else {
                        egui::Modifiers::NONE
                    };
                    frame_sized(&mut app, &ctx, 780.0, vec![key(egui::Key::Tab, modifiers)]);
                    let index = if backwards {
                        (controls.len() - step % controls.len()) % controls.len()
                    } else {
                        step % controls.len()
                    };
                    assert_eq!(
                        ctx.memory(|memory| memory.focused()),
                        Some(controls[index].1),
                        "{page}, step {step}"
                    );
                }
            }
        }
    }

    #[test]
    fn dialogs_keep_local_navigation_and_single_focus_borders() {
        for page in ["locked-setup", "poll-create", "new-chat", "location"] {
            let mut app = app();
            apply_flags(&mut app, Some(page));
            let ctx = egui::Context::default();
            app.attach(&ctx);
            // Let the dialog's opening opacity animation finish.
            for _ in 0..8 {
                render(&mut app, &ctx);
            }
            for _ in 0..8 {
                frame_sized(&mut app, &ctx, 780.0, tab());
                // egui's local order transfers focus at the end of a pass,
                // then reveals off-screen dialog rows on subsequent frames.
                render(&mut app, &ctx);
                let shapes = frame_sized(&mut app, &ctx, 780.0, Vec::new());
                if let Some(id) = ctx.memory(|memory| memory.focused()) {
                    assert!(
                        ctx.read_response(id).unwrap().layer_id.order >= egui::Order::Foreground,
                        "{page}: focus stays in the dialog"
                    );
                    assert_single_focus_border(&app, &ctx, &shapes);
                }
            }
        }
    }

    #[test]
    fn tab_still_completes_emoji_and_mentions_before_leaving_the_input() {
        for page in ["emoji-complete", "mention"] {
            let mut app = app();
            apply_flags(&mut app, Some(page));
            let before = app.composer.clone();
            let ctx = egui::Context::default();
            app.attach(&ctx);
            render(&mut app, &ctx);
            frame_sized(&mut app, &ctx, 780.0, tab());
            render(&mut app, &ctx);
            assert_ne!(app.composer, before);
            assert!(app.emoji_start.is_none());
            assert!(app.mention_start.is_none());
            assert_eq!(focused_stop(&ctx), Some(crate::ui::focus::Stop::Composer));
        }
    }

    #[test]
    fn up_from_the_first_member_scrolls_the_mention_list_to_the_last() {
        let mut app = app();
        apply_flags(&mut app, Some("mention-everyone"));
        // More members than the five rows the list shows.
        let group = app.open_chat.clone().expect("group open");
        if let Some(chat) = app.chats.iter_mut().find(|chat| chat.id == group) {
            chat.participants
                .extend((0..4).map(|index| format!("1555000010{index}@s.whatsapp.net")));
        }
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        render(&mut app, &ctx);
        let chat = app.current_chat().expect("group open").clone();
        let members = app.mention_candidates(&chat, "").len();
        assert!(members > 5, "the list scrolls with {members} members");
        let offset = |ctx: &egui::Context| {
            ctx.data(|data| data.get_temp::<f32>(egui::Id::unique("mention-members-offset")))
        };
        assert_eq!(offset(&ctx), Some(0.0));
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::ArrowUp, egui::Modifiers::NONE)],
        );
        render(&mut app, &ctx);
        assert_eq!(app.mention_selected, members - 1);
        let rect = |id| ctx.data(|data| data.get_temp::<egui::Rect>(id));
        let list = rect(crate::ui::conversation::suggestion_list_id()).expect("list drawn");
        let row = rect(crate::ui::conversation::mention_row_test_id()).expect("row drawn");
        assert!(
            list.contains_rect(row),
            "the last member shows whole: {row:?} in {list:?}"
        );
        assert_eq!(
            offset(&ctx),
            Some((members - 5) as f32 * 38.0),
            "the last member scrolls into view"
        );
        frame_with(
            &mut app,
            &ctx,
            vec![key(egui::Key::ArrowDown, egui::Modifiers::NONE)],
        );
        render(&mut app, &ctx);
        assert_eq!(app.mention_selected, 0);
        assert_eq!(offset(&ctx), Some(0.0), "and the first back");
    }

    #[test]
    fn question_mark_opens_help_but_never_steals_it_from_text_fields() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        let input = egui::Id::unique("composer-text");
        ctx.memory_mut(|memory| memory.request_focus(input));
        frame_sized(&mut app, &ctx, 780.0, Vec::new());
        let events = || {
            vec![
                egui::Event::Key {
                    key: egui::Key::Questionmark,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::SHIFT,
                },
                egui::Event::Text("?".into()),
            ]
        };
        frame_sized(&mut app, &ctx, 780.0, events());
        assert_eq!(app.composer, "?");
        assert!(app.dialog.is_none());
        ctx.memory_mut(|memory| memory.surrender_focus(input));
        frame_sized(&mut app, &ctx, 780.0, Vec::new());
        frame_sized(&mut app, &ctx, 780.0, events());
        assert_eq!(app.dialog, Some(crate::model::Dialog::Shortcuts));
    }

    /// Ctrl+. and Ctrl+; in the message field open the emoji picker with
    /// its search focused, and Escape closes it and gives the message field
    /// its focus back (#822).
    #[test]
    fn the_emoji_keys_open_the_picker_and_escape_returns_to_the_message() {
        // What a real Control press carries: Ctrl alone on macOS, and Ctrl
        // and Command elsewhere.
        let control = if cfg!(target_os = "macos") {
            egui::Modifiers::CTRL
        } else {
            egui::Modifiers {
                ctrl: true,
                command: true,
                ..egui::Modifiers::NONE
            }
        };
        let composer = egui::Id::unique("composer-text");
        for key in [egui::Key::Period, egui::Key::Semicolon] {
            let mut app = app();
            let ctx = egui::Context::default();
            app.attach(&ctx);
            render(&mut app, &ctx);
            assert_eq!(ctx.memory(|memory| memory.focused()), Some(composer));
            press_key(&mut app, &ctx, key, control);
            assert_eq!(
                app.picker,
                Some(crate::model::PickerTab::Emoji),
                "{key:?} opened the picker"
            );
            assert_eq!(
                ctx.memory(|memory| memory.focused()),
                Some(egui::Id::unique("emoji-search")),
                "{key:?} focused the picker's search"
            );
            press_key(&mut app, &ctx, egui::Key::Escape, egui::Modifiers::NONE);
            assert!(app.picker.is_none(), "Escape closed the picker");
            assert_eq!(
                ctx.memory(|memory| memory.focused()),
                Some(composer),
                "Escape after {key:?} returned to the message"
            );
        }
    }

    /// The About dialog shows the mark the app ships, rendered at its pixel
    /// size from the packaged SVG, not a disc drawn in the theme's colours.
    #[test]
    fn about_shows_the_shipped_mark() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.dialog = Some(crate::model::Dialog::About);
        render(&mut app, &ctx);
        let texture = ctx
            .data_mut(|data| {
                data.get_temp::<egui::TextureHandle>(egui::Id::unique(("zapfast-mark", 44_usize)))
            })
            .expect("the mark was drawn at 44 pixels");
        assert_eq!(texture.resolution(), [44, 44]);
    }

    /// The shortcuts dialog stays inside the window: two columns where the
    /// window is wide enough, and a list that scrolls where it is too short.
    #[test]
    fn the_shortcuts_dialog_fits_the_window() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.dialog = Some(crate::model::Dialog::Shortcuts);
        for size in [
            [1180.0, 780.0],
            [1600.0, 1000.0],
            [760.0, 560.0],
            [420.0, 380.0],
        ] {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::from(size));
            for _ in 0..4 {
                let input = egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                });
                output.textures_delta.clear();
            }
            let dialog = ctx
                .memory(|memory| memory.area_rect(egui::Id::unique("dialog")))
                .expect("the dialog is open");
            assert!(
                screen.shrink(8.0).contains_rect(dialog),
                "{size:?}: {dialog:?}"
            );
        }
    }

    /// The profile picture in the chat-list header is the first control Tab
    /// reaches outside macOS. Registered as hover first and made clickable
    /// afterwards, it dropped focus on every frame and Tab went nowhere.
    #[test]
    fn a_clickable_avatar_keeps_keyboard_focus() {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        let palette = crate::theme::Palette::dark();
        let mut id = None;
        for _ in 0..3 {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let response = crate::ui::widgets::clickable_avatar(
                    ui,
                    &palette,
                    "Fixture",
                    "1@s.whatsapp.net",
                    34.0,
                    None,
                    "Your profile and settings",
                );
                if id.is_none() {
                    response.request_focus();
                    id = Some(response.id);
                }
            });
            output.textures_delta.clear();
        }
        assert_eq!(ctx.memory(|memory| memory.focused()), id);
    }

    /// egui does not scroll to focus by itself; Tab must not lead the focus
    /// out of sight in a long page.
    #[test]
    fn tab_scrolls_the_focused_control_into_view() {
        let mut app = app();
        apply_flags(&mut app, Some("settings"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let height = 420.0;
        for _ in 0..3 {
            frame_sized(&mut app, &ctx, height, Vec::new());
        }
        // The chat list only lays out rows it shows.
        let row = |ctx: &egui::Context, id: &str| {
            ctx.data(|data| data.get_temp::<egui::Rect>(crate::ui::chats::chat_row_id(id)))
        };
        let ids: Vec<String> = app.chats.iter().map(|chat| chat.id.clone()).collect();
        let hidden: Vec<&String> = ids
            .iter()
            .filter(|id| row(&ctx, id).is_none_or(|rect| rect.top() >= height))
            .collect();
        assert!(
            !hidden.is_empty(),
            "the window is short enough to hide rows"
        );
        let mut reached_hidden = false;
        for _ in 0..30 {
            frame_sized(&mut app, &ctx, height, tab());
            // egui moves focus at the end of the Tab frame; the next frame
            // scrolls, and egui asks for the frames that show the result.
            for _ in 0..3 {
                frame_sized(&mut app, &ctx, height, Vec::new());
            }
            let Some(focused) = ctx
                .memory(|memory| memory.focused())
                .and_then(|id| ctx.read_response(id))
            else {
                continue;
            };
            assert_eq!(
                focused.interact_rect, focused.rect,
                "the focused control is fully visible"
            );
            reached_hidden |= hidden
                .iter()
                .any(|id| row(&ctx, id).is_some_and(|rect| rect == focused.rect));
        }
        assert!(reached_hidden, "Tab reached chats that were out of view");
    }

    #[test]
    fn tab_scrolls_a_focused_collapsed_avatar_into_view() {
        let mut app = app();
        apply_flags(&mut app, Some("settings,rail"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let height = 300.0;
        for _ in 0..3 {
            frame_sized(&mut app, &ctx, height, Vec::new());
        }
        let avatar = |ctx: &egui::Context, id: &str| {
            ctx.data(|data| data.get_temp::<egui::Rect>(crate::ui::chats::compact_chat_id(id)))
        };
        let ids: Vec<String> = app.chats.iter().map(|chat| chat.id.clone()).collect();
        let hidden: Vec<&String> = ids
            .iter()
            .filter(|id| avatar(&ctx, id).is_none_or(|rect| rect.top() >= height))
            .collect();
        assert!(
            !hidden.is_empty(),
            "the window is short enough to hide avatars"
        );
        let mut reached_hidden = false;
        for _ in 0..40 {
            frame_sized(&mut app, &ctx, height, tab());
            for _ in 0..3 {
                frame_sized(&mut app, &ctx, height, Vec::new());
            }
            let Some(focused) = ctx
                .memory(|memory| memory.focused())
                .and_then(|id| ctx.read_response(id))
            else {
                continue;
            };
            // Settings has its own scrolling; only the rail is under test.
            if !ids
                .iter()
                .any(|id| avatar(&ctx, id).is_some_and(|rect| rect == focused.rect))
            {
                continue;
            }
            assert_eq!(
                focused.interact_rect, focused.rect,
                "the focused avatar is fully visible"
            );
            reached_hidden |= hidden
                .iter()
                .any(|id| avatar(&ctx, id).is_some_and(|rect| rect == focused.rect));
        }
        assert!(reached_hidden, "Tab reached avatars that were out of view");
    }

    /// Records the images the UI asks for, answering at once so a frame can be
    /// inspected without waiting on a decoding thread.
    struct CountingImages(std::sync::Arc<std::sync::Mutex<Vec<String>>>);

    impl egui::load::ImageLoader for CountingImages {
        fn id(&self) -> &str {
            "zapfast::demo::tests::CountingImages"
        }

        fn load(
            &self,
            _ctx: &egui::Context,
            uri: &str,
            _size_hint: egui::load::SizeHint,
        ) -> egui::load::ImageLoadResult {
            self.0
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .push(uri.to_owned());
            Ok(egui::load::ImagePoll::Ready {
                image: std::sync::Arc::new(egui::ColorImage::filled(
                    [900, 1200],
                    egui::Color32::from_rgb(20, 40, 60),
                )),
            })
        }

        fn forget(&self, _uri: &str) {}

        fn forget_all(&self) {}

        fn byte_size(&self) -> usize {
            0
        }
    }

    #[test]
    fn pictures_out_of_view_are_not_decoded() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let loads = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        ctx.add_image_loader(std::sync::Arc::new(CountingImages(std::sync::Arc::clone(
            &loads,
        ))));

        // Far more picture rows than the window holds, each with its own path
        // so every row would ask for an image of its own.
        let chat = app.chats[0].id.clone();
        app.open_chat = Some(chat.clone());
        let rows: Vec<Message> = (0..40)
            .map(|index| {
                let mut media = media("image/jpeg", 1_000, Some(900), Some(1200));
                media.path = Some(std::path::PathBuf::from(format!(
                    "/nonexistent/demo-picture-{index}.jpg"
                )));
                message(
                    &chat,
                    &format!("picture-{index}"),
                    false,
                    1_700_000_000 + index,
                    Content::Image {
                        motion: None,
                        caption: None,
                        media,
                    },
                )
            })
            .collect();
        app.conversations.entry(chat).or_default().messages = rows;

        render(&mut app, &ctx);

        let asked = loads
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .iter()
            .filter(|uri| uri.contains("demo-picture-"))
            .count();
        assert!(
            asked < 15,
            "only the rows on screen should be decoded, {asked} of 40 were"
        );
    }

    #[test]
    fn video_posters_out_of_view_are_not_registered() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);

        let chat = app.chats[0].id.clone();
        app.open_chat = Some(chat.clone());
        let id = |index: usize| format!("poster-{index}");
        let rows: Vec<Message> = (0..40)
            .map(|index| {
                let mut row = message(
                    &chat,
                    &id(index),
                    false,
                    1_700_000_000 + index as i64,
                    Content::Video {
                        caption: None,
                        media: media("video/mp4", 820_000, Some(1280), Some(720)),
                        seconds: Some(5),
                        gif: false,
                        note: false,
                    },
                );
                row.thumbnail = Some(sample_thumbnail(index as u32));
                row
            })
            .collect();
        app.conversations.entry(chat.clone()).or_default().messages = rows;

        render(&mut app, &ctx);

        // Registering a poster decodes it, so only the rows on screen may have
        // done so, and at least one of them must have.
        let key: String = chat.chars().filter(char::is_ascii_alphanumeric).collect();
        let registered = (0..40)
            .filter(|index| {
                let uri = format!("bytes://thumb-{key}-{}-smooth", id(*index));
                ctx.try_load_bytes(&uri).is_ok()
            })
            .count();
        assert!(
            (1..15).contains(&registered),
            "only the rows on screen should register a poster, {registered} of 40 did"
        );
    }

    /// A video sent before ZapFast made thumbnails has none. With its file
    /// here it shows its first frame; without either it still draws as a
    /// video, on a dark fill, never as a file card.
    #[test]
    fn a_video_without_a_thumbnail_shows_from_its_file() {
        fn texts(shape: &egui::Shape, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(text) => out.push(text.galley.text().to_owned()),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| texts(shape, out)),
                _ => {}
            }
        }
        let drawn = |app: &mut App, ctx: &egui::Context| {
            let mut shapes = Vec::new();
            for _ in 0..3 {
                shapes = frame_sized(app, ctx, 780.0, Vec::new());
            }
            let mut drawn = Vec::new();
            for clipped in &shapes {
                texts(&clipped.shape, &mut drawn);
            }
            drawn
        };
        let mut app = app();
        apply_flags(&mut app, Some("video"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = SAMPLES[0].id;
        let rows = &mut app.conversations.get_mut(chat).unwrap().messages;
        rows.retain(|row| row.id == "demo-video");
        rows[0].thumbnail = None;
        let card = |drawn: &[String]| drawn.iter().any(|text| text == "Video");
        assert!(
            !card(&drawn(&mut app, &ctx)),
            "a video with its file here is not a file card"
        );

        let rows = &mut app.conversations.get_mut(chat).unwrap().messages;
        if let Content::Video { media, .. } = &mut rows[0].content {
            media.path = None;
        }
        assert!(
            !card(&drawn(&mut app, &ctx)),
            "without a thumbnail or a file it is still a video frame"
        );
    }

    #[test]
    fn sidebar_can_be_hidden_and_the_composer_sends() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.actions.push(crate::model::Action::ToggleSidebar);
        render(&mut app, &ctx);
        assert!(!app.sidebar_visible);
        app.composer = "hello".into();
        app.actions.push(crate::model::Action::SendText {
            chat: sample_ids()[0].into(),
            text: "hello".into(),
            quoting: None,
        });
        render(&mut app, &ctx);
        assert!(app.reply_to.is_none());
    }
}

/// A long transcript lays out only the rows near the screen.
#[cfg(test)]
mod wallpaper_tests {
    use super::tests::{app, render};
    use super::*;
    use crate::settings::WallpaperColor;
    use egui::epaint::{ClippedShape, Shape};

    fn shapes(app: &mut App, ctx: &egui::Context) -> Vec<Shape> {
        render(app, ctx);
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 780.0),
                )),
                ..Default::default()
            },
            |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            },
        );
        output.textures_delta.clear();
        let mut flat = Vec::new();
        fn flatten(shape: Shape, into: &mut Vec<Shape>) {
            match shape {
                Shape::Vec(shapes) => shapes.into_iter().for_each(|shape| flatten(shape, into)),
                shape => into.push(shape),
            }
        }
        for ClippedShape { shape, .. } in output.shapes {
            flatten(shape, &mut flat);
        }
        flat
    }

    /// Where meshes with this texture were painted.
    fn textured(shapes: &[Shape], texture: egui::TextureId) -> Vec<egui::Rect> {
        shapes
            .iter()
            .filter_map(|shape| match shape {
                Shape::Mesh(mesh) if mesh.texture_id == texture => Some(mesh.calc_bounds()),
                _ => None,
            })
            .collect()
    }

    /// Where rectangles of this colour were filled.
    fn filled(shapes: &[Shape], color: egui::Color32) -> Vec<egui::Rect> {
        shapes
            .iter()
            .filter_map(|shape| match shape {
                Shape::Rect(rect) if rect.fill == color => Some(rect.rect),
                _ => None,
            })
            .collect()
    }

    /// The default Theme wallpaper is the palette's chat colour, in the chat,
    /// the preview, and its swatch, and follows a theme switch at once.
    #[test]
    fn the_theme_wallpaper_follows_the_palette() {
        let mut app = app();
        apply_flags(&mut app, Some("theme=Nord.json"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        render(&mut app, &ctx);
        assert_eq!(app.settings.dark_wallpaper_color, WallpaperColor::Theme);
        assert!(app.current_chat().is_some(), "the sample opens a chat");
        let nord = app.palette.chat;
        assert_ne!(nord, crate::theme::Palette::dark().chat);
        let chat = shapes(&mut app, &ctx);
        assert!(
            filled(&chat, nord)
                .iter()
                .any(|rect| rect.width() > 600.0 && rect.height() > 600.0),
            "the conversation is filled with the theme's chat colour"
        );
        let (_, doodles) = crate::wallpaper::texture_ids(&ctx);
        assert!(!textured(&chat, doodles).is_empty(), "doodles draw over it");

        app.page = Page::Wallpaper;
        let page = shapes(&mut app, &ctx);
        let fills = filled(&page, nord);
        assert!(
            fills
                .iter()
                .any(|rect| rect.width() > 300.0 && rect.height() > 600.0),
            "the preview shows the theme's chat colour"
        );
        assert!(
            fills.iter().any(|rect| (rect.width() - 80.0).abs() < 1.0),
            "the Theme swatch shows it too"
        );

        // Switching to a light theme recolours the preview with no new choice.
        apply_flags(&mut app, Some("theme=Rose Pine Dawn.json"));
        render(&mut app, &ctx);
        assert!(!app.palette.dark);
        let dawn = app.palette.chat;
        assert_eq!(app.settings.wallpaper_color, WallpaperColor::Theme);
        let page = shapes(&mut app, &ctx);
        assert!(
            filled(&page, dawn)
                .iter()
                .any(|rect| rect.width() > 300.0 && rect.height() > 600.0)
        );
    }

    /// An image covers the chat and the preview in place of colour and
    /// doodles, in light and dark mode, until it is removed.
    #[test]
    fn a_wallpaper_image_replaces_colour_and_doodles() {
        let mut app = app();
        apply_flags(&mut app, Some("wallpaper,wallpaper-image"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let page = shapes(&mut app, &ctx);
        let (image, doodles) = crate::wallpaper::texture_ids(&ctx);
        let image = image.expect("the image is uploaded");
        let previews = textured(&page, image);
        assert_eq!(previews.len(), 1, "one image fills the preview");
        assert!(previews[0].width() > 300.0 && previews[0].height() > 600.0);
        assert!(textured(&page, doodles).is_empty(), "no doodles over it");

        app.page = Page::Chats;
        let chat = shapes(&mut app, &ctx);
        assert_eq!(
            crate::wallpaper::texture_ids(&ctx).0,
            Some(image),
            "the texture is made once"
        );
        let covers = textured(&chat, image);
        assert_eq!(covers.len(), 1);
        assert!(covers[0].width() > 600.0 && covers[0].height() > 600.0);
        assert!(textured(&chat, doodles).is_empty());

        apply_flags(&mut app, Some("light"));
        let light = shapes(&mut app, &ctx);
        assert!(!app.palette.dark);
        assert_eq!(textured(&light, image).len(), 1, "light mode keeps it");

        app.actions.push(crate::model::Action::RemoveWallpaperImage);
        let chat = shapes(&mut app, &ctx);
        assert!(app.account().settings.wallpaper_image.is_none());
        assert_eq!(crate::wallpaper::texture_ids(&ctx).0, None);
        assert!(textured(&chat, image).is_empty());
        assert!(!textured(&chat, doodles).is_empty(), "the doodles return");
    }
}

#[cfg(test)]
mod long_chat_tests {
    use super::tests::app;
    use super::*;
    use crate::model::{Action, Content};

    const ROWS: i64 = 1500;

    /// Opens the first sample chat with `ROWS` messages of varied length, far
    /// more than a screen, spread over many days.
    ///
    /// The rows' heights depend on the clock: where the local days start
    /// places the day separators, and the clock format sets each footer's
    /// width and so where a text wraps. The time, zone, and format are fixed
    /// until the returned guard drops, so every run lays out the same rows.
    fn long_chat() -> (App, egui::Context, String, crate::util::fixed_clock::Guard) {
        let clock = crate::util::fixed_clock::set(crate::util::fixed_clock::Clock {
            // 14:00 UTC on Wednesday 11 March 2026.
            now: 1_773_237_600,
            zone: jiff::tz::TimeZone::UTC,
            twelve_hour: false,
        });
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        let chat = SAMPLES[0].id.to_owned();
        let conversation = app.conversations.get_mut(&chat).unwrap();
        let template = conversation.messages.last().unwrap().clone();
        conversation.messages.clear();
        for n in 0..ROWS {
            let mut row = template.clone();
            row.id = format!("long-{n}");
            row.from_me = n % 3 == 0;
            row.timestamp = template.timestamp - (ROWS - n) * 3_000;
            // Lengths vary from one line to several, so estimates are off.
            let words = 2 + (n * 7_919 % 70) as usize;
            let body: Vec<&str> = std::iter::repeat_n("lorem", words).collect();
            row.content = Content::text(format!("Row {n} {}", body.join(" ")));
            conversation.messages.push(row);
        }
        // No unread divider: its first placement lays out every row.
        for row in &mut app.chats {
            row.unread = 0;
        }
        app.actions.push(Action::OpenChat(chat.clone()));
        (app, ctx, chat, clock)
    }

    fn frame_output(
        app: &mut App,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 780.0),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            },
        );
        output.textures_delta.clear();
        output
    }

    fn frame(
        app: &mut App,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
    ) -> Vec<egui::epaint::ClippedShape> {
        frame_output(app, ctx, events).shapes
    }

    /// A trackpad scroll by `delta` points. Steps under 8 points apply at
    /// once; a larger wheel step would be smoothed over several frames.
    fn wheel(delta: f32) -> Vec<egui::Event> {
        let step = delta / 50.0;
        std::iter::once(egui::Event::PointerMoved(egui::pos2(700.0, 400.0)))
            .chain((0..50).map(|_| egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, step),
                modifiers: egui::Modifiers::NONE,
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
            }))
            .collect()
    }

    /// Where each row's text (`Row N ...`) is painted inside its clip rect.
    fn painted_rows(shapes: &[egui::epaint::ClippedShape]) -> std::collections::HashMap<i64, f32> {
        shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text)
                    if clipped.clip_rect.contains(text.pos + egui::vec2(1.0, 1.0)) =>
                {
                    let number = text.galley.text().strip_prefix("Row ")?;
                    let number = number.split_whitespace().next()?.parse().ok()?;
                    Some((number, text.pos.y))
                }
                _ => None,
            })
            .collect()
    }

    fn laid_out(ctx: &egui::Context, chat: &str, row: i64) -> bool {
        let id = crate::ui::conversation::bubble_id(chat, &format!("long-{row}")).with("rect");
        ctx.data(|data| data.get_temp::<egui::Rect>(id)).is_some()
    }

    fn selection_button(pos: egui::Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    fn assert_scroll_inside_content(ctx: &egui::Context, chat: &crate::model::ChatId) {
        let (id, maximum) = ctx
            .data(|data| {
                data.get_temp::<(egui::Id, f32)>(
                    crate::ui::conversation::scroll_metrics_id(chat).with("bounds"),
                )
            })
            .expect("the transcript exposes its measured scroll bounds");
        let state = egui::scroll_area::State::load(ctx, id).unwrap();
        assert!(
            state.clamped_offset().y >= 0.0 && state.clamped_offset().y <= maximum + 0.5,
            "selection offset {} must stay inside 0..{maximum}",
            state.clamped_offset().y
        );
    }

    fn last_layout_count(app: &App, chat: &str) -> usize {
        let measured = &app.conversations[chat].rows;
        let pass = measured.values().filter_map(|row| row.pass).max();
        measured.values().filter(|row| row.pass == pass).count()
    }

    /// Drag through actual text cursors, whose heights and wrapping vary by font.
    fn selection_points(
        shapes: &[egui::epaint::ClippedShape],
        view: egui::Rect,
    ) -> Vec<(i64, egui::Pos2, egui::Pos2)> {
        let mut points: Vec<_> = shapes
            .iter()
            .filter_map(|clipped| {
                let egui::Shape::Text(text) = &clipped.shape else {
                    return None;
                };
                let number = text.galley.text().strip_prefix("Row ")?;
                let number = number.split_whitespace().next()?.parse().ok()?;
                let rect = text.galley.mesh_bounds.translate(text.pos.to_vec2());
                if !view.shrink2(egui::vec2(2.0, 60.0)).contains_rect(rect) {
                    return None;
                }
                let start = text.galley.pos_from_cursor(text.galley.begin()).center();
                let end = text.galley.pos_from_cursor(text.galley.end()).center();
                Some((number, text.pos + start.to_vec2(), text.pos + end.to_vec2()))
            })
            .collect();
        points.sort_by_key(|(number, ..)| *number);
        points
    }

    fn scrolled_selection_chat() -> (App, egui::Context, String, crate::util::fixed_clock::Guard) {
        let (mut app, ctx, chat, clock) = long_chat();
        for row in &mut app.conversations.get_mut(&chat).unwrap().messages {
            if let Content::Text { text, .. } = &mut row.content {
                text.push_str("\nSecond line 🦊 café");
            }
        }
        for _ in 0..4 {
            frame(&mut app, &ctx, Vec::new());
        }
        for _ in 0..12 {
            frame(&mut app, &ctx, wheel(300.0));
        }
        // These tests start from stationary text. End the positioning gesture
        // before choosing cursors: Linux adds a delayed touchpad glide, so a
        // fixed number of idle frames can otherwise capture moving targets.
        app.scrolling.stop();
        for _ in 0..15 {
            frame(&mut app, &ctx, Vec::new());
        }
        (app, ctx, chat, clock)
    }

    #[test]
    fn only_rows_near_the_screen_are_laid_out() {
        let (mut app, ctx, chat, _clock) = long_chat();
        for _ in 0..3 {
            frame(&mut app, &ctx, Vec::new());
        }
        let rows = painted_rows(&frame(&mut app, &ctx, Vec::new()));
        assert!(
            rows.contains_key(&(ROWS - 1)),
            "the newest row is on screen"
        );
        assert!(laid_out(&ctx, &chat, ROWS - 1));
        // The first frame starts at the top, so the oldest rows were laid
        // out once; the middle of the history never was.
        assert!(!laid_out(&ctx, &chat, ROWS / 2), "a far row is skipped");
    }

    /// Dragging visible text must not relayout the entire archive or move the
    /// rows under the pointer. Both drag directions copy the same messages.
    #[test]
    fn selecting_text_in_a_long_chat_keeps_the_view_stable_and_virtualized() {
        for reverse in [false, true] {
            let (mut app, ctx, chat, _clock) = scrolled_selection_chat();
            let view = app.selection_view.lock().unwrap().unwrap();
            let shapes = frame(&mut app, &ctx, Vec::new());
            let before = painted_rows(&shapes);
            let candidates = selection_points(&shapes, view);
            assert!(candidates.len() >= 2, "two complete bodies are visible");
            let (first, start, _) = candidates[0];
            let (last, _, end) = *candidates.last().unwrap();
            let (from, to) = if reverse { (end, start) } else { (start, end) };
            let mut events = vec![
                vec![
                    egui::Event::PointerMoved(from),
                    selection_button(from, true),
                ],
                vec![egui::Event::PointerMoved(to)],
            ];
            events.extend((0..5).map(|_| vec![egui::Event::PointerMoved(to)]));
            events.push(vec![selection_button(to, false)]);
            for events in events {
                let rows = painted_rows(&frame(&mut app, &ctx, events));
                assert_scroll_inside_content(&ctx, &chat);
                assert!(!rows.is_empty(), "selection never scrolls into blank space");
                assert!(
                    (rows[&first] - before[&first]).abs() < 2.0,
                    "a drag inside the view must not move its anchor row"
                );
                let drawn = last_layout_count(&app, &chat);
                assert!(
                    drawn < ROWS as usize / 3,
                    "only the selection and nearby rows need layout, not all {drawn} messages"
                );
            }
            let output = frame_output(&mut app, &ctx, vec![egui::Event::Copy]);
            let copied = output
                .platform_output
                .commands
                .iter()
                .find_map(|command| {
                    if let egui::OutputCommand::CopyText(text) = command {
                        Some(text)
                    } else {
                        None
                    }
                })
                .expect("the selected messages copy");
            assert!(copied.contains(&format!("Row {first} ")), "{copied:?}");
            assert!(copied.contains(&format!("Row {last} ")), "{copied:?}");
            assert!(copied.contains("Second line 🦊 café"), "{copied:?}");
            assert_eq!(copied.matches("Row ").count(), (last - first + 1) as usize);
        }
    }

    /// An off-screen anchor stays copyable while edge scrolling. Clicking
    /// outside the text then releases its pinned rows without closing the chat.
    #[test]
    fn edge_selection_in_a_long_chat_releases_without_blank_overscroll() {
        for down in [false, true] {
            assert_edge_selection_survives_pointer_loss(down);
        }
    }

    fn assert_edge_selection_survives_pointer_loss(down: bool) {
        let (mut app, ctx, chat, _clock) = scrolled_selection_chat();
        let view = app.selection_view.lock().unwrap().unwrap();
        let shapes = frame(&mut app, &ctx, Vec::new());
        let (anchor, start, end) = selection_points(&shapes, view)[0];
        let from = if down { start } else { end };
        let edge = egui::pos2(
            view.center().x,
            if down {
                view.bottom() + 200.0
            } else {
                view.top() - 200.0
            },
        );
        let offset = |ctx: &egui::Context| {
            ctx.data(|data| {
                data.get_temp::<(f32, f32)>(crate::ui::conversation::scroll_metrics_id(&chat))
            })
            .unwrap()
            .0
        };
        let before = offset(&ctx);
        frame(
            &mut app,
            &ctx,
            vec![
                egui::Event::PointerMoved(from),
                selection_button(from, true),
            ],
        );
        for _ in 0..300 {
            let rows = painted_rows(&frame(
                &mut app,
                &ctx,
                vec![egui::Event::PointerMoved(edge), egui::Event::PointerGone],
            ));
            assert!(!rows.is_empty(), "edge selection leaves messages on screen");
            assert_scroll_inside_content(&ctx, &chat);
        }
        assert!(
            if down {
                offset(&ctx) > before + 100.0
            } else {
                offset(&ctx) < before - 100.0
            },
            "the held drag scrolls towards its edge"
        );
        frame(
            &mut app,
            &ctx,
            vec![selection_button(edge, false), egui::Event::PointerGone],
        );
        assert!(ctx.input(|input| input.pointer.latest_pos().is_none()));
        let output = frame_output(&mut app, &ctx, vec![egui::Event::Copy]);
        let copied = output
            .platform_output
            .commands
            .iter()
            .find_map(|command| {
                if let egui::OutputCommand::CopyText(text) = command {
                    Some(text)
                } else {
                    None
                }
            })
            .expect("the off-screen selection anchor remains copyable");
        assert!(copied.contains(&format!("Row {anchor} ")), "{copied:?}");
        assert!(copied.contains("Second line 🦊 café"), "{copied:?}");
        let selected: Vec<i64> = copied
            .lines()
            .filter_map(|line| {
                line.split_once("Row ")?
                    .1
                    .split_whitespace()
                    .next()?
                    .parse()
                    .ok()
            })
            .collect();
        assert!(
            selected.len() >= 5,
            "the selection crosses several messages"
        );
        assert_eq!(
            if down {
                selected.first()
            } else {
                selected.last()
            },
            Some(&anchor)
        );
        assert!(
            selected.windows(2).all(|pair| pair[1] == pair[0] + 1),
            "no virtualized middle message is omitted: {selected:?}"
        );
        assert!(
            !copied.contains(&format!(
                "Row {} ",
                if down { anchor - 1 } else { anchor + 1 }
            )),
            "the message beyond the anchor is not selected"
        );
        assert!(
            selected[1..selected.len() - 1].iter().any(|number| {
                let id = crate::ui::conversation::bubble_id(&chat, &format!("long-{number}"))
                    .with("body");
                ctx.data(|data| data.get_temp::<egui::Rect>(id))
                    .is_some_and(|rect| !view.intersects(rect))
            }),
            "the copied middle includes text kept outside the viewport"
        );
        let visible = painted_rows(&frame(&mut app, &ctx, Vec::new()));
        let gutter = visible
            .keys()
            .filter(|number| *number % 3 != 0)
            .find_map(|number| {
                let id = crate::ui::conversation::bubble_id(&chat, &format!("long-{number}"))
                    .with("rect");
                ctx.data(|data| data.get_temp::<egui::Rect>(id))
                    .filter(|rect| view.shrink2(egui::vec2(2.0, 20.0)).contains_rect(*rect))
                    .map(|rect| {
                        egui::pos2(
                            (rect.right() + 45.0).min(view.right() - 25.0),
                            rect.center().y,
                        )
                    })
            })
            .expect("an incoming row has an empty gutter beside its text");
        frame(
            &mut app,
            &ctx,
            vec![
                egui::Event::PointerMoved(gutter),
                selection_button(gutter, true),
            ],
        );
        frame(&mut app, &ctx, vec![selection_button(gutter, false)]);
        for _ in 0..3 {
            frame(&mut app, &ctx, Vec::new());
        }
        assert!(
            !ctx.plugin::<egui::text_selection::LabelSelectionState>()
                .lock()
                .has_selection()
        );
        assert_eq!(app.open_chat.as_deref(), Some(chat.as_str()));
        assert!(last_layout_count(&app, &chat) < ROWS as usize / 3);
        assert_scroll_inside_content(&ctx, &chat);
    }

    /// Rows scrolled past are measured for the first time, and their real
    /// heights differ from the estimates, but what is on screen moves only
    /// with the scroll: the same distance for the same scroll every frame.
    #[test]
    fn scrolling_up_moves_the_rows_by_the_scroll_alone() {
        let (mut app, ctx, _, _clock) = long_chat();
        for _ in 0..3 {
            frame(&mut app, &ctx, Vec::new());
        }
        // The first scroll only releases the view from the end.
        frame(&mut app, &ctx, wheel(150.0));
        let mut before = painted_rows(&frame(&mut app, &ctx, wheel(150.0)));
        let mut step = None;
        for n in 0..60 {
            let after = painted_rows(&frame(&mut app, &ctx, wheel(150.0)));
            let moves: Vec<f32> = before
                .iter()
                .filter_map(|(row, y)| Some(after.get(row)? - y))
                .collect();
            assert!(!moves.is_empty(), "some row stays on screen");
            // Whatever the frame moved by, every row on screen took it: a row
            // measured for the first time moves the rows below it and nothing
            // else, so it would stand out here.
            for moved in &moves {
                assert!(
                    (moved - moves[0]).abs() < 1.0,
                    "a row moved {moved} where the frame moves {}",
                    moves[0]
                );
            }
            // The delta that accumulated while the view was still held at the
            // end lands in one frame, so the first frame's step is not the
            // wheel's. Every frame after it is, and it does not change.
            if n > 0 {
                let step = *step.get_or_insert(moves[0]);
                assert!(step > 100.0, "the view scrolls up: {step}");
                assert!(
                    (moves[0] - step).abs() < 1.0,
                    "a frame moved {} where the scroll moves {step}",
                    moves[0]
                );
            }
            before = after;
        }
        assert!(
            before.keys().all(|row| *row < ROWS - 60),
            "the scroll went well into the history: {:?}",
            before.keys()
        );
    }

    #[test]
    fn a_jump_far_up_lands_on_the_message_and_stays_there() {
        let (mut app, ctx, chat, _clock) = long_chat();
        for _ in 0..3 {
            frame(&mut app, &ctx, Vec::new());
        }
        app.actions.push(Action::OpenMessage {
            chat: chat.clone(),
            message: "long-40".into(),
        });
        for _ in 0..3 {
            frame(&mut app, &ctx, Vec::new());
        }
        let first = painted_rows(&frame(&mut app, &ctx, Vec::new()));
        let y = *first.get(&40).expect("the message is on screen");
        assert!(
            (150.0..650.0).contains(&y),
            "the message is near the middle: {y}"
        );
        for _ in 0..5 {
            frame(&mut app, &ctx, Vec::new());
        }
        let later = painted_rows(&frame(&mut app, &ctx, Vec::new()));
        assert_eq!(
            later.get(&40),
            Some(&y),
            "the message stays where it landed"
        );
    }

    /// One frame of a trackpad gesture at `pos`: several small steps, which
    /// egui applies at once, or the fingers lifting when `steps` is empty.
    fn swipe(pos: egui::Pos2, steps: &[f32]) -> Vec<egui::Event> {
        let wheel = |delta: f32, phase| egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, delta),
            modifiers: egui::Modifiers::NONE,
            phase,
            source: egui::MouseWheelSource::Unknown,
        };
        std::iter::once(egui::Event::PointerMoved(pos))
            .chain(if steps.is_empty() {
                vec![wheel(0.0, egui::TouchPhase::End)]
            } else {
                steps
                    .iter()
                    .map(|&step| wheel(step, egui::TouchPhase::Move))
                    .collect()
            })
            .collect()
    }

    /// #274: a trackpad scroll that begins over the messages stays with them
    /// when the pointer drifts over the chat list, fingers down and in the
    /// glide after they lift; a gesture that begins over the list scrolls it.
    #[test]
    fn a_scroll_stays_with_the_pane_it_began_over() {
        let (mut app, ctx, chat, _clock) = long_chat();
        // Enough chats for the list to scroll.
        let template = app.chats[1].clone();
        for n in 0..60 {
            let mut extra = template.clone();
            extra.id = format!("39000000{n:04}@s.whatsapp.net");
            app.chats.push(extra);
        }
        for _ in 0..3 {
            frame(&mut app, &ctx, Vec::new());
        }
        let list = |ctx: &egui::Context| {
            ctx.data(|data| data.get_temp::<f32>(crate::ui::chats::list_offset_id()))
                .expect("the chat list has drawn")
        };
        let messages = |ctx: &egui::Context| {
            ctx.data(|data| {
                data.get_temp::<(f32, f32)>(crate::ui::conversation::scroll_metrics_id(&chat))
            })
            .expect("the message list has drawn")
            .0
        };
        let over_list = egui::pos2(150.0, 400.0);
        let over_messages = egui::pos2(700.0, 400.0);
        let settle = |app: &mut App| {
            for _ in 0..90 {
                frame(app, &ctx, Vec::new());
            }
        };

        // Down the list first, so it has room to move either way.
        let before = list(&ctx);
        for _ in 0..4 {
            frame(&mut app, &ctx, swipe(over_list, &[-6.0; 6]));
        }
        frame(&mut app, &ctx, swipe(over_list, &[]));
        settle(&mut app);
        assert!(
            list(&ctx) > before + 50.0,
            "a swipe over the list scrolls it"
        );

        // Up the messages, then over the list with the fingers still down.
        let list_before = list(&ctx);
        let start = messages(&ctx);
        for _ in 0..3 {
            frame(&mut app, &ctx, swipe(over_messages, &[6.0; 6]));
        }
        let over = messages(&ctx);
        assert!(over < start, "the swipe scrolls the messages up");
        for _ in 0..3 {
            frame(&mut app, &ctx, swipe(over_list, &[6.0; 6]));
        }
        assert!(
            messages(&ctx) < over - 50.0,
            "the messages keep scrolling with the pointer over the list"
        );
        assert_eq!(list(&ctx), list_before, "the list holds still");
        // The fingers lift over the list; the glide stays with the messages.
        let lifted = messages(&ctx);
        frame(&mut app, &ctx, swipe(over_list, &[]));
        settle(&mut app);
        assert_eq!(list(&ctx), list_before, "the glide leaves the list alone");
        if cfg!(target_os = "linux") {
            assert!(messages(&ctx) < lifted, "the glide scrolls the messages");
        }

        // A new gesture over the list scrolls the list.
        let still = messages(&ctx);
        for _ in 0..3 {
            frame(&mut app, &ctx, swipe(over_list, &[6.0; 6]));
        }
        assert!(
            list(&ctx) < list_before,
            "a new swipe over the list scrolls it"
        );
        assert_eq!(messages(&ctx), still, "and leaves the messages alone");
    }
}

/// A picture whose file does not have the proportions its message states
/// takes one height on screen and another while scrolled away. At the edge of
/// a transcript held at its end, that must not shake the chat (#179).
#[cfg(test)]
mod picture_edge_tests {
    use super::tests::app;
    use super::*;
    use crate::model::{Action, Content};

    /// Opens a chat of text rows with an undimensioned portrait picture
    /// `after` rows from the end, in a window `height` points tall.
    fn chat_with_picture(after: i64, height: f32) -> Vec<(String, egui::Pos2)> {
        let mut app = app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.typing.clear();
        let (photo, _) = sample_files(&app);
        let chat = SAMPLES[0].id.to_owned();
        let conversation = app.conversations.get_mut(&chat).unwrap();
        let template = conversation.messages.last().unwrap().clone();
        conversation.messages.clear();
        let rows = 30 + 1 + after;
        for n in 0..rows {
            let mut row = template.clone();
            row.id = format!("edge-{n}");
            row.from_me = n % 3 == 0;
            row.reactions.clear();
            row.quoted = None;
            row.timestamp = template.timestamp - (rows - n) * 60;
            let words: Vec<&str> =
                std::iter::repeat_n("lorem", 3 + (n * 7 % 20) as usize).collect();
            row.content = Content::text(format!("Row {n} {}", words.join(" ")));
            if n == 30 {
                // The sample photo is portrait; the message gives no size.
                let mut picture = media("image/jpeg", 402_113, None, None);
                picture.path = Some(photo.clone());
                row.content = Content::Image {
                    motion: None,
                    caption: Some("Row 30 picture".into()),
                    media: picture,
                };
            }
            conversation.messages.push(row);
        }
        for row in &mut app.chats {
            row.unread = 0;
        }
        app.open_chat = None;
        app.actions.push(Action::OpenChat(chat));
        let mut time = 0.0;
        let mut frame = |app: &mut App| {
            time += 1.0 / 60.0;
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, height),
                    )),
                    time: Some(time),
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
            let view = app.selection_view.lock().unwrap().unwrap();
            output
                .shapes
                .iter()
                .filter(|clipped| clipped.clip_rect == view)
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) => Some((text.galley.text().to_owned(), text.pos)),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        // The picture decodes on a loader thread.
        for _ in 0..30 {
            frame(&mut app);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let settled = frame(&mut app);
        for _ in 0..6 {
            assert_eq!(
                frame(&mut app),
                settled,
                "the transcript moved without input ({after} rows below, {height} tall)"
            );
        }
        settled
    }

    #[test]
    fn a_picture_across_the_top_edge_keeps_a_chat_at_its_end_still() {
        // Somewhere in this range the picture straddles the top edge.
        for height in (480..=720).step_by(20) {
            let shown = chat_with_picture(2, height as f32);
            assert!(!shown.is_empty(), "the chat shows its end ({height} tall)");
        }
    }
}

/// The call card and the call window: what opens each, and what closing the window does.
#[cfg(test)]
mod call_surface_tests {
    use super::tests::{app, frame_with};
    use super::*;

    /// A running call, with the main window attached to it.
    fn on_a_call() -> (App, egui::Context) {
        let mut app = app();
        apply_flags(&mut app, Some("call-active"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        (app, ctx)
    }

    /// The labels one frame publishes to a screen reader, after the surface has settled.
    fn labels(app: &mut App, ctx: &egui::Context) -> Vec<String> {
        labelled(app, ctx)
            .into_iter()
            .map(|(label, _)| label)
            .collect()
    }

    /// The labels one frame publishes, with whether each control is disabled.
    fn labelled(app: &mut App, ctx: &egui::Context) -> Vec<(String, bool)> {
        let mut labels = Vec::new();
        for _ in 0..3 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1180.0, 780.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    app.background_frame(&ctx);
                    app.frame_ui(ui);
                },
            );
            output.textures_delta.clear();
            labels = output
                .platform_output
                .accesskit_update
                .expect("accessibility tree")
                .nodes
                .iter()
                .filter_map(|(_, node)| {
                    node.label()
                        .map(|label| (label.to_owned(), node.is_disabled()))
                })
                .collect();
        }
        labels
    }

    /// The call window's state, as the app handed it over.
    fn view(app: &App) -> Option<crate::ui::call::CallView> {
        app.call_window.lock().unwrap().view.clone()
    }

    /// Labels only the upstream full-screen call surface had.
    const SURFACE: [&str; 5] = [
        "Full screen",
        "Exit full screen",
        "Hide the call screen",
        "Return to the call",
        "Back to the call",
    ];

    #[test]
    fn a_ringing_call_is_a_card_in_the_main_window() {
        let mut app = app();
        apply_flags(&mut app, Some("call"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.window_focused = true;
        ctx.enable_accesskit();
        let shown = labels(&mut app, &ctx);
        assert!(!app.call_in_window(), "in front, the card is enough");
        assert!(view(&app).is_none(), "and no call window opens");
        for expected in ["Accept", "Decline"] {
            assert!(
                shown.contains(&expected.to_owned()),
                "{expected} is on the card: {shown:?}"
            );
        }
        frame_with(&mut app, &ctx, Vec::new());
        assert!(app.call_live(), "the card keeps ringing");
    }

    #[test]
    fn a_ringing_video_call_is_answered_with_video_or_voice_only() {
        let mut app = app();
        apply_flags(&mut app, Some("call-video-incoming"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        app.window_focused = true;
        ctx.enable_accesskit();
        let shown = labels(&mut app, &ctx);
        for expected in ["Decline", "Accept with voice only", "Accept with video"] {
            assert!(
                shown.contains(&expected.to_owned()),
                "{expected} is on the card: {shown:?}"
            );
        }
    }

    #[test]
    fn an_answered_call_opens_its_window_and_the_end_closes_it() {
        let (mut app, ctx) = on_a_call();
        ctx.enable_accesskit();
        let shown = labels(&mut app, &ctx);
        assert!(app.call_in_window());
        assert!(view(&app).is_some(), "the call window shows the call");
        for expected in ["Mute", "Start video", "Speaker and devices", "Hang up"] {
            assert!(
                shown.contains(&expected.to_owned()),
                "{expected} is in the call window: {shown:?}"
            );
        }
        for gone in SURFACE {
            assert!(
                !shown.contains(&gone.to_owned()),
                "{gone} belonged to the full-screen surface: {shown:?}"
            );
        }
        // The peer hangs up: the window says so for its farewell, and goes with the call.
        let call = app.call.as_mut().expect("a call is up");
        call.phase = CallPhase::Ended;
        call.outcome = Some(crate::calls::CallOutcome::Answered);
        frame_with(&mut app, &ctx, Vec::new());
        assert_eq!(
            view(&app).map(|view| view.call.phase),
            Some(CallPhase::Ended)
        );
        app.call = None;
        frame_with(&mut app, &ctx, Vec::new());
        assert!(view(&app).is_none(), "the call window closes");
    }

    #[test]
    fn a_placed_call_opens_its_window_at_once() {
        let mut app = app();
        apply_flags(&mut app, Some("call-outgoing"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        frame_with(&mut app, &ctx, Vec::new());
        assert!(app.call_in_window());
        let view = view(&app).expect("the call window is open");
        assert_eq!(view.peer, app.call_name());
    }

    #[test]
    fn closing_the_call_window_hangs_up() {
        let (mut app, ctx) = on_a_call();
        frame_with(&mut app, &ctx, Vec::new());
        crate::ui::call::close_window(&mut app.call_window.lock().unwrap());
        frame_with(&mut app, &ctx, Vec::new());
        assert!(app.call.is_none(), "the call goes with its window");
        assert!(view(&app).is_none());
    }

    #[test]
    fn a_video_call_shows_their_picture_and_ours_in_the_corner() {
        let mut app = app();
        apply_flags(&mut app, Some("call-video"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        ctx.enable_accesskit();
        let shown = labels(&mut app, &ctx);
        let window = app.call_window.lock().unwrap();
        assert!(window.frames.remote.is_some() && window.frames.local.is_some());
        assert!(
            window.textures.remote.is_some(),
            "the other side's picture is drawn"
        );
        assert!(window.textures.local.is_some(), "and our own camera's");
        drop(window);
        for expected in ["Turn the camera off", "Hang up"] {
            assert!(
                shown.contains(&expected.to_owned()),
                "{expected} is in the call window: {shown:?}"
            );
        }
        for gone in SURFACE {
            assert!(!shown.contains(&gone.to_owned()), "{gone}: {shown:?}");
        }
    }

    #[test]
    fn the_farewell_offers_no_action_for_a_call_that_is_over() {
        let (mut app, ctx) = on_a_call();
        ctx.enable_accesskit();
        let call = app.call.as_mut().expect("a call is up");
        call.phase = CallPhase::Ended;
        call.outcome = Some(crate::calls::CallOutcome::Answered);
        let shown = labelled(&mut app, &ctx);
        for tip in ["Mute", "Hang up"] {
            let control = shown.iter().find(|(label, _)| label == tip);
            assert!(
                matches!(control, Some((_, true))),
                "{tip} is disabled once the call is over: {shown:?}"
            );
        }
    }

    /// A group's call rings under the group's name and says who started it, and once up it has a
    /// tile for everyone on its roster, saying who has not joined. A voice call in a group offers
    /// no camera: WhatsApp takes video only in a group call that began as one.
    #[test]
    fn a_group_call_names_its_group_who_rang_and_who_is_on_it() {
        let mut ringing = app();
        apply_flags(&mut ringing, Some("call-group"));
        assert_eq!(ringing.call_name(), "Rust Berlin", "named by its group");
        let caller = ringing.call_caller_name();
        assert_eq!(caller.as_deref(), Some("Jonas"));
        let call = ringing.call.clone().unwrap();
        assert_eq!(
            crate::ui::call::incoming_text(ringing.locale, &call, caller.as_deref()),
            "Group voice call from Jonas"
        );

        let mut running = app();
        apply_flags(&mut running, Some("call-group-active"));
        let people: Vec<(String, bool)> = running
            .call_people()
            .into_iter()
            .map(|person| (person.name, person.joined))
            .collect();
        assert_eq!(
            people,
            [
                ("Jonas".to_owned(), true),
                ("Mira".to_owned(), true),
                ("Tom".to_owned(), true),
                ("Ada Lovelace".to_owned(), true),
                ("Grace Hopper".to_owned(), false),
            ]
        );
        let ctx = egui::Context::default();
        running.attach(&ctx);
        ctx.enable_accesskit();
        let shown = labels(&mut running, &ctx);
        for expected in ["Mute", "Speaker and devices", "Hang up"] {
            assert!(
                shown.contains(&expected.to_owned()),
                "{expected} is in the call window: {shown:?}"
            );
        }
        assert!(
            !shown.contains(&"Start video".to_owned()),
            "a group voice call offers no camera: {shown:?}"
        );

        // A locked group's call names nobody on it.
        let group = running.call.as_ref().unwrap().chat.clone();
        for chat in running.chats.iter_mut().filter(|chat| chat.id == group) {
            chat.locked = true;
        }
        running.settings.set_chat_lock_code(Some("test-code"));
        assert!(running.call_people().is_empty());
        assert_eq!(
            running.call_self().map(|me| me.name).as_deref(),
            Some("You"),
            "our own tile is ours to name"
        );
        assert_eq!(running.call_caller_name(), None);
    }
}

/// The call surface's previews: what they hand it, and the picture they hand it with.
#[cfg(test)]
mod call_preview_tests {
    use super::tests::app;
    use super::*;

    #[test]
    fn the_call_previews_hand_the_surface_a_live_call() {
        let mut screen = app();
        call_sample(&mut screen, true, false);
        let incoming = screen.call.clone().expect("a call is on screen");
        assert_eq!(incoming.phase, CallPhase::Incoming);
        assert_eq!(incoming.direction, CallDirection::Incoming);
        assert!(incoming.phase.is_live(), "a ringing call is still a call");
        assert!(
            !incoming.video,
            "the ringing preview is the voice one, so the two do not read alike"
        );

        let mut screen = app();
        call_sample(&mut screen, false, true);
        let live = screen.call.clone().expect("a call is on screen");
        assert_eq!(live.phase, CallPhase::Active);
        assert_eq!(live.direction, CallDirection::Outgoing);
        assert!(
            live.started.is_some(),
            "the duration has something to count from"
        );
        assert!(live.remote_video && live.camera_on);
        assert!(
            screen.call_remote_frame.is_some() && screen.call_local_frame.is_some(),
            "a video preview has both pictures"
        );
        assert_eq!(
            screen
                .call_remote_frame
                .as_ref()
                .map(|frame| frame.resolution()),
            Some([540, 720]),
            "the peer's picture keeps the shape a portrait phone sends"
        );
    }
}

/// The navigation rail beside the chat list, and the Calls tab beside the
/// open chat.
#[cfg(test)]
mod rail_tests {
    use super::tests::app;
    use super::*;
    use crate::model::{Action, Page};
    use crate::ui::focus::{self, Stop};
    use crate::ui::rail::{self, Destination};

    /// One frame at `width` by 780 points, with the layout records of the
    /// last one cleared, so a part not drawn leaves none.
    fn frame(app: &mut App, ctx: &egui::Context, width: f32, events: Vec<egui::Event>) {
        frame_at(app, ctx, egui::vec2(width, 780.0), events);
    }

    /// One frame at `size`, as [`frame`]; returns the text it painted.
    fn frame_at(
        app: &mut App,
        ctx: &egui::Context,
        size: egui::Vec2,
        events: Vec<egui::Event>,
    ) -> Vec<String> {
        ctx.data_mut(|data| {
            data.remove::<egui::Rect>(rail::rect_id());
            data.remove::<egui::Rect>(crate::ui::chats::header_row_id());
            data.remove::<egui::Rect>(crate::ui::conversation::header_row_id());
            for chat in &app.chats {
                data.remove::<egui::Rect>(crate::ui::chats::compact_chat_id(&chat.id));
            }
        });
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                events,
                ..Default::default()
            },
            |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            },
        );
        output.textures_delta.clear();
        fn texts(shape: &egui::Shape, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(text) => out.push(text.galley.text().to_owned()),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| texts(shape, out)),
                _ => {}
            }
        }
        let mut drawn = Vec::new();
        for clipped in &output.shapes {
            texts(&clipped.shape, &mut drawn);
        }
        drawn
    }

    /// The demo on `page`, laid out wide, in the macOS chrome when `macos`.
    fn open(page: &str, macos: bool) -> (App, egui::Context) {
        open_layout(page, macos, true)
    }

    /// As [`open`], with the rail when `rail`, else the list's own header.
    fn open_layout(page: &str, macos: bool, rail: bool) -> (App, egui::Context) {
        let mut app = app();
        app.settings.rail_layout = rail;
        apply_flags(&mut app, Some(page));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        if macos {
            crate::theme::preview_macos(&ctx);
        }
        for _ in 0..3 {
            frame(&mut app, &ctx, 1180.0, Vec::new());
        }
        (app, ctx)
    }

    fn recorded(ctx: &egui::Context, id: egui::Id) -> Option<egui::Rect> {
        ctx.data(|data| data.get_temp::<egui::Rect>(id))
    }

    fn rail_rect(ctx: &egui::Context) -> Option<egui::Rect> {
        recorded(ctx, rail::rect_id())
    }

    fn list_header(ctx: &egui::Context) -> Option<egui::Rect> {
        recorded(ctx, crate::ui::chats::header_row_id())
    }

    fn conversation_header(ctx: &egui::Context) -> Option<egui::Rect> {
        recorded(ctx, crate::ui::conversation::header_row_id())
    }

    /// Where the control registered for `stop` was drawn this frame.
    fn stop_rect(ctx: &egui::Context, stop: Stop) -> Option<egui::Rect> {
        focus::stops(ctx)
            .into_iter()
            .find(|(known, _)| *known == stop)
            .and_then(|(_, id)| ctx.read_response(id))
            .map(|response| response.rect)
    }

    fn destination_rect(ctx: &egui::Context, destination: Destination) -> egui::Rect {
        ctx.read_response(rail::destination_id(destination))
            .expect("the rail draws every destination")
            .rect
    }

    fn click(app: &mut App, ctx: &egui::Context, width: f32, pos: egui::Pos2) {
        frame(app, ctx, width, vec![egui::Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                app,
                ctx,
                width,
                vec![egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                }],
            );
        }
        frame(app, ctx, width, Vec::new());
    }

    /// Ctrl+Shift (Cmd+Shift on macOS) and the digit at `physical`, which
    /// the layout reports as `key` with Shift held.
    fn shifted(key: egui::Key, physical: egui::Key) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: Some(physical),
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        }
    }

    fn escape() -> egui::Event {
        egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    /// The chat header gives the name all the room before its buttons, and the
    /// name never runs under them.
    #[test]
    fn the_chat_header_draws_a_name_whole_when_it_fits() {
        for (width, whole) in [(547.0, true), (420.0, true), (330.0, false)] {
            let (mut app, ctx) = open("chat", false);
            let open_chat = app.open_chat.clone().expect("a chat is open");
            app.chats
                .iter_mut()
                .find(|chat| chat.id == open_chat)
                .unwrap()
                .name = "Carmem Miranda".into();
            app.contacts.remove(&open_chat);
            frame(&mut app, &ctx, width, Vec::new());
            let output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(width, 780.0),
                    )),
                    ..Default::default()
                },
                |ui| app.frame_ui(ui),
            );
            let header = conversation_header(&ctx).expect("the header is drawn");
            let (right, elided) = output
                .shapes
                .iter()
                .find_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text)
                        if text.galley.text() == "Carmem Miranda"
                            && header.contains(text.pos + egui::vec2(1.0, 1.0)) =>
                    {
                        Some((text.pos.x + text.galley.size().x, text.galley.elided))
                    }
                    _ => None,
                })
                .expect("the name is drawn");
            let search = stop_rect(&ctx, Stop::ChatSearch).expect("Search is drawn");
            // The two call buttons stand between the name and Search or after it.
            assert!(right <= search.left(), "{width}: {right} under {search:?}");
            assert_eq!(!elided, whole, "{width}: ends at {right} of {search:?}");
        }
    }

    /// The rail stands at the window's left edge beside the list, with Chats,
    /// Calls and Starred at its top and Settings and our avatar at its foot;
    /// with the list hidden, the chats' avatars fill it between the two. On
    /// macOS it starts below the traffic lights.
    #[test]
    fn the_rail_carries_the_destinations_with_the_list_shown_or_hidden() {
        for macos in [false, true] {
            let (app, ctx) = open("chat", macos);
            let rail = rail_rect(&ctx).expect("the rail is drawn");
            assert!(rail.left() < 1.0, "{macos}: at the left edge: {rail:?}");
            assert!(
                (rail.width() - crate::ui::chats::compact_width(&ctx, true)).abs() < 1.0,
                "{macos}: as wide as the collapsed list was: {rail:?}"
            );
            let header = list_header(&ctx).expect("the list is drawn");
            assert!(
                header.left() >= rail.right(),
                "{macos}: the list is beside it"
            );
            let top = [Destination::Chats, Destination::Calls, Destination::Starred]
                .map(|destination| destination_rect(&ctx, destination));
            let settings = destination_rect(&ctx, Destination::Settings);
            let shown_settings = settings;
            let me = stop_rect(&ctx, Stop::Profile).expect("our avatar is drawn");
            for rect in top.iter().chain([&settings, &me]) {
                assert!(rail.contains_rect(*rect), "{macos}: {rect:?} in {rail:?}");
            }
            assert!(top[0].bottom() <= top[1].top() && top[1].bottom() <= top[2].top());
            assert!(
                (me.top() - settings.bottom() - 8.0).abs() < 0.5
                    && (rail.bottom() - me.bottom() - 8.0).abs() < 0.5,
                "{macos}: Settings, our avatar and the edge 8 points apart: {settings:?} {me:?}"
            );
            assert_eq!(settings.size(), egui::vec2(36.0, 36.0));
            assert_eq!(me.size(), egui::vec2(32.0, 32.0));
            if macos {
                assert!(
                    top[0].top() >= 36.0 && top[0].top() < 60.0,
                    "just below the traffic lights: {:?}",
                    top[0]
                );
                // The lights reach over the list header, whose title makes
                // way for them.
                assert!(header.left() + 14.0 + crate::ui::rail::lights_overhang(&ctx) >= 84.0);
            } else {
                // Chats sits level with the list header's title row.
                assert!((top[0].center().y - header.center().y).abs() < 3.0);
            }
            assert!(Destination::Chats.lit(&app));
            // Beside the list the rail does not repeat its chats.
            let first = app.visible_chats()[0].id.clone();
            assert!(
                recorded(&ctx, crate::ui::chats::compact_chat_id(&first)).is_none(),
                "{macos}: no avatars in the rail beside the list"
            );

            let (app, ctx) = open("rail", macos);
            let rail = rail_rect(&ctx).expect("the rail is drawn with the list hidden");
            assert!(list_header(&ctx).is_none(), "{macos}: the list is hidden");
            let chats = destination_rect(&ctx, Destination::Chats);
            let starred = destination_rect(&ctx, Destination::Starred);
            let settings = destination_rect(&ctx, Destination::Settings);
            let show = stop_rect(&ctx, Stop::Sidebar).expect("Show the chat list");
            assert!(rail.contains_rect(show) && show.top() >= starred.bottom());
            // Nothing the list's toggle leaves in place moves.
            assert_eq!(chats, top[0], "{macos}: Chats stays put");
            assert_eq!(starred, top[2], "{macos}: Starred stays put");
            assert_eq!(settings, shown_settings, "{macos}: Settings stays put");
            let first = app.visible_chats()[0].id.clone();
            let avatar = recorded(&ctx, crate::ui::chats::compact_chat_id(&first))
                .expect("the chats' avatars fill the rail");
            assert!(
                rail.contains_rect(avatar),
                "{macos}: {avatar:?} in {rail:?}"
            );
            assert!(
                avatar.top() >= starred.bottom() && avatar.bottom() <= settings.top(),
                "{macos}: between the destinations and Settings: {avatar:?}"
            );
            // Under Show the chat list, which takes a cell of its own.
            assert!(avatar.top() >= show.bottom());
            if crate::theme::macos_chrome(&ctx) {
                // Over the rail alone the lights get a strip of their own,
                // and the rail and the open chat's header start under it.
                assert!(crate::ui::macos_title_strip(&app, &ctx));
                let strip = crate::ui::title_strip_height(&ctx);
                assert_eq!(strip, 32.0);
                assert_eq!(rail.top(), strip, "the rail starts under the strip");
                let header = recorded(&ctx, crate::ui::conversation::header_rect_id())
                    .expect("the open chat's header");
                assert!(header.top() >= strip, "{header:?} starts under the strip");
                // Nothing interactive under the lights, centred in the strip.
                let lights = egui::Rect::from_min_max(
                    egui::pos2(0.0, strip / 2.0 - 9.0),
                    egui::pos2(84.0, strip / 2.0 + 9.0),
                );
                for (stop, id) in focus::stops(&ctx) {
                    let response = ctx.read_response(id).unwrap();
                    assert!(
                        !response.rect.intersects(lights),
                        "{stop:?} at {:?} is under the traffic lights",
                        response.rect
                    );
                }
            }
        }
    }

    /// With the list shown, the lights sit in its header's row and there is
    /// no strip; in full screen there are no lights and no strip either.
    #[test]
    fn the_macos_title_strip_appears_only_over_the_rail_alone() {
        let (app, ctx) = open("chat", true);
        assert!(!crate::ui::macos_title_strip(&app, &ctx));
        assert_eq!(rail_rect(&ctx).unwrap().top(), 0.0);
        // Over the rail alone there is a strip on macOS, and only there.
        let (app, ctx) = open("rail", false);
        let mac = crate::theme::macos_chrome(&ctx);
        assert_eq!(crate::ui::macos_title_strip(&app, &ctx), mac);
        let strip = if mac {
            crate::ui::title_strip_height(&ctx)
        } else {
            0.0
        };
        assert_eq!(rail_rect(&ctx).unwrap().top(), strip);
        // Whole points of room around the 14-point buttons at any zoom.
        for zoom in [0.8_f32, 1.0, 1.1, 1.25, 1.5, 2.0] {
            for bar in [32.0, crate::theme::TOP_BAR_HEIGHT] {
                let height = crate::ui::appkit_bar_height(bar, zoom);
                let room = (height * zoom - 14.0) / 2.0;
                assert!(
                    (room - room.round()).abs() < 1e-3,
                    "{bar} at {zoom}: {room}"
                );
                assert!((height - bar).abs() * zoom <= 1.0 + 1e-3);
            }
        }
    }

    #[test]
    fn the_macos_title_strip_preserves_the_forks_classic_layout() {
        for page in ["chat", "rail"] {
            let (app, ctx) = open_layout(page, true, false);
            assert!(!crate::ui::macos_title_strip(&app, &ctx));
        }
    }

    /// At the minimum window height, Tab and Shift+Tab reveal every rail
    /// control, including the bottom group, without crossing the title bar.
    #[test]
    fn tab_reveals_every_rail_control_in_a_short_window() {
        for macos in [false, true] {
            for page in ["chat", "rail"] {
                for reverse in [false, true] {
                    let (mut app, ctx) = open(page, macos);
                    let size = egui::vec2(1180.0, 300.0);
                    for _ in 0..3 {
                        frame_at(&mut app, &ctx, size, Vec::new());
                    }
                    let mut expected = vec![
                        Stop::Chats,
                        Stop::Calls,
                        Stop::Updates,
                        Stop::Starred,
                        Stop::Archived,
                        Stop::Locked,
                        Stop::Settings,
                        Stop::Profile,
                    ];
                    if page == "rail" {
                        expected.push(Stop::Sidebar);
                    }
                    for stop in &expected {
                        assert!(stop_rect(&ctx, *stop).is_some(), "{stop:?} is offered");
                    }
                    ctx.memory_mut(|memory| {
                        memory.request_focus(rail::destination_id(Destination::Chats));
                    });
                    let mut reached = std::collections::BTreeSet::new();
                    for _ in 0..40 {
                        frame_at(
                            &mut app,
                            &ctx,
                            size,
                            vec![egui::Event::Key {
                                key: egui::Key::Tab,
                                physical_key: None,
                                pressed: true,
                                repeat: false,
                                modifiers: if reverse {
                                    egui::Modifiers::SHIFT
                                } else {
                                    egui::Modifiers::NONE
                                },
                            }],
                        );
                        for _ in 0..3 {
                            frame_at(&mut app, &ctx, size, Vec::new());
                        }
                        let focused = ctx.memory(|memory| memory.focused());
                        let Some((stop, id)) = focus::stops(&ctx)
                            .into_iter()
                            .find(|(stop, id)| Some(*id) == focused && expected.contains(stop))
                        else {
                            continue;
                        };
                        let response = ctx.read_response(id).unwrap();
                        let mut viewport = rail_rect(&ctx).unwrap();
                        if crate::theme::traffic_light_inset(&ctx) > 0.0 {
                            // Under the lights, whether they sit over the
                            // rail or in the strip above it.
                            viewport.min.y = viewport
                                .min
                                .y
                                .max(crate::theme::TOP_BAR_HEIGHT / 2.0 + 12.0);
                        }
                        assert_eq!(
                            response.interact_rect, response.rect,
                            "{page}, macOS={macos}, reverse={reverse}: {stop:?} is fully visible"
                        );
                        assert!(
                            viewport.contains_rect(response.rect),
                            "{stop:?} stays in the rail below the title bar"
                        );
                        reached.insert(stop);
                    }
                    assert_eq!(reached, expected.into_iter().collect());
                }
            }
        }
    }

    /// Wheel scrolling reaches the account button at the minimum height;
    /// growing the window restores the usual top and bottom positions.
    #[test]
    fn a_short_rail_scrolls_and_resets_when_the_window_grows() {
        for macos in [false, true] {
            for page in ["chat", "rail"] {
                let (mut app, ctx) = open(page, macos);
                let chats = destination_rect(&ctx, Destination::Chats);
                let profile = stop_rect(&ctx, Stop::Profile).unwrap();
                let size = egui::vec2(1180.0, 300.0);
                for _ in 0..3 {
                    frame_at(&mut app, &ctx, size, Vec::new());
                }
                assert!(stop_rect(&ctx, Stop::Profile).unwrap().bottom() > size.y);
                let pointer = destination_rect(&ctx, Destination::Calls).center();
                frame_at(
                    &mut app,
                    &ctx,
                    size,
                    vec![
                        egui::Event::PointerMoved(pointer),
                        egui::Event::MouseWheel {
                            unit: egui::MouseWheelUnit::Point,
                            delta: egui::vec2(0.0, -600.0),
                            modifiers: egui::Modifiers::NONE,
                            phase: egui::TouchPhase::Move,
                            source: egui::MouseWheelSource::Unknown,
                        },
                    ],
                );
                for _ in 0..30 {
                    frame_at(&mut app, &ctx, size, Vec::new());
                }
                let id = focus::control(&ctx, Stop::Profile).unwrap();
                let response = ctx.read_response(id).unwrap();
                assert_eq!(
                    response.interact_rect, response.rect,
                    "{page}, macOS={macos}: the account button is fully visible after scrolling"
                );
                assert!(rail_rect(&ctx).unwrap().contains_rect(response.rect));
                for _ in 0..3 {
                    frame(&mut app, &ctx, 1180.0, Vec::new());
                }
                assert_eq!(destination_rect(&ctx, Destination::Chats), chats);
                assert_eq!(stop_rect(&ctx, Stop::Profile), Some(profile));
            }
        }
    }

    /// The Calls page's chips, All and Missed, are the chat list's own,
    /// under its search field and in its Tab order. Missed keeps only calls
    /// to us nobody took, a group's included; a search looks among them,
    /// and the choice is kept with the account.
    #[test]
    fn the_calls_chips_pick_missed_calls_and_combine_with_search() {
        use crate::model::CallFilter;
        use crate::ui::calls;
        let (mut app, ctx) = open("calls", false);
        let chip = |ctx: &egui::Context, filter| {
            recorded(ctx, calls::filter_chip_id(filter)).expect("the chip is drawn")
        };
        let (all, missed) = (chip(&ctx, CallFilter::All), chip(&ctx, CallFilter::Missed));
        let search = stop_rect(&ctx, Stop::Search).expect("the search field");
        assert!(all.top() >= search.bottom() && all.right() <= missed.left());
        assert_eq!(all.height(), 28.0, "the chat list's chip");
        assert_eq!(stop_rect(&ctx, Stop::All), Some(all));
        assert_eq!(stop_rect(&ctx, Stop::Missed), Some(missed));
        let rows: Vec<(Message, bool)> = calls::rows(&app.call_log)
            .into_iter()
            .map(|row| {
                let missed = calls::Entry::of(row[0]).unwrap().missed();
                (row[0].clone(), missed)
            })
            .collect();
        assert!(rows.iter().filter(|(_, missed)| *missed).count() >= 2);
        assert!(
            rows.iter().any(|(call, missed)| *missed
                && matches!(call.content, Content::Call { group: true, .. })),
            "a missed group call"
        );
        let drawn = |ctx: &egui::Context| -> Vec<String> {
            rows.iter()
                .filter(|(call, _)| {
                    ctx.read_response(calls::row_id(&call.chat, &call.id))
                        .is_some()
                })
                .map(|(call, _)| call.id.clone())
                .collect()
        };
        let ids = |keep: &dyn Fn(&Message, bool) -> bool| -> Vec<String> {
            rows.iter()
                .filter(|(call, missed)| keep(call, *missed))
                .map(|(call, _)| call.id.clone())
                .collect()
        };
        assert_eq!(drawn(&ctx), ids(&|_, _| true), "All lists every row");

        click(&mut app, &ctx, 1180.0, missed.center());
        // A response can come from the pass before the last.
        frame(&mut app, &ctx, 1180.0, Vec::new());
        assert_eq!(app.call_filter, CallFilter::Missed);
        assert_eq!(
            app.account().settings.call_filter.as_deref(),
            Some("missed")
        );
        assert_eq!(drawn(&ctx), ids(&|_, missed| missed), "only missed calls");

        // A search looks among the missed calls only.
        let ada = SAMPLES[0].id;
        app.calls_search = app.display_name(ada);
        frame(&mut app, &ctx, 1180.0, Vec::new());
        frame(&mut app, &ctx, 1180.0, Vec::new());
        assert_eq!(
            drawn(&ctx),
            ids(&|call, missed| missed && call.chat == ada),
            "Ada's missed calls"
        );
        let grace = SAMPLES[2].id;
        app.calls_search = app.display_name(grace);
        frame(&mut app, &ctx, 1180.0, Vec::new());
        frame(&mut app, &ctx, 1180.0, Vec::new());
        let texts = frame_at(&mut app, &ctx, egui::vec2(1180.0, 780.0), Vec::new());
        assert!(drawn(&ctx).is_empty(), "Grace has no missed call");
        assert!(texts.iter().any(|text| text == "No matching calls"));
        // The chips stay while searching: All brings Grace's call back.
        let missed = chip(&ctx, CallFilter::Missed);
        click(&mut app, &ctx, 1180.0, missed.center());
        assert_eq!(app.call_filter, CallFilter::All, "a second click is All");
        assert_eq!(app.account().settings.call_filter, None);
        frame(&mut app, &ctx, 1180.0, Vec::new());
        assert_eq!(drawn(&ctx), ids(&|call, _| call.chat == grace));
    }

    /// Missed with no missed call says so, and points back to All.
    #[test]
    fn missed_with_no_missed_calls_says_so() {
        use crate::model::CallFilter;
        use crate::ui::calls;
        let (mut app, ctx) = open("calls-missed-none", false);
        assert_eq!(app.call_filter, CallFilter::Missed);
        assert!(!app.call_log.is_empty(), "other calls remain");
        let texts = frame_at(&mut app, &ctx, egui::vec2(1180.0, 780.0), Vec::new());
        assert!(
            texts.iter().any(|text| text == "No missed calls"),
            "{texts:?}"
        );
        assert!(
            texts
                .iter()
                .any(|text| text == "Choose All to see every call."),
            "{texts:?}"
        );
        assert!(
            app.call_log.iter().all(|call| ctx
                .read_response(calls::row_id(&call.chat, &call.id))
                .is_none()),
            "no rows"
        );
        let (app, ctx) = open("calls-missed", false);
        assert_eq!(app.call_filter, CallFilter::Missed);
        assert!(recorded(&ctx, calls::filter_chip_id(CallFilter::Missed)).is_some());
    }

    /// Archived sits in the rail's bottom group, lit while the archive fills
    /// the list column, and Chats leads back; the chip row has no Archived.
    #[test]
    fn the_archive_opens_from_the_rail_into_the_list() {
        let (mut app, ctx) = open("chat", false);
        assert!(
            Destination::Archived.offered(&app),
            "the demo archives chats"
        );
        let archived = destination_rect(&ctx, Destination::Archived);
        let settings = destination_rect(&ctx, Destination::Settings);
        let rail = rail_rect(&ctx).unwrap();
        assert!(rail.contains_rect(archived) && archived.bottom() <= settings.top());
        assert!(
            ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::unique("archived-chip")))
                .is_none(),
            "no Archived chip"
        );
        click(&mut app, &ctx, 1180.0, archived.center());
        assert!(app.show_archived && Destination::Archived.lit(&app));
        assert!(!Destination::Chats.lit(&app));
        assert!(
            list_header(&ctx).is_some(),
            "the archive is in the list column"
        );
        let chats = destination_rect(&ctx, Destination::Chats);
        click(&mut app, &ctx, 1180.0, chats.center());
        assert!(!app.show_archived && Destination::Chats.lit(&app));
    }

    /// The rail is one shade darker than the list in every palette, light,
    /// dark and the Messages theme's.
    #[test]
    fn the_rail_is_a_shade_darker_than_the_list() {
        let luma = |color: egui::Color32| {
            u32::from(color.r()) + u32::from(color.g()) + u32::from(color.b())
        };
        for palette in [
            crate::theme::Palette::light(),
            crate::theme::Palette::dark(),
        ] {
            assert!(luma(palette.rail()) < luma(palette.panel));
            assert!(palette.rail().a() >= palette.panel.a());
        }
    }

    /// The list header keeps only New chat and Hide the chat list beside its
    /// title; the starred messages' header has only Back and its title, and
    /// the Calls tab's New call and Clear call history.
    #[test]
    fn the_list_header_has_only_its_own_buttons() {
        let in_header = |ctx: &egui::Context| {
            let header = list_header(ctx).expect("the list header is drawn");
            focus::stops(ctx)
                .into_iter()
                .filter(|(_, id)| {
                    ctx.read_response(*id)
                        .is_some_and(|response| header.intersects(response.rect))
                })
                .map(|(stop, _)| stop)
                .collect::<Vec<_>>()
        };
        for macos in [false, true] {
            let (_app, ctx) = open("chat", macos);
            assert_eq!(in_header(&ctx), [Stop::NewChat, Stop::Sidebar], "{macos}");
            let (_app, ctx) = open("starred", macos);
            assert_eq!(in_header(&ctx), [Stop::Back], "{macos}");
            let (_app, ctx) = open("calls", macos);
            assert_eq!(
                in_header(&ctx),
                [Stop::ClearCallLog, Stop::NewChat],
                "{macos}: Calls controls"
            );
        }
    }

    /// The Chats button's menu, opened with the mouse or the keyboard, marks
    /// the list's chats read. The button itself still only goes to Chats.
    #[test]
    fn the_chats_buttons_menu_marks_every_chat_read() {
        for keyboard in [false, true] {
            let (mut app, ctx) = open("chat", false);
            assert!(app.chats_to_mark_read().next().is_some());
            let button = destination_rect(&ctx, Destination::Chats).center();
            click(&mut app, &ctx, 1180.0, button);
            assert!(app.chats_to_mark_read().next().is_some());
            let key = |key, modifiers| egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            };
            if keyboard {
                ctx.memory_mut(|memory| {
                    memory.request_focus(rail::destination_id(Destination::Chats));
                });
                frame(&mut app, &ctx, 1180.0, Vec::new());
                let open = key(egui::Key::F10, egui::Modifiers::SHIFT);
                frame(&mut app, &ctx, 1180.0, vec![open]);
            } else {
                frame(
                    &mut app,
                    &ctx,
                    1180.0,
                    vec![egui::Event::PointerMoved(button)],
                );
                for pressed in [true, false] {
                    let event = egui::Event::PointerButton {
                        pos: button,
                        button: egui::PointerButton::Secondary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    };
                    frame(&mut app, &ctx, 1180.0, vec![event]);
                }
            }
            frame(&mut app, &ctx, 1180.0, Vec::new());
            let down = key(egui::Key::ArrowDown, egui::Modifiers::NONE);
            if !keyboard {
                frame(&mut app, &ctx, 1180.0, vec![down]);
            }
            let enter = key(egui::Key::Enter, egui::Modifiers::NONE);
            frame(&mut app, &ctx, 1180.0, vec![enter]);
            frame(&mut app, &ctx, 1180.0, Vec::new());
            assert!(app.chats_to_mark_read().next().is_none(), "{keyboard}");
        }
    }

    /// Opening Calls keeps the open chat beside the history; picking a row
    /// opens that row's chat there, still on Calls. With no chat open the
    /// pane offers to start a call.
    #[test]
    fn the_calls_tab_keeps_the_open_chat_beside_its_history() {
        let (mut app, ctx) = open("chat", false);
        let chat = app.open_chat.clone().expect("a chat is open to start");
        let calls = destination_rect(&ctx, Destination::Calls);
        click(&mut app, &ctx, 1180.0, calls.center());
        assert_eq!(app.page, Page::Calls);
        assert!(Destination::Calls.lit(&app) && !Destination::Chats.lit(&app));
        assert_eq!(app.open_chat.as_deref(), Some(chat.as_str()));
        assert!(
            conversation_header(&ctx).is_some(),
            "the chat stays on the right"
        );
        assert!(list_header(&ctx).is_some(), "the history is on the left");

        let (mut app, ctx) = open("calls-chat", false);
        let opened = app.open_chat.clone().unwrap();
        assert!(conversation_header(&ctx).is_some());
        let other = app
            .call_log
            .iter()
            .find(|call| call.chat != opened)
            .cloned()
            .expect("a call with someone else");
        let row = ctx
            .read_response(crate::ui::calls::row_id(&other.chat, &other.id))
            .expect("the row is drawn")
            .rect;
        click(
            &mut app,
            &ctx,
            1180.0,
            row.left_center() + egui::vec2(40.0, 0.0),
        );
        assert_eq!(app.page, Page::Calls, "picking a call stays on Calls");
        assert_eq!(app.open_chat.as_deref(), Some(other.chat.as_str()));
        assert!(app.call_picked());
        assert!(conversation_header(&ctx).is_some());

        let (app, ctx) = open("calls-info", false);
        assert_eq!(app.page, Page::Calls);
        assert!(app.call_picked() && conversation_header(&ctx).is_some());

        let (_app, ctx) = open("calls", false);
        assert!(
            conversation_header(&ctx).is_none(),
            "no chat: the start pane"
        );
    }

    /// Calls and Starred are left through Chats or Escape, and Ctrl+Shift+1
    /// and Ctrl+Shift+2 lead to Chats and Calls from anywhere.
    #[test]
    fn escape_and_the_shortcuts_return_to_the_chats() {
        let (mut app, ctx) = open("calls-chat", false);
        let chat = app.open_chat.clone().unwrap();
        frame(&mut app, &ctx, 1180.0, vec![escape()]);
        frame(&mut app, &ctx, 1180.0, Vec::new());
        assert_eq!(app.page, Page::Calls, "Escape while typing leaves nothing");
        ctx.memory_mut(|memory| memory.surrender_focus(egui::Id::unique("composer-text")));
        frame(&mut app, &ctx, 1180.0, vec![escape()]);
        frame(&mut app, &ctx, 1180.0, Vec::new());
        assert_eq!(app.page, Page::Chats);
        assert_eq!(
            app.open_chat.as_deref(),
            Some(chat.as_str()),
            "the chat stays open"
        );

        frame(
            &mut app,
            &ctx,
            1180.0,
            vec![shifted(egui::Key::Num2, egui::Key::Num2)],
        );
        frame(&mut app, &ctx, 1180.0, Vec::new());
        assert_eq!(app.page, Page::Calls);
        frame(
            &mut app,
            &ctx,
            1180.0,
            vec![shifted(egui::Key::Exclamationmark, egui::Key::Num1)],
        );
        frame(&mut app, &ctx, 1180.0, Vec::new());
        assert_eq!(app.page, Page::Chats);
        assert_eq!(app.open_chat.as_deref(), Some(chat.as_str()));

        let starred = destination_rect(&ctx, Destination::Starred);
        click(&mut app, &ctx, 1180.0, starred.center());
        assert!(app.show_starred && Destination::Starred.lit(&app));
        click(&mut app, &ctx, 1180.0, starred.center());
        assert!(app.show_starred, "Starred is not a toggle");
        frame(&mut app, &ctx, 1180.0, vec![escape()]);
        frame(&mut app, &ctx, 1180.0, Vec::new());
        assert!(!app.show_starred && Destination::Chats.lit(&app));
        click(&mut app, &ctx, 1180.0, starred.center());
        assert!(app.show_starred);
        let chats = destination_rect(&ctx, Destination::Chats);
        click(&mut app, &ctx, 1180.0, chats.center());
        assert!(!app.show_starred && app.page == Page::Chats);
    }

    /// A narrow window keeps the rail beside the list, and the rail goes
    /// with the list when a picked call's chat slides over it; Escape
    /// brings the history back.
    #[test]
    fn a_narrow_window_hides_the_rail_with_the_list() {
        let (mut app, ctx) = open("calls", false);
        for _ in 0..30 {
            frame(&mut app, &ctx, 480.0, Vec::new());
        }
        let rail = rail_rect(&ctx).expect("the rail stands beside the history");
        let header = list_header(&ctx).expect("the history fills the window");
        assert!(rail.right() <= header.left());
        let call = app.call_log[0].clone();
        app.actions.push(Action::PickCall {
            chat: call.chat.clone(),
            message: call.id.clone(),
        });
        for _ in 0..30 {
            frame(&mut app, &ctx, 480.0, Vec::new());
        }
        assert!(conversation_header(&ctx).is_some(), "the chat slides over");
        assert!(rail_rect(&ctx).is_none() && list_header(&ctx).is_none());
        // Escape in the message field leaves the chat open.
        ctx.memory_mut(|memory| memory.stop_text_input());
        frame(&mut app, &ctx, 480.0, vec![escape()]);
        for _ in 0..30 {
            frame(&mut app, &ctx, 480.0, Vec::new());
        }
        assert_eq!(app.page, Page::Calls);
        assert!(app.open_chat.is_none());
        assert!(rail_rect(&ctx).is_some() && list_header(&ctx).is_some());
    }

    /// One frame like [`frame`], returning where `needle` was painted.
    fn find_text(
        app: &mut App,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
        needle: &str,
    ) -> Option<egui::Pos2> {
        fn walk(shape: &egui::Shape, needle: &str, found: &mut Option<egui::Pos2>) {
            match shape {
                egui::Shape::Text(text) if text.galley.text() == needle => {
                    *found = Some(text.visual_bounding_rect().center());
                }
                egui::Shape::Vec(shapes) => {
                    shapes.iter().for_each(|shape| walk(shape, needle, found))
                }
                _ => {}
            }
        }
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 780.0),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            },
        );
        output.textures_delta.clear();
        let mut found = None;
        for clipped in &output.shapes {
            walk(&clipped.shape, needle, &mut found);
        }
        found
    }

    fn secondary_click(app: &mut App, ctx: &egui::Context, pos: egui::Pos2) {
        frame(app, ctx, 1180.0, vec![egui::Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                app,
                ctx,
                1180.0,
                vec![egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Secondary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                }],
            );
        }
        frame(app, ctx, 1180.0, Vec::new());
    }

    /// The default layout keeps the buttons in the list's header, in this
    /// order from left to right, which is also the order of Tab.
    #[test]
    fn the_default_layout_is_the_header_on_top_of_the_list() {
        for macos in [false, true] {
            assert!(
                !crate::settings::Settings::default().rail_layout,
                "the header is the default"
            );
            let (mut app, ctx) = open_layout("chat", macos, false);
            app.chats[0].archived = true;
            frame(&mut app, &ctx, 1180.0, Vec::new());
            assert!(rail_rect(&ctx).is_none(), "{macos}: no rail");
            let header = list_header(&ctx).expect("the list header is drawn");
            let order = [
                Stop::HeaderProfile,
                Stop::Calls,
                Stop::Archived,
                Stop::Settings,
                Stop::Menu,
            ];
            let mut last = f32::MIN;
            for stop in order {
                let rect = stop_rect(&ctx, stop).unwrap_or_else(|| panic!("{macos}: {stop:?}"));
                assert!(
                    header.contains(rect.center()),
                    "{macos}: {stop:?} in the header"
                );
                assert!(
                    rect.left() > last,
                    "{macos}: {stop:?} is to the right of the last"
                );
                last = rect.left();
            }
            let tab: Vec<_> = focus::stops(&ctx)
                .into_iter()
                .map(|(stop, _)| stop)
                .filter(|stop| order.contains(stop))
                .collect();
            assert_eq!(tab, order, "{macos}: Tab follows the same order");
        }
    }

    /// A right click on the account's picture flips between the layouts, in
    /// both directions.
    #[test]
    fn a_right_click_on_the_avatar_switches_the_layout() {
        let (mut app, ctx) = open_layout("chat", false, false);
        let avatar = stop_rect(&ctx, Stop::HeaderProfile).expect("the avatar is in the header");
        secondary_click(&mut app, &ctx, avatar.center());
        assert!(app.settings.rail_layout, "the rail replaces the header");
        assert!(rail_rect(&ctx).is_some());
        let avatar = stop_rect(&ctx, Stop::Profile).expect("the avatar is on the rail");
        secondary_click(&mut app, &ctx, avatar.center());
        assert!(!app.settings.rail_layout, "and back to the header");
        assert!(rail_rect(&ctx).is_none());
        assert!(stop_rect(&ctx, Stop::HeaderProfile).is_some());
    }

    /// Settings turns accent while open, and the archive carries no badge.
    #[test]
    fn the_header_lights_settings_and_shows_no_archive_badge() {
        let (mut app, ctx) = open_layout("chat", false, false);
        app.chats[0].archived = true;
        app.chats[0].unread = 3;
        frame(&mut app, &ctx, 1180.0, Vec::new());
        let archived = stop_rect(&ctx, Stop::Archived).expect("Archived is offered");
        let badge = find_text(&mut app, &ctx, Vec::new(), "3");
        assert!(
            badge.is_none_or(|at| !archived.expand(8.0).contains(at)),
            "no count over the archive icon"
        );
        let settings = stop_rect(&ctx, Stop::Settings).unwrap();
        click(&mut app, &ctx, 1180.0, settings.center());
        assert_eq!(app.page, Page::Settings);
        assert_eq!(
            crate::ui::chats::settings_button_color(&app),
            app.palette.accent,
            "the gear is lit while open"
        );
        let settings = stop_rect(&ctx, Stop::Settings).unwrap();
        click(&mut app, &ctx, 1180.0, settings.center());
        assert_eq!(app.page, Page::Chats, "a second click closes it");
    }

    /// The menu's three items run their actions.
    #[test]
    fn the_menu_runs_starred_hide_and_new_chat() {
        for (item, check) in [
            ("Starred messages", 0),
            ("Hide the chat list (Ctrl+B)", 1),
            ("New chat", 2),
        ] {
            let (mut app, ctx) = open_layout("chat", false, false);
            let menu = stop_rect(&ctx, Stop::Menu).expect("the menu button");
            click(&mut app, &ctx, 1180.0, menu.center());
            let at = find_text(&mut app, &ctx, Vec::new(), item)
                .unwrap_or_else(|| panic!("the menu offers {item}"));
            click(&mut app, &ctx, 1180.0, at);
            match check {
                0 => assert!(app.show_starred, "starred messages open"),
                1 => assert!(!app.sidebar_visible, "the list hides"),
                _ => assert!(
                    matches!(app.dialog, Some(crate::model::Dialog::NewChat)),
                    "the new chat dialog opens"
                ),
            }
        }
    }

    /// Hiding the list leaves the compact avatars, as the fork had them.
    #[test]
    fn the_hidden_list_collapses_to_avatars_without_the_rail() {
        let (mut app, ctx) = open_layout("chat", false, false);
        app.sidebar_visible = false;
        frame(&mut app, &ctx, 1180.0, Vec::new());
        frame(&mut app, &ctx, 1180.0, Vec::new());
        assert!(rail_rect(&ctx).is_none());
        let show = stop_rect(&ctx, Stop::Sidebar).expect("Show the chat list");
        assert!(show.left() < 60.0);
        let second = app.chats[1].id.clone();
        assert!(
            recorded(&ctx, crate::ui::chats::compact_chat_id(&second)).is_some(),
            "the avatars stand in a column"
        );
    }

    /// Where chats are locked, the Locked chip ends the row of filters.
    #[test]
    fn the_locked_chip_returns_without_the_rail() {
        let mut app = app();
        // The widest list, so the last chip is not scrolled out of sight.
        app.settings.sidebar_width = 520.0;
        app.settings.rail_layout = false;
        apply_flags(&mut app, Some("chat"));
        let ctx = egui::Context::default();
        app.attach(&ctx);
        for _ in 0..3 {
            frame(&mut app, &ctx, 1400.0, Vec::new());
        }
        for chat in &mut app.chats {
            chat.locked = false;
        }
        frame(&mut app, &ctx, 1180.0, Vec::new());
        assert!(recorded(&ctx, egui::Id::unique("locked-chip")).is_none());
        app.chats[0].locked = true;
        frame(&mut app, &ctx, 1180.0, Vec::new());
        let chip = recorded(&ctx, egui::Id::unique("locked-chip")).expect("the Locked chip");
        click(&mut app, &ctx, 1400.0, chip.center());
        assert!(
            matches!(app.dialog, Some(crate::model::Dialog::UnlockLockedChats)),
            "the chip asks for the code"
        );
    }
}

/// Right-to-left names inside interface text, in every right-to-left script.
#[cfg(test)]
mod rtl_names {
    use std::sync::Arc;

    /// Names in each right-to-left script ZapFast lays out, and controls.
    const NAMES: [&str; 10] = [
        "بابا",
        "إبراهيم حاتم سالم",
        "שרה כהן",
        "دانیال رضایی",
        "عائشہ خان",
        "ܐܦܪܝܡ ܣܘܪܝܝܐ",
        "އަޙްމަދު ޙަސަން",
        "ߡߊߡߊߘߎ ߞߊ߲",
        "Ada Lovelace",
        "Ada بابا",
    ];

    /// Lays `text` out on one line as a chat row or a tooltip does.
    fn layout(text: &str) -> Arc<egui::Galley> {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        let mut galley = None;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let line = crate::ui::widgets::line(
                ui,
                text,
                crate::theme::regular(13.0),
                egui::Color32::WHITE,
                10_000.0,
                1,
            );
            galley = Some(line.galley);
        });
        output.textures_delta.clear();
        galley.expect("laid out")
    }

    /// The horizontal centre of the glyph for the character at `index`, in
    /// characters: the galley keeps its glyphs in logical order.
    fn centre(galley: &egui::Galley, index: usize) -> f32 {
        let row = &galley.rows[0];
        let glyph = &row.glyphs[index];
        row.pos.x + glyph.pos.x + glyph.advance_width / 2.0
    }

    /// Where `needle` starts in `haystack`, in characters.
    fn char_index(haystack: &str, needle: &str) -> usize {
        haystack[..haystack.find(needle).expect("present")]
            .chars()
            .count()
    }

    /// Whether a name's words read in its own direction: the first word on
    /// the right of the last for a right-to-left name, on its left otherwise.
    fn assert_reading_order(galley: &egui::Galley, text: &str, name: &str) {
        let words: Vec<&str> = name.split(' ').collect();
        if words.len() < 2 || name.starts_with("Ada") {
            return;
        }
        let at = char_index(text, name);
        let first = centre(galley, at);
        let last = centre(galley, at + char_index(name, words[words.len() - 1]));
        assert!(
            first > last,
            "{name:?}: first word at {first}, last at {last}"
        );
    }

    /// A group row's "Name: " keeps the colon after the name, on its right,
    /// whatever script the name is in. A bare right-to-left name took the
    /// colon to its left: ":بابا".
    #[test]
    fn a_senders_colon_follows_their_name_in_every_script() {
        for name in NAMES {
            let prefix = crate::ui::chats::sender_prefix(name);
            let galley = layout(&prefix);
            let colon = centre(&galley, char_index(&prefix, ":"));
            let at = char_index(&prefix, name);
            for (offset, _) in name.chars().enumerate().filter(|(_, c)| !c.is_whitespace()) {
                let letter = centre(&galley, at + offset);
                assert!(
                    colon > letter,
                    "{name:?}: colon at {colon}, a letter at {letter}"
                );
            }
            assert_reading_order(&galley, &prefix, name);
        }
    }

    /// The reactions tooltip reads "😂: name, name": the emoji and the colon
    /// first, then each name in list order, with a right-to-left name's words
    /// in its own reading order. An egui label placed those words left to
    /// right, so "إبراهيم حاتم سالم" read "سالم حاتم إبراهيم".
    #[test]
    fn reaction_tooltips_keep_names_in_reading_order_in_every_script() {
        for pair in NAMES.windows(2) {
            let reactions: Vec<crate::model::Reaction> = pair
                .iter()
                .map(|name| crate::model::Reaction {
                    sender: (*name).to_owned(),
                    from_me: false,
                    emoji: "😂".to_owned(),
                })
                .collect();
            let names: Vec<String> = reactions
                .iter()
                .map(|reaction| reaction.sender.clone())
                .collect();
            let text = &crate::ui::conversation::reaction_tooltip("😂", &names);
            let galley = layout(text);
            let colon = centre(&galley, char_index(text, ":"));
            let emoji = centre(&galley, 0);
            assert!(emoji < colon, "{text:?}: the emoji leads");
            let starts: Vec<usize> = pair.iter().map(|name| char_index(text, name)).collect();
            for (name, at) in pair.iter().zip(&starts) {
                for (offset, _) in name.chars().enumerate().filter(|(_, c)| !c.is_whitespace()) {
                    let letter = centre(&galley, at + offset);
                    assert!(colon < letter, "{name:?} comes after the colon in {text:?}");
                }
                assert_reading_order(&galley, text, name);
            }
            // The list itself reads left to right, like the line around it.
            let ends = |name: &str, at: usize| {
                let xs: Vec<f32> = (0..name.chars().count())
                    .map(|offset| centre(&galley, at + offset))
                    .collect();
                (
                    xs.iter().copied().fold(f32::INFINITY, f32::min),
                    xs.iter().copied().fold(f32::NEG_INFINITY, f32::max),
                )
            };
            let (_, first_right) = ends(pair[0], starts[0]);
            let (second_left, _) = ends(pair[1], starts[1]);
            assert!(
                first_right < second_left,
                "{pair:?} keep their order in {text:?}"
            );
        }
    }
}
