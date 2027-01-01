use super::*;
use anyhow::{ensure, Context as _, Result};
use calamine::{Reader, Xlsx};
use std::io::Read;
#[derive(Default)]
pub(in crate::ui) struct Browser {
    pub dir: PathBuf,
    pub entries: Vec<(String, bool)>,
    pub ready: bool,
    pub picture: Option<TextureHandle>,
    pub zoom: f32,
    pub preview: bool,
    pub sheets: Vec<(String, Vec<Vec<String>>)>,
    pub sheet: usize,
    pub readonly: bool,
    pub dirty: bool,
}
pub(in crate::ui) fn markdown(ui: &mut Ui, s: &str) {
    use pulldown_cmark::{Event as Md, Options, Parser, Tag, TagEnd};
    let mut job = text::LayoutJob::default();
    let mut bold = false;
    let mut heading = 0.;
    let mut code = false;
    let mut italic = false;
    let flush = |ui: &mut Ui, job: &mut text::LayoutJob| {
        if !job.text.is_empty() {
            ui.label(std::mem::take(job));
        }
    };
    for ev in Parser::new_ext(s, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH) {
        match ev {
            Md::Start(Tag::Heading { level, .. }) => heading = 25. - (level as u8 as f32) * 1.8,
            Md::Start(Tag::Strong) => bold = true,
            Md::End(TagEnd::Strong) => bold = false,
            Md::Start(Tag::Emphasis) => italic = true,
            Md::End(TagEnd::Emphasis) => italic = false,
            Md::Start(Tag::CodeBlock(_)) => code = true,
            Md::Start(Tag::Item) => job.append(
                "•  ",
                0.,
                TextFormat::simple(FontId::proportional(14.), ROSE),
            ),
            Md::End(
                TagEnd::Heading(_)
                | TagEnd::Paragraph
                | TagEnd::Item
                | TagEnd::CodeBlock
                | TagEnd::TableRow,
            ) => {
                flush(ui, &mut job);
                heading = 0.;
                code = false;
            }
            Md::End(TagEnd::TableCell) => job.append(
                "   │   ",
                0.,
                TextFormat::simple(FontId::monospace(13.), ROSE),
            ),
            Md::SoftBreak | Md::HardBreak => job.append("\n", 0., TextFormat::default()),
            Md::Text(value) | Md::Code(value) => {
                let font_id = if code {
                    FontId::monospace(13.)
                } else if heading > 0. {
                    font("chapter", heading)
                } else if bold {
                    font("bold", 15.)
                } else {
                    FontId::proportional(14.)
                };
                job.append(
                    &value,
                    0.,
                    TextFormat {
                        font_id,
                        italics: italic,
                        color: ui.visuals().text_color(),
                        background: if code {
                            Color32::from_black_alpha(18)
                        } else {
                            Color32::TRANSPARENT
                        },
                        ..Default::default()
                    },
                );
            }
            _ => {}
        }
    }
    flush(ui, &mut job);
}
fn docx(path: &std::path::Path) -> Result<String> {
    let mut archive = zip::ZipArchive::new(fs::File::open(path)?)?;
    let mut xml = String::new();
    archive
        .by_name("word/document.xml")?
        .take(16 << 20)
        .read_to_string(&mut xml)?;
    let mut reader = quick_xml::Reader::from_str(&xml);
    use quick_xml::events::Event as X;
    let mut out = String::new();
    let mut text = false;
    loop {
        match reader.read_event()? {
            X::Start(e) => text = e.local_name().as_ref() == b"t",
            X::Text(s) if text => out.push_str(&s.unescape()?),
            X::End(e) => {
                text = false;
                if e.local_name().as_ref() == b"p" {
                    out.push('\n');
                }
            }
            X::Empty(e) if e.local_name().as_ref() == b"tab" => out.push('\t'),
            X::Eof => break,
            _ => {}
        }
    }
    Ok(out)
}
fn table(raw: &str, sep: u8) -> Result<Vec<Vec<String>>> {
    csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .delimiter(sep)
        .from_reader(raw.as_bytes())
        .records()
        .map(|r| Ok(r?.iter().map(str::to_string).collect()))
        .collect()
}
fn encode(rows: &[Vec<String>], sep: u8) -> Result<String> {
    let mut w = csv::WriterBuilder::new()
        .delimiter(sep)
        .flexible(true)
        .from_writer(vec![]);
    for row in rows {
        w.write_record(row)?;
    }
    Ok(String::from_utf8(w.into_inner()?)?)
}
pub(in crate::ui) fn picture(ctx: &Context, path: &std::path::Path) -> Result<TextureHandle> {
    ensure!(path.metadata()?.len() <= 20 << 20, "图片超过 20 MB");
    let mut reader = image::ImageReader::open(path)?.with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(160 << 20);
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    reader.limits(limits);
    let img = reader.decode()?.into_rgba8();
    Ok(ctx.load_texture(
        "preview",
        ColorImage::from_rgba_unmultiplied(
            [img.width() as usize, img.height() as usize],
            img.as_raw(),
        ),
        TextureOptions::LINEAR,
    ))
}
impl App {
    fn browse(&mut self) -> Result<()> {
        let browser = &mut self.work.browser;
        let dir = if browser.dir.as_os_str().is_empty() {
            self.book.root.clone()
        } else {
            workspace::resolve(
                &self.book.root,
                browser.dir.to_str().context("目录编码无效")?,
            )?
        };
        let mut items = vec![];
        for e in fs::read_dir(dir)? {
            let e = e?;
            let kind = e.file_type()?;
            let name = e.file_name().to_string_lossy().into_owned();
            if matches!(
                name.as_str(),
                ".git" | "node_modules" | ".next" | "dist" | "build" | "coverage"
            ) || kind.is_symlink()
            {
                continue;
            }
            items.push((name, kind.is_dir()));
        }
        items.sort_by_key(|(name, d)| (!*d, name.to_lowercase()));
        items.truncate(500);
        browser.entries = items;
        browser.ready = true;
        Ok(())
    }
    fn open_file(&mut self, ctx: &Context, name: &str) -> Result<()> {
        ensure!(
            self.original == self.editor && !self.work.browser.dirty,
            "请先保存或放弃当前修改"
        );
        let path = workspace::resolve(&self.book.root, name)?;
        ensure!(path.metadata()?.len() <= 25 << 20, "文件过大");
        let ext = path
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();
        let mut next = Browser::default();
        let text = match ext.as_str() {
            "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "ico" => {
                next.picture = Some(picture(ctx, &path)?);
                String::new()
            }
            "xlsx" => {
                let mut book: Xlsx<_> = calamine::open_workbook(&path)?;
                for sheet in book.sheet_names() {
                    let range = book.worksheet_range(&sheet)?;
                    ensure!(
                        range.width().saturating_mul(range.height()) <= 500_000,
                        "工作表过大"
                    );
                    next.sheets.push((
                        sheet,
                        range
                            .rows()
                            .map(|r| r.iter().map(|c| c.to_string()).collect())
                            .collect(),
                    ));
                }
                next.readonly = true;
                String::new()
            }
            "docx" => {
                next.readonly = true;
                docx(&path)?
            }
            "csv" | "tsv" => {
                let s = workspace::read(&path)?;
                let sep = if ext == "csv" { b',' } else { b'\t' };
                next.sheets.push((name.into(), table(&s, sep)?));
                s
            }
            "pdf" => {
                ensure!(fs::read(&path)?.starts_with(b"%PDF-"), "无效 PDF");
                #[cfg(target_os = "linux")]
                std::process::Command::new("xdg-open").arg(&path).spawn()?;
                #[cfg(target_os = "macos")]
                std::process::Command::new("open").arg(&path).spawn()?;
                #[cfg(windows)]
                std::process::Command::new("explorer.exe")
                    .arg(&path)
                    .spawn()?;
                return Ok(());
            }
            _ => workspace::read(&path)?,
        };
        self.original = text.clone();
        self.editor = text;
        self.selected = name.into();
        self.notice.clear();
        next.dir = self.work.browser.dir.clone();
        self.work.browser = next;
        Ok(())
    }
    fn save_file(&mut self) -> Result<()> {
        let b = &mut self.work.browser;
        ensure!(
            !self.selected.is_empty() && !b.readonly && b.picture.is_none(),
            "请选择可编辑文件"
        );
        if !b.sheets.is_empty() {
            self.editor = encode(
                &b.sheets[0].1,
                if self.selected.to_lowercase().ends_with(".tsv") {
                    b'\t'
                } else {
                    b','
                },
            )?;
        }
        let file = workspace::resolve(&self.book.root, &self.selected)?;
        workspace::save(&file, &self.editor, Some(&self.original))?;
        self.original = self.editor.clone();
        b.dirty = false;
        Ok(())
    }
    pub(super) fn files(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let p = ui.painter().clone();
        let left = size(
            r.left(),
            r.top(),
            (r.width() * 0.25).clamp(220., 320.),
            r.height(),
        );
        let right = Rect::from_min_max(left.right_top() + vec2(12., 0.), r.max);
        for panel in [left, right] {
            shadow(&p, panel, 32, 12);
            p.rect_filled(
                panel,
                4.,
                if panel == left {
                    Color32::from_rgb(251, 243, 246)
                } else {
                    PAPER
                },
            );
            outline(&p, panel, 4., PINK);
            p.rect_filled(
                panel.shrink(1.).with_max_y(panel.top() + 48.),
                3.,
                Color32::from_rgb(255, 250, 247),
            );
            p.hline(panel.x_range(), r.top() + 48., Stroke::new(1f32, PINK));
        }
        p.text(
            left.min + vec2(15., 26.),
            Align2::LEFT_CENTER,
            "项目文件",
            font("chapter", 14.),
            INK,
        );
        let refresh = size(left.right() - 44., left.top() + 10., 29., 28.);
        outline(&p, refresh, 6., PINK);
        p.text(
            refresh.center(),
            Align2::CENTER_CENTER,
            "↻",
            FontId::proportional(14.),
            INK,
        );
        if hit(ui, refresh, "refresh").clicked() {
            self.work.browser.ready = false;
        }
        let search = size(left.left() + 11., left.top() + 58., left.width() - 22., 34.);
        p.rect_filled(search, 17., PAPER);
        outline(&p, search, 17., PINK);
        ui.put(
            search.shrink2(vec2(11., 6.)),
            TextEdit::singleline(&mut self.filter)
                .id(Id::new("file-search"))
                .font(FontId::proportional(11.))
                .hint_text("筛选文件…")
                .frame(false)
                .desired_width(f32::INFINITY),
        );
        if !self.work.browser.ready {
            if let Err(e) = self.browse() {
                self.notice = e.to_string();
                self.work.browser.ready = true;
            }
        }
        let mut list = left.shrink(2.);
        list.min.y += 99.;
        let b = &mut self.work.browser;
        if !b.dir.as_os_str().is_empty() {
            let back = list.with_max_y(list.top() + 30.);
            label(
                &p,
                back.left_center() + vec2(12., 0.),
                &format!("‹  ../  {}", b.dir.display()),
                12.,
                VIOLET,
            );
            if hit(ui, back, "back").clicked() {
                b.dir.pop();
                b.ready = false;
                self.filter.clear();
            }
            list.min.y += 30.;
        }
        let mut target = None;
        ui.scope_builder(UiBuilder::new().max_rect(list), |ui| {
            ui.set_clip_rect(list);
            ui.spacing_mut().item_spacing.y = 0.;
            ScrollArea::vertical().id_salt("files").show(ui, |ui| {
                for (name, is_dir) in &b.entries {
                    if !name.to_lowercase().contains(&self.filter.to_lowercase()) {
                        continue;
                    }
                    let (entry, res) =
                        ui.allocate_exact_size(vec2(list.width() - 2., 34.), Sense::click());
                    if res.hovered() {
                        ui.painter().rect_filled(entry, 2., PINK);
                    }
                    let display = format!("  {}", name);
                    let center = entry.left_center() + vec2(15., 0.);
                    if *is_dir {
                        ui.painter().add(Shape::convex_polygon(
                            vec![
                                center + vec2(-2., -3.),
                                center + vec2(3., 0.),
                                center + vec2(-2., 3.),
                            ],
                            VIOLET,
                            Stroke::NONE,
                        ));
                    } else {
                        ui.painter().circle_filled(center, 1., INK);
                    }
                    label(
                        ui.painter(),
                        entry.left_center() + vec2(12., 0.),
                        &display,
                        11.,
                        if *is_dir { VIOLET } else { INK },
                    );
                    if res.clicked() {
                        if *is_dir {
                            b.dir.push(name);
                            b.ready = false;
                            self.filter.clear();
                        } else {
                            target = Some(b.dir.join(name).to_string_lossy().into_owned());
                        }
                    }
                }
            });
        });
        if let Some(name) = target {
            if let Err(e) = self.open_file(ui.ctx(), &name) {
                self.notice = e.to_string();
            }
        }
        let bar = right.shrink(12.).with_max_y(right.top() + 38.);
        let dirty = self.original != self.editor || self.work.browser.dirty;
        let mut save = false;
        let mut reset = false;
        ui.scope_builder(UiBuilder::new().max_rect(bar), |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(if self.selected.is_empty() {
                        "选择文件以查看"
                    } else {
                        &self.selected
                    })
                    .size(11.),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().button_padding = vec2(10., 5.);
                    save = ui
                        .add_enabled(
                            dirty,
                            Button::new(RichText::new("保存").color(PAPER).size(11.)).fill(VIOLET),
                        )
                        .clicked();
                    if dirty {
                        reset = ui.small_button("放弃修改").clicked();
                    }
                    let b = &mut self.work.browser;
                    if b.readonly {
                        ui.label("只读预览");
                    }
                    if self.selected.to_lowercase().ends_with(".md")
                        && ui
                            .small_button(if b.preview { "编辑" } else { "渲染预览" })
                            .clicked()
                    {
                        b.preview = !b.preview;
                    }
                    if let Some(img) = &b.picture {
                        if ui.small_button("＋").clicked() {
                            b.zoom = b.zoom.max(1.) * 1.2;
                        }
                        if ui.small_button("适应窗口").clicked() {
                            b.zoom = 0.;
                        }
                        if ui.small_button("−").clicked() {
                            b.zoom = (if b.zoom == 0. { 1. } else { b.zoom } / 1.2).max(0.1);
                        }
                        ui.label(format!("{} × {}", img.size()[0], img.size()[1]));
                    }
                });
            });
        });
        if save || dirty && ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::S)) {
            if let Err(e) = self.save_file() {
                self.notice = e.to_string();
            }
        }
        if reset {
            self.editor = self.original.clone();
            self.work.browser.dirty = false;
            let name = self.selected.clone();
            if let Err(e) = self.open_file(ui.ctx(), &name) {
                self.notice = e.to_string();
            }
        }
        let area = right.shrink(20.).with_min_y(right.top() + 66.);
        ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
            ui.set_clip_rect(area);
            let b = &mut self.work.browser;
            if self.selected.is_empty() {
                ui.label(RichText::new("从左侧选择文本文件").size(12.).weak());
                return;
            }
            if !b.sheets.is_empty() {
                ui.horizontal(|ui| {
                    ComboBox::from_id_salt("sheet")
                        .selected_text(&b.sheets[b.sheet].0)
                        .show_ui(ui, |ui| {
                            for (i, (name, _)) in b.sheets.iter().enumerate() {
                                ui.selectable_value(&mut b.sheet, i, name);
                            }
                        });
                    let rows = &mut b.sheets[b.sheet].1;
                    if !b.readonly {
                        if ui.button("添加行").clicked() {
                            rows.push(vec![String::new(); rows.first().map_or(1, Vec::len)]);
                            b.dirty = true;
                        }
                        if ui.button("添加列").clicked() {
                            for row in rows {
                                row.push(String::new())
                            }
                            b.dirty = true;
                        }
                    }
                });
                let rows = &mut b.sheets[b.sheet].1;
                ScrollArea::both().show_rows(ui, 24., rows.len(), |ui, range| {
                    for i in range {
                        ui.horizontal(|ui| {
                            ui.label(format!("{:03}", i + 1));
                            for cell in &mut rows[i] {
                                if b.readonly {
                                    ui.add_sized([110., 24.], Label::new(cell.as_str()).truncate());
                                } else {
                                    b.dirty |= ui
                                        .add_sized([110., 24.], TextEdit::singleline(cell))
                                        .changed();
                                }
                            }
                        });
                    }
                });
                return;
            }
            ScrollArea::both().show(ui, |ui| {
                if let Some(img) = &b.picture {
                    let factor = if b.zoom == 0. {
                        (area.width() / img.size_vec2().x)
                            .min(area.height() / img.size_vec2().y)
                            .min(1.)
                    } else {
                        b.zoom
                    };
                    ui.image((img.id(), img.size_vec2() * factor));
                } else if b.preview {
                    ui.set_max_width(area.width());
                    markdown(ui, &self.editor);
                } else if b.readonly {
                    ui.set_max_width(area.width());
                    ui.label(&self.editor);
                } else {
                    ui.add(
                        TextEdit::multiline(&mut self.editor)
                            .code_editor()
                            .frame(false)
                            .desired_width(area.width())
                            .desired_rows(32),
                    );
                }
            });
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn csv_round_trip() {
        let s = "a,b\n1,\"a,b\"\n";
        assert_eq!(encode(&table(s, b',').unwrap(), b',').unwrap(), s);
    }
}
