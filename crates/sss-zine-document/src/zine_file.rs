use std::{
    io::{Cursor, Read, Write},
    path::PathBuf,
};

use drawing_function_api::{Argument, Value, check_svg_limits};
use image::{
    DynamicImage, ExtendedColorType, ImageDecoder, ImageEncoder, ImageError, ImageFormat, Limits,
    codecs::{
        jpeg::JpegEncoder,
        png::{PngDecoder, PngEncoder},
    },
};
use serde::{Deserialize, Serialize};
use serde_json::Number;
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

use crate::object::Flip;
use crate::{
    BackgroundImage, BackgroundPlacement, BlendMode, DrawingObject, ImageObject, LetterSpacing,
    LineHeight, Object, ObjectId, Opacity, RgbColor, Rotation, RotationError, Sheet, SheetSize,
    TextAlign, TextObject, WritingMode,
    drawing_object::plugin_file_name,
    frame::Frame,
    hundredths::Hundredths,
    image_object::DecodedImage,
    text_format::TextFormat,
    text_shadow::{ShadowBlur, ShadowOffset, TextShadow},
};

/// The extension of a save file, without the dot.
pub const ZINE_EXTENSION: &str = "zine";
/// The most bytes that a save file may have, and that its contents may take when unpacked.
pub const MAX_SAVE_FILE_SIZE: u64 = 512 * 1024 * 1024;
const VERSION: u32 = 1;
const MANIFEST_NAME: &str = "manifest.json";
const THUMBNAIL_NAME: &str = "thumbnail.jpg";
const THUMBNAIL_QUALITY: u8 = 85;
const BACKGROUND_IMAGE_FILE: &str = "images/background.png";

#[derive(Serialize, Deserialize)]
struct Manifest {
    version: u32,
    sheet: SheetEntry,
    objects: Vec<ObjectEntry>,
}

#[derive(Deserialize)]
struct VersionEntry {
    version: Number,
}

#[derive(Serialize, Deserialize)]
struct SheetEntry {
    width: u32,
    height: u32,
    #[serde(default)]
    background: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    background_image: Option<BackgroundImageEntry>,
}

#[derive(Serialize, Deserialize)]
struct BackgroundImageEntry {
    file: String,
    name: String,
    placement: PlacementEntry,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum PlacementEntry {
    Actual,
    Fit,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum ObjectEntry {
    Image {
        x: FrameNumber,
        y: FrameNumber,
        width: FrameNumber,
        height: FrameNumber,
        file: String,
        name: String,
        #[serde(flatten)]
        look: LookEntry,
    },
    Text {
        x: FrameNumber,
        y: FrameNumber,
        width: FrameNumber,
        height: FrameNumber,
        font_size: u32,
        font_family: Option<String>,
        #[serde(default)]
        color: Option<String>,
        #[serde(default)]
        bold: Option<bool>,
        #[serde(default)]
        italic: Option<bool>,
        #[serde(default)]
        align: Option<String>,
        #[serde(flatten)]
        shadow: ShadowEntry,
        #[serde(default)]
        letter_spacing: Option<i32>,
        #[serde(default)]
        line_height: Option<u32>,
        #[serde(default)]
        writing_mode: Option<String>,
        text: String,
        #[serde(flatten)]
        look: LookEntry,
    },
    Drawing {
        x: FrameNumber,
        y: FrameNumber,
        width: FrameNumber,
        height: FrameNumber,
        plugin: String,
        plugin_version: u32,
        arguments: Vec<ArgumentEntry>,
        file: String,
        #[serde(flatten)]
        look: LookEntry,
    },
}

#[derive(Serialize, Deserialize)]
struct ArgumentEntry {
    name: String,
    #[serde(flatten)]
    value: ValueEntry,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "lowercase")]
enum ValueEntry {
    Integer(i32),
    Float(f64),
    Choice(String),
    Color(String),
    Seed(u32),
}

impl ArgumentEntry {
    fn of(argument: &Argument) -> Self {
        Self {
            name: argument.name.clone(),
            value: match &argument.value {
                Value::Integer(value) => ValueEntry::Integer(*value),
                Value::Float(value) => ValueEntry::Float(*value),
                Value::Choice(value) => ValueEntry::Choice(value.clone()),
                Value::Color(value) => ValueEntry::Color(value.clone()),
                Value::Seed(value) => ValueEntry::Seed(*value),
            },
        }
    }

