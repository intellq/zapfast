//! Link previews for text we send: the title, description, and picture a web
//! page gives for itself (its Open Graph tags, or its title and description),
//! fetched while the link is in the composer and carried in the message, as
//! the phone and WhatsApp's own clients do.
//!
//! The page is read from this computer, through the proxy in Settings, so the
//! linked site sees the request, as it does when the phone builds a preview.

use std::io::Read;
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use tokio::sync::mpsc;
use ureq::ResponseExt;
use whatsapp_rust::download::MediaType;
use whatsapp_rust::prelude::{Client, MessageField, wa};
use whatsapp_rust::upload::UploadOptions;

use super::{Command, encode_jpeg};
use crate::model::{LinkCard, LinkImage, LinkPreview};

/// How long typing must pause on a link before its page is fetched: each key
/// in a link typed by hand asks for a new one.
const PAUSE: Duration = Duration::from_millis(500);
/// The whole of a request, answer included.
const TIMEOUT: Duration = Duration::from_secs(8);
/// How much of a page is read at most: the tags are in its head, which some
/// sites fill with a megabyte of scripts first.
const PAGE_LIMIT: usize = 2 * 1024 * 1024;
const IMAGE_LIMIT: u64 = 8 * 1024 * 1024;
/// Larger pictures are not decoded at all.
const IMAGE_MAX_SIDE: u32 = 8192;
/// The small picture carried inside the message.
const THUMBNAIL_SIDE: u32 = 192;
/// The larger picture phones show across the message, for pictures at least
/// this wide and no taller than wide.
const IMAGE_SIDE: u32 = 1200;
const WIDE_MIN_WIDTH: u32 = 300;
const TITLE_LIMIT: usize = 200;
const DESCRIPTION_LIMIT: usize = 300;

/// Sites that keep their tags for known previewers answer WhatsApp.
const USER_AGENT: &str = concat!("WhatsApp/2 ZapFast/", env!("CARGO_PKG_VERSION"));

/// The latest request: an earlier one still waiting out [`PAUSE`] is dropped.
static LATEST: AtomicU64 = AtomicU64::new(0);

/// Fetches the preview of `link` once typing pauses, and reports it back as
/// [`Command::LinkPreviewFetched`].
pub(super) fn request(link: String, commands: mpsc::UnboundedSender<Command>) {
    let turn = LATEST.fetch_add(1, Ordering::SeqCst) + 1;
    tokio::spawn(async move {
        tokio::time::sleep(PAUSE).await;
        if LATEST.load(Ordering::SeqCst) != turn {
            return;
        }
        let card = tokio::task::spawn_blocking({
            let link = link.clone();
            move || fetch(&link)
        })
        .await
        .ok()
        .flatten();
        let _ = commands.send(Command::LinkPreviewFetched { link, card });
    });
}

/// Carries a preview in a text message, which then goes as extended text.
pub(super) fn attach(message: &mut wa::Message, card: &LinkCard) {
    if let Some(text) = message.conversation.take() {
        message.extended_text_message = MessageField::some({
            let mut proto = wa::message::ExtendedTextMessage::default();
            proto.text = Some(text);
            proto
        });
    }
    let Some(extended) = message.extended_text_message.as_option_mut() else {
        return;
    };
    extended.matched_text = Some(card.link.clone());
    extended.title = card.title.clone();
    extended.description = card.description.clone();
    extended.jpeg_thumbnail = card.thumbnail.clone();
    extended.preview_type = Some(wa::message::extended_text_message::PreviewType::NONE);
}

/// The preview as our own message shows it, like a received one.
pub(super) fn shown(card: &LinkCard) -> Option<LinkPreview> {
    Some(LinkPreview {
        url: crate::safety::preview_url(&card.link)?,
        title: card.title.clone(),
        description: card.description.clone(),
    })
}

