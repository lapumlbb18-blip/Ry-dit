// crates/migui/src/font_native.rs
// Fuentes - v0.13.0
// ab_glyph con API correcta

use crate::Color;

// Intentar usar ab_glyph si está disponible
#[cfg(feature = "ab_glyph_feat")]
mod real_font {
    use ab_glyph::{point, Font, FontRef, PxScale, ScaleFont};
    use crate::Color;

    pub struct TextTexture {
        pub pixels: Vec<u8>,
        pub width: u32,
        pub height: u32,
    }

    pub struct NativeFontManager {
        font: Option<FontRef<'static>>,
    }

    impl NativeFontManager {
        pub fn new() -> Self {
            const FONT_CANDIDATES: &[&str] = &[
                // Termux (Infinix): TTF reales instalados en $PREFIX.
                "/data/data/com.termux/files/usr/share/fonts/TTF/DejaVuSans.ttf",
                "/data/data/com.termux/files/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
                "/data/data/com.termux/files/usr/share/fonts/TTF/DejaVuSansMono.ttf",
                // Android / Redmi Note 8.
                "/system/fonts/Roboto-Regular.ttf",
                "/system/fonts/DroidSans.ttf",
                "/system/fonts/NotoSans-Regular.ttf",
                // Desktop Linux / Windows / macOS.
                "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
                "C:/Windows/Fonts/arial.ttf",
                "/Library/Fonts/Arial.ttf",
            ];

            let font = FONT_CANDIDATES
                .iter()
                .find_map(|path| std::fs::read(path).ok())
                .and_then(|bytes| {
                    let leaked: &'static [u8] = Box::leak(bytes.into_boxed_slice());
                    FontRef::try_from_slice(leaked).ok()
                });

            Self { font }
        }

        /// Renderiza con ab_glyph cuando hay TTF; si no, usa un bitmap de respaldo.
        pub fn render_text(&self, text: &str, size: f32, color: Color) -> Option<TextTexture> {
            let font = match self.font.as_ref() {
                Some(font) => font,
                None => return render_fallback(text, size, color),
            };

            let scale = PxScale::from(size);
            let scaled = font.as_scaled(scale);
            let mut pen_x = 0.0f32;
            let mut outlines = Vec::new();

            for ch in text.chars() {
                let glyph = font.glyph_id(ch).with_scale_and_position(scale, point(pen_x, 0.0));
                pen_x += scaled.h_advance(glyph.id);
                if let Some(outline) = scaled.outline_glyph(glyph) {
                    outlines.push(outline);
                }
            }

            let width = (pen_x.ceil() as u32).max(1);
            let height = (scaled.height().ceil() as u32).max(1);
            let mut pixels = vec![0u8; (width * height * 4) as usize];

            for outline in outlines {
                let bb = outline.px_bounds();
                outline.draw(|gx, gy, coverage| {
                    let x = gx as i32 + bb.min.x as i32;
                    let y = gy as i32 + bb.min.y as i32;
                    if x < 0 || y < 0 || x as u32 >= width || y as u32 >= height {
                        return;
                    }
                    let idx = ((y as u32 * width + x as u32) * 4) as usize;
                    let alpha = (coverage * color.a as f32).round() as u8;
                    pixels[idx] = color.r;
                    pixels[idx + 1] = color.g;
                    pixels[idx + 2] = color.b;
                    pixels[idx + 3] = alpha;
                });
            }

            Some(TextTexture { pixels, width, height })
        }

        pub fn text_dimensions(&self, text: &str, size: f32) -> (u32, u32) {
            if let Some(font) = self.font.as_ref() {
                let scaled = font.as_scaled(PxScale::from(size));
                let width: f32 = text.chars().map(|ch| scaled.h_advance(font.glyph_id(ch))).sum();
                (width.ceil() as u32, scaled.height().ceil() as u32)
            } else {
                let char_w = (size as u32 / 2).max(4);
                (text.len() as u32 * char_w, size as u32)
            }
        }

        pub fn has_font(&self) -> bool { self.font.is_some() }
    }

    impl Default for NativeFontManager {
        fn default() -> Self { Self::new() }
    }

    fn render_fallback(text: &str, size: f32, color: Color) -> Option<TextTexture> {
        let char_w = (size as u32 / 2).max(4);
        let char_h = size as u32;
        let w = text.len() as u32 * char_w;
        let h = char_h;
        let mut pixels = vec![0u8; (w * h * 4) as usize];

        for (ci, ch) in text.chars().enumerate() {
            let ox = ci as u32 * char_w;
            for py in 0..h {
                for px in 0..char_w {
                    if (ch as u32 + px + py) % 3 != 0 {
                        let idx = ((py * w + ox + px) * 4) as usize;
                        pixels[idx] = color.r;
                        pixels[idx + 1] = color.g;
                        pixels[idx + 2] = color.b;
                        pixels[idx + 3] = 200;
                    }
                }
            }
        }

        Some(TextTexture { pixels, width: w, height: h })
    }
}

#[cfg(not(feature = "ab_glyph_feat"))]
mod bitmap_font {
    use crate::Color;

    /// Textura de texto renderizado
    pub struct TextTexture {
        pub pixels: Vec<u8>,
        pub width: u32,
        pub height: u32,
    }

    /// Gestor de fuentes
    pub struct NativeFontManager {
        has_font: bool,
    }

    impl NativeFontManager {
        pub fn new() -> Self {
            Self { has_font: false }
        }

        /// Renderizar texto como bitmap simple
        /// Cada carácter = bloque de color (placeholder hasta tener TTF real)
        pub fn render_text(&self, text: &str, size: f32, color: Color) -> Option<TextTexture> {
            let char_w = (size as u32 / 2).max(4);
            let char_h = size as u32;
            let w = text.len() as u32 * char_w;
            let h = char_h;
            let mut pixels = vec![0u8; (w * h * 4) as usize];

            for (ci, ch) in text.chars().enumerate() {
                // Dibujar bloque simple como representación del carácter
                let ox = ci as u32 * char_w;
                for py in 0..h {
                    for px in 0..char_w {
                        // Patrón simple basado en el carácter
                        let pattern = (ch as u32 + px + py) % 3;
                        if pattern != 0 {
                            let i = ((py * w + ox + px) * 4) as usize;
                            if i + 3 < pixels.len() {
                                pixels[i] = color.r;
                                pixels[i+1] = color.g;
                                pixels[i+2] = color.b;
                                pixels[i+3] = 200;
                            }
                        }
                    }
                }
            }

            Some(TextTexture { pixels, width: w, height: h })
        }

        pub fn text_dimensions(&self, text: &str, size: f32) -> (u32, u32) {
            let char_w = (size as u32 / 2).max(4);
            (text.len() as u32 * char_w, size as u32)
        }

        pub fn has_font(&self) -> bool { self.has_font }
    }

    impl Default for NativeFontManager {
        fn default() -> Self { Self::new() }
    }
}

#[cfg(feature = "ab_glyph_feat")]
pub use real_font::*;

#[cfg(not(feature = "ab_glyph_feat"))]
pub use bitmap_font::*;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_create() { let _ = NativeFontManager::new(); }
    #[test]
    fn test_render() {
        let m = NativeFontManager::new();
        let tex = m.render_text("Hola", 16.0, Color { r: 255, g: 255, b: 255, a: 255 });
        assert!(tex.is_some());
    }
}