    fn read(self) -> Result<Argument, ReadZineError> {
        let value = match self.value {
            ValueEntry::Integer(value) => Value::Integer(value),
            ValueEntry::Float(value) => Value::Float(value),
            ValueEntry::Choice(value) => Value::Choice(value),
            ValueEntry::Color(value) if is_color(&value) => Value::Color(value),
            ValueEntry::Color(_) => return Err(ReadZineError::Invalid),
            ValueEntry::Seed(value) => Value::Seed(value),
        };
        if self.name.is_empty() {
            return Err(ReadZineError::Invalid);
        }
        Ok(Argument {
            name: self.name,
            value,
        })
    }
}

#[derive(Serialize, Deserialize)]
struct LookEntry {
    #[serde(default)]
    opacity: Option<u32>,
    #[serde(default)]
    blend: Option<String>,
    #[serde(default)]
    rotation: Option<Number>,
    #[serde(default)]
    visible: Option<bool>,
    #[serde(default)]
    flip_horizontal: Option<bool>,
    #[serde(default)]
    flip_vertical: Option<bool>,
}

impl LookEntry {
    fn of(object: &Object) -> Self {
        Self {
            opacity: Some(object.opacity().get()),
            blend: Some(object.blend().name().to_owned()),
            rotation: Some(degrees_of(object.rotation())),
            visible: Some(object.is_visible()),
            flip_horizontal: Some(object.is_flipped_horizontally()),
            flip_vertical: Some(object.is_flipped_vertically()),
        }
    }

    fn rotation(&self) -> Result<Rotation, ReadZineError> {
        self.rotation
            .as_ref()
            .map_or(Ok(Rotation::ZERO), |degrees| {
                degrees
                    .as_f64()
                    .ok_or(RotationError)
                    .and_then(Rotation::from_degrees)
            })
            .map_err(|_| ReadZineError::Invalid)
    }

    fn flip(&self) -> Flip {
        Flip {
            horizontal: self.flip_horizontal.unwrap_or(false),
            vertical: self.flip_vertical.unwrap_or(false),
        }
    }

    fn visible(&self) -> bool {
        self.visible.unwrap_or(true)
    }

    fn opacity(&self) -> Result<Opacity, ReadZineError> {
        self.opacity
            .map_or(Ok(Opacity::FULL), Opacity::new)
            .map_err(|_| ReadZineError::Invalid)
    }

    fn blend(&self) -> Result<BlendMode, ReadZineError> {
        self.blend
            .as_deref()
            .map_or(Some(BlendMode::Normal), BlendMode::from_name)
            .ok_or(ReadZineError::Invalid)
    }
}

#[derive(Serialize, Deserialize)]
struct ShadowEntry {
    #[serde(default)]
    shadow: Option<bool>,
    #[serde(default)]
    shadow_x: Option<i32>,
    #[serde(default)]
    shadow_y: Option<i32>,
    #[serde(default)]
    shadow_blur: Option<u32>,
    #[serde(default)]
    shadow_color: Option<String>,
}

impl ShadowEntry {
    fn of(shadow: TextShadow) -> Self {
        Self {
            shadow: Some(shadow.on),
            shadow_x: Some(shadow.x.get()),
            shadow_y: Some(shadow.y.get()),
            shadow_blur: Some(shadow.blur.get()),
            shadow_color: Some(shadow.color.to_hex()),
        }
    }