/// Uploads the larger picture and names it in the message. Without it, phones
/// show the small picture beside the title, so a failed upload still sends.
pub(super) async fn upload_image(client: &Client, message: &mut wa::Message, image: LinkImage) {
    let upload = match client
        .upload(
            image.jpeg,
            MediaType::LinkThumbnail,
            UploadOptions::default(),
        )
        .await
    {
        Ok(upload) => upload,
        Err(error) => {
            log::warn!("could not upload a link preview picture: {error}");
            return;
        }
    };
    if let Some(extended) = message.extended_text_message.as_option_mut() {
        extended.thumbnail_direct_path = Some(upload.direct_path);
        extended.thumbnail_sha256 = Some(upload.file_sha256.to_vec());
        extended.thumbnail_enc_sha256 = Some(upload.file_enc_sha256.to_vec());
        extended.media_key = Some(upload.media_key.to_vec());
        extended.media_key_timestamp = Some(upload.media_key_timestamp);
        extended.thumbnail_width = Some(image.width);
        extended.thumbnail_height = Some(image.height);
    }
}

/// Reads a page up to the end of its head, or to [`PAGE_LIMIT`]. A page that
/// stalls, breaks off or is cut there keeps only its whole tags, so it still
/// gives what its head named. One that simply ends loses only a tag it left
/// unfinished, so the text of a title it never closed stays.
fn read_head(mut reader: impl Read) -> Vec<u8> {
    let mut body = Vec::new();
    let mut chunk = vec![0; 16 * 1024];
    loop {
        let read = match reader.read(&mut chunk) {
            Ok(0) => {
                if let Some(start) = scan_tags(&body, |_, _| {}).open_tag {
                    body.truncate(start);
                }
                break;
            }
            Ok(read) => read,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => {
                body.truncate(whole_tags_end(&body));
                break;
            }
        };
        let scanned = body.len();
        body.extend_from_slice(&chunk[..read]);
        if let Some(end) = head_end_after(&body, scanned).filter(|&end| end <= PAGE_LIMIT) {
            body.truncate(end);
            break;
        }
        if body.len() >= PAGE_LIMIT {
            body.truncate(PAGE_LIMIT);
            body.truncate(whole_tags_end(&body));
            break;
        }
    }
    body
}

/// Where `</head>` or `<body` first starts in `body` after its first `scanned`
/// bytes, including a marker split across that point.
fn head_end_after(body: &[u8], scanned: usize) -> Option<usize> {
    const MARKERS: [&[u8]; 2] = [b"</head>", b"<body"];
    let from = scanned.saturating_sub(b"</head>".len() - 1);
    (from..body.len()).find(|&at| {
        MARKERS.iter().any(|marker| {
            body.get(at..at + marker.len())
                .is_some_and(|found| found.eq_ignore_ascii_case(marker))
        })
    })
}

/// How much of `head` runs through the last `>` that closes a tag. A `>`
/// inside a quoted attribute value closes nothing, so a cut there cannot leave
/// half a value for `Tags::parse` to read as a title. The text of a script, a
/// style, a title or a comment is not markup, so its `<` and quotes open
/// nothing either.
fn whole_tags_end(head: &[u8]) -> usize {
    scan_tags(head, |_, _| {}).whole
}

/// Where a head's markup stands at its last byte.
struct TagScan {
    /// How much runs through the last `>` that closes a tag.
    whole: usize,
    /// Where a tag still open at the end starts.
    open_tag: Option<usize>,
}

