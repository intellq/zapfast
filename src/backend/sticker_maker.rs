//! Turns a picture into a WhatsApp sticker: a square crop scaled to 512
//! pixels, encoded as a still WebP under WhatsApp's 100 KB limit, with the
//! chosen emojis in its metadata. An animated WebP or GIF stays animated,
//! every frame cropped the same way, under the 500 KB limit for animations.

use crate::i18n::tr;
use crate::model::StickerCrop;

/// WhatsApp's sticker side, in pixels.
pub const SIDE: u32 = 512;
/// WhatsApp rejects still stickers larger than this.
const LIMIT: usize = 100 * 1024;
/// WhatsApp rejects animated stickers larger than this.
const ANIMATED_LIMIT: usize = 500 * 1024;
/// Most frames read from an animation, so a long clip cannot exhaust memory.
const MAX_FRAMES: usize = 600;
/// Shortest frame kept, as browsers and phones play faster frames this slow.
const MIN_DELAY_MS: u32 = 20;

/// A picture's size and whether it has any transparent pixel.
pub fn inspect(bytes: &[u8]) -> Result<(u32, u32, bool), String> {
    let picture = image::load_from_memory(bytes).map_err(|error| {
        format!(
            "{}: {error}",
            crate::i18n::tr("This picture could not be read")
        )
    })?;
    // An animation counts as see-through when any of its frames is.
    let transparent = match animation(bytes) {
        Some(frames) => frames
            .iter()
            .any(|(frame, _)| frame.pixels().any(|pixel| pixel[3] < 255)),
        None => {
            picture.color().has_alpha() && picture.to_rgba8().pixels().any(|pixel| pixel[3] < 255)
        }
    };
    Ok((picture.width(), picture.height(), transparent))
}

/// Makes the sticker. Without `transparent`, see-through areas become white.
pub fn make(
    bytes: &[u8],
    crop: StickerCrop,
    transparent: bool,
    emojis: &[String],
) -> Result<Vec<u8>, String> {
    let info = crate::sticker_meta::StickerInfo {
        pack_id: "zapfast".to_owned(),
        pack_name: "ZapFast".to_owned(),
        emojis: emojis.to_vec(),
        ..Default::default()
    };
    let webp = match animation(bytes) {
        Some(frames) => make_animated(bytes, &frames, crop, transparent)?,
        None => make_still(bytes, crop, transparent)?,
    };
    Ok(crate::sticker_meta::write(&webp, &info).unwrap_or(webp))
}

/// An animated WebP attached to a message, made into an animated sticker:
/// sent as a picture it would lose every frame but the first, as WhatsApp
/// shows a WebP photo still. `None` for anything else, which goes as before.
pub fn from_animated_webp(bytes: &[u8]) -> Option<Result<Vec<u8>, String>> {
    if !(bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP")) {
        return None;
    }
    let frames = animation(bytes)?;
    let (width, height) = frames[0].0.dimensions();
    let crop = StickerCrop::centered(width, height);
    let webp = match make_animated(bytes, &frames, crop, true) {
        Ok(webp) => webp,
        Err(error) => return Some(Err(error)),
    };
    let info = crate::sticker_meta::StickerInfo {
        pack_id: "zapfast".to_owned(),
        pack_name: "ZapFast".to_owned(),
        ..Default::default()
    };
    Some(Ok(crate::sticker_meta::write(&webp, &info).unwrap_or(webp)))
}

/// The still sticker: one cropped, scaled frame.
fn make_still(bytes: &[u8], crop: StickerCrop, transparent: bool) -> Result<Vec<u8>, String> {
    let picture = image::load_from_memory(bytes)
        .map_err(|error| {
            format!(
                "{}: {error}",
                crate::i18n::tr("This picture could not be read")
            )
        })?
        .to_rgba8();
    encode(&square_frame(&picture, crop, transparent))
}

/// The frame cropped to the square, scaled to the sticker's side and, without
/// `transparent`, laid on white.
fn square_frame(
    picture: &image::RgbaImage,
    crop: StickerCrop,
    transparent: bool,
) -> image::RgbaImage {
    let crop = crop.clamped(picture.width(), picture.height());
    let square =
        image::imageops::crop_imm(picture, crop.x, crop.y, crop.side, crop.side).to_image();
    let mut sticker =
        image::imageops::resize(&square, SIDE, SIDE, image::imageops::FilterType::Lanczos3);
    if !transparent {
        for pixel in sticker.pixels_mut() {
            let alpha = f32::from(pixel[3]) / 255.0;
            for channel in 0..3 {
                pixel[channel] =
                    (f32::from(pixel[channel]) * alpha + 255.0 * (1.0 - alpha)).round() as u8;
            }
            pixel[3] = 255;
        }
    }
    sticker
}

