use std::{
    cell::RefCell,
    collections::{BTreeSet, HashMap},
    rc::Rc,
};

use skia_safe::{Canvas, FontMgr, textlayout::FontCollection};
#[cfg(feature = "testing")]
use skia_safe::{Data, textlayout::TypefaceFontProvider};
use sss_zine_document::{DrawingObject, Object, ObjectId, Sheet, TextObject};

use crate::{
    drawings::Drawings,
    images::Images,
    text::{TextLayout, TextSpec},
};

/// The fonts, and what was made from the objects to draw them fast.
///
/// It keeps the Skia image of each image, the read SVG and the bitmap of each drawing object,
/// and the layout of each text object. Drawing the same sheet again with the same value does
/// not make them again. The screen keeps one value while a sheet is shown. A PNG export can
/// draw with a new value or with the value of the screen.
///
/// It is not [`Send`] and not [`Sync`]. Make it, use it and drop it on one thread.
///
/// Drop it only after every canvas that it drew on has finished drawing. The images on the
/// canvas borrow the pixels that this value holds. A recording canvas must be played back
/// first, and a GPU canvas must be flushed first.
pub struct Resources {
    fonts: FontCollection,
    font_manager: FontMgr,
    fallback_families: Vec<String>,
    pub(crate) images: Images,
    pub(crate) drawings: Drawings,
    texts: RefCell<HashMap<ObjectId, Rc<TextLayout>>>,
    missing_fonts: RefCell<BTreeSet<String>>,
}

impl Resources {
    /// Makes resources that find the fonts of this machine.
    ///
    /// The fallback font families are those that Freya uses on this OS, so a text object
    /// without a font looks like the texts of the panels. They are used for the characters
    /// that the font of a text object does not have, and for a text object without a font.
    pub fn with_system_fonts() -> Self {
        let mut fonts = FontCollection::new();
        fonts.set_default_font_manager(FontMgr::default(), None);
        fonts.paragraph_cache_mut().turn_on(false);
        Self::with_fonts(fonts, FontMgr::default(), system_fallback_families())
    }

    /// Makes resources that have only one font, for the tests.
    ///
    /// `font` is the bytes of a font file. Every text is laid out and drawn with this font,
    /// also a text object with another font family, and the fonts of this machine are not
    /// used. So a layout has the same boxes on every machine.
    ///
    /// # Panics
    ///
    /// Panics when `font` is not a font file that Skia can read.
    #[cfg(feature = "testing")]
    pub fn with_only_font(font: &[u8]) -> Self {
        let typeface = FontMgr::default()
            .new_from_data(Data::new_copy(font), None)
            .expect("the bytes are a font file");
        let family = typeface.family_name();
        let mut provider = TypefaceFontProvider::new();
        provider.register_typeface(typeface, Some(family.as_str()));
        let manager: FontMgr = provider.into();
        let mut fonts = FontCollection::new();
        fonts.set_asset_font_manager(Some(manager.clone()));
        fonts.disable_font_fallback();
        fonts.paragraph_cache_mut().turn_on(false);
        Self::with_fonts(fonts, manager, vec![family])
    }

    fn with_fonts(
        fonts: FontCollection,
        font_manager: FontMgr,
        fallback_families: Vec<String>,
    ) -> Self {
        Self {
            fonts,
            font_manager,
            fallback_families,
            images: Images::default(),
            drawings: Drawings::default(),
            texts: RefCell::default(),
            missing_fonts: RefCell::default(),
        }
    }

    /// Makes ready what the objects of `sheet` need, and drops what no object of it needs.
    ///
    /// The screen calls it each time the sheet changes. [`draw_sheet`](crate::draw_sheet) calls
    /// it by itself. It also decides which drawing objects are light enough to be painted
    /// without a bitmap (ADR 015).
    pub fn prepare(&self, sheet: &Sheet) {
        self.images.keep_only(sheet);
        self.drawings.keep_only(sheet);
        let ids: Vec<ObjectId> = sheet.objects().iter().map(Object::id).collect();
        self.texts.borrow_mut().retain(|id, _| ids.contains(id));
    }

    /// Keeps the bitmap of a drawing object as it is while the artist resizes the object.
    ///
    /// With [`None`], the bitmap of every drawing object follows the size of its frame again.
    pub fn hold_bitmap_of(&self, resized: Option<ObjectId>) {
        self.drawings.hold_bitmap_of(resized);
    }

    /// Returns the layout of a text object at a scale.
    ///
    /// `scale` is the number of pixels of the canvas for one pixel of the sheet.
    /// The layout is kept until the text object, or the scale, changes.
    pub fn text_layout(&self, text: &TextObject, scale: f32) -> Rc<TextLayout> {
        let spec = TextSpec::of(text, scale);
        let mut texts = self.texts.borrow_mut();
        if let Some(layout) = texts.get(&text.id()).filter(|layout| layout.is_of(&spec)) {
            return layout.clone();
        }
        let layout = Rc::new(TextLayout::new(
            spec,
            self.font_family_to_draw(text),
            &self.fonts,
            &self.fallback_families,
        ));
        texts.insert(text.id(), layout.clone());
        layout
    }

    /// Returns the font families of the laid out text objects that this machine does not have.
    ///
    /// Such a text is drawn with the fallback font families. The names are sorted.
    ///
    /// A name is added when [`text_layout`](Self::text_layout) makes a new layout for a text
    /// object with that font family. It does not add a name when it returns a kept layout.
    /// A name is never removed. [`prepare`](Self::prepare) does not remove it either, also
    /// after the text object is gone.
    pub fn missing_fonts(&self) -> Vec<String> {
        self.missing_fonts.borrow().iter().cloned().collect()
    }

    /// Returns whether the SVG of a drawing object can be read and drawn.
    pub fn has_picture(&self, drawing: &DrawingObject) -> bool {
        self.drawings.has_picture(drawing)
    }

    /// Draws the picture of a drawing object for a list, at the top left corner of the canvas.
    ///
    /// The picture is as large as fits in `size`, and keeps the ratio of the frame of the
    /// object. `size` is in the units of the canvas, and `pixel_scale` is the number of pixels
    /// for one unit. The bitmap of the picture is kept apart from the bitmap for the sheet.
    pub fn draw_drawing_thumbnail(
        &self,
        canvas: &Canvas,
        drawing: &DrawingObject,
        size: (f32, f32),
        pixel_scale: f32,
    ) {
        self.drawings
            .draw_thumbnail(canvas, drawing, size, pixel_scale);
    }

    /// Returns the font families that draw the characters that the font of a text object does
    /// not have, for the tests.
    #[cfg(feature = "testing")]
    pub fn fallback_families(&self) -> &[String] {
        &self.fallback_families
    }

    fn font_family_to_draw<'a>(&self, text: &'a TextObject) -> Option<&'a str> {
        let family = text.font_family()?;
        if self.font_manager.match_family(family).count() == 0 {
            self.missing_fonts.borrow_mut().insert(family.to_owned());
            return None;
        }
        Some(family)
    }
}

fn system_fallback_families() -> Vec<String> {
    let of_os: &[&str] = if cfg!(target_os = "windows") {
        &["Segoe UI", "Segoe UI Emoji"]
    } else if cfg!(target_os = "macos") {
        &[".AppleSystemUIFont"]
    } else if cfg!(target_os = "linux") {
        &["Ubuntu", "Adwaita Sans"]
    } else {
        &[]
    };
    of_os
        .iter()
        .chain(&["Noto Sans", "Arial"])
        .map(|family| (*family).to_owned())
        .collect()
}
