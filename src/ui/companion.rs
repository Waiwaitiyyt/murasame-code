use super::*;
use std::time::Instant;
#[derive(Default)]
pub(super) struct Companion {
    pub pet: bool,
    pub timer: bool,
    settings: bool,
    phase: usize,
    round: u32,
    remaining: Option<Duration>,
    started: Option<Instant>,
    finished: u32,
    reaction: Option<Instant>,
    minutes: [u32; 3],
    interval: u32,
    auto: bool,
}
impl Companion {
    fn init(&mut self) {
        if self.interval == 0 {
            self.interval = 4;
            self.minutes = [25, 5, 15];
        }
    }
    fn duration(&self) -> Duration {
        Duration::from_secs(self.minutes[self.phase] as u64 * 60)
    }
    fn left(&self) -> Duration {
        self.remaining
            .unwrap_or_else(|| self.duration())
            .saturating_sub(self.started.map_or(Duration::ZERO, |t| t.elapsed()))
    }
    fn tick(&mut self) {
        if self.started.is_none() || !self.left().is_zero() {
            return;
        }
        self.phase = match self.phase {
            0 => {
                self.finished += 1;
                self.round += 1;
                if self.round >= self.interval {
                    2
                } else {
                    1
                }
            }
            2 => {
                self.round = 0;
                0
            }
            _ => 0,
        };
        self.started = self.auto.then(Instant::now);
        self.remaining = None;
        self.timer = true;
    }
    fn clock(&self) -> String {
        let s = self.left().as_secs_f64().ceil() as u64;
        format!("{:02}:{:02}", s / 60, s % 60)
    }
    fn show(&mut self, ctx: &Context) {
        CentralPanel::default()
            .frame(Frame::new().fill(PAPER).inner_margin(14))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            Label::new(RichText::new("丛雨的专注手帐   ✧").size(19.).color(INK))
                                .sense(Sense::drag()),
                        )
                        .drag_started()
                    {
                        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("×").clicked() {
                            self.timer = false;
                        }
                    });
                });
                ui.label("今天也陪在你身边。");
                ui.separator();
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.settings, false, "专注时光");
                    ui.selectable_value(&mut self.settings, true, "小小设置");
                });
                if self.settings {
                    for (i, label) in ["专注时间", "短暂休息", "长长休息"].iter().enumerate()
                    {
                        ui.horizontal(|ui| {
                            ui.label(*label);
                            ui.add(
                                DragValue::new(&mut self.minutes[i])
                                    .range(1..=180)
                                    .suffix(" 分钟"),
                            );
                        });
                    }
                    ui.horizontal(|ui| {
                        ui.label("长休息间隔");
                        ui.add(
                            DragValue::new(&mut self.interval)
                                .range(1..=12)
                                .suffix(" 轮"),
                        );
                    });
                    ui.checkbox(&mut self.auto, "自动进入下一阶段");
                    return;
                }
                ui.vertical_centered(|ui| {
                    ui.label(format!(
                        "{} · 第 {} 轮",
                        ["专注", "短暂休息", "长长休息"][self.phase],
                        self.round + u32::from(self.phase == 0)
                    ));
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(155.), Sense::hover());
                    let p = ui.painter();
                    p.circle_stroke(r.center(), 71., Stroke::new(6f32, PINK));
                    let ratio =
                        1. - (self.left().as_secs_f32() / self.duration().as_secs_f32()).min(1.);
                    let arc = (0..=120)
                        .map(|i| {
                            r.center()
                                + Vec2::angled(
                                    i as f32 / 120. * ratio * std::f32::consts::TAU
                                        - std::f32::consts::FRAC_PI_2,
                                ) * 71.
                        })
                        .collect();
                    if ratio > 0. {
                        p.add(Shape::line(
                            arc,
                            Stroke::new(6f32, Color32::from_rgb(211, 125, 159)),
                        ));
                    }
                    p.text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        self.clock(),
                        FontId::proportional(35.),
                        INK,
                    );
                    if ui
                        .button(if self.started.is_some() {
                            "暂停"
                        } else {
                            "开始计时"
                        })
                        .clicked()
                    {
                        self.remaining = Some(self.left());
                        self.started = if self.started.is_some() {
                            None
                        } else {
                            Some(Instant::now())
                        };
                    }
                    ui.horizontal(|ui| {
                        if ui.button("重新开始").clicked() {
                            self.started = None;
                            self.remaining = None;
                        }
                        if ui.button("结束").clicked() {
                            self.started = None;
                            self.remaining = None;
                            self.phase = 0;
                            self.round = 0;
                        }
                    });
                    ui.label(format!("已完成 {} 颗番茄", self.finished));
                    ui.label("慢慢来，丛雨陪着你 ♡");
                });
            });
    }
}
impl App {
    pub(super) fn companion(&mut self, ctx: &Context) {
        let c = &mut self.work.companion;
        c.init();
        c.tick();
        if c.started.is_some() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        let mut restore = false;
        let mut changed = false;
        if c.pet {
            ctx.show_viewport_immediate(
                ViewportId::from_hash_of("pet"),
                ViewportBuilder::default()
                    .with_title("丛雨")
                    .with_inner_size([150., 340.])
                    .with_decorations(false)
                    .with_transparent(true)
                    .with_resizable(false)
                    .with_always_on_top(),
                |ctx, _| {
                    if ctx.input(|i| i.viewport().close_requested()) {
                        restore = true;
                    }
                    CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                        let hit =
                            ui.interact(ui.max_rect(), Id::new("pet"), Sense::click_and_drag());
                        if hit.drag_started() {
                            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                        }
                        if hit.double_clicked() {
                            restore = true;
                        }
                        if hit.clicked() {
                            c.reaction = Some(Instant::now());
                        }
                        hit.context_menu(|ui| {
                            if ui.button("打开工作台").clicked() {
                                restore = true;
                                ui.close_menu();
                            }
                            if ui.button("番茄钟").clicked() {
                                c.timer = true;
                                ui.close_menu();
                            }
                            for (i, name) in ["刀服", "制服", "私服"].iter().enumerate() {
                                if ui
                                    .selectable_value(&mut self.cfg.costume, i, *name)
                                    .clicked()
                                {
                                    changed = true;
                                    ui.close_menu();
                                }
                            }
                        });
                        let reaction = c
                            .reaction
                            .is_some_and(|t| t.elapsed() < Duration::from_secs(3));
                        let (body, w, h) = [
                            ("a_1950", 1589f32, 2912f32),
                            ("a_1952", 1387., 2905.),
                            ("a_1978", 1234., 2928.),
                        ][self.cfg.costume];
                        let (_, x, y) = crate::layers::layer(body);
                        let scale = (150. / w).min(275. / h);
                        for key in [body, if reaction { "a_1316" } else { "a_1292" }, "a_1273"] {
                            let (bytes, u, v) = crate::layers::layer(key);
                            let (id, sz) = self.scene.texture(ctx, key, bytes);
                            ui.painter().image(
                                id,
                                Rect::from_min_size(
                                    pos2(
                                        75. - w * scale / 2. + (u - x) * scale,
                                        65. + (v - y) * scale,
                                    ),
                                    sz * scale,
                                ),
                                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                                Color32::WHITE,
                            );
                        }
                        if reaction || c.started.is_some() {
                            let rect = Rect::from_min_size(pos2(5., 8.), vec2(140., 40.));
                            ui.painter().rect_filled(rect, 12., PAPER);
                            ui.painter().text(
                                rect.center(),
                                Align2::CENTER_CENTER,
                                if reaction {
                                    "……何を見ておる".into()
                                } else {
                                    c.clock()
                                },
                                FontId::proportional(13.),
                                INK,
                            );
                            ctx.request_repaint_after(Duration::from_millis(250));
                        }
                    });
                },
            );
        }
        if c.timer {
            ctx.show_viewport_immediate(
                ViewportId::from_hash_of("timer"),
                ViewportBuilder::default()
                    .with_inner_size([300., 430.])
                    .with_title("丛雨番茄钟")
                    .with_decorations(false)
                    .with_resizable(false)
                    .with_always_on_top(),
                |ctx, _| {
                    if ctx.input(|i| i.viewport().close_requested()) {
                        c.timer = false;
                    }
                    c.show(ctx);
                },
            );
        }
        if restore {
            c.pet = false;
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
        }
        if changed {
            self.save_config();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cycles() {
        let mut c = Companion::default();
        c.init();
        for expected in [1, 0, 1, 0, 1, 0, 2, 0] {
            c.started = Some(Instant::now());
            c.remaining = Some(Duration::ZERO);
            c.tick();
            assert_eq!(c.phase, expected);
        }
        assert_eq!(c.finished, 4);
        assert_eq!(c.round, 0);
    }
}
