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
    pub full: bool,
    pub input_mode: bool,
    pub front: bool,
    pub log: bool,
    pub outfits: bool,
    pub focus: bool,
    finished: Option<Instant>,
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
            input_mode: true,
            front: true,
            log: false,
            outfits: false,
            focus: true,
            finished: None,
        }
    }
}
impl Scene {
    pub fn say(&mut self, s: &str) {
        self.input_mode = false;
        self.pages = dialogue(s);
        self.index = 0;
        self.hidden = false;
        self.reset();
    }
    fn reset(&mut self) {
        self.since = Instant::now();
        self.finished = None;
        self.full = false;
    }
    pub fn prompt(&mut self) {
        self.input_mode = true;
        self.skip = false;
        self.focus = true;
        self.hidden = false;
    }
    pub fn advance(&mut self) {
        if self.hidden {
            self.hidden = false;
            return;
        }
        if self.outfits {
            self.outfits = false;
            return;
        }
        if self.input_mode || self.log {
            return;
        }
        if !self.full {
            self.full = true;
            self.finished = Some(Instant::now());
        } else if self.index + 1 < self.pages.len() {
            self.index += 1;
            self.reset();
        } else {
            self.prompt();
        }
    }
    pub fn line(&mut self, ctx: &Context) -> String {
        let text = format!("「{}」", self.pages[self.index]);
        let n = (self.since.elapsed().as_millis() / 28) as usize;
        self.full |= self.skip || n >= text.chars().count();
        if self.full {
            let finished = self.finished.get_or_insert_with(Instant::now);
            let delay = if self.skip {
                70
            } else {
                (300 + (width(&text) * 32.) as u64).clamp(600, 3500)
            };
            if self.index + 1 == self.pages.len() {
                self.skip = false;
            } else if (self.auto || self.skip) && !self.log && !self.hidden {
                if finished.elapsed() >= Duration::from_millis(delay) {
                    self.advance();
                    ctx.request_repaint();
                    return String::new();
                }
                ctx.request_repaint_after(Duration::from_millis(28));
            }
            text
        } else {
            ctx.request_repaint_after(Duration::from_millis(28));
            text.chars().take(n).collect()
        }
    }
    pub fn texture(&mut self, ctx: &Context, key: &str, bytes: &[u8]) -> (TextureId, Vec2) {
        let tex = self.textures.entry(key.into()).or_insert_with(|| {
            let img = image::load_from_memory(bytes)
                .expect("embedded asset")
                .into_rgba8();
            let size = [img.width() as usize, img.height() as usize];
            ctx.load_texture(
                key,
                ColorImage {
                    size,
                    pixels: img.pixels().map(|p| rgba(p[0], p[1], p[2], p[3])).collect(),
                },
                TextureOptions::LINEAR,
            )
        });
        (tex.id(), tex.size_vec2())
    }
    pub fn paint(
        &mut self,
        ui: &Ui,
        background: usize,
        costume: usize,
        busy: bool,
        drawer: bool,
        wallpaper: Option<&TextureHandle>,
    ) {
        let r = ui.max_rect();
        let painter = ui.painter();
        let uv = Rect::from_min_max(Pos2::ZERO, pos2(1., 1.));
        if let Some(tex) = wallpaper {
            let scale = (r.width() / tex.size_vec2().x).max(r.height() / tex.size_vec2().y);
            painter.image(
                tex.id(),
                Rect::from_center_size(r.center(), tex.size_vec2() * scale),
                uv,
                Color32::WHITE,
            );
        } else if background == 0 {
            gradient(painter, r);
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
            if self.front {
                "b_1524"
            } else {
                "a_1548"
            }
        } else if line.is_empty() {
            "b_1329"
        } else {
            expression(line, self.front)
        };
        let a = face.starts_with('a');
        let body = if a {
            ["a_1950", "a_1952", "a_1978"]
        } else {
            ["b_1715", "b_1716", "b_1717"]
        };
        let pw = (r.width() * 0.17).clamp(130., 230.);
        let portrait = Rect::from_min_size(
            pos2(
                r.left() + (r.width() * 0.04).clamp(10., 70.),
                r.bottom() - pw * 1.25,
            ),
            vec2(pw, pw * 1.25),
        );
        for small in [false, true] {
            if small {
                if self.hidden {
                    break;
                }
                let h = (r.height() * 0.31).clamp(170., 300.);
                let mut m = Mesh::default();
                for (i, (t, alpha)) in [(0., 0), (0.16, 97), (0.42, 189), (1., 219)]
                    .into_iter()
                    .enumerate()
                {
                    let y = r.bottom() - h * (1. - t);
                    for x in [r.left(), r.right()] {
                        m.colored_vertex(pos2(x, y), rgba(92, 62, 88, alpha));
                    }
                    if i > 0 {
                        let j = i as u32 * 2;
                        m.add_triangle(j - 2, j - 1, j);
                        m.add_triangle(j - 1, j, j + 1);
                    }
                }
                painter.add(m);
            }
            let scale = if small { pw / 780. } else { r.height() / 1500. };
            let origin = if small {
                portrait.center() - vec2(1850., 2150.) * scale
            } else {
                pos2(r.center().x - 1880. * scale, r.top() - 1700. * scale)
            };
            for key in [
                body[costume],
                face,
                if a { "a_1958" } else { "b_1719" },
                if a { "a_1273" } else { "b_1261" },
            ] {
                if matches!(key, "a_1958" | "b_1719")
                    && !matches!(face, "a_1455" | "a_1399" | "b_1406" | "b_1616")
                {
                    continue;
                }
                let (bytes, x, y) = layer(key);
                let (id, size) = self.texture(ui.ctx(), key, bytes);
                let rect = Rect::from_min_size(origin + vec2(x, y) * scale, size * scale);
                if !small {
                    let id = if drawer {
                        // Match the drawer's backdrop blur without reading back the GPU frame.
                        self.textures
                            .entry(format!("blur/{key}"))
                            .or_insert_with(|| {
                                let mut raw = image::load_from_memory(bytes)
                                    .expect("embedded layer")
                                    .into_rgba8();
                                for px in raw.pixels_mut() {
                                    let a = u16::from(px[3]);
                                    for c in &mut px.0[..3] {
                                        *c = ((u16::from(*c) * a + 127) / 255) as u8;
                                    }
                                }
                                let small = image::imageops::thumbnail(
                                    &raw,
                                    (raw.width() / 5).max(1),
                                    (raw.height() / 5).max(1),
                                );
                                let soft = image::imageops::blur(&small, 0.75);
                                let pixels = ColorImage::from_rgba_premultiplied(
                                    [soft.width() as usize, soft.height() as usize],
                                    soft.as_raw(),
                                );
                                ui.ctx().load_texture(key, pixels, TextureOptions::LINEAR)
                            })
                            .id()
                    } else {
                        id
                    };
                    painter.image(id, rect, uv, Color32::WHITE);
                } else {
                    let mut mesh = Mesh::with_texture(id);
                    let split = portrait.bottom() - portrait.height() * 0.2;
                    let mut rows = vec![rect.top(), rect.bottom()];
                    if split > rect.top() && split < rect.bottom() {
                        rows.insert(1, split);
                    }
                    if portrait.bottom() > rect.top() && portrait.bottom() < rect.bottom() {
                        rows.pop();
                        rows.push(portrait.bottom());
                    }
                    for (i, y) in rows.into_iter().enumerate() {
                        let alpha =
                            ((portrait.bottom() - y) / (portrait.height() * 0.2)).clamp(0., 1.);
                        for x in [0., 1.] {
                            mesh.vertices.push(epaint::Vertex {
                                pos: pos2(rect.left() + x * rect.width(), y),
                                uv: pos2(x, (y - rect.top()) / rect.height()),
                                color: white((alpha * 255.) as u8),
                            });
                        }
                        if i > 0 {
                            let j = i as u32 * 2;
                            mesh.add_triangle(j - 2, j - 1, j);
                            mesh.add_triangle(j - 1, j, j + 1);
                        }
                    }
                    painter.with_clip_rect(portrait).add(mesh);
                }
            }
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

fn width(s: &str) -> f32 {
    s.chars()
        .map(|c| if c as u32 > 0x2e7f { 1. } else { 0.55 })
        .sum()
}
fn dialogue(s: &str) -> Vec<String> {
    let mut pages = vec![];
    let mut block = false;
    let mut table = false;
    for raw in s.lines() {
        let line = raw.trim();
        if line.starts_with("```") || line.starts_with("~~~") {
            block = !block;
            if block {
                pages.push("代码已经整理好了，放在记录里，打开 LOG 看看吧。".into());
            }
            continue;
        }
        if block {
            continue;
        }
        if line.starts_with('|') && line.matches('|').count() > 1 {
            if !table {
                pages.push("表格放在记录里了，打开 LOG 看看吧。".into());
            }
            table = true;
            continue;
        }
        table = false;
        let line = line
            .trim_start_matches(['#', '>', ' '])
            .replace("`", "")
            .replace("**", "");
        let mut current = String::new();
        let mut chunk = String::new();
        let mut chars = line.chars().peekable();
        let mut len = 0.;
        while let Some(ch) = chars.next() {
            let units = if ch as u32 > 0x2e7f { 1. } else { 0.55 };
            if len + units > 78. {
                if !current.is_empty() {
                    pages.push(std::mem::take(&mut current));
                }
                pages.push(std::mem::take(&mut chunk));
                len = 0.;
            }
            chunk.push(ch);
            len += units;
            let next = chars.peek().copied();
            let end = "。！？!?…".contains(ch)
                && !next.is_some_and(|c| "。！？!?…」』".contains(c))
                || ".;:".contains(ch) && next.is_some_and(char::is_whitespace);
            if end || next.is_none() {
                let part = chunk.trim();
                let space = if current.ends_with(|c: char| c.is_ascii()) {
                    " "
                } else {
                    ""
                };
                if !current.is_empty() && width(&current) + width(space) + width(part) > 46. {
                    pages.push(std::mem::take(&mut current));
                } else {
                    current.push_str(space);
                }
                current.push_str(part);
                chunk.clear();
                len = 0.;
            }
        }
        if !current.is_empty() {
            pages.push(current);
        }
    }
    if pages.is_empty() {
        pages.push(String::new())
    }
    pages
}
fn expression(s: &str, front: bool) -> &'static str {
    let s = s.to_lowercase();
    for (terms, id) in [
        (
            "失败|错误|报错|抱歉|对不起|无法|不行|异常|error|fail|sorry|unable|cannot|失敗|エラー",
            "a_1596",
        ),
        (
            "遗憾|可惜|难过|伤心|寂寞|unfortunately|sadly|残念|悲しい",
            "b_1429",
        ),
        ("可恶|生气|笨蛋|混蛋|バカ|怒|damn", "a_1620"),
        ("讨厌|过分|不理你|むぅ|ずるい|no fair", "b_1475"),
        ("又来|真是的|无语|まったく|seriously", "b_1452"),
        ("别误会|才不是|べ、|別に|不、不", "a_1399"),
        (
            "谢谢|喜欢|害羞|ありがと|好き|照れ|thank",
            if front { "b_1406" } else { "a_1455" },
        ),
        ("嘿嘿|呵呵|えへ|ふふ|hehe|haha", "a_1904"),
        ("哼|当然|当たり前|of course", "a_1644"),
        (
            "哇|诶|咦|wow|竟然|居然|なんと",
            if front { "b_1376" } else { "a_1368" },
        ),
        (
            "辛苦了|别担心|没关系|慢慢来|放心|お疲れ|安心|no worries",
            "b_1352",
        ),
        (
            "完成|搞定|好了|成功|通过|没问题|done|finished|success|pass|完了|できた",
            if front { "b_1329" } else { "a_1316" },
        ),
        ("拜托|求你|好不好|お願い|頼む", "b_1616"),
        ("？|?", "a_1337"),
    ] {
        if terms.split('|').any(|word| s.contains(word)) {
            return id;
        }
    }
    if front {
        "b_1306"
    } else {
        "a_1292"
    }
}
fn gradient(p: &Painter, r: Rect) {
    // CSS linear-gradient(160deg), sampled along the projected corner-to-corner axis.
    let axis = vec2(0.34202015, 0.9396926);
    let span = r.size().dot(axis);
    let mut m = Mesh::default();
    let perpendicular = axis.rot90() * r.size().length();
    for (t, c) in [
        (0., [243, 230, 236]),
        (0.48, [217, 205, 230]),
        (1., [183, 201, 189]),
    ] {
        let pos = r.min + axis * (span * t);
        for point in [pos - perpendicular, pos + perpendicular] {
            m.colored_vertex(point, Color32::from_rgb(c[0], c[1], c[2]));
        }
    }
    for i in [0, 2] {
        m.add_triangle(i, i + 1, i + 2);
        m.add_triangle(i + 1, i + 2, i + 3);
    }
    p.add(m);
}

// Chromium composites these layers in sRGB. Premultiply in that same space.
pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    let pm = |v: u8| ((v as u16 * a as u16 + 127) / 255) as u8;
    Color32::from_rgba_premultiplied(pm(r), pm(g), pm(b), a)
}
pub fn white(a: u8) -> Color32 {
    Color32::from_rgba_premultiplied(a, a, a, a)
}