/// The whole canvas of each frame of an animated WebP or GIF, with how long
/// it shows. `None` for a still picture or one that does not decode.
fn animation(bytes: &[u8]) -> Option<Vec<(image::RgbaImage, u32)>> {
    let frames = if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        webp_frames(bytes)?
    } else if bytes.starts_with(b"GIF8") {
        gif_frames(bytes)?
    } else {
        return None;
    };
    (frames.len() > 1).then_some(frames)
}

fn webp_frames(bytes: &[u8]) -> Option<Vec<(image::RgbaImage, u32)>> {
    let decoder = webp_animation::Decoder::new(bytes).ok()?;
    let (width, height) = decoder.dimensions();
    let mut frames = Vec::new();
    let mut previous = 0i32;
    // libwebp gives each frame's end time.
    for frame in decoder.into_iter().take(MAX_FRAMES) {
        let picture = image::RgbaImage::from_raw(width, height, frame.data().to_vec())?;
        let delay = (frame.timestamp() - previous).max(0) as u32;
        previous = frame.timestamp();
        frames.push((picture, delay.max(MIN_DELAY_MS)));
    }
    Some(frames)
}

fn gif_frames(bytes: &[u8]) -> Option<Vec<(image::RgbaImage, u32)>> {
    use image::AnimationDecoder;
    let decoder = image::codecs::gif::GifDecoder::new(std::io::Cursor::new(bytes)).ok()?;
    let mut frames = Vec::new();
    for frame in decoder.into_frames().take(MAX_FRAMES) {
        let frame = frame.ok()?;
        let (numerator, denominator) = frame.delay().numer_denom_ms();
        let delay = numerator / denominator.max(1);
        frames.push((frame.into_buffer(), delay.max(MIN_DELAY_MS)));
    }
    Some(frames)
}

/// The animated sticker. A WebP already shaped as a sticker and within the
/// limit is kept as it is, so its quality is not lost to a second encoding.
fn make_animated(
    bytes: &[u8],
    frames: &[(image::RgbaImage, u32)],
    crop: StickerCrop,
    transparent: bool,
) -> Result<Vec<u8>, String> {
    let (width, height) = frames[0].0.dimensions();
    let whole = crop.clamped(width, height) == StickerCrop::centered(width, height);
    let see_through = frames
        .iter()
        .any(|(frame, _)| frame.pixels().any(|pixel| pixel[3] < 255));
    if bytes.starts_with(b"RIFF")
        && (width, height) == (SIDE, SIDE)
        && whole
        && (transparent || !see_through)
        && bytes.len() <= ANIMATED_LIMIT
    {
        return Ok(bytes.to_vec());
    }
    let squares: Vec<_> = frames
        .iter()
        .map(|(frame, delay)| (square_frame(frame, crop, transparent), *delay))
        .collect();
    let mut smallest = Vec::new();
    for quality in [80.0, 65.0, 50.0, 35.0, 20.0] {
        let webp = encode_animated(&squares, quality)?;
        if webp.len() <= ANIMATED_LIMIT {
            return Ok(webp);
        }
        smallest = webp;
    }
    Ok(smallest)
}

/// One lossy pass over every frame with libwebp's animation encoder.
fn encode_animated(frames: &[(image::RgbaImage, u32)], quality: f32) -> Result<Vec<u8>, String> {
    let failed = |_| tr("Could not encode the sticker").to_owned();
    let options = webp_animation::EncoderOptions {
        encoding_config: Some(webp_animation::EncodingConfig::new_lossy(quality)),
        ..Default::default()
    };
    let mut encoder =
        webp_animation::Encoder::new_with_options((SIDE, SIDE), options).map_err(failed)?;
    let mut at = 0i32;
    for (frame, delay) in frames {
        encoder.add_frame(frame.as_raw(), at).map_err(failed)?;
        at += *delay as i32;
    }
    let webp = encoder.finalize(at).map_err(failed)?;
    Ok(webp.to_vec())
}

