//! Soft shapes and text on a transparent bitmap. No platform code.

use ab_glyph::{Font as _, FontVec, ScaleFont as _};
use tiny_skia::{
    Color, FillRule, FilterQuality, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Stroke,
    Transform,
};

pub type Font = FontVec;
pub type Rgb = (u8, u8, u8);

#[derive(Clone, Copy)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Area {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }

    fn inset(&self, by: f32) -> Self {
        Self::new(
            self.x + by,
            self.y + by,
            self.w - 2.0 * by,
            self.h - 2.0 * by,
        )
    }
}

/// A drawing surface measured in units at 100 % zoom.
pub struct Canvas {
    pub pixmap: Pixmap,
    scale: f32,
}

fn paint(color: Rgb, alpha: u8) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color(Color::from_rgba8(color.0, color.1, color.2, alpha));
    paint.anti_alias = true;
    paint
}

/// Rectangle with rounded corners. A radius of half the side makes a circle.
fn rounded(a: Area, radius: f32) -> Option<Path> {
    let r = radius.min(a.w / 2.0).min(a.h / 2.0).max(0.0);
    // Distance of the control points that best imitates a quarter circle.
    let k = r * 0.447_715;
    let (l, t, right, bottom) = (a.x, a.y, a.x + a.w, a.y + a.h);
    let mut p = PathBuilder::new();
    p.move_to(l + r, t);
    p.line_to(right - r, t);
    p.cubic_to(right - k, t, right, t + k, right, t + r);
    p.line_to(right, bottom - r);
    p.cubic_to(right, bottom - k, right - k, bottom, right - r, bottom);
    p.line_to(l + r, bottom);
    p.cubic_to(l + k, bottom, l, bottom - k, l, bottom - r);
    p.line_to(l, t + r);
    p.cubic_to(l, t + k, l + k, t, l + r, t);
    p.close();
    p.finish()
}

/// Three box blurs look like a Gaussian and cost the same for any radius.
fn blur(pixmap: &mut Pixmap, radius: usize) {
    if radius == 0 {
        return;
    }
    let (w, h) = (pixmap.width() as usize, pixmap.height() as usize);
    let data = pixmap.data_mut();
    let mut line = Vec::new();
    for _ in 0..3 {
        for (count, length, step, stride) in [(h, w, 4, w * 4), (w, h, w * 4, 4)] {
            for n in 0..count {
                for channel in 0..4 {
                    let start = n * stride + channel;
                    line.clear();
                    line.extend((0..length).map(|i| data[start + i * step]));
                    let size = 2 * radius + 1;
                    let mut sum: usize =
                        line.iter().take(radius + 1).map(|&v| usize::from(v)).sum();
                    for i in 0..length {
                        data[start + i * step] = (sum / size) as u8;
                        if i + radius + 1 < length {
                            sum += usize::from(line[i + radius + 1]);
                        }
                        if i >= radius {
                            sum -= usize::from(line[i - radius]);
                        }
                    }
                }
            }
        }
    }
}

impl Canvas {
    pub fn new(width: f32, height: f32, scale: f32) -> Option<Self> {
        let pixmap = Pixmap::new((width * scale) as u32, (height * scale) as u32)?;
        Some(Self { pixmap, scale })
    }

    fn transform(&self) -> Transform {
        Transform::from_scale(self.scale, self.scale)
    }

    pub fn fill(&mut self, a: Area, radius: f32, color: Rgb, alpha: u8) {
        if let Some(path) = rounded(a, radius) {
            let t = self.transform();
            self.pixmap
                .fill_path(&path, &paint(color, alpha), FillRule::Winding, t, None);
        }
    }

    pub fn outline(&mut self, a: Area, radius: f32, width: f32, color: Rgb, alpha: u8) {
        if let Some(path) = rounded(a, radius) {
            let stroke = Stroke {
                width,
                ..Stroke::default()
            };
            let t = self.transform();
            self.pixmap
                .stroke_path(&path, &paint(color, alpha), &stroke, t, None);
        }
    }

    /// Blurred copy of a shape: a shadow, or a glow when not displaced.
    #[allow(clippy::too_many_arguments)]
    pub fn shadow(
        &mut self,
        a: Area,
        radius: f32,
        (dx, dy): (f32, f32),
        softness: f32,
        color: Rgb,
        alpha: u8,
    ) {
        let moved = Area::new(a.x + dx, a.y + dy, a.w, a.h);
        let Some(path) = rounded(moved, radius) else {
            return;
        };
        self.blurred(moved.inset(-1.5 * softness), softness, |layer, t| {
            layer.fill_path(&path, &paint(color, alpha), FillRule::Winding, t, None);
        });
    }

    /// Draws on a layer covering `bounds`, blurs it and lays it on the surface.
    fn blurred(&mut self, bounds: Area, softness: f32, draw: impl FnOnce(&mut Pixmap, Transform)) {
        let x = (bounds.x * self.scale).floor() as i32;
        let y = (bounds.y * self.scale).floor() as i32;
        let width = (bounds.w * self.scale).ceil() as u32 + 1;
        let height = (bounds.h * self.scale).ceil() as u32 + 1;
        let Some(mut layer) = Pixmap::new(width, height) else {
            return;
        };
        draw(
            &mut layer,
            self.transform().post_translate(-x as f32, -y as f32),
        );
        blur(&mut layer, (softness * self.scale / 2.0) as usize);
        let settings = PixmapPaint {
            quality: FilterQuality::Nearest,
            ..PixmapPaint::default()
        };
        self.pixmap
            .draw_pixmap(x, y, layer.as_ref(), &settings, Transform::identity(), None);
    }

