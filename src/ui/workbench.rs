pub(super) mod files;
use super::*;
use crate::scene::{rgba, white};
use eframe::egui::Event as Input;
const ROSE: Color32 = Color32::from_rgb(184, 72, 115);
const VIOLET: Color32 = Color32::from_rgb(108, 76, 156);
const GOLD: Color32 = Color32::from_rgb(201, 154, 78);
fn size(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
fn font(name: &str, pt: f32) -> FontId {
    FontId::new(pt, FontFamily::Name(name.into()))
}
fn label(p: &Painter, pos: Pos2, txt: &str, pt: f32, c: Color32) {
    p.text(pos, Align2::LEFT_CENTER, txt, FontId::proportional(pt), c);
}
fn hit(ui: &Ui, r: Rect, id: impl std::hash::Hash) -> Response {
    ui.interact(r, ui.id().with(id), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
}
fn outline(p: &Painter, r: Rect, radius: f32, c: Color32) {
    p.rect_stroke(r, radius, Stroke::new(1f32, c), StrokeKind::Inside);
}
fn petal(p: &Painter, center: Pos2, r: f32, c: Color32) {
    for i in 0..5 {
        let a = std::f32::consts::TAU * i as f32 / 5. - std::f32::consts::FRAC_PI_2;
        let d = Vec2::angled(a) * r;
        let n = d.rot90();
        let pts = [
            (0.08, 0.),
            (0.42, 0.27),
            (0.73, 0.29),
            (1., 0.15),
            (0.84, 0.),
            (1., -0.15),
            (0.73, -0.29),
            (0.42, -0.27),
        ]
        .map(|(x, y)| center + d * x + n * y);
        p.add(Shape::convex_polygon(pts.to_vec(), c, Stroke::NONE));
    }
}
fn shaded(p: &Painter, r: Rect, a: Color32, b: Color32) {
    let mut m = Mesh::default();
    for (pt, c) in [
        (r.left_top(), a),
        (r.right_top(), a),
        (r.right_bottom(), b),
        (r.left_bottom(), b),
    ] {
        m.colored_vertex(pt, c)
    }
    m.add_triangle(0, 1, 2);
    m.add_triangle(2, 3, 0);
    p.add(m);
}
fn shadow(p: &Painter, r: Rect, blur: u8, y: i8) {
    p.add(
        epaint::Shadow {
            offset: [0, y],
            blur,
            spread: 0,
            color: rgba(70, 24, 36, 53),
        }
        .as_shape(r, 4.),
    );
}
fn card(p: &Painter, r: Rect) {
    shadow(p, r, 36, 14);
    p.rect_filled(r, 4., Color32::from_rgb(255, 249, 247));
    for d in [0., 4.] {
        outline(p, r.shrink(d), 4., Color32::from_rgb(245, 179, 204));
    }
    for (origin, x, y) in [
        (r.left_top(), 1., 1.),
        (r.right_top(), -1., 1.),
        (r.right_bottom(), -1., -1.),
        (r.left_bottom(), 1., -1.),
    ] {
        for d in [9., 12.] {
            let pos = origin + vec2(x * d, y * d);
            p.add(Shape::line(
                vec![pos + vec2(x * 10., 0.), pos, pos + vec2(0., y * 10.)],
                Stroke::new(1f32, PINK),
            ));
        }
        p.circle_filled(origin + vec2(x * 16., y * 16.), 1.2, ROSE);
    }
}
#[derive(Default)]
pub(super) struct Work {
    pub(super) browser: files::Browser,
    exit: bool,
    holding: bool,
    remove: Option<usize>,
    drawer: bool,
    settings: bool,
    config: bool,
    pub(super) commands: Vec<String>,
    pub(super) command_index: usize,
    avatar: Option<TextureHandle>,
    pub(super) wallpaper: Option<TextureHandle>,
    pub(super) companion: super::companion::Companion,
    rename: Option<usize>,
}
impl App {
    fn chapter(&mut self, ui: &mut Ui) {
        let p = ui.painter();
        let top = ui.max_rect().top() + 20.;
        let title = self
            .book
            .root
            .file_name()
            .map(|s| format!("{}{}", s.to_string_lossy(), std::path::MAIN_SEPARATOR))
            .unwrap_or_else(|| self.book.root.display().to_string());
        let mut job = text::LayoutJob::simple_singleline(
            title,
            font("chapter", 20.),
            Color32::from_rgb(59, 36, 48),
        );
        job.sections[0].format.extra_letter_spacing = 1.6;
        job.wrap.max_width = (ui.max_rect().width() * 0.48).min(520.) - 66.;
        job.wrap.max_rows = 1;
        let galley = p.layout_job(job);
        let w = galley.size().x + 66.;
        let rect = size(0., top, w, 44.);
        let tab = hit(ui, rect.expand2(vec2(20., 0.)), "chapter")
            .on_hover_text(self.book.root.display().to_string());
        let dx = if tab.hovered() { 4. } else { 0. };
        if tab.clicked() {
            self.work.drawer = !self.work.drawer;
            self.work.config = false;
        }
        let r = rect.translate(vec2(dx, 0.));
        shadow(p, r, 16, 6);
        shaded(
            p,
            r,
            Color32::from_rgb(255, 253, 248),
            Color32::from_rgb(244, 229, 218),
        );
        for (d, c) in [(0., GOLD), (3., Color32::from_rgb(220, 179, 106))] {
            for y in [r.top() + d, r.bottom() - d - 1.] {
                p.rect_filled(size(0., y, r.right(), 1.), 0., c);
            }
        }
        for (width, c) in [
            (12., GOLD),
            (10., Color32::from_rgb(199, 52, 68)),
            (7., Color32::from_rgb(169, 32, 47)),
        ] {
            p.rect_filled(size(0., top + 4., width + dx, 36.), 0., c);
        }
        for i in 0..5 {
            for (x, y) in [(35., 10.), (87., 31.), (118., 13.), (61., 37.)] {
                let x = x + i as f32 * 120.;
                if x < w {
                    p.add(Shape::ellipse_filled(
                        pos2(x, top + y),
                        vec2(3.4, 2.2),
                        Color32::from_rgb(247, 206, 214),
                    ));
                }
            }
        }
        p.galley(
            pos2(26. + dx, top + 22. - galley.size().y / 2.),
            galley,
            INK,
        );
        let c = pos2(r.right() - 2., top + 22.);
        let red = Color32::from_rgb(183, 42, 58);
        let cord = c + vec2(4., 21.);
        p.line_segment([cord, cord + vec2(0., 18.)], Stroke::new(1.5f32, red));
        p.circle_filled(cord + vec2(0., 12.), 2.8, GOLD);
        p.add(Shape::convex_polygon(
            vec![
                cord + vec2(-2., 16.),
                cord + vec2(2., 16.),
                cord + vec2(4., 29.),
                cord + vec2(-4., 29.),
            ],
            red,
            Stroke::NONE,
        ));
        shadow(p, Rect::from_center_size(c, vec2(37., 37.)), 7, 3);
        p.circle(c, 21., red, Stroke::new(1.6f32, GOLD));
        for i in 0..39 {
            p.circle_filled(
                c + Vec2::angled(i as f32 * std::f32::consts::TAU / 39.) * 18.5,
                0.65,
                GOLD,
            );
        }
        petal(p, c, 14.8, PAPER);
        p.circle_filled(c, 3.1, GOLD);
    }
    fn stage(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let w = r.width();
        let h = r.height();
        let busy = self.rx.is_some();
        self.scene.paint(
            ui,
            self.cfg.background,
            self.cfg.costume,
            busy,
            self.work.drawer,
            self.work.wallpaper.as_ref(),
        );
        let keyboard = !self.work.drawer && !self.work.settings && self.approval.is_none();
        let hitbox = hit(ui, r, "advance");
        if keyboard && !self.scene.input_mode && ui.input(|i| i.modifiers.ctrl) {
            self.scene.skip = true;
            self.work.holding = true;
        } else if self.work.holding {
            self.work.holding = false;
            self.scene.skip = false;
        }
        let scroll = ui.input(|i| i.raw_scroll_delta.y);
        let key = |k| keyboard && ui.input(|i| i.key_pressed(k));
        if keyboard && hitbox.secondary_clicked() {
            if self.scene.log {
                self.scene.log = false
            } else {
                self.scene.hidden = !self.scene.hidden;
            }
        }
        if self.scene.log {
            if key(Key::Escape) {
                self.scene.log = false;
            }
            self.log(ui);
            return;
        }
        if key(Key::Escape) {
            self.scene.outfits = false;
            self.scene.hidden = false;
        }
        let hh = (h * 0.31).clamp(170., 300.);
        let tx = (w * 0.22).clamp(130., 420.);
        let ty = r.bottom() - hh * 0.74;
        let name = (w * 0.021).clamp(19., 27.);
        let text_rect = Rect::from_min_max(
            pos2(tx, ty + name * 1.45 + 6.),
            pos2(w - (w * 0.13).clamp(56., 260.), r.bottom() - hh * 0.16),
        );
        let hovering = ui.rect_contains_pointer(text_rect) && self.scene.input_mode;
        if keyboard && !hovering && scroll > 0.
            || !self.scene.input_mode && (key(Key::ArrowUp) || key(Key::PageUp))
        {
            self.scene.log = true;
            return;
        }
        if keyboard
            && (hitbox.clicked()
                || !hovering && scroll < 0.
                || !self.scene.input_mode
                    && (key(Key::Space)
                        || key(Key::Enter)
                        || key(Key::ArrowDown)
                        || key(Key::PageDown)))
        {
            if !busy || self.scene.hidden || self.scene.outfits {
                self.scene.advance();
            }
        }
        if self.scene.hidden {
            return;
        }
        let p = ui.painter().clone();
        let ink = Color32::from_rgb(255, 250, 246);
        let pos = pos2(tx + 1., ty + name * 0.72);
        let title = match (self.cfg.ui_language.as_str(), self.scene.input_mode) {
            ("en", true) => "【You】",
            ("en", false) => "【Murasame】",
            ("ja", true) => "【あなた】",
            ("ja", false) => "【ムラサメ】",
            (_, true) => "【你】",
            _ => "【丛雨】",
        };
        for delta in [
            vec2(-1., -1.),
            vec2(1., -1.),
            vec2(1., 1.),
            vec2(-1., 1.),
            Vec2::ZERO,
        ] {
            p.text(
                pos + delta,
                Align2::LEFT_CENTER,
                title,
                font("bold", name),
                if delta == Vec2::ZERO {
                    ink
                } else {
                    Color32::from_rgb(64, 38, 58)
                },
            );
        }
        if self.scene.input_mode {
            let id = Id::new("gal-prompt");
            if keyboard && self.scene.focus {
                ui.memory_mut(|m| m.request_focus(id));
                self.scene.focus = false;
            }
            let focus = ui.memory(|m| m.has_focus(id));
            let submit =
                keyboard && focus && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
            p.rect_filled(text_rect, 6., white(if focus { 31 } else { 20 }));
            outline(&p, text_rect, 6., white(if focus { 153 } else { 71 }));
            let f = (w * 0.0145).clamp(15., 19.);
            if self.input.is_empty() {
                label(
                    &p,
                    text_rect.min + vec2(7., 19.),
                    match self.cfg.ui_language.as_str(){"en"=>"Give Murasame a task, or type / for commands… (Enter to send, Shift+Enter for a new line)","ja"=>"ムラサメに頼みごとを入力、または / でコマンド…（Enter 送信、Shift+Enter 改行）",_=>"向丛雨下达任务，或输入 / 使用命令…（Enter 发送，Shift+Enter 换行）"},
                    f,
                    rgba(255, 245, 250, 158),
                );
            }
            ui.scope_builder(
                UiBuilder::new().max_rect(text_rect.shrink2(vec2(6., 5.))),
                |ui| {
                    ui.set_clip_rect(text_rect.shrink(2.));
                    ui.visuals_mut().text_cursor.stroke.color = ink;
                    ui.add_enabled(
                        keyboard,
                        TextEdit::multiline(&mut self.input)
                            .id(id)
                            .frame(false)
                            .text_color(ink)
                            .font(FontId::proportional(f))
                            .desired_width(f32::INFINITY)
                            .desired_rows(3),
                    );
                },
            );
            if submit {
                self.start(false);
            }
        } else {
            let line = if busy {
                "「……」".into()
            } else {
                self.scene.line(ui.ctx())
            };
            let galley = p.layout(
                line,
                FontId::proportional((w * 0.0155).clamp(15., 20.)),
                ink,
                text_rect.width(),
            );
            for delta in [vec2(1., 1.), vec2(-1., -1.), Vec2::ZERO] {
                p.with_clip_rect(text_rect).galley_with_override_text_color(
                    text_rect.min + delta,
                    galley.clone(),
                    if delta == Vec2::ZERO { ink } else { INK },
                );
            }
            if busy {
                label(
                    &p,
                    text_rect.left_bottom() - vec2(0., 8.),
                    &format!(
                        "丛雨正在思考 · {}",
                        if self.live.is_empty() {
                            self.scene.pages[self.scene.index].clone()
                        } else {
                            self.live
                                .chars()
                                .rev()
                                .take(60)
                                .collect::<String>()
                                .chars()
                                .rev()
                                .collect()
                        }
                    ),
                    11.,
                    PAPER,
                );
            } else if self.scene.full {
                petal(&p, text_rect.right_bottom() + vec2(24., -15.), 10., PINK);
            }
            if !busy && self.scene.pages[self.scene.index].contains("打开 LOG") {
                let rect = size(tx, text_rect.bottom() - 26., 78., 24.);
                outline(&p, rect, 12., PAPER);
                label(
                    &p,
                    rect.left_center() + vec2(11., 0.),
                    "查看记录",
                    11.,
                    PAPER,
                );
                if hit(ui, rect, "extra").clicked() {
                    self.scene.log = true;
                }
            }
        }
        for (x, dx) in [(12., 1.), (w - 12., -1.)] {
            let pos = pos2(x, r.bottom() - 10.);
            let c = white(148);
            let mut pts = vec![pos - vec2(0., 30.)];
            for i in 0..=12 {
                let a = std::f32::consts::FRAC_PI_2 * i as f32 / 12.;
                pts.push(pos + vec2(dx * 14. * (1. - a.cos()), -14. * (1. - a.sin())));
            }
            pts.push(pos + vec2(46. * dx, 0.));
            p.add(Shape::line(pts, Stroke::new(1f32, c)));
            petal(&p, pos + vec2(13. * dx, -12.), 5.5, c);
        }
        let mut right = w - 70.;
        for (text, width) in [
            ("STOP", 48.),
            ("OUTFIT", 64.),
            ("HIDE", 48.),
            ("SKIP", 46.),
            ("AUTO", 52.),
            ("LOG", 44.),
        ] {
            if text == "STOP" && !busy {
                continue;
            }
            let btn = size(right - width, r.bottom() - 32., width, 20.);
            right -= width + 4.;
            let response = hit(ui, btn, text);
            let on = text == "AUTO" && self.scene.auto || text == "SKIP" && self.scene.skip;
            if response.hovered() || on {
                p.rect_filled(btn, 6., white(32));
                outline(&p, btn, 6., PINK);
            }
            let mut job =
                text::LayoutJob::simple_singleline(text.into(), font("control", 10.), white(211));
            job.sections[0].format.extra_letter_spacing = 1.2;
            let g = p.layout_job(job);
            p.galley(btn.center() - g.size() / 2., g, ink);
            if response.clicked() {
                self.scene.outfits = text == "OUTFIT" && !self.scene.outfits;
                match text {
                    "LOG" => self.scene.log = true,
                    "AUTO" => {
                        self.scene.auto = !self.scene.auto;
                        self.scene.skip = false;
                    }
                    "SKIP" => {
                        self.scene.skip = !self.scene.skip;
                        self.scene.auto = false;
                    }
                    "HIDE" => self.scene.hidden = true,
                    "STOP" => self.cancel(),
                    _ => {}
                }
            }
        }
        if self.scene.outfits {
            let bounds = size(w - 202., r.bottom() - 145., 132., 105.);
            p.rect_filled(bounds, 10., rgba(46, 28, 48, 210));
            outline(&p, bounds, 10., PINK);
            for (i, name) in ["刀服", "制服", "私服"].iter().enumerate() {
                let btn = size(
                    bounds.left() + 6.,
                    bounds.top() + 6. + i as f32 * 31.,
                    120.,
                    31.,
                );
                let res = hit(ui, btn, ("outfit", i));
                if res.hovered() {
                    p.rect_filled(btn, 6., white(34));
                }
                if i == self.cfg.costume {
                    petal(&p, btn.left_center() + vec2(12., 0.), 5., PINK);
                }
                label(&p, btn.left_center() + vec2(24., 0.), name, 13., PAPER);
                if res.clicked() {
                    self.cfg.costume = i;
                    self.scene.outfits = false;
                    self.save_config();
                }
            }
        }
    }
    fn log(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let p = ui.painter();
        p.rect_filled(r, 0., rgba(36, 24, 40, 216));
        let rect = r.shrink2(vec2((r.width() * 0.08).clamp(16., 120.), 18.));
        label(p, rect.min + vec2(0., 16.), "对话记录", 18., PAPER);
        let close = size(rect.right() - 60., rect.top(), 60., 30.);
        outline(p, close, 6., PAPER);
        label(p, close.center() - vec2(13., 0.), "关闭", 12., PAPER);
        if hit(ui, close, "close-log").clicked() {
            self.scene.log = false;
        }
        let mut area = rect;
        area.min.y += 46.;
        ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
            ui.visuals_mut().override_text_color = Some(PAPER);
            if self.book.current().is_empty() {
                ui.centered_and_justified(|ui| ui.label("还没有对话记录。"));
            } else {
                self.history(ui);
            }
        });
    }
    pub(super) fn save_config(&mut self) {
        if let Err(e) = agent::persist("config.json", &self.cfg) {
            self.notice = e.to_string();
        }
    }
    pub(super) fn slash(&mut self, cmd: &str) {
        let (key, arg) = cmd.trim().split_once(' ').unwrap_or((cmd.trim(), ""));
        if self.rx.is_some() {
            self.notice = "请等当前任务完成".into();
            return;
        }
        let msg = match key {
            "/clear" => {
                self.book.usage[self.book.active] = (0, 0);
                self.book.sessions[self.book.active].clear();
                self.save();
                self.restore();
                return;
            }
            "/compact" => {
                self.compact();
                return;
            }
            "/config" => {
                self.work.settings = true;
                return;
            }
            "/model" => {
                if !arg.is_empty() {
                    self.cfg.model = arg.into();
                    self.save_config()
                }
                format!("当前模型：{}", self.cfg.model)
            }
            "/lang" => {
                if matches!(arg, "zh" | "en" | "ja") {
                    self.cfg.language = arg.into();
                    self.save_config()
                }
                format!("回答语言：{}", self.cfg.language)
            }
            "/permission" => {
                if matches!(arg, "auto" | "manual") {
                    self.cfg.manual = arg == "manual";
                    self.save_config()
                }
                format!(
                    "只读工具授权：{}",
                    if self.cfg.manual { "手动" } else { "自动" }
                )
            }
            "/cost" => {
                let (input, output) = self.book.usage[self.book.active];
                format!("当前会话 Token 用量：输入 {input}，输出 {output}（仅统计服务端返回值）")
            }
            "/detail" => {
                if matches!(arg, "off" | "command" | "threeLines" | "all") {
                    self.cfg.detail = arg.into();
                    self.save_config();
                }
                format!("工具输出详细程度：{}", self.cfg.detail)
            }
            "/exit" => {
                self.work.exit = true;
                return;
            }
            "/help" => [
                "/clear 清除会话",
                "/config 模型接口",
                "/model 切换模型",
                "/lang 回答语言",
                "/permission 权限",
                "/detail 工具详情",
                "/cost 用量",
                "/compact 压缩会话",
                "/exit 退出",
            ]
            .join(" · "),
            _ => "未知命令，请输入 /help".into(),
        };
        self.scene.say(&msg);
        if self.normal {
            self.notice = msg;
        }
    }
    fn menu(&mut self, ctx: &Context) {
        let hot = |key| ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, key));
        if self.approval.is_none() {
            if hot(Key::K) {
                self.tab = 2;
                ctx.memory_mut(|m| m.request_focus(Id::new("file-search")));
            }
            if hot(Key::L) {
                self.tab = 0;
                self.scene.prompt();
                ctx.memory_mut(|m| m.request_focus(Id::new("normal-prompt")));
            }
            if hot(Key::G) {
                self.tab = 0;
                self.normal = !self.normal;
                self.cfg.normal = self.normal;
                self.save_config();
                self.scene.focus = true;
            }
            if hot(Key::B) {
                self.work.drawer = !self.work.drawer;
            }
            if hot(Key::O) {
                self.work.settings = true;
            }
            for (key, i) in [(Key::Num1, 0), (Key::Num2, 2), (Key::Num3, 3)] {
                if hot(key) {
                    self.tab = i;
                }
            }
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                if self.work.settings {
                    self.work.settings = false;
                } else if self.work.config {
                    self.work.config = false;
                } else {
                    self.work.drawer = false;
                }
            }
        }
        if std::env::var_os("MURASAME_SCREENSHOT").is_some() {
            return;
        }
        TopBottomPanel::top("system-menu")
            .exact_height(25.)
            .frame(Frame::new().fill(Color32::from_gray(244)))
            .show(ctx, |ui| {
                ui.spacing_mut().button_padding = vec2(8., 2.);
                ui.spacing_mut().item_spacing = vec2(1., 2.);
                menu::bar(ui, |ui| {
                    ui.menu_button("文件", |ui| {
                        if ui.button("打开文件夹…      Ctrl+O").clicked() {
                            self.work.settings = true;
                            ui.close_menu();
                        }
                        if ui.button("关闭窗口").clicked() {
                            self.work.exit = true;
                        }
                    });
                    ui.menu_button("工作台设置", |ui| {
                        if ui.button("打开设置面板…").clicked() {
                            self.work.drawer = true;
                            self.work.config = true;
                            ui.close_menu();
                        }
                        for cmd in [
                            "/help",
                            "/clear",
                            "/config",
                            "/lang",
                            "/model",
                            "/permission",
                            "/cost",
                            "/compact",
                            "/detail",
                        ] {
                            if ui.button(cmd).clicked() {
                                self.slash(cmd);
                                ui.close_menu();
                            }
                        }
                    });
                    ui.menu_button("编辑", |ui| {
                        for (text, event) in [("复制", Input::Copy), ("剪切", Input::Cut)] {
                            if ui.button(text).clicked() {
                                ui.ctx().input_mut(|i| i.events.push(event));
                                ui.close_menu();
                            }
                        }
                        if ui.button("粘贴").clicked() {
                            ctx.send_viewport_cmd(ViewportCommand::RequestPaste);
                            ui.close_menu();
                        }
                    });
                    ui.menu_button("视图", |ui| {
                        if ui
                            .selectable_label(!self.normal, "Galgame 模式      Ctrl+G")
                            .clicked()
                        {
                            self.tab = 0;
                            self.normal = !self.normal;
                            self.cfg.normal = self.normal;
                            self.save_config();
                            self.scene.focus = true;
                            ui.close_menu();
                        }
                        if ui.button("背景设置…").clicked() {
                            self.work.settings = true;
                            ui.close_menu();
                        }
                        if ui.button("侧边栏      Ctrl+B").clicked() {
                            self.work.drawer = !self.work.drawer;
                            ui.close_menu();
                        }
                    });
                    ui.menu_button("窗口", |ui| {
                        if ui.button("收进桌宠").clicked() {
                            self.work.companion.pet = true;
                            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                            ui.close_menu();
                        }
                        if ui.button("番茄钟").clicked() {
                            self.work.companion.timer = true;
                            ui.close_menu();
                        }
                        if ui.button("最小化").clicked() {
                            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                            ui.close_menu();
                        }
                        if ui.button("关闭窗口").clicked() {
                            self.work.exit = true;
                        }
                    });
                });
            });
    }
    fn drawer(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let p = ui.painter().clone();
        let top = r.top();
        if hit(ui, r, "scrim").clicked() {
            self.work.drawer = false;
            self.work.config = false;
        }
        p.rect_filled(r, 0., rgba(36, 20, 44, 76));
        let panel = size(0., top, 284., r.height());
        hit(ui, panel, "panel");
        shadow(&p, panel, 40, 2);
        shaded(
            &p,
            panel,
            Color32::from_rgb(253, 248, 247),
            Color32::from_rgb(247, 237, 243),
        );
        for x in [272., 277.] {
            p.vline(x, top..=r.bottom(), Stroke::new(1f32, PINK));
        }
        for (index, y, en, zh) in [
            (0, top + 96., "Chat", "对话"),
            (2, top + 154., "Files", "文件"),
            (3, top + 212., "Terminal", "终端"),
            (4, r.bottom() - 70., "Config", "工作台设置"),
        ] {
            let row = size(0., y, 266., 54.);
            let res = hit(ui, row, ("nav", index));
            let active = self.tab == index;
            if active || res.hovered() || index == 4 && self.work.config {
                let corners = CornerRadius {
                    nw: 0,
                    sw: 0,
                    ne: 27,
                    se: 27,
                };
                p.rect_filled(row, corners, Color32::from_rgb(245, 221, 230));
                if active {
                    petal(&p, pos2(22., y + 27.), 7., ROSE);
                    if !self.work.config {
                        p.rect_stroke(
                            row.shrink(1.),
                            corners,
                            Stroke::new(2f32, Color32::from_rgb(224, 133, 172)),
                            StrokeKind::Inside,
                        );
                    }
                }
            }
            p.text(
                pos2(40., y + 17.),
                Align2::LEFT_CENTER,
                en,
                font("nav", 22.),
                if active { ROSE } else { VIOLET },
            );
            label(
                &p,
                pos2(40., y + 40.),
                zh,
                11.,
                Color32::from_rgb(149, 124, 143),
            );
            if res.clicked() {
                if index == 4 {
                    self.work.config = !self.work.config;
                } else {
                    self.tab = index;
                    self.work.drawer = false;
                    self.work.config = false;
                    self.scene.focus = true;
                }
            }
        }
        for (y, en, zh, x) in [
            (306., "Workspace", "工作目录", 101.),
            (405., "Save Data", "会话", 96.),
        ] {
            p.text(
                pos2(26., top + y),
                Align2::LEFT_CENTER,
                en,
                font("nav", 14.),
                ROSE,
            );
            label(&p, pos2(x, top + y), zh, 10., INK);
            p.hline(x + 54. ..=238., top + y, Stroke::new(1f32, PINK));
        }
        let path = size(22., top + 323., 244., 38.);
        outline(&p, path, 6., PINK);
        outline(&p, size(35., top + 337., 14., 10.), 1., INK);
        label(
            &p.with_clip_rect(path),
            pos2(59., top + 342.),
            &self.book.root.display().to_string(),
            11.,
            INK,
        );
        if hit(ui, path, "open").clicked() {
            self.work.settings = true;
        }
        let plus = pos2(254., top + 405.);
        p.circle_filled(plus, 12., ROSE);
        p.text(
            plus,
            Align2::CENTER_CENTER,
            "+",
            FontId::proportional(17.),
            PAPER,
        );
        if hit(ui, Rect::from_center_size(plus, Vec2::splat(26.)), "new").clicked()
            && self.rx.is_none()
        {
            self.book.sessions.push(vec![]);
            self.book.titles.push(String::new());
            self.book.usage.push((0, 0));
            self.book.active = self.book.sessions.len() - 1;
            self.save();
            self.restore();
            self.tab = 0;
        }
        let list = size(22., top + 425., 244., (r.height() - 535.).max(32.));
        ui.scope_builder(UiBuilder::new().max_rect(list), |ui| {
            ui.set_clip_rect(list);
            ScrollArea::vertical().show(ui, |ui| {
                for i in (0..self.book.sessions.len()).rev() {
                    let (row, _) = ui.allocate_exact_size(vec2(242., 40.), Sense::hover());
                    let p = ui.painter().clone();
                    p.rect_filled(
                        row,
                        6.,
                        if i == self.book.active {
                            Color32::from_rgb(248, 230, 240)
                        } else {
                            PAPER
                        },
                    );
                    outline(&p, row, 6., ROSE);
                    p.text(
                        row.left_center() + vec2(10., 0.),
                        Align2::LEFT_CENTER,
                        format!("No.{:02}", i + 1),
                        font("nav", 11.),
                        ROSE,
                    );
                    let name = if !self.book.titles[i].is_empty() {
                        self.book.titles[i].clone()
                    } else if i == 0 {
                        "默认会话".into()
                    } else {
                        "新会话".into()
                    };
                    let title = row.shrink2(vec2(52., 3.));
                    if self.work.rename == Some(i) {
                        let res = ui.put(
                            title,
                            TextEdit::singleline(&mut self.book.titles[i]).char_limit(60),
                        );
                        res.request_focus();
                        if res.lost_focus() || ui.input(|i| i.key_pressed(Key::Enter)) {
                            self.work.rename = None;
                            self.save();
                        }
                    } else {
                        label(
                            &p.with_clip_rect(title),
                            title.left_center(),
                            &name,
                            11.,
                            INK,
                        );
                        let mut area = row;
                        area.max.x -= 55.;
                        if hit(ui, area, ("session", i)).clicked() && self.rx.is_none() {
                            self.book.active = i;
                            self.tab = 0;
                            self.restore();
                            self.save();
                            self.work.drawer = false;
                        }
                    }
                    for (offset, icon) in [(38., "···"), (15., "×")] {
                        let c = row.right_center() - vec2(offset, 0.);
                        p.text(
                            c,
                            Align2::CENTER_CENTER,
                            icon,
                            FontId::proportional(13.),
                            INK,
                        );
                        if hit(ui, Rect::from_center_size(c, vec2(22., 26.)), (icon, i)).clicked()
                            && self.rx.is_none()
                        {
                            if offset > 20. {
                                self.work.rename = Some(i)
                            } else {
                                self.work.remove = Some(i);
                            }
                        }
                    }
                }
            });
        });
        petal(&p, pos2(45., r.bottom() - 86.), 5.5, ROSE);
        label(&p, pos2(61., r.bottom() - 86.), "千恋＊万花", 11., ROSE);
        if self.work.config {
            let config = size(290., r.bottom() - 308., 328., 294.);
            hit(ui, config, "config-card");
            card(&p, config);
            p.rect_filled(config.shrink(5.), 2., rgba(76, 48, 61, 24));
            p.text(
                config.min + vec2(25., 28.),
                Align2::LEFT_CENTER,
                "Config",
                font("nav", 13.),
                ROSE,
            );
            label(&p, config.min + vec2(25., 48.), "工作台设置", 18., INK);
            let y = config.top();
            let toggle = size(304., y + 68., 300., 40.);
            outline(&p, toggle, 11., Color32::from_rgb(225, 155, 182));
            label(&p, pos2(318., y + 88.), "外观模式", 12., INK);
            label(
                &p,
                pos2(565., y + 88.),
                if self.cfg.dark { "深色" } else { "浅色" },
                12.,
                VIOLET,
            );
            if hit(ui, toggle, "theme").clicked() {
                self.cfg.dark = !self.cfg.dark;
                self.save_config();
            }
            label(&p, pos2(318., y + 129.), "界面语言 / Language", 12., INK);
            let languages = [("zh", "简体中文"), ("en", "English"), ("ja", "日本語")];
            ui.scope_builder(
                UiBuilder::new().max_rect(size(515., y + 115., 87., 30.)),
                |ui| {
                    let current = languages
                        .iter()
                        .find(|v| v.0 == self.cfg.ui_language)
                        .unwrap_or(&languages[0])
                        .1;
                    ui.style_mut().override_font_id = Some(FontId::proportional(11.));
                    ui.spacing_mut().button_padding.x = 3.;
                    ComboBox::from_id_salt("language")
                        .width(75.)
                        .selected_text(current)
                        .show_ui(ui, |ui| {
                            for (key, value) in languages {
                                if ui
                                    .selectable_value(&mut self.cfg.ui_language, key.into(), value)
                                    .clicked()
                                {
                                    self.save_config();
                                }
                            }
                        });
                },
            );
            for offset in [161., 245.] {
                p.hline(307. ..=602., y + offset, Stroke::new(1f32, PINK));
            }
            label(&p, pos2(318., y + 177.), "对话头像", 11., ROSE);
            for (i, name) in ["上传头像…", "恢复默认"].iter().enumerate() {
                let btn = size(315. + 143. * i as f32, y + 200., 135., 32.);
                outline(&p, btn, 8., PINK);
                p.text(
                    btn.center(),
                    Align2::CENTER_CENTER,
                    *name,
                    FontId::proportional(11.),
                    INK,
                );
                if hit(ui, btn, ("avatar", i)).clicked() {
                    if i == 0 {
                        if let Some(path) = pick_image() {
                            match files::picture(ui.ctx(), &path) {
                                Ok(image) => {
                                    self.work.avatar = Some(image);
                                    self.cfg.avatar = Some(path);
                                }
                                Err(e) => self.notice = e.to_string(),
                            }
                        }
                    } else {
                        self.cfg.avatar = None;
                        self.work.avatar = None;
                    }
                    self.save_config();
                }
            }
            ui.scope_builder(
                UiBuilder::new().max_rect(size(315., y + 249., 280., 35.)),
                |ui| {
                    ui.menu_button(
                        RichText::new("› 会话命令").size(12.).color(ROSE),
                        |ui| {
                            for name in [
                                "/config",
                                "/model",
                                "/lang",
                                "/permission",
                                "/detail",
                                "/cost",
                                "/compact",
                                "/clear",
                                "/help",
                            ] {
                                if ui.button(name).clicked() {
                                    self.work.drawer = false;
                                    self.work.config = false;
                                    self.slash(name);
                                    ui.close_menu();
                                }
                            }
                        },
                    );
                },
            );
        }
    }
    fn normal_chat(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let p = ui.painter().clone();
        let w = (r.width() - 40.).min(960.);
        let x = r.center().x - w / 2.;
        let welcome = size(x, r.top() + 94., w, 113.);
        card(&p, welcome);
        let avatar = self.work.avatar.get_or_insert_with(|| {
            if let Some(tex) = self
                .cfg
                .avatar
                .as_ref()
                .and_then(|path| files::picture(ui.ctx(), path).ok())
            {
                return tex;
            }
            let img = image::load_from_memory(include_bytes!("../../assets/icon.png"))
                .unwrap()
                .into_rgba8();
            ui.ctx().load_texture(
                "icon",
                ColorImage::from_rgba_unmultiplied(
                    [img.width() as usize, img.height() as usize],
                    &img,
                ),
                TextureOptions::LINEAR,
            )
        });
        let center = welcome.left_center() + vec2(65., 0.);
        p.circle_stroke(center, 34., Stroke::new(1f32, PINK));
        p.circle_stroke(center, 30., Stroke::new(1f32, PINK));
        p.image(
            avatar.id(),
            Rect::from_center_size(center, Vec2::splat(56.)),
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            Color32::WHITE,
        );
        p.text(
            welcome.min + vec2(111., 26.),
            Align2::LEFT_CENTER,
            "M U R A S A M E  /  W O R K S P A C E",
            font("nav", 12.),
            ROSE,
        );
        p.text(
            welcome.min + vec2(111., 55.),
            Align2::LEFT_CENTER,
            "汝の願い、聞き届けよう。",
            font("chapter", 22.),
            INK,
        );
        label(
            &p,
            welcome.min + vec2(111., 85.),
            "丛雨会在选定的工作目录里阅读和修改项目。",
            12.,
            INK,
        );
        petal(
            &p,
            welcome.right_center() - vec2(49., 0.),
            14.,
            Color32::from_rgb(225, 150, 176),
        );
        let area = size(x + 32., welcome.bottom() + 18., w - 64., r.height() - 395.);
        if self.book.current().is_empty() {
            label(
                &p,
                pos2(r.center().x - 157., r.top() + 172.),
                "试试：",
                11.,
                INK,
            );
            for (dx, txt, width) in [
                (-116., "阅读项目结构并总结", 125.),
                (17., "检查当前项目中的问题", 136.),
            ] {
                let btn = size(r.center().x + dx, r.top() + 155., width, 34.);
                p.rect_filled(btn, 17., PAPER);
                outline(&p, btn, 17., PINK);
                p.text(
                    btn.center(),
                    Align2::CENTER_CENTER,
                    txt,
                    FontId::proportional(11.),
                    VIOLET,
                );
                if hit(ui, btn, txt).clicked() {
                    self.input = txt.into();
                }
            }
        } else {
            ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
                ui.set_clip_rect(area);
                self.history(ui);
            });
        }
        let form = size(x + 20., r.bottom() - 154., w - 40., 138.);
        card(&p, form);
        let id = Id::new("normal-prompt");
        let submit = ui.memory(|m| m.has_focus(id))
            && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
        ui.put(
            size(x + 41., form.top() + 15., w - 82., 71.),
            TextEdit::multiline(&mut self.input)
                .id(id)
                .font(FontId::proportional(14.))
                .frame(false)
                .desired_width(f32::INFINITY)
                .hint_text("描述任务，或输入 / 使用命令…（Enter 发送，Shift+Enter 换行）"),
        );
        label(
            &p,
            form.left_bottom() + vec2(21., -29.),
            "由 murasame-code 提供 · 请检查 AI 生成的修改",
            10.,
            Color32::from_rgb(155, 124, 146),
        );
        let btn = size(form.right() - 122., form.bottom() - 47., 101., 34.);
        p.rect_filled(btn, 17., ROSE);
        p.text(
            btn.center(),
            Align2::CENTER_CENTER,
            if self.rx.is_some() {
                "停止"
            } else {
                "交给丛雨 ↗"
            },
            FontId::proportional(11.),
            PAPER,
        );
        if hit(ui, btn, "send").clicked() || submit {
            if self.rx.is_some() {
                self.cancel()
            } else {
                self.start(false)
            }
        }
    }
    fn terminal(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let p = ui.painter().clone();
        let panel = size(18., r.top() + 84., r.width() - 36., r.height() - 102.);
        shaded(
            &p,
            panel,
            Color32::from_rgb(37, 28, 43),
            Color32::from_rgb(28, 22, 33),
        );
        p.rect_filled(
            size(18., panel.top(), panel.width(), 52.),
            4.,
            Color32::from_rgb(52, 41, 59),
        );
        outline(&p, panel, 4., Color32::from_rgb(107, 89, 111));
        label(&p, panel.min + vec2(17., 26.), "工作区终端", 14., PAPER);
        label(
            &p,
            panel.min + vec2(104., 26.),
            &self.book.root.display().to_string(),
            10.,
            PINK,
        );
        let clear = size(panel.right() - 59., panel.top() + 12., 42., 29.);
        outline(&p, clear, 7., Color32::from_gray(130));
        label(&p, clear.left_center() + vec2(11., 0.), "清屏", 10., PAPER);
        if hit(ui, clear, "clear").clicked() {
            self.output.clear();
        }
        let log = size(
            35.,
            panel.top() + 66.,
            panel.width() - 34.,
            panel.height() - 120.,
        );
        ui.scope_builder(UiBuilder::new().max_rect(log), |ui| {
            ui.set_clip_rect(log);
            ScrollArea::both().stick_to_bottom(true).show(ui, |ui| {
                ui.label(
                    RichText::new(&self.output)
                        .monospace()
                        .size(11.)
                        .color(PAPER),
                );
            });
        });
        let bottom = panel.bottom() - 42.;
        p.rect_filled(
            size(19., bottom, panel.width() - 2., 41.),
            3.,
            Color32::from_rgb(42, 34, 48),
        );
        label(&p, pos2(31., bottom + 21.), "›", 16., PINK);
        let id = Id::new("command");
        if ui.memory(|m| m.has_focus(id)) {
            for (key, d) in [(Key::ArrowUp, -1), (Key::ArrowDown, 1)] {
                if ui.input_mut(|i| i.consume_key(Modifiers::NONE, key)) {
                    self.work.command_index = self
                        .work
                        .command_index
                        .saturating_add_signed(d)
                        .min(self.work.commands.len());
                    self.command = self
                        .work
                        .commands
                        .get(self.work.command_index)
                        .cloned()
                        .unwrap_or_default();
                }
            }
        }
        let response = ui.put(
            size(45., bottom + 10., panel.width() - 110., 22.),
            TextEdit::singleline(&mut self.command)
                .id(id)
                .text_color(PAPER)
                .font(FontId::monospace(12.))
                .frame(false)
                .desired_width(f32::INFINITY)
                .hint_text(
                    RichText::new("输入命令并按 Enter").color(Color32::from_rgb(192, 165, 184)),
                ),
        );
        let btn = size(panel.right() - 59., bottom + 7., 46., 29.);
        p.rect_filled(btn, 7., ROSE);
        label(
            &p,
            btn.left_center() + vec2(12., 0.),
            if self.rx.is_none() {
                "运行"
            } else {
                "停止"
            },
            10.,
            PAPER,
        );
        if hit(ui, btn, "run").clicked()
            || response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
        {
            if self.rx.is_some() {
                self.cancel()
            } else {
                self.start(true);
            }
            response.request_focus();
        }
    }
    pub(super) fn workbench(&mut self, ctx: &Context) {
        if self.frame == 0 && std::env::var_os("MURASAME_SCREENSHOT").is_some() {
            self.normal = false;
            match std::env::var("MURASAME_VIEW").unwrap_or_default().as_str() {
                "drawer" => self.work.drawer = true,
                "config" => {
                    self.work.drawer = true;
                    self.work.config = true
                }
                "normal" => self.normal = true,
                "terminal" => self.tab = 3,
                "files" => self.tab = 2,
                "outfit" => self.scene.outfits = true,
                _ => {}
            }
        }
        if self.cfg.wallpaper.is_some() && self.work.wallpaper.is_none() {
            self.work.wallpaper = self
                .cfg
                .wallpaper
                .as_ref()
                .and_then(|path| files::picture(ctx, path).ok());
            if self.work.wallpaper.is_none() {
                self.cfg.wallpaper = None;
            }
        }
        self.menu(ctx);
        if self.work.exit {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        if !self.notice.is_empty() {
            TopBottomPanel::bottom("notice").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("关闭").clicked() {
                        self.notice.clear();
                    }
                    ui.label(&self.notice);
                });
            });
        }
        CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            let r = ui.max_rect();
            if self.tab != 0 || self.normal {
                let p = ui.painter();
                if self.tab == 3 {
                    shaded(
                        p,
                        r,
                        Color32::from_rgb(47, 35, 54),
                        Color32::from_rgb(35, 27, 42),
                    );
                } else {
                    shaded(
                        p,
                        r,
                        Color32::from_rgb(247, 232, 238),
                        Color32::from_rgb(240, 232, 245),
                    );
                }
                if self.tab != 3 {
                    if let Some(tex) = &self.work.wallpaper {
                        let scale =
                            (r.width() / tex.size_vec2().x).max(r.height() / tex.size_vec2().y);
                        p.image(
                            tex.id(),
                            Rect::from_center_size(r.center(), tex.size_vec2() * scale),
                            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                            Color32::WHITE,
                        );
                    }
                    if self.cfg.dark {
                        p.rect_filled(r, 0., Color32::from_rgb(56, 43, 65));
                    }
                }
                if self.tab != 0 {
                    p.text(
                        r.right_top() + vec2(-34., 36.),
                        Align2::RIGHT_CENTER,
                        if self.tab == 3 { "Terminal" } else { "Files" },
                        font("nav", 46.),
                        if self.tab == 3 {
                            Color32::from_rgb(151, 130, 149)
                        } else {
                            Color32::from_rgb(170, 147, 201)
                        },
                    );
                    p.hline(
                        r.width() * 0.35..=r.right() - 34.,
                        r.top() + 72.,
                        Stroke::new(1f32, PINK),
                    );
                }
            }
            ui.scope_builder(UiBuilder::new().max_rect(r), |ui| {
                if self.work.settings || self.approval.is_some() {
                    ui.disable();
                    ui.set_opacity(1.);
                }
                match self.tab {
                    0 if !self.normal => self.stage(ui),
                    0 => self.normal_chat(ui),
                    3 => self.terminal(ui),
                    _ => {
                        let panel = size(18., r.top() + 84., r.width() - 36., r.height() - 102.);
                        ui.scope_builder(UiBuilder::new().max_rect(panel), |ui| self.files(ui));
                    }
                }
            });
            if self.work.drawer {
                self.drawer(ui);
            }
            self.chapter(ui);
        });
        if self.work.settings {
            Window::new("工作台设置")
                .collapsible(false)
                .resizable(true)
                .default_width(610.)
                .show(ctx, |ui| {
                    self.settings(ui);
                    if ui.button("关闭").clicked() {
                        self.work.settings = false;
                        self.work.drawer = false;
                        self.work.config = false;
                    }
                });
        }
        if let Some(i) = self.work.remove {
            Modal::new(Id::new("remove")).show(ctx, |ui| {
                ui.label("确认删除这条会话？");
                ui.horizontal(|ui| {
                    if ui.button("取消").clicked() {
                        self.work.remove = None
                    }
                    if ui.button("删除").clicked() {
                        self.book.sessions.remove(i);
                        self.book.titles.remove(i);
                        self.book.usage.remove(i);
                        if self.book.sessions.is_empty() {
                            self.book.sessions.push(vec![]);
                            self.book.titles.push(String::new());
                            self.book.usage.push((0, 0));
                        }
                        self.book.active = self
                            .book
                            .active
                            .saturating_sub(usize::from(i <= self.book.active));
                        self.restore();
                        self.save();
                        self.work.remove = None;
                    }
                });
            });
        }
    }
}