/// Visit each complete tag and the text it encloses for script, style and
/// title. An unclosed text element runs to the end of the head.
fn scan_tags(head: &[u8], mut visit: impl FnMut(Range<usize>, Range<usize>)) -> TagScan {
    let mut whole = 0;
    let mut tag_start = None;
    // As `attributes` reads them: a quote opens a value only right after `=`.
    let mut after_equals = false;
    let mut quote = None;
    let mut at = 0;
    while let Some(&byte) = head.get(at) {
        if let Some(open) = quote {
            if byte == open {
                quote = None;
            }
        } else if let Some(start) = tag_start {
            if byte == b'>' {
                tag_start = None;
                after_equals = false;
                whole = at + 1;
                let mut text_end = whole;
                if let Some(name) = text_element(&head[start..whole]) {
                    let text = &head[whole..];
                    text_end += end_tag_in(text, name).unwrap_or(text.len());
                }
                visit(start..whole, whole..text_end);
                at = text_end;
                continue;
            } else if after_equals && matches!(byte, b'"' | b'\'') {
                quote = Some(byte);
                after_equals = false;
            } else if byte == b'=' {
                after_equals = true;
            } else if !byte.is_ascii_whitespace() {
                after_equals = false;
            }
        } else if head[at..].starts_with(b"<!--") {
            // A comment's text is not markup: skip it through its `-->`.
            match head[at + 2..].windows(3).position(|found| found == b"-->") {
                Some(length) => {
                    at += 2 + length + 3;
                    whole = at;
                    continue;
                }
                // The rest is the comment's text, not a tag.
                None => break,
            }
        } else if byte == b'<' {
            tag_start = Some(at);
        }
        at += 1;
    }
    TagScan {
        whole,
        open_tag: tag_start,
    }
}

/// The name of the element `tag`, from its `<`, starts if its text is not
/// markup: `script` and `style` (raw text) and `title` (escapable raw text).
fn text_element(tag: &[u8]) -> Option<&'static [u8]> {
    [&b"script"[..], b"style", b"title"]
        .into_iter()
        .find(|name| tag_is(tag, name))
}

/// Whether `tag`, from its `<`, has this name, up to a name boundary.
fn tag_is(tag: &[u8], name: &[u8]) -> bool {
    tag.get(1..1 + name.len())
        .is_some_and(|found| found.eq_ignore_ascii_case(name))
        && tag.get(1 + name.len()).copied().is_some_and(ends_name)
}

/// Where the end tag `</name`, followed by the end of its name, first starts
/// in `text`; `</scripture` does not end a script.
fn end_tag_in(text: &[u8], name: &[u8]) -> Option<usize> {
    let length = name.len() + 3;
    text.windows(length).position(|found| {
        found.starts_with(b"</")
            && found[2..2 + name.len()].eq_ignore_ascii_case(name)
            && ends_name(found[length - 1])
    })
}

fn ends_name(byte: u8) -> bool {
    byte.is_ascii_whitespace() || matches!(byte, b'>' | b'/')
}

/// Reads the page behind `link` and its picture. `None` when the page cannot
/// be read, is not HTML, or says nothing about itself.
fn fetch(link: &str) -> Option<LinkCard> {
    let url = crate::safety::preview_url(link)?;
    let agent = crate::proxy::agent_from(
        ureq::Agent::config_builder()
            .tls_config(crate::tls::ureq_config())
            .timeout_global(Some(TIMEOUT))
            .max_redirects(5)
            .user_agent(USER_AGENT),
    );
    let mut response = agent
        .get(&url)
        .header("Accept", "text/html,application/xhtml+xml;q=0.9,*/*;q=0.5")
        .call()
        .ok()?;
    let page = reqwest::Url::parse(&response.get_uri().to_string()).ok()?;
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !content_type.is_empty() && !content_type.contains("html") {
        return None;
    }
    let bytes = read_head(response.body_mut().as_reader());
    let tags = Tags::parse(&decode(&bytes, &content_type));
    let (thumbnail, image) = tags
        .image
        .as_deref()
        .and_then(|source| page.join(source).ok())
        .filter(|source| matches!(source.scheme(), "http" | "https"))
        .and_then(|source| pictures(&agent, source.as_str()))
        .map_or((None, None), |(thumbnail, image)| (Some(thumbnail), image));
    if tags.title.is_none() && tags.description.is_none() && thumbnail.is_none() {
        return None;
    }
    Some(LinkCard {
        link: link.to_owned(),
        title: tags.title,
        description: tags.description,
        thumbnail,
        image,
    })
}