    /// Neumorphic surface: light comes from the top left.
    pub fn raised(&mut self, a: Area, radius: f32, depth: f32, color: Rgb) {
        self.shadow(
            a,
            radius,
            (-depth, -depth),
            depth * 2.0,
            (255, 255, 255),
            255,
        );
        self.shadow(a, radius, (depth, depth), depth * 2.0, (148, 163, 190), 190);
        self.fill(a, radius, color, 255);
    }

    /// The opposite of `raised`: a hollow, used for places to type in.
    pub fn sunken(&mut self, a: Area, radius: f32, color: Rgb) {
        self.fill(a, radius, (188, 198, 217), 255);
        self.fill(
            Area::new(a.x + 3.0, a.y + 3.0, a.w - 3.0, a.h - 3.0),
            radius,
            (255, 255, 255),
            255,
        );
        self.fill(a.inset(2.0), radius - 2.0, color, 255);
    }

    /// Glowing frame around the control to click.
    pub fn halo(&mut self, a: Area, radius: f32, color: Rgb, strength: f32) {
        let alpha = (200.0 * strength.clamp(0.0, 1.0)) as u8;
        let ring = a.inset(-5.0);
        if let Some(path) = rounded(ring, radius + 5.0) {
            self.blurred(ring.inset(-22.0), 14.0, |layer, t| {
                let stroke = Stroke {
                    width: 9.0,
                    ..Stroke::default()
                };
                layer.stroke_path(&path, &paint(color, alpha), &stroke, t, None);
            });
        }
        self.outline(ring, radius + 5.0, 6.0, (255, 255, 255), 255);
        self.outline(ring, radius + 5.0, 3.0, color, 255);
    }

    /// Writes `text` centred in `area`, wrapping and dropping what does not fit.
    pub fn text(&mut self, font: &Font, text: &str, area: Area, size: f32, color: Rgb) {
        self.write(font, text, area, size, color, true);
    }

    /// Like `text`, but every line starts at the left edge.
    pub fn text_left(&mut self, font: &Font, text: &str, area: Area, size: f32, color: Rgb) {
        self.write(font, text, area, size, color, false);
    }

    fn write(&mut self, font: &Font, text: &str, area: Area, size: f32, color: Rgb, centred: bool) {
        // `size` is the em size, as in design tools.
        let em = font.units_per_em().unwrap_or(1000.0);
        let px = size * self.scale * font.height_unscaled() / em;
        let font = font.as_scaled(px);
        let width = |s: &str| -> f32 {
            s.chars()
                .map(|c| font.h_advance(font.glyph_id(c)))
                .sum::<f32>()
        };
        let mut lines: Vec<String> = Vec::new();
        for word in text.split_whitespace() {
            match lines.last_mut() {
                Some(line) if width(&format!("{line} {word}")) <= area.w * self.scale => {
                    line.push(' ');
                    line.push_str(word);
                }
                _ => lines.push(word.to_owned()),
            }
        }
        let height = size * self.scale * 1.35;
        lines.truncate(((area.h * self.scale / height) as usize).max(1));
        // Centred text sits in the middle of its area; left-aligned starts on top.
        let free = area.h * self.scale - height * lines.len() as f32;
        let top = area.y * self.scale + if centred { free / 2.0 } else { 0.0 };
        let middle = (height + font.ascent() + font.descent()) / 2.0;
        for (row, line) in lines.iter().enumerate() {
            let baseline = top + height * row as f32 + middle;
            let spare = if centred {
                (area.w * self.scale - width(line)) / 2.0
            } else {
                0.0
            };
            let mut x = area.x * self.scale + spare;
            for c in line.chars() {
                let id = font.glyph_id(c);
                let glyph = id.with_scale_and_position(px, ab_glyph::point(x, baseline));
                if let Some(outline) = font.font.outline_glyph(glyph) {
                    let origin = outline.px_bounds().min;
                    outline.draw(|gx, gy, coverage| {
                        self.blend(
                            origin.x as i32 + gx as i32,
                            origin.y as i32 + gy as i32,
                            coverage,
                            color,
                        );
                    });
                }
                x += font.h_advance(id);
            }
        }
    }

    /// Premultiplied "source over" of one pixel.
    fn blend(&mut self, x: i32, y: i32, coverage: f32, color: Rgb) {
        let (w, h) = (self.pixmap.width() as i32, self.pixmap.height() as i32);
        if x < 0 || y < 0 || x >= w || y >= h {
            return;
        }
        let a = (coverage.clamp(0.0, 1.0) * 255.0) as u32;
        let at = ((y * w + x) * 4) as usize;
        let data = self.pixmap.data_mut();
        for (channel, value) in [color.0, color.1, color.2, 255].into_iter().enumerate() {
            let old = u32::from(data[at + channel]);
            data[at + channel] = ((u32::from(value) * a + old * (255 - a)) / 255) as u8;
        }
    }
}

pub fn load_font(bytes: Vec<u8>) -> Option<Font> {
    FontVec::try_from_vec(bytes).ok()
}
