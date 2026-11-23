//! The user's own pictures: opened once, kept with the settings (as PNG,
//! base64) so they survive a restart, also in the browser. Each can be the
//! label's content or an icon beside the text (see [`icons::custom`]).

use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use katasymbol_core::icons;
use katasymbol_core::label::Picture;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

/// Room for pictures in the settings (the browser keeps ~5 MB per site).
const MAX_BYTES: usize = 3_000_000;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct UserImage {
    pub id: u32,
    pub name: String,
    /// Grayscale PNG, base64.
    png: String,
    pub threshold: u8,
    pub dither: bool,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Library {
    pub images: Vec<UserImage>,
    next_id: u32,
    /// Decoded pictures by id.
    #[serde(skip)]
    cache: HashMap<u32, Picture>,
    /// Bumped on every change, so pages and thumbnails get redrawn.
    #[serde(skip)]
    pub rev: u64,
}

impl Library {
    /// Add `pic` (already trimmed and downscaled) named after its file.
    pub fn add(&mut self, name: &str, pic: &Picture) -> Result<u32, String> {
        let png = crate::render::encode_gray_png(pic)?;
        let used: usize = self.images.iter().map(|i| i.png.len()).sum();
        let b64 = B64.encode(png);
        if used + b64.len() > MAX_BYTES {
            return Err("Kein Platz mehr für Bilder – bitte erst ein paar aus der Sammlung löschen.".into());
        }
        let id = self.next_id.max(self.images.iter().map(|i| i.id + 1).max().unwrap_or(0));
        self.next_id = id + 1;
        let stem = name.rsplit_once('.').map_or(name, |(s, _)| s);
        self.images.push(UserImage { id, name: stem.to_owned(), png: b64, threshold: pic.threshold, dither: pic.dither });
        self.cache.insert(id, pic.clone());
        self.rev += 1;
        Ok(id)
    }

    pub fn remove(&mut self, id: u32) {
        self.images.retain(|i| i.id != id);
        self.cache.remove(&id);
        self.rev += 1;
    }

    pub fn get(&self, id: u32) -> Option<&UserImage> {
        self.images.iter().find(|i| i.id == id)
    }

    /// Change how picture `id` prints.
    pub fn set_look(&mut self, id: u32, threshold: u8, dither: bool) {
        if let Some(i) = self.images.iter_mut().find(|i| i.id == id)
            && (i.threshold, i.dither) != (threshold, dither)
        {
            i.threshold = threshold;
            i.dither = dither;
            self.rev += 1;
        }
    }

    /// Picture `id` with its print settings.
    pub fn picture(&mut self, id: u32) -> Option<Arc<Picture>> {
        let img = self.images.iter().find(|i| i.id == id)?;
        let (threshold, dither) = (img.threshold, img.dither);
        if !self.cache.contains_key(&id) {
            let pic = crate::render::decode_gray_png(&B64.decode(&img.png).ok()?).ok()?;
            self.cache.insert(id, pic);
        }
        let base = self.cache.get(&id)?;
        Some(Arc::new(Picture { threshold, dither, ..base.clone() }))
    }

    /// Name of the picture behind icon `ch`, if it is one of the user's.
    pub fn icon_name(&self, ch: char) -> Option<&str> {
        icons::custom_id(ch).and_then(|id| self.get(id)).map(|i| i.name.as_str())
    }
}