/// The small JPEG, and the larger one for a wide enough picture.
fn pictures(agent: &ureq::Agent, url: &str) -> Option<(Vec<u8>, Option<LinkImage>)> {
    let bytes = agent
        .get(url)
        .header("Accept", "image/*")
        .call()
        .ok()?
        .body_mut()
        .with_config()
        .limit(IMAGE_LIMIT)
        .read_to_vec()
        .ok()?;
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(IMAGE_MAX_SIDE);
    limits.max_image_height = Some(IMAGE_MAX_SIDE);
    reader.limits(limits);
    let picture = on_white(reader.decode().ok()?);
    let thumbnail = encode_jpeg(&picture.thumbnail(THUMBNAIL_SIDE, THUMBNAIL_SIDE), 70).ok()?;
    let image = (picture.width() >= WIDE_MIN_WIDTH && picture.width() >= picture.height())
        .then(|| {
            let wide = picture.thumbnail(IMAGE_SIDE, IMAGE_SIDE);
            encode_jpeg(&wide, 80).ok().map(|jpeg| LinkImage {
                jpeg,
                width: wide.width(),
                height: wide.height(),
            })
        })
        .flatten();
    Some((thumbnail, image))
}

/// JPEG has no transparency: a see-through logo goes on white, not black.
fn on_white(picture: image::DynamicImage) -> image::DynamicImage {
    if !picture.color().has_alpha() {
        return picture;
    }
    let rgba = picture.to_rgba8();
    let blend = |channel: u8, alpha: u8| {
        ((u32::from(channel) * u32::from(alpha) + 255 * (255 - u32::from(alpha))) / 255) as u8
    };
    image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(
        rgba.width(),
        rgba.height(),
        |x, y| {
            let [r, g, b, a] = rgba.get_pixel(x, y).0;
            image::Rgb([blend(r, a), blend(g, a), blend(b, a)])
        },
    ))
}

/// The page as text: UTF-8 unless the answer or the page says Latin-1.
fn decode(bytes: &[u8], content_type: &str) -> String {
    let declared = charset(content_type).or_else(|| {
        let head = String::from_utf8_lossy(&bytes[..bytes.len().min(2048)]).to_ascii_lowercase();
        charset(&head)
    });
    match declared.as_deref() {
        Some("iso-8859-1" | "latin1" | "windows-1252") => {
            bytes.iter().map(|&byte| char::from(byte)).collect()
        }
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// The value after the first `charset=` in lowercase `text`.
fn charset(text: &str) -> Option<String> {
    let rest = &text[text.find("charset=")? + "charset=".len()..];
    let rest = rest.trim_start_matches(['"', '\'']);
    let end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .unwrap_or(rest.len());
    (end > 0).then(|| rest[..end].to_owned())
}

/// What a page's head says about it.
#[derive(Debug, Default, PartialEq)]
struct Tags {
    title: Option<String>,
    description: Option<String>,
    /// The picture's address, maybe relative to the page.
    image: Option<String>,
}

impl Tags {
    fn parse(html: &str) -> Self {
        let end = html
            .to_ascii_lowercase()
            .find("</head")
            .unwrap_or(html.len());
        let html = &html[..end];
        let mut properties: Vec<(String, String)> = Vec::new();
        let mut title_tag = None;
        // Tags written inside a script, a style or a comment are not markup.
        scan_tags(html.as_bytes(), |tag, text| {
            let tag = &html[tag];
            if tag_is(tag.as_bytes(), b"meta") {
                let attributes = attributes(&tag["<meta".len()..tag.len() - 1]);
                let value = |name: &str| {
                    attributes
                        .iter()
                        .find(|(key, _)| key == name)
                        .map(|(_, value)| value.as_str())
                };
                if let Some(key) = value("property").or_else(|| value("name"))
                    && let Some(content) = value("content")
                {
                    properties.push((key.to_ascii_lowercase(), content.to_owned()));
                }
            } else if title_tag.is_none() && tag_is(tag.as_bytes(), b"title") {
                title_tag = Some(&html[text]);
            }
        });
        let property = |names: &[&str], limit: usize| {
            names.iter().find_map(|name| {
                properties
                    .iter()
                    .filter(|(key, _)| key == name)
                    .find_map(|(_, content)| clean(content, limit))
            })
        };
        let title = property(&["og:title", "twitter:title"], TITLE_LIMIT)
            .or_else(|| clean(title_tag?, TITLE_LIMIT));
        Self {
            title,
            description: property(
                &["og:description", "twitter:description", "description"],
                DESCRIPTION_LIMIT,
            ),
            image: property(
                &[
                    "og:image:secure_url",
                    "og:image",
                    "og:image:url",
                    "twitter:image",
                    "twitter:image:src",
                ],
                usize::MAX,
            ),
        }
    }
}

/// A tag's attributes as lowercase names and raw values.
fn attributes(tag: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut rest = tag;
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '/');
        let Some(first) = rest.chars().next() else {
            break;
        };
        let name_end = rest
            .find(|c: char| c.is_whitespace() || c == '=' || c == '/')
            .unwrap_or(rest.len());
        if name_end == 0 {
            rest = &rest[first.len_utf8()..];
            continue;
        }
        let name = rest[..name_end].to_ascii_lowercase();
        rest = rest[name_end..].trim_start();
        let mut value = "";
        if let Some(after) = rest.strip_prefix('=') {
            let after = after.trim_start();
            if let Some(quote) = after.chars().next().filter(|c| *c == '"' || *c == '\'') {
                let inside = &after[1..];
                let end = inside.find(quote).unwrap_or(inside.len());
                value = &inside[..end];
                rest = inside.get(end + 1..).unwrap_or_default();
            } else {
                let end = after.find(char::is_whitespace).unwrap_or(after.len());
                value = &after[..end];
                rest = &after[end..];
            }
        }
        found.push((name, value.to_owned()));
    }
    found
}