    fn read(self) -> Result<TextShadow, ReadZineError> {
        let default = TextShadow::default();
        let offset = |value: Option<i32>| {
            value
                .map_or(Ok(ShadowOffset::default()), ShadowOffset::new)
                .map_err(|_| ReadZineError::Invalid)
        };
        Ok(TextShadow {
            on: self.shadow.unwrap_or_default(),
            x: offset(self.shadow_x)?,
            y: offset(self.shadow_y)?,
            blur: self
                .shadow_blur
                .map_or(Ok(ShadowBlur::default()), ShadowBlur::new)
                .map_err(|_| ReadZineError::Invalid)?,
            color: self
                .shadow_color
                .map_or(Some(default.color), |hex| RgbColor::from_hex(&hex))
                .ok_or(ReadZineError::Invalid)?,
        })
    }
}

/// Returns the bytes of the save file of a sheet.
///
/// `thumbnail` is a PNG of the sheet. It goes into the file as a JPEG.
/// The file has no thumbnail when `thumbnail` is [`None`] or is not a PNG.
///
/// # Panics
///
/// Panics when the sheet cannot be written. The types of the sheet do not let this happen.
pub fn write_zine(sheet: &Sheet, thumbnail: Option<&[u8]>) -> Vec<u8> {
    let mut images = Vec::new();
    let mut drawings = Vec::new();
    let objects = sheet
        .objects()
        .iter()
        .map(|object| match object {
            Object::Image(image) => {
                let file = format!("images/{}.png", images.len() + 1);
                images.push((
                    file.clone(),
                    png_of(image.pixels(), image.pixel_width(), image.pixel_height()),
                ));
                ObjectEntry::Image {
                    x: FrameNumber(image.frame.x),
                    y: FrameNumber(image.frame.y),
                    width: FrameNumber(image.frame.width),
                    height: FrameNumber(image.frame.height),
                    file,
                    name: image.file_name(),
                    look: LookEntry::of(object),
                }
            }
            Object::Drawing(drawing) => {
                let file = format!("drawings/{}.svg", drawings.len() + 1);
                drawings.push((file.clone(), drawing.svg.as_bytes().to_vec()));
                ObjectEntry::Drawing {
                    x: FrameNumber(drawing.frame.x),
                    y: FrameNumber(drawing.frame.y),
                    width: FrameNumber(drawing.frame.width),
                    height: FrameNumber(drawing.frame.height),
                    plugin: drawing.plugin().to_owned(),
                    plugin_version: drawing.plugin_version(),
                    arguments: drawing.arguments().iter().map(ArgumentEntry::of).collect(),
                    file,
                    look: LookEntry::of(object),
                }
            }
            Object::Text(text) => text_entry(text, object),
        })
        .collect();
    let background_image = sheet.background_image().map(|image| {
        images.push((
            BACKGROUND_IMAGE_FILE.to_owned(),
            png_of(image.pixels(), image.pixel_width(), image.pixel_height()),
        ));
        BackgroundImageEntry {
            file: BACKGROUND_IMAGE_FILE.to_owned(),
            name: image.file_name(),
            placement: match image.placement() {
                BackgroundPlacement::Actual => PlacementEntry::Actual,
                BackgroundPlacement::Fit => PlacementEntry::Fit,
            },
        }
    });
    let manifest = Manifest {
        version: VERSION,
        sheet: SheetEntry {
            width: sheet.size().width(),
            height: sheet.size().height(),
            background: Some(sheet.background().to_hex()),
            background_image,
        },
        objects,
    };
    let manifest = serde_json::to_vec_pretty(&manifest).expect("a manifest always turns into JSON");

    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    add_entry(
        &mut zip,
        MANIFEST_NAME,
        CompressionMethod::Deflated,
        &manifest,
    );
    for (file, svg) in drawings {
        add_entry(&mut zip, &file, CompressionMethod::Deflated, &svg);
    }
    for (file, png) in images {
        add_entry(&mut zip, &file, CompressionMethod::Stored, &png);
    }
    if let Some(jpeg) = thumbnail.and_then(jpeg_of) {
        add_entry(&mut zip, THUMBNAIL_NAME, CompressionMethod::Stored, &jpeg);
    }
    zip.finish()
        .expect("a zip file in memory can always be finished")
        .into_inner()
}

fn text_entry(text: &TextObject, object: &Object) -> ObjectEntry {
    ObjectEntry::Text {
        x: FrameNumber(text.frame.x),
        y: FrameNumber(text.frame.y),
        width: FrameNumber(text.frame.width),
        height: FrameNumber(text.frame.height),
        font_size: text.font_size(),
        font_family: text.font_family().map(str::to_owned),
        color: Some(text.color().to_hex()),
        bold: Some(text.is_bold()),
        italic: Some(text.is_italic()),
        align: Some(text.align().name().to_owned()),
        shadow: ShadowEntry::of(text.shadow()),
        letter_spacing: Some(text.letter_spacing().get()),
        line_height: text.line_height().get(),
        writing_mode: Some(text.writing_mode().name().to_owned()),
        text: text.text().to_owned(),
        look: LookEntry::of(object),
    }
}

fn add_entry(
    zip: &mut ZipWriter<Cursor<Vec<u8>>>,
    name: &str,
    compression: CompressionMethod,
    content: &[u8],
) {
    let options = SimpleFileOptions::default().compression_method(compression);
    zip.start_file(name, options)
        .and_then(|()| Ok(zip.write_all(content)?))
        .expect("an entry of a zip file in memory can always be written");
}

fn jpeg_of(png: &[u8]) -> Option<Vec<u8>> {
    let picture = image::load_from_memory_with_format(png, ImageFormat::Png)
        .ok()?
        .to_rgb8();
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, THUMBNAIL_QUALITY)
        .encode_image(&picture)
        .ok()?;
    Some(jpeg)
}

