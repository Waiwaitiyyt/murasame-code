use crate::layers::layer;
use eframe::egui::*;
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

pub const INK: Color32 = Color32::from_rgb(61, 45, 78);
pub const PINK: Color32 = Color32::from_rgb(255, 199, 219);
pub const PAPER: Color32 = Color32::from_rgb(255, 249, 247);
pub struct Scene {
    textures: HashMap<String, TextureHandle>,
    pub pages: Vec<String>,
    pub index: usize,
    pub auto: bool,
    pub skip: bool,
    pub hidden: bool,
    since: Instant,
    full: bool,
}
impl Default for Scene {
    fn default() -> Self {
        Self {
            textures: HashMap::new(),
            pages: vec![],
            index: 0,
            auto: false,
            skip: false,
            hidden: false,
            since: Instant::now(),
            full: false,
        }
    }
}
impl Scene {
    pub fn say(&mut self, s: &str) {
        self.pages.clear();
        self.index = 0;
        self.full = false;
        self.since = Instant::now();
        self.hidden = false;
        let mut line = String::new();
        let mut width = 0;
        for ch in s.chars() {
            line.push(ch);
            width += if ch == '\n' {
                60
            } else if ch.is_ascii() {
                1
            } else {
                2
            };
            if width >= 152 || (width >= 90 && "。！？；\n".contains(ch)) {
                if !line.trim().is_empty() {
                    self.pages.push(std::mem::take(&mut line));
                } else {
                    line.clear()
                }
                width = 0;
            }
        }
        if !line.is_empty() || self.pages.is_empty() {
            self.pages.push(line);
        }
    }
    pub fn advance(&mut self) {
        if self.hidden {
            self.hidden = false;
            return;
        }
        if !self.full {
            self.full = true;
        } else if self.index + 1 < self.pages.len() {
            self.index += 1;
            self.full = false;
            self.since = Instant::now();
        }
    }
    pub fn line(&mut self, ctx: &Context) -> String {
        let elapsed = self.since.elapsed();
        let count = (elapsed.as_millis() / 32) as usize;
        let len = self.pages[self.index].chars().count();
        self.full |= self.skip || count >= len;
        if self.skip {
            self.index = self.pages.len() - 1;
            self.skip = false;
        }
        if self.auto
            && self.index + 1 < self.pages.len()
            && elapsed.as_millis() > len as u128 * 32 + 1500
        {
            self.advance();
        }
        if !self.full || self.auto && self.index + 1 < self.pages.len() {
            ctx.request_repaint_after(Duration::from_millis(32));
        }
        self.pages[self.index]
            .chars()
            .take(if self.full { usize::MAX } else { count })
            .collect()
    }
    fn texture(&mut self, ctx: &Context, key: &str, bytes: &[u8]) -> (TextureId, Vec2) {
        let tex = self.textures.entry(key.into()).or_insert_with(|| {
            let img = image::load_from_memory(bytes)
                .expect("embedded asset")
                .into_rgba8();
            let size = [img.width() as usize, img.height() as usize];
            ctx.load_texture(
                key,
                ColorImage::from_rgba_unmultiplied(size, img.as_raw()),
                TextureOptions::LINEAR,
            )
        });
        (tex.id(), tex.size_vec2())
    }
    pub fn paint(&mut self, ui: &Ui, background: usize, costume: usize, busy: bool) {
        let r = ui.max_rect();
        let painter = ui.painter();
        let uv = Rect::from_min_max(Pos2::ZERO, pos2(1., 1.));
        if background == 0 {
            landscape(painter, r);
        } else {
            let images: [&[u8]; 3] = [
                include_bytes!("../assets/backgrounds/pic01.jpg"),
                include_bytes!("../assets/backgrounds/pic02.jpg"),
                include_bytes!("../assets/backgrounds/pic03.jpg"),
            ];
            let (id, size) =
                self.texture(ui.ctx(), &format!("bg{background}"), images[background - 1]);
            let scale = (r.width() / size.x).max(r.height() / size.y);
            painter.image(
                id,
                Rect::from_center_size(r.center(), size * scale),
                uv,
                Color32::WHITE,
            );
        }
        let line = &self.pages[self.index];
        let face = if busy {
            "a_1548"
        } else {
            [
                ("错误", "a_1596"),
                ("失败", "b_1429"),
                ("可恶", "a_1620"),
                ("害羞", "a_1455"),
                ("喜欢", "a_1399"),
                ("拜托", "b_1616"),
                ("哼", "b_1475"),
                ("……", "b_1452"),
                ("？！", "b_1376"),
                ("！", "a_1368"),
                ("？", "a_1337"),
                ("完成", "b_1329"),
                ("谢谢", "b_1406"),
                ("呵呵", "a_1904"),
                ("嘿", "a_1644"),
                ("注意", "b_1524"),
                ("休息", "b_1352"),
                ("代码", "b_1306"),
                ("文件", "a_1292"),
            ]
            .into_iter()
            .find(|(word, _)| line.contains(word))
            .map(|(_, f)| f)
            .unwrap_or("a_1316")
        };
        let a = face.starts_with('a');
        let body = if a {
            ["a_1950", "a_1952", "a_1978"]
        } else {
            ["b_1715", "b_1716", "b_1717"]
        };
        let scale = r.height() / 1500.;
        let origin = pos2(r.center().x - 1880. * scale, r.top() - 1700. * scale);
        for key in [
            body[costume],
            face,
            if a { "a_1958" } else { "b_1719" },
            if a { "a_1273" } else { "b_1261" },
        ] {
            if matches!(key, "a_1958" | "b_1719") && !matches!(face, "a_1455" | "a_1399" | "b_1406")
            {
                continue;
            }
            let (bytes, x, y) = layer(key);
            let (id, size) = self.texture(ui.ctx(), key, bytes);
            painter.image(
                id,
                Rect::from_min_size(origin + vec2(x, y) * scale, size * scale),
                uv,
                Color32::WHITE,
            );
        }
        if self.textures.len() > 15 {
            self.textures.retain(|k, _| {
                !matches!(
                    k.as_str(),
                    "a_1950" | "a_1952" | "a_1978" | "b_1715" | "b_1716" | "b_1717"
                ) || k == body[costume]
            });
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paging() {
        let mut s = Scene::default();
        let msg = "测试原生对话。".repeat(40);
        s.say(&msg);
        assert_eq!(s.pages.concat(), msg);
        s.advance();
        assert_eq!(s.index, 0);
        s.advance();
        assert_eq!(s.index, 1);
    }
}

fn landscape(p: &Painter, r: Rect) {
    let at = |x: f32, y: f32| r.min + vec2(x * r.width(), y * r.height());
    let mut mesh = Mesh::default();
    for (pos, color) in [
        (r.left_top(), [151, 142, 192]),
        (r.right_top(), [211, 166, 190]),
        (r.right_bottom(), [255, 231, 188]),
        (r.left_bottom(), [254, 208, 206]),
    ] {
        mesh.colored_vertex(pos, Color32::from_rgb(color[0], color[1], color[2]));
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(2, 3, 0);
    p.add(mesh);
    let sun = at(0.79, 0.29);
    for (radius, opacity) in [(0.24, 15), (0.20, 25), (0.15, 215)] {
        p.circle_filled(
            sun,
            r.height() * radius,
            Color32::from_rgba_unmultiplied(255, 242, 211, opacity),
        );
    }
    for i in 0..12 {
        let x = ((i * 37) % 100) as f32 / 100.;
        let y = 0.23 + ((i * 19) % 27) as f32 / 100.;
        p.rect_filled(
            Rect::from_center_size(
                at(x, y),
                vec2(80. + i as f32 * 12., (i % 3 + 1) as f32 * 3.),
            ),
            8.,
            Color32::from_white_alpha(45),
        );
    }
    for layer in 0..3 {
        let l = layer as f32;
        let hill = |x: f32| {
            0.51 + l * 0.101 + 0.065 * (x * 11. + l * 4.).sin() + 0.023 * (x * 27. + l).cos()
        };
        let mut m = Mesh::default();
        let col = [
            Color32::from_rgb(183, 148, 177),
            Color32::from_rgb(142, 122, 161),
            Color32::from_rgb(100, 92, 134),
        ][layer];
        for i in 0..=150u32 {
            let x = i as f32 / 150.;
            m.colored_vertex(at(x, hill(x)), col);
            m.colored_vertex(at(x, 1.), col);
            if i > 0 {
                let j = i * 2;
                m.add_triangle(j - 2, j - 1, j);
                m.add_triangle(j - 1, j, j + 1);
            }
        }
        p.add(m);
    }
    // Shrine gate on the near ridge.
    let wood = Color32::from_rgb(105, 70, 101);
    let bar =
        |x, y, u, v, w| p.line_segment([at(x, y), at(u, v)], Stroke::new(r.height() * w, wood));
    bar(0.12, 0.38, 0.107, 0.75, 0.021);
    bar(0.255, 0.38, 0.268, 0.75, 0.021);
    bar(0.079, 0.457, 0.295, 0.457, 0.017);
    bar(0.187, 0.38, 0.187, 0.457, 0.019);
    bar(0.086, 0.385, 0.288, 0.385, 0.023);
    let points = (0..=50)
        .map(|i| {
            let t = i as f32 / 25. - 1.;
            at(0.187 + t * 0.13, 0.366 - 0.034 * t.powi(4))
        })
        .collect();
    p.add(Shape::line(points, Stroke::new(r.height() * 0.027, INK)));
    for i in 0..80 {
        let x = (i * 73 % 127) as f32 / 127.;
        let y = (i * i * 13 % 193) as f32 / 193.;
        if (0.32..0.68).contains(&x) {
            continue;
        }
        let size = (i % 6 + 2) as f32;
        p.line_segment(
            [
                at(x, y),
                at(x, y) + vec2(size, if i % 2 == 0 { size * 0.7 } else { -size * 0.6 }),
            ],
            Stroke::new(
                size * 0.65,
                Color32::from_rgba_unmultiplied(255, 229, 237, 190),
            ),
        );
    }
}