/// Entities decoded, runs of spaces made one, and at most `limit` characters.
fn clean(text: &str, limit: usize) -> Option<String> {
    let text = unescape(text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if text.is_empty() {
        return None;
    }
    if text.chars().count() <= limit {
        return Some(text);
    }
    let mut short: String = text.chars().take(limit.saturating_sub(1)).collect();
    short.truncate(short.trim_end().len());
    short.push('…');
    Some(short)
}

/// Decodes HTML character references; an unknown one stays as written.
fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp + 1..];
        let decoded = after
            .find(';')
            .filter(|end| *end <= 10)
            .and_then(|end| entity(&after[..end]).map(|c| (c, end)));
        match decoded {
            Some((c, end)) => {
                out.push(c);
                rest = &after[end + 1..];
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

fn entity(name: &str) -> Option<char> {
    if let Some(number) = name.strip_prefix('#') {
        let code = match number.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16).ok()?,
            None => number.parse().ok()?,
        };
        return char::from_u32(code);
    }
    let named = match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => ' ',
        "hellip" => '…',
        "mdash" => '—',
        "ndash" => '–',
        "lsquo" => '‘',
        "rsquo" => '’',
        "ldquo" => '“',
        "rdquo" => '”',
        "laquo" => '«',
        "raquo" => '»',
        "middot" => '·',
        "bull" => '•',
        "copy" => '©',
        "reg" => '®',
        "trade" => '™',
        "szlig" => 'ß',
        _ => return accented(name),
    };
    Some(named)
}