fn png_of(pixels: &[u8], width: u32, height: u32) -> Vec<u8> {
    let mut png = Vec::new();
    PngEncoder::new(&mut png)
        .write_image(pixels, width, height, ExtendedColorType::Rgba8)
        .expect("pixels that fill the width and the height always turn into PNG");
    png
}

/// The bytes are not a save file that this app can read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadZineError {
    /// The bytes are not a save file, or the file is broken.
    Invalid,
    /// A newer version of the app made the file. This app does not know its format.
    NewerVersion,
    /// The contents of the file take more bytes than the limit when they are unpacked.
    TooLarge,
}

/// Returns the sheet that the bytes of a save file hold.
///
/// The objects are in the stacking order of the file.
/// Their identities count from 0 at the bottom.
/// The file of an image is its file name, without a folder.
///
/// # Errors
///
/// Returns [`ReadZineError::Invalid`] when the bytes are not a save file.
/// Returns [`ReadZineError::NewerVersion`] when the version of the file is larger than
/// the version that this app knows.
/// Returns [`ReadZineError::TooLarge`] when the contents take more than `max_size` bytes
/// in total when they are unpacked. The contents are `manifest.json`, the PNG of each
/// image, and the pixels that the PNG decodes to. The size that the zip file declares is
/// not trusted.
pub fn read_zine(bytes: &[u8], max_size: u64) -> Result<Sheet, ReadZineError> {
    read_zine_from(bytes, max_size, 0)
}

/// Returns the sheet that the bytes of a save file hold, as [`read_zine`] does.
///
/// The identities of the objects count from `first_id` at the bottom.
///
/// # Errors
///
/// Returns the errors of [`read_zine`].
pub fn read_zine_from(bytes: &[u8], max_size: u64, first_id: u64) -> Result<Sheet, ReadZineError> {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).map_err(|_| ReadZineError::Invalid)?;
    let mut budget = max_size;
    let manifest = entry_of(&mut zip, MANIFEST_NAME, &mut budget)?;
    let VersionEntry { version } =
        serde_json::from_slice(&manifest).map_err(|_| ReadZineError::Invalid)?;
    check_version(&version)?;
    let manifest: Manifest =
        serde_json::from_slice(&manifest).map_err(|_| ReadZineError::Invalid)?;
    let size = SheetSize::new(manifest.sheet.width, manifest.sheet.height)
        .map_err(|_| ReadZineError::Invalid)?;
    let background = match manifest.sheet.background {
        None => RgbColor::WHITE,
        Some(hex) => RgbColor::from_hex(&hex).ok_or(ReadZineError::Invalid)?,
    };
    let background_image = manifest
        .sheet
        .background_image
        .map(|entry| background_image_of(&mut zip, entry, &mut budget))
        .transpose()?;
    let objects = manifest
        .objects
        .into_iter()
        .zip(first_id..)
        .map(|(entry, id)| object_of(&mut zip, entry, ObjectId(id), &mut budget))
        .collect::<Result<_, _>>()?;
    Ok(Sheet::new(size, objects, background, background_image))
}

fn background_image_of(
    zip: &mut ZipArchive<Cursor<&[u8]>>,
    entry: BackgroundImageEntry,
    budget: &mut u64,
) -> Result<BackgroundImage, ReadZineError> {
    let image = decode_png(&entry_of(zip, &entry.file, budget)?, budget)?;
    let mut image = BackgroundImage::new(PathBuf::from(file_name_of(&entry.name)), image);
    image.placement = match entry.placement {
        PlacementEntry::Actual => BackgroundPlacement::Actual,
        PlacementEntry::Fit => BackgroundPlacement::Fit,
    };
    Ok(image)
}