pub(super) fn pick_image() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("图片", &["png", "jpg", "jpeg", "webp"])
        .pick_file()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn control_hits_and_navigation() {
        let ctx = Context::default();
        let mut fonts = FontDefinitions::default();
        for name in ["nav", "chapter", "bold", "control"] {
            fonts.families.insert(
                FontFamily::Name(name.into()),
                fonts.families[&FontFamily::Proportional].clone(),
            );
        }
        ctx.set_fonts(fonts);
        let dir = tempfile::tempdir().unwrap();
        let mut app = App::new(
            Config {
                normal: false,
                ..Default::default()
            },
            dir.path().to_owned(),
        )
        .unwrap();
        let frame = |app: &mut App, events: Vec<Input>| {
            let _ = ctx.run(
                RawInput {
                    screen_rect: Some(size(0., 0., 1180., 800.)),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    app.workbench(ctx);
                },
            );
        };
        let click = |app: &mut App, x, y| {
            let pos = pos2(x, y);
            frame(app, vec![Input::PointerMoved(pos)]);
            for pressed in [true, false] {
                frame(
                    app,
                    vec![Input::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    }],
                );
            }
            frame(app, vec![]);
        };
        frame(&mut app, vec![]);
        click(&mut app, 1075., 778.);
        assert!(app.scene.outfits);
        click(&mut app, 420., 210.);
        assert!(!app.scene.outfits);
        click(&mut app, 1015., 778.);
        assert!(app.scene.hidden);
        click(&mut app, 450., 202.);
        assert!(!app.scene.hidden);
        click(&mut app, 862., 778.);
        assert!(app.scene.log);
        click(&mut app, 1050., 55.);
        assert!(!app.scene.log);
        click(&mut app, 65., 63.);
        assert!(app.work.drawer);
        click(&mut app, 67., 197.);
        assert_eq!(app.tab, 2);
        assert!(!app.work.drawer);
        click(&mut app, 65., 63.);
        click(&mut app, 60., 257.);
        assert_eq!(app.tab, 3);
    }
}