/// Accented Latin letters, such as `atilde` and `Ccedil`.
fn accented(name: &str) -> Option<char> {
    const LETTERS: &[(&str, char)] = &[
        ("aacute", 'á'),
        ("agrave", 'à'),
        ("acirc", 'â'),
        ("atilde", 'ã'),
        ("auml", 'ä'),
        ("eacute", 'é'),
        ("egrave", 'è'),
        ("ecirc", 'ê'),
        ("euml", 'ë'),
        ("iacute", 'í'),
        ("igrave", 'ì'),
        ("icirc", 'î'),
        ("iuml", 'ï'),
        ("oacute", 'ó'),
        ("ograve", 'ò'),
        ("ocirc", 'ô'),
        ("otilde", 'õ'),
        ("ouml", 'ö'),
        ("uacute", 'ú'),
        ("ugrave", 'ù'),
        ("ucirc", 'û'),
        ("uuml", 'ü'),
        ("ccedil", 'ç'),
        ("ntilde", 'ñ'),
    ];
    let first = name.chars().next()?;
    let lower = format!(
        "{}{}",
        first.to_ascii_lowercase(),
        &name[first.len_utf8()..]
    );
    let letter = LETTERS
        .iter()
        .find(|(entity, _)| *entity == lower)
        .map(|(_, letter)| *letter)?;
    if first.is_ascii_uppercase() {
        letter.to_uppercase().next()
    } else {
        Some(letter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tags quoted in a script, a style, a comment or an attribute do not
    /// name the page (#1718).
    #[test]
    fn markup_in_page_text_is_not_the_pages() {
        for before in [
            "<script>// Set the <title> below before the page loads.\n</script>",
            "<STYLE>/* <title> */</style>",
            "<!-- <title> -->",
            r#"<link data-example="<title>">"#,
        ] {
            let tags = Tags::parse(&format!("{before}<title>News &amp; events</title>"));
            assert_eq!(tags.title.as_deref(), Some("News & events"), "{before}");
        }
        let tags = Tags::parse(
            r#"<script type="text/javascript">
            const example = '<meta property="og:title" content="Sample">';
            </script>
            <!-- <meta property="og:image" content="/hidden.png"> -->
            <style>/* <meta name="description" content="Sample"> */</style>
            <meta name="twitter:title" content="News">"#,
        );
        assert_eq!(tags.title.as_deref(), Some("News"));
        assert_eq!(tags.description, None);
        assert_eq!(tags.image, None);
    }

    /// Gives its bytes a few at a time and then fails, as a stalled page does.
    struct Stalls<'a>(&'a [u8]);

    impl std::io::Read for Stalls<'_> {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            let count = self.0.len().min(buffer.len()).min(5);
            if count == 0 {
                return Err(std::io::ErrorKind::TimedOut.into());
            }
            buffer[..count].copy_from_slice(&self.0[..count]);
            self.0 = &self.0[count..];
            Ok(count)
        }
    }

    /// A page with a large script before its tags still names itself, and
    /// nothing after its head is read.
    #[test]
    fn a_large_head_is_read_to_its_end_and_no_further() {
        let mut page = b"<head><script>".to_vec();
        page.resize(1024 * 1024, b'x');
        page.extend_from_slice(b"</script><meta property='og:title' content='Late'></head>");
        let head = page.len() - "</head>".len();
        page.extend_from_slice(b"<body>text</body>");
        let read = read_head(&page[..]);
        assert_eq!(read.len(), head);
        let tags = Tags::parse(&String::from_utf8(read).unwrap());
        assert_eq!(tags.title.as_deref(), Some("Late"));
    }

    /// Whole tags survive a page that stalls; a tag cut in half does not.
    #[test]
    fn a_stalled_page_keeps_only_its_whole_tags() {
        let page =
            b"<meta property='og:title' content='Kept'><meta name='description' content='a > b";
        let read = read_head(Stalls(page));
        assert_eq!(read, b"<meta property='og:title' content='Kept'>");
    }

    #[test]
    fn whole_tags_end_ignores_a_quoted_close() {
        fn end(html: &str) -> &str {
            &html[..whole_tags_end(html.as_bytes())]
        }
        assert_eq!(end("<a><meta content=\"Tom > Jer"), "<a>");
        assert_eq!(end("<a><meta content='Tom > Jer"), "<a>");
        assert_eq!(end("<title>Tom > Jer"), "<title>");
        assert_eq!(end("<meta content=it's><b"), "<meta content=it's>");
        assert_eq!(end("<meta content = \"a>b\">x"), "<meta content = \"a>b\">");
        assert_eq!(end("no tags"), "");
    }

    #[test]
    fn whole_tags_end_reads_script_text_as_text() {
        fn end(html: &str) -> &str {
            &html[..whole_tags_end(html.as_bytes())]
        }
        // In script, `<b` and an escaped quote would open a value that never closes.
        let page = "<script>if (a<b) c = 'it\\'s';</script>\
                    <meta content=\"ok\"><meta content=\"cut";
        assert_eq!(
            end(page),
            &page[..page.find("<meta content=\"cut").unwrap()]
        );
        assert_eq!(
            end("<SCRIPT type=\"x\">a<b='</Script><a><b"),
            "<SCRIPT type=\"x\">a<b='</Script><a>"
        );
        assert_eq!(end("<script>a<b='<meta>"), "<script>");
        assert_eq!(
            end("<script>a</scripture><b c='</script><meta>"),
            "<script>a</scripture><b c='</script><meta>"
        );
        assert_eq!(end("<scripts><a x='>"), "<scripts>");
        assert_eq!(end("<script>a</script ><b c='"), "<script>a</script >");
    }

    #[test]
    fn whole_tags_end_reads_style_and_title_text_as_text() {
        fn end(html: &str) -> &str {
            &html[..whole_tags_end(html.as_bytes())]
        }
        let page = "<style>a[href='x</style><meta content=\"ok\"><meta content=\"cut";
        assert_eq!(
            end(page),
            &page[..page.find("<meta content=\"cut").unwrap()]
        );
        assert_eq!(
            end("<STYLE>a<b='</Style ><a><b"),
            "<STYLE>a<b='</Style ><a>"
        );
        assert_eq!(
            end("<title>a<b c='</title><a><b"),
            "<title>a<b c='</title><a>"
        );
        assert_eq!(end("<styles><a x='>"), "<styles>");
    }

    /// `</head>` split between two reads still ends the page.
    #[test]
    fn a_head_end_split_between_reads_is_found() {
        assert_eq!(
            read_head(Stalls(b"<title>A</title></HEAD><body>")),
            b"<title>A</title>"
        );
    }

    #[test]
    fn open_graph_tags_come_before_the_title_and_description() {
        let tags = Tags::parse(
            "<html><head><title>Plain</title>\
             <meta name=\"description\" content=\"Plain description\">\
             <meta property=\"og:title\" content=\"Caf&eacute; &amp; P&atilde;o\" />\
             <meta content='/pic.png' property='og:image'>\
             </head><body><meta property=\"og:description\" content=\"Body\"></body></html>",
        );
        assert_eq!(
            tags,
            Tags {
                title: Some("Café & Pão".into()),
                description: Some("Plain description".into()),
                image: Some("/pic.png".into()),
            }
        );
    }

    #[test]
    fn a_page_without_tags_keeps_its_title() {
        let tags = Tags::parse("<TITLE>\n  Só   o título &#8212; &#x41;\n</TITLE>");
        assert_eq!(tags.title.as_deref(), Some("Só o título — A"));
        assert_eq!(tags.description, None);
        assert_eq!(tags.image, None);
    }

    #[test]
    fn unknown_references_stay_as_written() {
        assert_eq!(
            unescape("a &unknown; b & c &Ccedil;"),
            "a &unknown; b & c Ç"
        );
    }

    #[test]
    fn long_text_is_shortened_with_an_ellipsis() {
        assert_eq!(clean("one two three", 8).as_deref(), Some("one two…"));
        assert_eq!(clean("   ", 8), None);
    }

    #[test]
    fn the_charset_comes_from_the_answer_or_the_page() {
        assert_eq!(decode(b"caf\xe9", "text/html; charset=iso-8859-1"), "café");
        assert_eq!(
            decode(b"<meta charset=\"windows-1252\">caf\xe9", ""),
            "<meta charset=\"windows-1252\">café"
        );
        assert_eq!(decode("café".as_bytes(), "text/html"), "café");
    }
}