fn check_version(version: &Number) -> Result<(), ReadZineError> {
    let is_newer = match version.as_u64() {
        Some(0) => return Err(ReadZineError::Invalid),
        Some(version) => version > u64::from(VERSION),
        None if is_integer_above_u64(version) => true,
        None => return Err(ReadZineError::Invalid),
    };
    if is_newer {
        return Err(ReadZineError::NewerVersion);
    }
    Ok(())
}

fn is_integer_above_u64(number: &Number) -> bool {
    number
        .as_f64()
        .is_some_and(|number| number >= u64::MAX as f64)
}

fn file_name_of(name: &str) -> &str {
    name.rsplit(['/', '\\']).next().unwrap_or(name)
}

fn entry_of(
    zip: &mut ZipArchive<Cursor<&[u8]>>,
    name: &str,
    budget: &mut u64,
) -> Result<Vec<u8>, ReadZineError> {
    let mut content = Vec::new();
    zip.by_name(name)
        .map_err(|_| ReadZineError::Invalid)?
        .take(budget.saturating_add(1))
        .read_to_end(&mut content)
        .map_err(|_| ReadZineError::Invalid)?;
    *budget = budget
        .checked_sub(content.len() as u64)
        .ok_or(ReadZineError::TooLarge)?;
    Ok(content)
}

fn object_of(
    zip: &mut ZipArchive<Cursor<&[u8]>>,
    entry: ObjectEntry,
    id: ObjectId,
    budget: &mut u64,
) -> Result<Object, ReadZineError> {
    match entry {
        ObjectEntry::Drawing {
            x,
            y,
            width,
            height,
            plugin,
            plugin_version,
            arguments,
            file,
            look,
        } => {
            let svg = String::from_utf8(entry_of(zip, &file, budget)?)
                .map_err(|_| ReadZineError::Invalid)?;
            Ok(Object::Drawing(DrawingObject {
                id,
                plugin: non_empty(Some(plugin_file_name(&plugin).to_owned()))?.unwrap_or_default(),
                plugin_version: positive(plugin_version)?,
                arguments: arguments
                    .into_iter()
                    .map(ArgumentEntry::read)
                    .collect::<Result<_, _>>()?,
                is_svg_over_limit: check_svg_limits(&svg).is_err(),
                svg: svg.into(),
                frame: frame_of(x, y, width, height)?,
                opacity: look.opacity()?,
                rotation: look.rotation()?,
                blend: look.blend()?,
                visible: look.visible(),
                flip: look.flip(),
            }))
        }
        ObjectEntry::Image {
            x,
            y,
            width,
            height,
            file,
            name,
            look,
        } => {
            let DecodedImage {
                width: pixel_width,
                height: pixel_height,
                pixels,
            } = decode_png(&entry_of(zip, &file, budget)?, budget)?;
            Ok(Object::Image(ImageObject {
                id,
                path: PathBuf::from(file_name_of(&name)),
                frame: frame_of(x, y, width, height)?,
                pixel_width,
                pixel_height,
                pixels,
                opacity: look.opacity()?,
                rotation: look.rotation()?,
                blend: look.blend()?,
                visible: look.visible(),
                flip: look.flip(),
            }))
        }
        ObjectEntry::Text {
            x,
            y,
            width,
            height,
            font_size,
            font_family,
            color,
            bold,
            italic,
            align,
            shadow,
            letter_spacing,
            line_height,
            writing_mode,
            text,
            look,
        } => Ok(Object::Text(TextObject {
            id,
            text,
            font_size: positive(font_size)?,
            font_family: non_empty(font_family)?,
            color: color
                .map_or(Some(RgbColor::BLACK), |hex| RgbColor::from_hex(&hex))
                .ok_or(ReadZineError::Invalid)?,
            format: text_format_of(bold, italic, align, letter_spacing, line_height)?,
            shadow: shadow.read()?,
            frame: frame_of(x, y, width, height)?,
            opacity: look.opacity()?,
            rotation: look.rotation()?,
            blend: look.blend()?,
            visible: look.visible(),
            flip: look.flip(),
            writing_mode: writing_mode
                .map_or(Some(WritingMode::default()), |name| {
                    WritingMode::from_name(&name)
                })
                .ok_or(ReadZineError::Invalid)?,
        })),
    }
}

