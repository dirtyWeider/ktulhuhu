use super::*;
#[derive(Clone, Copy, PartialEq)]
pub struct Options {
    pub size: f32,
    pub code: f32,
    pub spacing: f32,
    pub width: f32,
    pub hide: bool,
    pub minutes: usize,
    pub expanded: bool,
    pub tools: bool,
    pub icon: usize,
}
impl Options {
    pub fn get(db: &Db) -> Self {
        let read = |id: i32, default: usize| {
            db.0.query_row("SELECT theme FROM prefs WHERE id=?", [id], |r| {
                r.get::<_, usize>(0)
            })
            .unwrap_or(default)
        };
        Self {
            size: read(2, 15).clamp(12, 26) as f32,
            code: read(3, 14).clamp(11, 24) as f32,
            spacing: read(4, 150).clamp(110, 220) as f32 / 100.,
            width: read(5, 705).clamp(410, 980) as f32,
            hide: read(6, 1) != 0,
            minutes: read(7, 5).clamp(1, 60),
            expanded: read(9, 0) != 0,
            tools: read(10, 1) != 0,
            icon: read(8, 0).min(15),
        }
    }
    pub fn save(self, db: &Db) -> Res<()> {
        for (i, v) in [
            self.size as usize,
            self.code as usize,
            (self.spacing * 100.).round() as usize,
            self.width as usize,
            self.hide as usize,
            self.minutes,
            self.icon,
            self.expanded as usize,
            self.tools as usize,
        ]
        .iter()
        .enumerate()
        {
            db.0.execute("INSERT OR REPLACE INTO prefs VALUES(?,?)", [i + 2, *v])
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}
const COLORS: [u32; 16] = [
    0xe62728, 0x2975eb, 0xd72c71, 0xf19294, 0xec6b23, 0xe3aa38, 0x63ac42, 0x349b7e, 0x138fa8,
    0x4abde3, 0x64879a, 0x305488, 0x9881d4, 0xb544d5, 0x93969a, 0x24252a,
];
pub fn logo_bytes(i: usize) -> image::RgbaImage {
    let mut img = image::load_from_memory(include_bytes!("../icon.png"))
        .unwrap()
        .into_rgba8();
    if i != 0 {
        let color = rgb(COLORS[i]);
        for (_, y, p) in img.enumerate_pixels_mut() {
            let white = p[1] as f32 / 255.;
            for j in 0..3 {
                p[j] = (white * 255. + (1. - white) * (color[j] as f32 + (128. - y as f32) * 0.18))
                    as u8;
            }
        }
    }
    img
}
pub fn logo(c: &Context, i: usize) -> TextureHandle {
    c.load_texture(
        format!("icon{i}"),
        ColorImage::from_rgba_unmultiplied([256, 256], &logo_bytes(i)),
        TextureOptions::LINEAR,
    )
}
impl App {
    pub fn unlock_view(&mut self, c: &Context, z: bool) -> Res<()> {
        let can_move = z && self.current().is_some();
        let sc = self.scene.get_or_insert_with(|| {
            let img = image::load_from_memory(include_bytes!("../assets/lock.png"))
                .unwrap()
                .into_rgba8();
            c.load_texture(
                "mountains",
                ColorImage::from_rgba_unmultiplied(
                    [img.width() as usize, img.height() as usize],
                    &img,
                ),
                TextureOptions::LINEAR,
            )
        });
        let mut submit = false;
        let mut back = false;
        CentralPanel::default()
            .frame(Frame::new().fill(rgb(0x101b29)))
            .show(c, |u| {
                let r = u.max_rect();
                let h = (r.height() - 144.).min(r.width() / 2.);
                let area = Rect::from_center_size(
                    pos2(r.center().x, r.top() + (r.height() - 144.) / 2.),
                    vec2(h * 2., h),
                );
                u.painter().image(
                    sc.id(),
                    area,
                    Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                    Color32::WHITE,
                );
                u.add_space(r.height() - if z { 164. } else { 131. });
                u.vertical_centered(|u| {
                    if !self.unlocking {
                        let (r, res) = u.allocate_exact_size(vec2(48., 48.), Sense::click());
                        u.painter()
                            .circle_stroke(r.center(), 23., Stroke::new(1., rgb(0x344559)));
                        for dx in [-10., 0., 10.] {
                            u.painter()
                                .circle_filled(r.center() + vec2(dx, 0.), 3., rgb(0xffbb42));
                        }
                        u.add_space(12.);
                        if res.clicked()
                            || u.add(
                                Button::new(
                                    RichText::new("Разблокировать ktilhuhu")
                                        .font(bold(17.))
                                        .color(Color32::WHITE),
                                )
                                .frame(false),
                            )
                            .clicked()
                            || c.input(|i| {
                                i.key_pressed(eg::Key::Enter)
                                    || i.events.iter().any(|e| matches!(e, Event::Text(_)))
                            })
                        {
                            c.input(|i| {
                                for event in &i.events {
                                    if let Event::Text(t) = event {
                                        self.pw.push_str(t)
                                    }
                                }
                            });
                            self.unlocking = true;
                            c.request_repaint()
                        }
                    } else {
                        u.label(
                            RichText::new(if self.move_note {
                                "Скрыть заметку"
                            } else if z {
                                "Открыть сейф"
                            } else {
                                "Разблокировать ktilhuhu"
                            })
                            .font(bold(17.))
                            .color(Color32::WHITE),
                        );
                        u.add_space(9.);
                        let pass = u.add(
                            TextEdit::singleline(&mut self.pw)
                                .password(true)
                                .hint_text("Пароль")
                                .desired_width(252.)
                                .margin(Margin::same(8))
                                .font(FontId::proportional(16.)),
                        );
                        pass.request_focus();
                        if can_move {
                            u.checkbox(
                                &mut self.move_note,
                                "Перенести текущую заметку в личный раздел",
                            );
                        }
                        submit = u
                            .add(
                                Button::new(
                                    RichText::new(if self.move_note {
                                        format!("Перенести   {}", ic::ARROW_ELBOW_DOWN_LEFT)
                                    } else {
                                        format!("Открыть   {}", ic::ARROW_ELBOW_DOWN_LEFT)
                                    })
                                    .color(rgb(0xffbe53)),
                                )
                                .frame(false),
                            )
                            .clicked()
                            || c.input(|i| i.key_pressed(eg::Key::Enter));
                        if z {
                            back = u.button("Отмена").clicked()
                        }
                        if c.input(|i| i.key_pressed(eg::Key::Escape)) {
                            if z {
                                back = true
                            } else {
                                self.pw.zeroize();
                                self.unlocking = false
                            }
                        }
                    }
                });
            });
        if back {
            self.clear();
            self.unlocking = false;
            self.page = Page::Desk;
            c.memory_mut(|m| m.data.clear())
        }
        if submit {
            let res = self.auth(z, false);
            self.pw.zeroize();
            c.memory_mut(|m| m.data.clear());
            res?
        }
        Ok(())
    }
    pub fn preferences(&mut self, c: &Context, p: Palette) -> Res<()> {
        let before = self.options;
        let mut err = Ok(());
        let mut close = c.input(|i| i.key_pressed(eg::Key::Escape));
        if self.recording {
            if close {
                self.recording = false;
                close = false
            } else {
                self.record_key(c)?
            }
        }
        CentralPanel::default().frame(Frame::new().fill(p.side)).show(c,|u|{
 u.add_space(((u.available_height()-550.)/2.).max(5.));u.vertical_centered(|u|{
 Frame::new().fill(p.bg).corner_radius(17).stroke(Stroke::new(1.,p.line)).inner_margin(16).show(u,|u|{
 u.set_width(596.);u.set_min_height(500.);
 u.horizontal(|u|{close|=icon(u,ic::X,"Закрыть",p.dim);u.add_space(210.);u.label(RichText::new("Настройки").font(bold(15.)));});
 u.horizontal(|u|{
 for(i,(g,t))in [(ic::SLIDERS_HORIZONTAL,"Общие"),(ic::TEXT_AA,"Типографика"),(ic::PALETTE,"Темы"),(ic::PAINT_BRUSH,"Значок"),(ic::LOCK,"Защита")].iter().enumerate(){
 let(r,res)=u.allocate_exact_size(vec2(110.,59.),Sense::click());let a=u.painter();let on=self.tab==i;
 if on||res.hovered(){a.rect_filled(r,9,p.sel);}
 let col=if on{p.ac}else{p.dim};a.text(r.center()-vec2(0.,10.),Align2::CENTER_CENTER,g,FontId::proportional(24.),col);a.text(r.center()+vec2(0.,15.),Align2::CENTER_CENTER,t,FontId::proportional(13.),col);
 if res.clicked(){self.tab=i;self.recording=false}
 }
 });u.separator();u.add_space(7.);
 u.with_layout(Layout::top_down(Align::Min),|u|{
 ScrollArea::vertical().id_salt(("prefs",self.tab)).max_height(388.).show(u,|u|{
 match self.tab{
 0=>{u.heading("Редактор");u.add_space(14.);u.checkbox(&mut self.options.hide,"Скрывать разметку Markdown");u.checkbox(&mut self.options.tools,"Показывать панель форматирования");u.checkbox(&mut self.options.expanded,"Показывать закреплённые и задачи в меню");u.add_space(20.);u.separator();u.add_space(10.);
 for (t,k) in [("Новая заметка","Ctrl + N"),("Поиск","Ctrl + F"),("Заблокировать","Ctrl + L"),("Режим фокуса","F11")]{u.horizontal(|u|{u.add_sized([215.,28.],Label::new(t));label(u,k,14.,p.ac);});}}
 1=>{
 u.heading("Текст и код");u.add_space(20.);
 u.spacing_mut().slider_width=210.;
 Grid::new("type").spacing([18.,17.]).show(u,|u|{
 for (t,v,range) in [("Размер текста",&mut self.options.size,12.0..=26.),("Размер кода",&mut self.options.code,11.0..=24.),("Интервал строк",&mut self.options.spacing,1.1..=2.2),("Ширина текста",&mut self.options.width,410.0..=980.)]{u.label(t);u.add(Slider::new(v,range).step_by(if t=="Интервал строк"{0.05}else{1.}));u.end_row()}
 });
 u.add_space(24.);u.label(RichText::new("Вечер у озера").font(bold(self.options.size+9.)));label(u,"Небо темнеет, и на воде загораются огни.",self.options.size,p.fg);u.label(RichText::new("println!(\"Hello\");").monospace().size(self.options.code).color(p.ac));u.add_space(18.);
 if u.button("По умолчанию").clicked(){self.options.size=15.;self.options.code=14.;self.options.spacing=1.5;self.options.width=705.;}
 }
 2=>{for row in 0..THEMES.len()/2{u.horizontal(|u|{
 for i in [row*2,row*2+1]{let(t,_,b,f,a)=THEMES[i];
 let (r,res)=u.allocate_exact_size(vec2(286.,122.),Sense::click());let paint=u.painter();paint.rect_filled(r,12,rgb(b));
 let pos=r.min+vec2(16.,15.);
 for(y,txt,font,col)in [(0.,t,bold(18.),f),(35.,"В каждой заметке есть",FontId::proportional(14.),f),(58.,"место для новой мысли.",FontId::proportional(14.),f),(81.,"#вдохновение",FontId::proportional(13.),a)]{paint.text(pos+vec2(0.,y),Align2::LEFT_TOP,txt,font,rgb(col));}
 if self.theme==i{paint.text(r.right_top()+vec2(-20.,22.),Align2::CENTER_CENTER,ic::CHECK_CIRCLE,FontId::proportional(19.),rgb(a));}
 paint.rect_stroke(r,12,if i==self.theme||res.hovered(){Stroke::new(2.,rgb(a))}else{Stroke::new(1.,p.line)},StrokeKind::Inside);
 if res.clicked(){self.theme=i;err=self.db.0.execute("INSERT OR REPLACE INTO prefs VALUES(1,?)",[i]).map(|_|()).map_err(|e|e.to_string())}
 }});u.add_space(6.);}}
 3=>{if self.icons.is_empty(){self.icons=(0..16).map(|i|logo(c,i)).collect()}
 for row in 0..4{u.horizontal(|u|{for i in row*4..row*4+4{
 let(r,res)=u.allocate_exact_size(vec2(137.,87.),Sense::click());
 if self.options.icon==i||res.hovered(){u.painter().rect_filled(r,11,p.sel);}
 eg::Image::new(&self.icons[i]).corner_radius(16).paint_at(u,Rect::from_center_size(r.center(),vec2(67.,67.)));
 if res.clicked(){self.options.icon=i;self.logo=self.icons[i].clone()}
 }});}label(u,"Меняет значок в приложении и в окне Windows.",13.,p.dim);}
 _=>{u.heading("Пароли и блокировка");u.add_space(18.);
 for z in [false,true]{
 let configured=self.configured[z as usize];u.horizontal(|u|{u.add_sized([212.,33.],Label::new(if z{"Личный раздел"}else{"Вход в приложение"}));if u.button(if configured{"Изменить пароль"}else{"Задать пароль"}).clicked(){self.page=Page::Password(z,true)}});}
 u.add_space(12.);
 u.horizontal(|u|{u.add_sized([212.,33.],Label::new("Открыть личный раздел"));
 if u.button(if self.recording{"Нажмите сочетание…".into()}else{self.key_name()}).clicked(){self.recording=!self.recording}});
 label(u,"Ctrl + Shift или Ctrl + Alt и буква. Работает в окне приложения.",13.,p.dim);
 u.add_space(20.);u.label("Блокировать при бездействии");u.horizontal(|u|{for m in [1,3,5,10,15,30,60]{u.selectable_value(&mut self.options.minutes,m,format!("{m} мин"));}});
 u.add_space(25.);label(u,"Пароли независимы. Восстановление забытых паролей недоступно.",13.,p.dim);}
 }
 });
 });
 });
 });
 });
        if close || self.page != Page::Themes {
            self.recording = false;
        }
        if close {
            self.page = Page::Desk
        }
        if self.options != before {
            self.options.save(&self.db)?
        }
        err
    }
}
