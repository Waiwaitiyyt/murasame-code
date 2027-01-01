use crate::{
    agent::{self, Config, History},
    scene::{Scene, INK, PAPER, PINK},
    workspace,
};
use anyhow::Result;
use eframe::egui::*;
use std::{
    fs,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
        Arc,
    },
    time::Duration,
};

pub fn open(cfg: Config, root: PathBuf) -> Result<()> {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))?;
    let opts = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1180., 780.])
            .with_min_inner_size([850., 620.])
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(
        "丛雨 Code",
        opts,
        Box::new(move |cc| {
            let ctx = &cc.egui_ctx;
            let mut fonts = FontDefinitions::default();
            let font = std::env::var("MURASAME_FONT")
                .into_iter()
                .chain(
                    [
                        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
                        "C:/Windows/Fonts/msyh.ttc",
                        "/System/Library/Fonts/PingFang.ttc",
                        "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
                    ]
                    .into_iter()
                    .map(str::to_owned),
                )
                .find_map(|path| fs::read(path).ok());
            if let Some(data) = font {
                fonts
                    .font_data
                    .insert("cjk".into(), FontData::from_owned(data).into());
                for family in fonts.families.values_mut() {
                    family.push("cjk".into());
                }
            }
            ctx.set_fonts(fonts);
            ctx.set_visuals(Visuals::light());
            ctx.style_mut(|style| {
                style.spacing.item_spacing = vec2(9., 8.);
                style.spacing.button_padding = vec2(12., 7.);
                style.visuals.override_text_color = Some(INK);
                style.visuals.selection.bg_fill = Color32::from_rgb(230, 202, 224);
                style.visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(244, 233, 240);
                for size in style.text_styles.values_mut() {
                    size.size += 2.;
                }
            });
            Ok(Box::new(App::new(cfg, root)?))
        }),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))
}
enum Event {
    Status(String),
    Confirm(String, Sender<bool>),
    Done(Result<String>),
    Output(Result<String>),
}
#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Book {
    root: PathBuf,
    sessions: Vec<History>,
    active: usize,
    #[serde(default)]
    titles: Vec<String>,
}
impl Book {
    fn file(root: &std::path::Path) -> String {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut hash = DefaultHasher::new();
        root.hash(&mut hash);
        format!("sessions-{:016x}.json", hash.finish())
    }
    fn load(root: PathBuf) -> Result<Self> {
        let path = agent::home().join("native").join(Self::file(&root));
        if !path.exists() {
            return Ok(Self {
                root,
                sessions: vec![vec![]],
                active: 0,
                titles: vec![String::new()],
            });
        }
        let mut book: Self = serde_json::from_slice(&fs::read(path)?)?;
        anyhow::ensure!(
            book.root == root && book.active < book.sessions.len(),
            "会话数据无效"
        );
        book.titles.resize(book.sessions.len(), String::new());
        Ok(book)
    }
    fn save(&self) -> Result<()> {
        agent::persist(&Self::file(&self.root), self)
    }
    fn current(&self) -> &History {
        &self.sessions[self.active]
    }
    fn add(&mut self, role: &str, text: String) {
        self.sessions[self.active].push((role.into(), text));
    }
}
struct App {
    cfg: Config,
    book: Book,
    scene: Scene,
    tab: usize,
    input: String,
    folder: String,
    notice: String,
    rx: Option<Receiver<Event>>,
    stop: Arc<AtomicBool>,
    approval: Option<(String, Sender<bool>)>,
    paths: Vec<PathBuf>,
    filter: String,
    selected: String,
    original: String,
    editor: String,
    command: String,
    output: String,
    normal: bool,
    frame: u32,
    deleting: bool,
}
impl App {
    fn new(cfg: Config, root: PathBuf) -> Result<Self> {
        let folder = root.display().to_string();
        let book = Book::load(root)?;
        let mut app = Self {
            cfg,
            book,
            scene: Scene::default(),
            tab: 0,
            input: String::new(),
            folder,
            notice: String::new(),
            rx: None,
            stop: Arc::default(),
            approval: None,
            paths: vec![],
            filter: String::new(),
            selected: String::new(),
            original: String::new(),
            editor: String::new(),
            command: String::new(),
            output: String::new(),
            normal: false,
            frame: 0,
            deleting: false,
        };
        app.restore();
        Ok(app)
    }
    fn restore(&mut self) {
        self.deleting = false;
        self.scene.say(
            self.book
                .current()
                .last()
                .map(|(_, s)| s.as_str())
                .unwrap_or("主人，汝回来啦。今日想和吾辈一起写些什么呢？"),
        );
    }
    fn save(&mut self) {
        if let Err(e) = self.book.save() {
            self.notice = e.to_string()
        }
    }
    fn preferences(&mut self) {
        self.notice = match agent::persist("config.json", &self.cfg) {
            Ok(_) => "设置已保存".into(),
            Err(e) => e.to_string(),
        };
    }
    fn start(&mut self, terminal: bool) {
        if self.rx.is_some() {
            return;
        }
        let prompt = if terminal {
            &mut self.command
        } else {
            &mut self.input
        };
        if prompt.trim().is_empty() {
            return;
        }
        let prompt = std::mem::take(prompt);
        self.notice.clear();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.stop = Arc::default();
        let stop = self.stop.clone();
        let root = self.book.root.clone();
        if terminal {
            self.output = format!("$ {prompt}\n");
            std::thread::spawn(move || {
                let _ = tx.send(Event::Output(workspace::shell(&root, &prompt, &stop)));
            });
            return;
        }
        self.book.add("user", prompt);
        self.save();
        self.scene.say("嗯，让吾辈想想……");
        let current = self.book.current();
        let history = current[current.len().saturating_sub(31)..].to_vec();
        let cfg = self.cfg.clone();
        std::thread::spawn(move || {
            let result = agent::run(
                &cfg,
                &root,
                &history,
                &stop,
                |name, args| {
                    let (answer, response) = mpsc::channel();
                    let _ = tx.send(Event::Confirm(
                        format!("{name}\n{}", serde_json::to_string_pretty(args).unwrap()),
                        answer,
                    ));
                    response.recv().unwrap_or(false)
                },
                |msg| {
                    let _ = tx.send(Event::Status(msg));
                },
            );
            let _ = tx.send(Event::Done(result));
        });
    }
    fn cancel(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.approval = None;
        self.rx = None;
        self.notice = "任务已停止。".into();
        self.scene.say("任务已停止。");
    }
    fn poll(&mut self, ctx: &Context) {
        while let Some(rx) = &self.rx {
            ctx.request_repaint_after(Duration::from_millis(60));
            match rx.try_recv() {
                Ok(Event::Confirm(msg, answer)) => self.approval = Some((msg, answer)),
                Ok(Event::Status(msg)) => self.scene.say(&msg),
                Ok(Event::Done(result)) => {
                    self.rx = None;
                    match result {
                        Ok(reply) => {
                            self.scene.say(&reply);
                            self.book.add("assistant", reply);
                            self.save();
                        }
                        Err(err) => {
                            self.notice = err.to_string();
                            self.scene.say(&self.notice);
                        }
                    }
                }
                Ok(Event::Output(result)) => {
                    self.rx = None;
                    self.output
                        .push_str(&result.unwrap_or_else(|e| e.to_string()));
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(_) => {
                    self.rx = None;
                    self.notice = "后台任务已中断".into();
                }
            }
        }
        if let Some((msg, answer)) = &self.approval {
            let mut decision = None;
            Modal::new(Id::new("approval")).show(ctx, |ui| {
                ui.set_width(540.);
                ui.heading("丛雨请求执行操作");
                ui.label(self.book.root.display().to_string());
                ui.label("命令将以当前用户身份执行，可能访问工作区以外的文件。");
                ScrollArea::vertical().max_height(320.).show(ui, |ui| {
                    ui.monospace(msg);
                });
                ui.horizontal(|ui| {
                    if ui.button("拒绝").clicked() {
                        decision = Some(false)
                    }
                    if ui.button("仅允许这一次").clicked() {
                        decision = Some(true)
                    }
                });
            });
            if let Some(d) = decision {
                let _ = answer.send(d);
                self.approval = None;
            }
        }
    }
    fn settings(&mut self, ui: &mut Ui) {
        ui.heading("工作目录");
        ui.horizontal(|ui| {
            ui.add(TextEdit::singleline(&mut self.folder).desired_width(460.));
            if ui
                .add_enabled(
                    self.rx.is_none() && self.editor == self.original,
                    Button::new("切换目录"),
                )
                .clicked()
            {
                match PathBuf::from(&self.folder)
                    .canonicalize()
                    .map_err(anyhow::Error::from)
                    .and_then(|p| {
                        anyhow::ensure!(p.is_dir(), "请选择目录");
                        Book::load(p)
                    }) {
                    Ok(book) => {
                        self.book = book;
                        self.selected.clear();
                        self.editor.clear();
                        self.original.clear();
                        self.paths.clear();
                        self.output.clear();
                        self.input.clear();
                        self.restore();
                        self.notice = "工作目录已切换".into();
                    }
                    Err(e) => self.notice = e.to_string(),
                }
            }
        });
        ui.separator();
        ui.heading("模型接口");
        ui.horizontal(|ui| {
            for (name, label) in [("claude", "Claude"), ("openai", "OpenAI 兼容")] {
                if ui
                    .selectable_label(self.cfg.provider == name, label)
                    .clicked()
                    && self.cfg.provider != name
                {
                    self.cfg.switch(name);
                }
            }
        });
        Grid::new("config").spacing([24., 12.]).show(ui, |ui| {
            ui.label("接口地址");
            if ui
                .add(TextEdit::singleline(&mut self.cfg.base_url).desired_width(440.))
                .changed()
            {
                self.cfg.api_key.clear();
            }
            ui.end_row();
            ui.label("模型名称");
            ui.text_edit_singleline(&mut self.cfg.model);
            ui.end_row();
            ui.label("API Key");
            ui.add(TextEdit::singleline(&mut self.cfg.api_key).password(true));
            ui.end_row();
            ui.label("回答语言");
            ui.horizontal(|ui| {
                for lang in ["zh", "en", "ja"] {
                    ui.selectable_value(&mut self.cfg.language, lang.to_string(), lang);
                }
            });
            ui.end_row();
        });
        ui.checkbox(&mut self.cfg.manual, "读取与搜索也要逐次确认");
        ui.label("写入、编辑与执行命令始终需要批准。密钥以明文保存在用户私有配置文件中。");
        ui.separator();
        ui.heading("场景");
        ui.horizontal(|ui| {
            for (i, name) in ["暮樱", "原画一", "原画二", "原画三"].iter().enumerate() {
                ui.selectable_value(&mut self.cfg.background, i, *name);
            }
        });
        if ui.button("保存设置").clicked() {
            self.preferences();
        }
    }
    fn files(&mut self, ui: &mut Ui) {
        ui.columns(2, |cols| {
            let left = &mut cols[0];
            left.horizontal(|ui| {
                if ui.button("刷新文件").clicked() {
                    self.paths.clear();
                }
                ui.add(
                    TextEdit::singleline(&mut self.filter)
                        .hint_text("筛选路径")
                        .desired_width(180.),
                );
            });
            if self.paths.is_empty() {
                self.paths = workspace::files(&self.book.root).take(5000).collect();
                self.paths.sort();
            }
            ScrollArea::vertical().id_salt("tree").show(left, |ui| {
                for path in &self.paths {
                    let name = path.display().to_string();
                    if !name.contains(&self.filter) {
                        continue;
                    }
                    if ui.selectable_label(name == self.selected, &name).clicked() {
                        if self.original != self.editor {
                            self.notice = "请先保存或放弃当前修改".into();
                            continue;
                        }
                        match workspace::resolve(&self.book.root, &name)
                            .and_then(|p| workspace::read(&p))
                        {
                            Ok(text) => {
                                self.selected = name;
                                self.original = text.clone();
                                self.editor = text;
                                self.notice.clear();
                            }
                            Err(e) => self.notice = e.to_string(),
                        }
                    }
                }
            });
            let right = &mut cols[1];
            right.horizontal(|ui| {
                if ui
                    .add_enabled(self.editor != self.original, Button::new("保存"))
                    .clicked()
                {
                    match workspace::resolve(&self.book.root, &self.selected)
                        .and_then(|p| workspace::save(&p, &self.editor, Some(&self.original)))
                    {
                        Ok(()) => {
                            self.original = self.editor.clone();
                            self.notice = "已保存".into();
                        }
                        Err(e) => self.notice = e.to_string(),
                    }
                }
                if ui.button("放弃修改").clicked() {
                    self.editor = self.original.clone();
                }
                ui.label(&self.selected);
            });
            ScrollArea::both().id_salt("editor").show(right, |ui| {
                ui.add_enabled(
                    !self.selected.is_empty(),
                    TextEdit::multiline(&mut self.editor)
                        .code_editor()
                        .desired_width(f32::INFINITY)
                        .desired_rows(32),
                );
            });
        });
    }
    fn history(&mut self, ui: &mut Ui) {
        ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
            for (role, msg) in self.book.current() {
                ui.strong(if role == "user" { "主人" } else { "丛雨" });
                ui.label(msg);
                ui.separator();
            }
        });
    }
    fn input(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let r = ui.add_sized(
                [ui.available_width() - 100., 38.],
                TextEdit::singleline(&mut self.input)
                    .hint_text("向丛雨描述任务，按 Enter 发送")
                    .margin(Margin::symmetric(12, 9)),
            );
            if self.rx.is_some() {
                if ui.button("停止").clicked() {
                    self.cancel();
                }
            } else if ui
                .add_sized(
                    [88., 38.],
                    Button::new(RichText::new("发送  ›").color(PAPER)).fill(INK),
                )
                .clicked()
                || r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
            {
                self.start(false);
                r.request_focus();
            }
        });
    }
    fn stage(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        self.scene
            .paint(ui, self.cfg.background, self.cfg.costume, self.rx.is_some());
        let hit = ui.interact(r, Id::new("advance"), Sense::click());
        if hit.clicked()
            || (!ui.ctx().wants_keyboard_input() && ui.input(|i| i.key_pressed(Key::Space)))
        {
            self.scene.advance();
        }
        if self.scene.hidden {
            return;
        }
        let box_rect = Rect::from_min_max(
            pos2(r.left() + 28., r.bottom() - 192.),
            r.right_bottom() - vec2(28., 18.),
        );
        let p = ui.painter();
        p.rect_filled(
            box_rect,
            18.,
            Color32::from_rgba_unmultiplied(42, 31, 61, 228),
        );
        p.rect_stroke(
            box_rect.shrink(5.),
            14.,
            Stroke::new(1.0f32, Color32::from_white_alpha(60)),
            StrokeKind::Inside,
        );
        p.text(
            box_rect.left_top() + vec2(30., 20.),
            Align2::LEFT_TOP,
            "丛 雨    /    M U R A S A M E",
            FontId::proportional(18.),
            PINK,
        );
        let line = self.scene.line(ui.ctx());
        let galley = p.layout(
            line,
            FontId::proportional(20.),
            PAPER,
            box_rect.width() - 64.,
        );
        p.galley(box_rect.left_top() + vec2(30., 55.), galley, PAPER);
        p.text(
            box_rect.right_bottom() - vec2(30., 18.),
            Align2::RIGHT_BOTTOM,
            format!(
                "{:02}   /   {:02}    ›",
                self.scene.index + 1,
                self.scene.pages.len()
            ),
            FontId::proportional(14.),
            PINK,
        );
        let controls =
            Rect::from_min_size(box_rect.right_top() + vec2(-350., 12.), vec2(335., 36.));
        ui.scope_builder(UiBuilder::new().max_rect(controls), |ui| {
            ui.horizontal(|ui| {
                for (label, action, on) in [
                    ("记录", 0, false),
                    ("自动", 1, self.scene.auto),
                    ("跳过", 2, false),
                    ("隐藏", 3, false),
                    (["佩刀", "制服", "礼服"][self.cfg.costume], 4, false),
                ] {
                    if ui
                        .add(
                            Button::new(RichText::new(label).color(if on { INK } else { PAPER }))
                                .fill(if on {
                                    PINK
                                } else {
                                    Color32::from_white_alpha(24)
                                }),
                        )
                        .clicked()
                    {
                        match action {
                            0 => self.tab = 1,
                            1 => self.scene.auto = !self.scene.auto,
                            2 => self.scene.skip = true,
                            3 => self.scene.hidden = true,
                            _ => {
                                self.cfg.costume = (self.cfg.costume + 1) % 3;
                                self.preferences();
                            }
                        }
                    }
                }
            });
        });
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.poll(ctx);
        TopBottomPanel::top("nav")
            .frame(
                Frame::new()
                    .fill(PAPER)
                    .inner_margin(Margin::symmetric(20, 12)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("丛 雨   /   CODE").size(20.).strong());
                    ui.add_space(24.);
                    for (i, name) in ["对话", "会话", "文件", "终端", "设置"].iter().enumerate()
                    {
                        if ui.selectable_value(&mut self.tab, i, *name).clicked() {
                            self.notice.clear();
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if self.tab == 0
                            && ui
                                .button(if self.normal {
                                    "视觉小说"
                                } else {
                                    "文本模式"
                                })
                                .clicked()
                        {
                            self.normal = !self.normal
                        }
                        ui.label(
                            RichText::new(
                                self.book
                                    .root
                                    .file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy(),
                            )
                            .weak(),
                        );
                        if self.rx.is_some() {
                            ui.spinner();
                            if ui.button("停止任务").clicked() {
                                self.cancel();
                            }
                        }
                    });
                });
            });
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
        if self.tab == 0 {
            TopBottomPanel::bottom("compose")
                .frame(
                    Frame::new()
                        .fill(PAPER)
                        .inner_margin(Margin::symmetric(28, 12)),
                )
                .show(ctx, |ui| self.input(ui));
        }
        if self.tab == 1 {
            SidePanel::left("sessions")
                .default_width(235.)
                .show(ctx, |ui| {
                    ui.add_enabled_ui(self.rx.is_none(), |ui| {
                        if ui.button("＋ 新建会话").clicked() {
                            self.book.sessions.push(vec![]);
                            self.book.titles.push(String::new());
                            self.book.active = self.book.sessions.len() - 1;
                            self.save();
                            self.restore();
                            self.tab = 0;
                        }
                        let index = self.book.active;
                        if ui
                            .add(
                                TextEdit::singleline(&mut self.book.titles[index])
                                    .hint_text("输入会话名称")
                                    .char_limit(60),
                            )
                            .changed()
                        {
                            self.save();
                        }
                        if self.deleting {
                            ui.horizontal(|ui| {
                                if ui.button("确认删除").clicked() {
                                    self.book.sessions.remove(index);
                                    self.book.titles.remove(index);
                                    if self.book.sessions.is_empty() {
                                        self.book.sessions.push(vec![]);
                                        self.book.titles.push(String::new());
                                    }
                                    self.book.active = index.min(self.book.sessions.len() - 1);
                                    self.restore();
                                    self.save();
                                }
                                if ui.button("取消").clicked() {
                                    self.deleting = false;
                                }
                            });
                        } else if ui.button("删除当前会话").clicked() {
                            self.deleting = true;
                        }
                        ui.separator();
                        ScrollArea::vertical().show(ui, |ui| {
                            for i in (0..self.book.sessions.len()).rev() {
                                let title = self.book.sessions[i]
                                    .first()
                                    .map(|(_, s)| s.chars().take(16).collect::<String>())
                                    .unwrap_or_else(|| "新会话".into());
                                let label = if self.book.titles[i].is_empty() {
                                    title
                                } else {
                                    self.book.titles[i].clone()
                                };
                                if ui.selectable_label(i == self.book.active, label).clicked() {
                                    self.book.active = i;
                                    self.restore();
                                    self.save();
                                }
                            }
                        });
                    });
                });
        }
        let stage = self.tab == 0 && !self.normal;
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(PAPER)
                    .inner_margin(if stage { 0 } else { 18 }),
            )
            .show(ctx, |ui| match self.tab {
                0 if stage => self.stage(ui),
                0 | 1 => self.history(ui),
                2 => self.files(ui),
                3 => {
                    ui.heading("终端");
                    ui.label(self.book.root.display().to_string());
                    ui.horizontal(|ui| {
                        let r = ui.add(
                            TextEdit::singleline(&mut self.command)
                                .desired_width(ui.available_width() - 110.)
                                .hint_text("输入命令"),
                        );
                        if ui
                            .add_enabled(self.rx.is_none(), Button::new("运行"))
                            .clicked()
                            || r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
                        {
                            self.start(true);
                        }
                    });
                    ScrollArea::both().show(ui, |ui| {
                        ui.monospace(&self.output);
                    });
                }
                _ => {
                    ScrollArea::vertical().show(ui, |ui| self.settings(ui));
                }
            });
        if let Some(path) = std::env::var_os("MURASAME_SCREENSHOT") {
            self.frame += 1;
            if self.frame == 12 {
                self.scene.advance();
            }
            if self.frame == 14 {
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()));
            }
            let screenshot = ctx.input(|i| {
                i.events.iter().find_map(|event| match event {
                    EventScreenshot::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            });
            if let Some(image) = screenshot {
                if let Err(e) = image::save_buffer(
                    &path,
                    image.as_raw(),
                    image.width() as u32,
                    image.height() as u32,
                    image::ColorType::Rgba8,
                ) {
                    eprintln!("{e}");
                }
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            ctx.request_repaint();
        }
    }
}
use eframe::egui::Event as EventScreenshot;