fn degrees_of(rotation: Rotation) -> Number {
    let tenths = rotation.tenths();
    if tenths % 10 == 0 {
        return Number::from(tenths / 10);
    }
    Number::from_f64(rotation.degrees()).expect("contract: a rotation is finite")
}

fn frame_of(
    x: FrameNumber,
    y: FrameNumber,
    width: FrameNumber,
    height: FrameNumber,
) -> Result<Frame, ReadZineError> {
    let place = |value: FrameNumber| {
        (Frame::MIN_PLACE..=Frame::MAX_PLACE)
            .contains(&value.0)
            .then_some(value.0)
            .ok_or(ReadZineError::Invalid)
    };
    let size = |value: FrameNumber| {
        (Hundredths::from_pixels(1)..=Frame::MAX_SIZE)
            .contains(&value.0)
            .then_some(value.0)
            .ok_or(ReadZineError::Invalid)
    };
    Ok(Frame {
        x: place(x)?,
        y: place(y)?,
        width: size(width)?,
        height: size(height)?,
    })
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(try_from = "f64", into = "Number")]
struct FrameNumber(Hundredths);

impl TryFrom<f64> for FrameNumber {
    type Error = &'static str;

    fn try_from(pixels: f64) -> Result<Self, Self::Error> {
        let hundredths = (pixels * 100.).round();
        if hundredths / 100. != pixels {
            return Err("not a number of hundredths");
        }
        Ok(Self(Hundredths(hundredths as i64)))
    }
}

impl From<FrameNumber> for Number {
    fn from(value: FrameNumber) -> Self {
        let Hundredths(hundredths) = value.0;
        if hundredths % 100 == 0 {
            return Number::from(hundredths / 100);
        }
        Number::from_f64(value.0.pixels()).expect("contract: a frame value is finite")
    }
}

fn text_format_of(
    bold: Option<bool>,
    italic: Option<bool>,
    align: Option<String>,
    letter_spacing: Option<i32>,
    line_height: Option<u32>,
) -> Result<TextFormat, ReadZineError> {
    Ok(TextFormat {
        bold: bold.unwrap_or_default(),
        italic: italic.unwrap_or_default(),
        align: align
            .map_or(Some(TextAlign::default()), |name| {
                TextAlign::from_name(&name)
            })
            .ok_or(ReadZineError::Invalid)?,
        letter_spacing: letter_spacing
            .map_or(Ok(LetterSpacing::default()), LetterSpacing::new)
            .map_err(|_| ReadZineError::Invalid)?,
        line_height: line_height
            .map_or(Ok(LineHeight::default()), LineHeight::new)
            .map_err(|_| ReadZineError::Invalid)?,
    })
}

fn decode_png(bytes: &[u8], budget: &mut u64) -> Result<DecodedImage, ReadZineError> {
    let mut limits = Limits::no_limits();
    limits.max_alloc = Some(*budget);
    let decoder =
        PngDecoder::with_limits(Cursor::new(bytes), limits).map_err(|error| match error {
            ImageError::Limits(_) => ReadZineError::TooLarge,
            _ => ReadZineError::Invalid,
        })?;
    *budget = budget
        .checked_sub(decoder.total_bytes())
        .ok_or(ReadZineError::TooLarge)?;
    match DynamicImage::from_decoder(decoder) {
        Ok(DynamicImage::ImageRgba8(image)) => Ok(DecodedImage::from_rgba(image)),
        _ => Err(ReadZineError::Invalid),
    }
}

fn non_empty(name: Option<String>) -> Result<Option<String>, ReadZineError> {
    if name.as_deref() == Some("") {
        return Err(ReadZineError::Invalid);
    }
    Ok(name)
}

fn is_color(value: &str) -> bool {
    value.len() == 6 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn positive(value: u32) -> Result<u32, ReadZineError> {
    if value == 0 {
        return Err(ReadZineError::Invalid);
    }
    Ok(value)
}
