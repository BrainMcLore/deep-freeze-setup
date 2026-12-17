use egui::{pos2 as pt, vec2 as v, Align2 as A, FontId as F, Rect, Stroke, StrokeKind};
const MINT: C = C::from_rgb(115, 236, 214);
const DIM: C = C::from_rgb(162, 177, 200);
const INK: C = C::from_rgb(12, 19, 32);
fn load(ctx: &egui::Context, id: &str, data: &[u8]) -> egui::TextureHandle {
    let im = image::load_from_memory(data).unwrap().to_rgba8();
    ctx.load_texture(
        id,
        egui::ColorImage::from_rgba_unmultiplied([im.width() as _, im.height() as _], &im),
        if id == "cat" {
            egui::TextureOptions::NEAREST
        } else {
            egui::TextureOptions::LINEAR
        },
    )
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pt(x, y), v(w, h))
}
fn label(p: &egui::Painter, x: f32, y: f32, size: f32, c: C, s: &str) {
    p.text(pt(x, y), A::LEFT_CENTER, s, F::proportional(size), c);
}
fn outline(p: &egui::Painter, r: Rect, c: C) {
    p.rect_stroke(r, 10., Stroke::new(1_f32, c), StrokeKind::Inside);
}
fn player(p: &egui::Painter, x: f32, y: f32, c: C) {
    p.circle_stroke(pt(x, y - 4.), 4., Stroke::new(1.7_f32, c));
    p.add(egui::Shape::line(
        vec![
            pt(x - 7., y + 8.),
            pt(x - 7., y + 5.),
            pt(x - 4., y + 3.),
            pt(x + 4., y + 3.),
            pt(x + 7., y + 5.),
            pt(x + 7., y + 8.),
        ],
        Stroke::new(1.7_f32, c),
    ));
}
impl Ui {
    fn draw(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(INK))
            .show(ctx, |ui| {
                let p = ui.painter().clone();
                let white = C::from_rgb(242, 247, 255);
                let border = C::from_rgb(46, 61, 83);
                let shade = C::from_rgb(21, 32, 50);
                let left = rect(0., 0., 390., 546.);
                p.image(self.lake.id(), left, rect(0.515, 0., 0.402, 1.), C::WHITE);
                for y in 0..546 {
                    let a = (((y as f32 - 249.) / 290.).clamp(0., 1.).powf(0.8) * 245.
                        + (1. - y as f32 / 160.).max(0.) * 142.) as u8;
                    p.rect_filled(
                        rect(0., y as f32, 390., 1.),
                        0.,
                        C::from_rgba_unmultiplied(4, 12, 30, a),
                    );
                }
                p.rect_filled(
                    rect(24., 24., 51., 51.),
                    14.,
                    C::from_rgba_unmultiplied(7, 15, 34, 205),
                );
                p.image(
                    self.cat.id(),
                    rect(30., 30., 39., 39.),
                    rect(0., 0., 1., 1.),
                    C::WHITE,
                );
                label(
                    &p,
                    30.,
                    372.,
                    13.,
                    MINT,
                    "M I N E C R A F T    /    J A V A",
                );
                label(&p, 27., 416., 47., white, "Deep Freeze");
                label(
                    &p,
                    31.,
                    459.,
                    16.,
                    C::from_rgb(208, 221, 242),
                    "Зимняя сборка для игры с друзьями",
                );
                p.line_segment(
                    [pt(31., 487.), pt(354., 487.)],
                    Stroke::new(1_f32, C::from_white_alpha(48)),
                );
                label(&p, 31., 514., 14., white, "26.4mods");
                label(&p, 123., 514., 14., DIM, "Fabric  0.20.1");
                label(&p, 285., 514., 14., DIM, "v 0.8.0");
                let busy = self.rx.is_some();
                let x = 432.;
                let w = 426.;
                let title = if self.ready {
                    "Всё готово"
                } else if busy {
                    "Собираем клиент"
                } else {
                    "Профиль игрока"
                };
                label(&p, x, 55., 30., white, title);
                let sub = if self.ready {
                    "Сервер Deep Freeze уже в списке сетевой игры."
                } else if busy {
                    "Файлы загружаются с сервера Deep Freeze."
                } else {
                    "Выберите, как войти в Minecraft."
                };
                label(&p, x, 91., 16., DIM, sub);
                if !self.ready && !busy {
                    for i in 0..2 {
                        let a = x + i as f32 * 218.;
                        let r = rect(a, 125., 208., 62.);
                        let resp = ui
                            .interact(r, egui::Id::new(("mode", i)), egui::Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        if resp.clicked() {
                            self.msa = i == 1;
                            self.error.clear();
                        }
                        let active = self.msa == (i == 1);
                        p.rect_filled(
                            r,
                            10.,
                            if active {
                                C::from_rgb(19, 54, 60)
                            } else if resp.hovered() {
                                border
                            } else {
                                shade
                            },
                        );
                        outline(&p, r, if active { MINT } else { border });
                        if i == 0 {
                            player(&p, a + 25., 156., if active { MINT } else { DIM })
                        } else {
                            for (j, c) in [0xf25022, 0x7fba00, 0x00a4ef, 0xffb900]
                                .into_iter()
                                .enumerate()
                            {
                                p.rect_filled(
                                    rect(
                                        a + 16. + (j % 2) as f32 * 10.,
                                        147. + (j / 2) as f32 * 10.,
                                        9.,
                                        9.,
                                    ),
                                    0.,
                                    C::from_rgb((c >> 16) as _, (c >> 8) as _, c as _),
                                );
                            }
                        }
                        label(
                            &p,
                            a + 45.,
                            156.,
                            16.,
                            white,
                            if i == 0 {
                                "Локальный"
                            } else {
                                "Microsoft"
                            },
                        );
                        p.circle_stroke(
                            pt(a + 185., 156.),
                            7.,
                            Stroke::new(1.5_f32, if active { MINT } else { DIM }),
                        );
                        if active {
                            p.circle_filled(pt(a + 185., 156.), 3.5, MINT);
                        }
                    }
                    if self.msa {
                        label(&p, x, 225., 18., white, "Лицензия Minecraft: Java Edition");
                        label(
                            &p,
                            x,
                            261.,
                            15.,
                            DIM,
                            "После установки откройте лаунчер и нажмите",
                        );
                        label(
                            &p,
                            x,
                            285.,
                            15.,
                            DIM,
                            "«Добавить аккаунт Microsoft». Вход откроется",
                        );
                        label(&p, x, 309., 15., DIM, "в браузере. Пароль здесь не нужен.");
                    } else {
                        label(&p, x, 221., 15., white, "Ник в игре");
                        let r = rect(x, 241., w, 48.);
                        p.rect_filled(r, 9., C::from_rgb(7, 13, 24));
                        let edit = ui.put(
                            r.shrink2(v(14., 11.)),
                            egui::TextEdit::singleline(&mut self.name)
                                .frame(false)
                                .desired_width(w - 28.)
                                .text_color(white)
                                .font(F::proportional(19.))
                                .hint_text("Введите ник")
                                .char_limit(16),
                        );
                        outline(&p, r, if edit.has_focus() { MINT } else { border });
                        label(
                            &p,
                            x,
                            310.,
                            14.,
                            if !self.name.is_empty() && !valid(&self.name) {
                                C::LIGHT_RED
                            } else {
                                DIM
                            },
                            "От 3 до 16 символов: латиница, цифры и _",
                        );
                    }
                } else {
                    for (j, s) in ["Лаунчер и профиль", "Моды и ресурсы", "Проверка файлов"]
                        .iter()
                        .enumerate()
                    {
                        let y = 144. + j as f32 * 47.;
                        let stage = [8, 93, 100][j];
                        let done = self.ready || self.pct >= stage;
                        let active = !done && self.pct >= [0, 8, 93][j];
                        let c = if done || active { MINT } else { DIM };
                        p.circle_stroke(pt(x + 11., y), 10., Stroke::new(1.4_f32, c));
                        if done {
                            p.add(egui::Shape::line(
                                vec![pt(x + 6., y), pt(x + 10., y + 4.), pt(x + 16., y - 4.)],
                                Stroke::new(2_f32, MINT),
                            ));
                        } else if active {
                            p.circle_filled(pt(x + 11., y), 4., c);
                        }
                        label(
                            &p,
                            x + 34.,
                            y,
                            17.,
                            if active || done { white } else { DIM },
                            s,
                        );
                    }
                    p.rect_filled(rect(x, 276., w, 6.), 3., border);
                    p.rect_filled(
                        rect(
                            x,
                            276.,
                            if self.ready {
                                w
                            } else {
                                w * self.pct as f32 / 100.
                            },
                            6.,
                        ),
                        3.,
                        MINT,
                    );
                    label(
                        &p,
                        x,
                        310.,
                        14.,
                        DIM,
                        if self.ready && self.link {
                            "Ярлыки на рабочем столе и в меню «Пуск»"
                        } else if self.ready {
                            "Лаунчер установлен"
                        } else {
                            "Не закрывайте установщик до завершения"
                        },
                    );
                }
                p.line_segment([pt(x, 344.), pt(x + w, 344.)], Stroke::new(1_f32, border));
                let migrated = self.dir.join(INST).join(prism::MARK).is_file();
                if !migrated && !busy {
                    if let Some(path) =
                        ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone()))
                    {
                        self.source = prism::detect(&path);
                        self.migrate = self.source.is_some();
                    }
                }
                if !busy && !migrated && self.source.is_some() {
                    let text = if self.ready {
                        "Перенести настройки Prism с резервной копией"
                    } else {
                        "Перенести настройки Prism · 26.4mods"
                    };
                    ui.put(
                        rect(x, 357., w, 32.),
                        egui::Checkbox::new(&mut self.migrate, R::new(text).size(15.).color(white)),
                    );
                } else {
                    label(
                        &p,
                        x,
                        375.,
                        15.,
                        white,
                        if migrated {
                            "Настройки Prism перенесены"
                        } else if busy {
                            "Сервер Deep Freeze"
                        } else {
                            "Prism: перетащите папку 26.4mods для переноса"
                        },
                    );
                }
                let path = self.dir.to_string_lossy();
                let path_text = if path.chars().count() > 54 {
                    "%LOCALAPPDATA%\\DeepFreezeLocal"
                } else {
                    &path
                };
                label(&p, x, 404., 13., DIM, path_text);
                if !self.error.is_empty() {
                    ui.put(
                        rect(x, 416., w, 34.),
                        egui::Label::new(R::new(&self.error).color(C::LIGHT_RED).size(12.)).wrap(),
                    );
                }
                let r = rect(x, 454., w, 54.);
                let enabled = self.ready || (!busy && (self.msa || valid(&self.name)));
                let resp = ui
                    .interact(r, egui::Id::new("go"), egui::Sense::click())
                    .on_hover_cursor(if enabled {
                        egui::CursorIcon::PointingHand
                    } else {
                        egui::CursorIcon::Default
                    });
                p.rect_filled(
                    r,
                    11.,
                    if !enabled {
                        C::from_rgb(32, 54, 68)
                    } else if resp.hovered() {
                        C::from_rgb(157, 255, 231)
                    } else {
                        MINT
                    },
                );
                let caption = if self.ready {
                    if self.link {
                        "Открыть лаунчер".into()
                    } else {
                        if self.migrate && self.source.is_some() && !migrated {
                            "Перенести и открыть".into()
                        } else {
                            "Обновить лаунчер и открыть".into()
                        }
                    }
                } else if busy {
                    format!("Установка    {}%", self.pct)
                } else {
                    "Установить Deep Freeze".into()
                };
                p.text(
                    r.center(),
                    A::CENTER_CENTER,
                    caption,
                    F::proportional(18.),
                    if enabled {
                        INK
                    } else {
                        C::from_rgb(161, 189, 201)
                    },
                );
                if enabled && resp.clicked() {
                    if self.ready {
                        if let Err(e) = refresh(&self.dir) {
                            self.error = format!("Закройте игру и повторите. {e}");
                            return;
                        }
                        if !self.link {
                            self.link = links::install(&self.dir);
                            if !self.link {
                                self.error =
                                    "Не удалось создать оба ярлыка. Проверьте права на запись."
                                        .into();
                            }
                        }
                        if self.migrate && !migrated {
                            if let Some(g) = &self.source {
                                if let Err(e) = prism::run(&self.dir.join(INST), g) {
                                    self.error = format!("Перенос Prism: {e}");
                                    return;
                                }
                            }
                        }
                        match Command::new(self.dir.join(EXE))
                            .current_dir(&self.dir)
                            .spawn()
                        {
                            Ok(_) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                            Err(e) => self.error = e.to_string(),
                        }
                    } else {
                        self.error.clear();
                        self.pct = 0;
                        let (tx, rx) = channel();
                        self.rx = Some(rx);
                        let d = self.dir.clone();
                        let source = if self.migrate {
                            self.source.clone()
                        } else {
                            None
                        };
                        let n = if self.msa {
                            String::new()
                        } else {
                            self.name.clone()
                        };
                        std::thread::spawn(move || {
                            let r = install(&d, &n, &tx, true, source.as_deref())
                                .map_err(|e| e.to_string());
                            let _ = tx.send(Msg::End(r));
                        });
                    }
                }
            });
    }
}