/// A lossy still WebP, lowering quality until it fits WhatsApp's limit.
fn encode(sticker: &image::RgbaImage) -> Result<Vec<u8>, String> {
    let mut smallest = Vec::new();
    for quality in [85.0, 70.0, 55.0, 40.0, 25.0] {
        let webp = encode_at(sticker, quality)?;
        if webp.len() <= LIMIT {
            return Ok(webp);
        }
        smallest = webp;
    }
    Ok(smallest)
}

/// One pass of libwebp's simple lossy encoder, which keeps the alpha channel.
fn encode_at(sticker: &image::RgbaImage, quality: f32) -> Result<Vec<u8>, String> {
    let (width, height) = sticker.dimensions();
    let mut output: *mut u8 = std::ptr::null_mut();
    // SAFETY: the buffer holds width * height RGBA pixels with a stride of
    // width * 4, and libwebp allocates `output`, which is copied out and
    // released with WebPFree before returning.
    let bytes = unsafe {
        let size = libwebp_sys::WebPEncodeRGBA(
            sticker.as_raw().as_ptr(),
            width as i32,
            height as i32,
            (width * 4) as i32,
            quality,
            &mut output,
        );
        if output.is_null() {
            return Err(tr("Could not encode the sticker").to_owned());
        }
        let bytes = std::slice::from_raw_parts(output, size).to_vec();
        libwebp_sys::WebPFree(output.cast());
        bytes
    };
    if bytes.is_empty() {
        return Err(tr("Could not encode the sticker").to_owned());
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(width: u32, height: u32, see_through: bool) -> Vec<u8> {
        use image::ImageEncoder;
        let picture = image::RgbaImage::from_fn(width, height, |x, _| {
            let alpha = if see_through && x < width / 2 { 0 } else { 255 };
            image::Rgba([200, (x % 256) as u8, 40, alpha])
        });
        let mut bytes = Vec::new();
        image::codecs::png::PngEncoder::new(&mut bytes)
            .write_image(&picture, width, height, image::ExtendedColorType::Rgba8)
            .expect("encodes");
        bytes
    }

    #[test]
    fn a_picture_becomes_a_still_512_pixel_sticker_with_its_emojis() {
        let source = png(800, 600, true);
        assert_eq!(inspect(&source).expect("reads"), (800, 600, true));
        let crop = StickerCrop::centered(800, 600);
        assert_eq!((crop.x, crop.y, crop.side), (100, 0, 600));
        let sticker = make(&source, crop, true, &["🎨".to_owned()]).expect("makes");
        assert!(sticker.len() <= LIMIT);
        let decoder =
            image::codecs::webp::WebPDecoder::new(std::io::Cursor::new(&sticker)).expect("webp");
        assert!(!decoder.has_animation(), "a still sticker");
        let picture = image::load_from_memory(&sticker)
            .expect("decodes")
            .to_rgba8();
        assert_eq!(picture.dimensions(), (SIDE, SIDE));
        assert!(
            picture.get_pixel(5, 256)[3] < 16,
            "the see-through half stays"
        );
        assert_eq!(crate::sticker_meta::emojis(&sticker), vec!["🎨"]);
    }

    /// An animated WebP of `count` frames that differ, `side` pixels wide.
    fn animated_webp(side: u32, count: u32) -> Vec<u8> {
        let mut encoder = webp_animation::Encoder::new((side, side)).expect("encoder");
        for index in 0..count {
            let frame = image::RgbaImage::from_fn(side, side, |x, _| {
                let alpha = if x < side / 4 { 0 } else { 255 };
                image::Rgba([(index * 60 % 256) as u8, (x % 256) as u8, 40, alpha])
            });
            encoder
                .add_frame(frame.as_raw(), (index * 100) as i32)
                .expect("frame");
        }
        encoder
            .finalize((count * 100) as i32)
            .expect("finalizes")
            .to_vec()
    }

    fn frame_count(sticker: &[u8]) -> usize {
        webp_animation::Decoder::new(sticker)
            .expect("decodes")
            .into_iter()
            .count()
    }

    #[test]
    fn an_animated_picture_becomes_an_animated_512_pixel_sticker() {
        let source = animated_webp(300, 3);
        let crop = StickerCrop::centered(300, 300);
        let sticker = make(&source, crop, true, &["🎉".to_owned()]).expect("makes");
        assert!(sticker.len() <= ANIMATED_LIMIT);
        let decoder =
            image::codecs::webp::WebPDecoder::new(std::io::Cursor::new(&sticker)).expect("webp");
        assert!(decoder.has_animation(), "an animated sticker");
        assert_eq!(image::ImageDecoder::dimensions(&decoder), (SIDE, SIDE));
        assert_eq!(frame_count(&sticker), 3);
        assert_eq!(crate::sticker_meta::emojis(&sticker), vec!["🎉"]);
    }

    #[test]
    fn a_ready_animated_sticker_keeps_its_frames_as_they_were() {
        let source = animated_webp(SIDE, 2);
        let crop = StickerCrop::centered(SIDE, SIDE);
        let sticker = make(&source, crop, true, &["🎉".to_owned()]).expect("makes");
        let original: Vec<Vec<u8>> = webp_animation::Decoder::new(&source)
            .expect("decodes")
            .into_iter()
            .map(|frame| frame.data().to_vec())
            .collect();
        let kept: Vec<Vec<u8>> = webp_animation::Decoder::new(&sticker)
            .expect("decodes")
            .into_iter()
            .map(|frame| frame.data().to_vec())
            .collect();
        assert_eq!(original, kept);
        assert_eq!(crate::sticker_meta::emojis(&sticker), vec!["🎉"]);
        // Without transparency the frames are laid on white, so it is redone.
        let flat = make(&source, crop, false, &[]).expect("makes");
        assert_eq!(frame_count(&flat), 2);
        let first = webp_animation::Decoder::new(&flat)
            .expect("decodes")
            .into_iter()
            .next()
            .expect("frame")
            .data()[3];
        assert_eq!(first, 255);
    }

    #[test]
    fn an_attached_animated_webp_becomes_an_animated_sticker() {
        let ready = animated_webp(SIDE, 2);
        let sticker = from_animated_webp(&ready)
            .expect("animated")
            .expect("makes");
        assert_eq!(frame_count(&sticker), 2);
        let wide = animated_webp(300, 3);
        let sticker = from_animated_webp(&wide).expect("animated").expect("makes");
        let decoder =
            image::codecs::webp::WebPDecoder::new(std::io::Cursor::new(&sticker)).expect("webp");
        assert_eq!(image::ImageDecoder::dimensions(&decoder), (SIDE, SIDE));
        // A still WebP or another format is left to the picture path.
        let still = encode(&image::RgbaImage::from_pixel(
            8,
            8,
            image::Rgba([1, 2, 3, 255]),
        ))
        .expect("encodes");
        assert!(from_animated_webp(&still).is_none());
        assert!(from_animated_webp(&png(8, 8, false)).is_none());
    }

    #[test]
    fn an_animated_gif_stays_animated() {
        use image::codecs::gif::GifEncoder;
        let mut gif = Vec::new();
        {
            let mut encoder = GifEncoder::new(&mut gif);
            for index in 0..2u8 {
                let frame =
                    image::RgbaImage::from_pixel(40, 20, image::Rgba([index * 100, 0, 0, 255]));
                encoder
                    .encode_frame(image::Frame::from_parts(
                        frame,
                        0,
                        0,
                        image::Delay::from_numer_denom_ms(100, 1),
                    ))
                    .expect("frame");
            }
        }
        let sticker = make(&gif, StickerCrop::centered(40, 20), true, &[]).expect("makes");
        assert_eq!(frame_count(&sticker), 2);
    }

    #[test]
    fn a_later_see_through_frame_makes_the_animation_transparent() {
        let mut encoder = webp_animation::Encoder::new((8, 8)).expect("encoder");
        let opaque = image::RgbaImage::from_pixel(8, 8, image::Rgba([10, 20, 30, 255]));
        let clear = image::RgbaImage::from_pixel(8, 8, image::Rgba([10, 20, 30, 0]));
        encoder.add_frame(opaque.as_raw(), 0).expect("frame");
        encoder.add_frame(clear.as_raw(), 100).expect("frame");
        let source = encoder.finalize(200).expect("finalizes").to_vec();
        assert_eq!(inspect(&source).expect("reads"), (8, 8, true));
    }

    #[test]
    fn without_transparency_the_background_turns_white() {
        let source = png(64, 64, true);
        let sticker = make(&source, StickerCrop::centered(64, 64), false, &[]).expect("makes");
        let picture = image::load_from_memory(&sticker)
            .expect("decodes")
            .to_rgba8();
        let corner = picture.get_pixel(5, 256);
        assert_eq!(corner[3], 255);
        assert!(corner[0] > 240 && corner[1] > 240 && corner[2] > 240);
        assert!(!inspect(&png(8, 8, false)).expect("reads").2);
    }
}
