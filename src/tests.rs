use super::*;
fn memory() -> Db {
    Db::open(std::path::Path::new(":memory:")).unwrap()
}
#[test]
fn filters() {
    let mut n = new_note(false);
    n.text = "Заголовок\n#Лес/Поход #лес/поход\n- [ ] план".into();
    assert!(matches(&n, 2, "лес", "ПЛАН"));
    assert_eq!(tags(&n.text).len(), 1);
    n.state = 2;
    assert!(!matches(&n, 0, "", ""));
    assert!(matches(&n, 4, "", ""));
}
#[test]
fn passwords_and_restart() -> Res<()> {
    let path = std::env::temp_dir().join(format!("ktil-test-{}.sqlite", new_note(false).id));
    let c = Context::default();
    let mut a = App::init(&c, Db::open(&path)?)?;
    a.create()?;
    a.notes[0].text = "UniqueSecret_Проверка".into();
    a.dirty = true;
    a.save()?;
    let pw = "pass one 12345";
    let other = "different 12345";
    a.pw = pw.into();
    a.repeat = pw.into();
    a.auth(false, true)?;
    assert!(a.db.unlock(false, "wrong password").is_err());
    a.old = pw.into();
    a.pw = other.into();
    a.repeat = other.into();
    a.auth(false, true)?;
    assert!(a.db.unlock(false, pw).is_err());
    a.lock(&c)?;
    a.pw = other.into();
    a.begin_enrollment()?;
    a.pw = pw.into();
    a.repeat = pw.into();
    a.auth(true, true)?;
    assert!(a.zone && a.keys[0].is_none());
    a.lock(&c)?;
    a.pw = other.into();
    a.auth(false, false)?;
    a.pw = pw.into();
    a.move_note = true;
    a.auth(true, false)?;
    assert!(!a.zone && a.keys[1].is_none());
    assert!(a.notes.is_empty());
    drop(a);
    assert!(!String::from_utf8_lossy(&std::fs::read(&path).unwrap()).contains("UniqueSecret"));
    let mut a = App::init(&c, Db::open(&path)?)?;
    assert!(a.page == Page::Password(false, false));
    assert!(a.notes.is_empty());
    a.pw = other.into();
    a.auth(false, false)?;
    assert!(a.notes.is_empty());
    assert!(a.db.unlock(true, other).is_err());
    a.pw = pw.into();
    a.auth(true, false)?;
    assert_eq!(a.notes[0].text, "UniqueSecret_Проверка");
    a.lock(&c)?;
    assert!(a.notes.is_empty());
    assert!(a.keys.iter().all(Option::is_none));
    drop(a);
    std::fs::remove_file(path).unwrap();
    Ok(())
}
#[test]
fn preview() {
    let mut cpu = cpu::Painter::default();
    let c = Context::default();
    let mut a = App::init(&c, memory()).unwrap();
    for s in ["Список книг\n\nСтанислав Лем — Солярис\n#книги","Домашняя сеть\n\nСхема подключения роутера\n#работа","Вечерний свет\n\nСнимки с набережной\n#фото","Заметки к проекту\n\nВыбрать шрифт для заголовков\n#работа","На выходные\n\nПроверить прогноз погоды\n#личное","Дорога к озеру\n\nВыезжаем в субботу на рассвете. До озера два часа по лесной дороге. У старого моста свернём к воде.\n\n## Взять с собой\n\n- [x] Скачать карту местности\n- [ ] Зарядить фотоаппарат\n- [ ] Заварить чай в термосе\n\n## Место для съёмки\n\nСеверный берег, где сосны растут у самой воды. Лучший свет здесь в первые полчаса после восхода.\n\n#поездки   #фото"]{
 a.create().unwrap();a.notes[0].text=s.into();a.notes[0].stamp-=60000*(7-a.notes.len() as i64)*21;
 }
    a.notes[0].text = r#"# Команды для работы с проектом

**Проверить версию Rust**
```bash
rustc --version
```

**Запустить тесты**
```
cargo test --locked
```

**Собрать приложение для Windows**
```sh
cargo build --release
```

> Готовое приложение появится в папке `target/release`.

#os/windows/rust"#
        .into();
    a.notes[1]
        .text
        .push_str("\n#os/windows/rdp #os/linux #hardware #auto #os/windows/raid #job");
    a.tab = 2;
    a.tag_ui.start("os/windows", false);
    a.tag_ui.selected = 1;
    a.tag = "os/windows/rust".into();
    a.typing = false;
    for (i, page) in [
        Page::Desk,
        Page::Themes,
        Page::Password(false, false),
        Page::Desk,
        Page::Themes,
        Page::Desk,
        Page::Tag,
        Page::Themes,
        Page::Desk,
        Page::Desk,
        Page::Password(false, false),
        Page::Desk,
        Page::Desk,
        Page::Desk,
        Page::Desk,
        Page::Themes,
        Page::Themes,
        Page::Themes,
        Page::Desk,
        Page::Desk,
        Page::Desk,
        Page::Desk,
    ]
    .into_iter()
    .enumerate()
    {
        a.page = page;
        if i == 20 {
            a.tools = Default::default();
            a.theme = 16;
            c.memory_mut(|m| m.close_popup());
            a.notes[0].text="Сетапы\n[Заявка № 596161](https://example.org/tickets/596161) — установка системы\n\n| Сервер | Ссылка | Статус |\n| --- | --- | --- |\n| EASY0084 | [Тикет](https://example.org/84) | Готово |\n| SRV0332 | [Тикет](https://example.org/332) | В работе |\n\n## План проверки\n- [x] Проверить доступ\n  - [ ] Запросить IPKVM\n  - [ ] Проверить загрузку через UEFI Shell\n- Сохранить отчёт\n  - Приложить снимки экрана\n  - Указать номер заявки".into();
        }
        if i == 19 {
            a.tools = Default::default();
            a.theme = 15;
            a.notes[0].text="Заметки к релизу\n\n## Сборка\n\n```sh\ncargo build --release\ncargo test --locked\n```\n\n## Проверка\n\nПроверить сборку приложения.".into();
            c.memory_mut(|m| {
                m.open_popup(Id::new(("document", a.id, a.epoch)).with("note-actions"))
            });
        }
        if i == 18 {
            a.zone = false;
            a.theme = 18;
            a.tools = Default::default();
            a.notes[0].text="Работа с BMC\n\n## Часто встречающиеся проблемы\n\nПроверьте, доступен ли BMC по сети.\n\n## Доступ к BMC\n\nОткройте веб-интерфейс BMC в браузере.".into();
            a.tools.find.open(Id::new(("document", a.id, a.epoch)));
        }
        if (15..18).contains(&i) {
            a.tab = [0, 1, 4][i - 15];
            a.zone = i == 17;
            a.configured = [true, true];
        }
        if i == 7 {
            a.tab = 4;
        }
        if i == 3 {
            a.info = true;
        }
        if i == 4 {
            a.tab = 3
        }
        if i == 5 {
            a.info = false;
            a.tag.clear();
            a.notes[0].text = "# Hello\n```\nhello\n```\n".into();
        }
        if i == 8 {
            a.theme = 14;
            a.notes[0].text = r#"# Заметки к релизу

**Проверка сборки**   ==g:готово==

```rust
fn main() {
    let title = "Привет, мир!";
    println!("{}", title);
}
```

## План работ

| Задача | Статус | Срок |
| --- | :---: | ---: |
| Редактор | Готово | 25 дек. |
| Тесты | В работе | 26 дек. |

> Проверьте настройки перед запуском.

#os/windows/rust"#
                .into();
        }
        if i == 9 {
            a.theme = 16;
            a.notes[0].text=r#"# Режимы подключения

> ⚠️ **Важно**
> - Проверьте конфигурацию перед переключением.
> - Длинный текст предупреждения переносится на следующую строку с общей полосой слева и сохраняет читаемость.

## Доступные режимы

| Режим | Код | Описание |
| --- | :---: | --- |
| **Dedicated** | `00` | Отдельный сетевой интерфейс |
| **Shared** | `01` | Подключение через общий порт |
| **FailOver** | `02` | Автоматическое переключение на резервный интерфейс |

- `00` → Dedicated
- `01` → Shared
- `02` → FailOver

#сеть"#.into();
        }
        if i == 10 {
            a.unlocking = true;
            a.tools = Default::default()
        }
        if i == 11 {
            a.tools.begin(
                40,
                Id::new(("document", a.id, a.epoch)),
                &a.notes[0].text,
                2..19,
            )
        }
        if i == 12 {
            a.tools = Default::default();
            a.theme = 18;
            a.filter = 3;
        }
        if i == 13 {
            a.theme = 2;
            a.filter = 0;
            a.overview.deselected = true;
        }
        if i == 14 {
            a.theme = 15;
            a.overview.deselected = false;
            a.id = a.notes[0].id;
            a.notes[0].text="Сборка проекта\n\n**Запустить тесты**\n```sh\ncargo test --locked --workspace --all-targets --no-fail-fast -- --test-threads=1 --nocapture\n```\n\n**Собрать приложение**\n```sh\ncargo build --release\n```\n".into();
            let button = Id::new(("document", a.id, a.epoch)).with(("copy", 0usize));
            a.tools.feedback.from_block(button);
            a.tools.feedback.dispatch(
                &mut vec![OutputCommand::CopyText("cargo test --locked".into())],
                |_| true,
            );
        }
        let mut output = FullOutput::default();
        for pass in 0..if i >= 20 {
            14
        } else if i == 19 {
            12
        } else {
            3
        } {
            output.append(c.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1240., 780.))),
                    events: if i == 21 && (1..=2).contains(&pass) {
                        let pos = pos2(361., 217.);
                        vec![
                            Event::PointerMoved(pos),
                            Event::PointerButton {
                                pos,
                                button: PointerButton::Secondary,
                                pressed: pass == 1,
                                modifiers: Modifiers::NONE,
                            },
                        ]
                    } else if i == 21 && pass == 7 {
                        vec![Event::PointerMoved(pos2(431., 340.))]
                    } else if i == 20 && pass == 1 {
                        vec![Event::PointerMoved(pos2(746., 229.))]
                    } else if i == 18 && pass == 0 {
                        vec![Event::PointerGone]
                    } else if i == 18 && pass == 1 {
                        vec![Event::Text("BMC".into())]
                    } else if i == 14 {
                        vec![Event::PointerMoved(pos2(1040., 60.))]
                    } else {
                        vec![]
                    },
                    ..Default::default()
                },
                |ctx| a.draw(ctx).unwrap(),
            ));
        }
        let mut buf = vec![0; 1240 * 780];
        cpu.paint(&c, output, 1240, 780, &mut buf);
        assert!(buf.iter().any(|&v| v != buf[0]));
        let img = image::RgbImage::from_fn(1240, 780, |x, y| {
            let v = buf[(x + y * 1240) as usize];
            image::Rgb([(v >> 16) as u8, (v >> 8) as u8, v as u8])
        });
        img.save(std::env::temp_dir().join(format!("preview{i}.png")))
            .unwrap();
    }
}
#[test]
fn failed_write_keeps_buffer_and_ciphertext_integrity() -> Res<()> {
    let c = Context::default();
    let mut app = App::init(&c, memory())?;
    app.create()?;
    app.notes[0].text = "не потерять".into();
    app.dirty = true;
    app.db.0.execute_batch("PRAGMA query_only=ON").unwrap();
    assert!(app.save().is_err() && app.dirty);
    assert_eq!(app.notes[0].text, "не потерять");
    app.db.0.execute_batch("PRAGMA query_only=OFF").unwrap();
    app.save()?;
    assert_eq!(app.db.load(false, None)?[0].text, "не потерять");
    let k = db::Key::new([1; 32]);
    app.db
        .0
        .execute_batch("INSERT INTO locks VALUES(1, X'01', X'02')")
        .unwrap();
    let mut n = new_note(true);
    n.text = "скрыто".into();
    app.db.save(&n, Some(&k))?;
    assert!(app.db.load(true, None).is_err());
    app.db
        .0
        .execute_batch("UPDATE notes SET body=zeroblob(55) WHERE secret=1")
        .unwrap();
    assert!(app.db.load(true, Some(&k)).is_err());
    Ok(())
}
#[test]
fn scaled_clipped_software_frame() {
    let ctx = Context::default();
    let mut painter = cpu::Painter::default();
    for scale in [1.0, 1.25, 1.5, 2.0] {
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(100., 100.))),
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&ViewportId::ROOT)
            .unwrap()
            .native_pixels_per_point = Some(scale);
        let out = ctx.run(input, |c| {
            let p = c
                .layer_painter(LayerId::background())
                .with_clip_rect(Rect::from_min_max(pos2(20., 20.), pos2(80., 80.)));
            p.rect_filled(
                Rect::from_min_max(pos2(-30., -30.), pos2(115., 115.)),
                0,
                Color32::from_rgb(25, 82, 130),
            );
        });
        let n = (scale * 100.) as u32;
        let mut buf = vec![0; (n * n) as usize];
        painter.paint(&ctx, out, n, n, &mut buf);
        assert_eq!(buf[0], 0);
        assert_eq!(buf[((n + 1) * (n / 2)) as usize], 0x195282);
        assert_eq!(
            buf.iter().filter(|&&x| x != 0).count(),
            (n * 6 / 10).pow(2) as usize
        );
    }
}
#[test]
fn fenced_code_and_unicode() {
    let c = Context::default();
    let p = palette(&c, 9);
    let mut opt = Options::get(&memory());
    for source in [
        "# Hello\n```\nhello\n```\n",
        "# Hello\n```rust\nhello\n    #это_код\n```",
        "Hello\n```\nhello",
    ] {
        assert_eq!(markdown::snippet(source), "hello");
        assert!(tags(source).is_empty());
        let job = markdown::job(source, p, 580., opt);
        assert_eq!(job.text, source);
        assert!(job
            .sections
            .iter()
            .any(|a| job.text[a.byte_range.clone()].contains("```")
                && a.format.color == Color32::TRANSPARENT));
        assert!(job
            .sections
            .iter()
            .any(|a| job.text[a.byte_range.clone()].contains("hello")
                && a.format.font_id.family == FontFamily::Monospace));
    }
    let mut s = "Я\nпривет".to_owned();
    let range = markdown::wrap(&mut s, 2..8, 7);
    assert_eq!(s, "Я\n```\nпривет\n```\n");
    assert_eq!(range, 6..12);
    opt.hide = false;
    assert!(markdown::job(&s, p, 570., opt)
        .sections
        .iter()
        .all(|a| a.format.color != Color32::TRANSPARENT));
}
#[test]
fn settings_survive_reopening() {
    let db = memory();
    let mut cfg = Options::get(&db);
    cfg.tools = false;
    cfg.expanded = true;
    cfg.icon = 6;
    cfg.minutes = 30;
    cfg.code = 19.;
    cfg.save(&db).unwrap();
    assert!(cfg == Options::get(&db));
}
#[test]
fn edit_tree_and_metadata() -> Res<()> {
    let c = Context::default();
    let mut a = App::init(&c, memory())?;
    a.create()?;
    a.notes[0].text="Заголовок\n#OS/windows/rdp #os/windows, #os/windows11\n```\n#os/windows\n```\n`#os/windows`".into();
    a.dirty = true;
    a.save()?;
    a.pin_tag("os/windows/rdp")?;
    a.tag_ui.start("os/windows", false);
    a.tag_ui.name = "ос/винда".into();
    a.tag_ui.selected = 1;
    a.change_tag()?;
    a.load(false)?;
    assert_eq!(
        a.notes[0].text,
        "Заголовок\n#ос/винда/rdp #ос/винда, #os/windows11\n```\n#os/windows\n```\n`#os/windows`"
    );
    assert_eq!(a.tag_ui.info("ос/винда"), (1, false));
    assert!(a.tag_ui.info("ос/винда/rdp").1);
    a.tag_ui.start("ос/винда", true);
    a.db.0.execute_batch("CREATE TRIGGER stop_edit BEFORE INSERT ON notes BEGIN SELECT RAISE(FAIL,'test rollback');END;").unwrap();
    assert!(a.change_tag().is_err());
    a.load(false)?;
    assert_eq!(a.tag_ui.info("ос/винда").0, 1);
    a.db.0.execute_batch("DROP TRIGGER stop_edit").unwrap();
    a.tag_ui.start("ос/винда", true);
    a.change_tag()?;
    assert_eq!(a.notes.len(), 1);
    assert_eq!(tags(&a.notes[0].text), ["os/windows11"]);
    Ok(())
}
#[test]
fn shortcut_and_secret_metadata() -> Res<()> {
    let c = Context::default();
    let mut a = App::init(&c, memory())?;
    let input = |key| {
        let mut i = RawInput::default();
        i.modifiers = Modifiers::CTRL | Modifiers::SHIFT;
        i.events.push(Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers: i.modifiers,
        });
        i
    };
    assert_eq!(a.key_name(), "Ctrl + Shift + H");
    let _ = c.run(input(eg::Key::Q), |ctx| a.record_key(ctx).unwrap());
    assert_eq!(a.key_name(), "Ctrl + Shift + Q");
    let _ = c.run(input(eg::Key::Q), |ctx| {
        assert!(access::shortcut(ctx).is_none())
    });
    let mut release = input(eg::Key::Q);
    if let Event::Key { pressed, .. } = &mut release.events[0] {
        *pressed = false;
    }
    let _ = c.run(release, |_| {});
    a = App::init(&c, a.db)?;
    assert_eq!(a.combo, 16);
    let pass = "private test 123";
    a.pw = pass.into();
    a.repeat = pass.into();
    a.auth(true, true)?;
    assert!(!a.zone);
    assert!(a.keys[1].is_none());
    let _ = c.run(input(eg::Key::Q), |ctx| a.draw(ctx).unwrap());
    assert!(a.page == Page::Password(true, false));
    a.pw = "bad".into();
    assert!(a.auth(true, false).is_err());
    assert!(!a.zone);
    a.pw = pass.into();
    a.auth(true, false)?;
    assert!(a.zone);
    a.pin_tag("secret_tag_value")?;
    let bytes: Vec<u8> =
        a.db.0
            .query_row("SELECT body FROM tag_data WHERE zone=1", [], |r| r.get(0))
            .unwrap();
    assert!(!String::from_utf8_lossy(&bytes).contains("secret_tag_value"));
    a.toggle_zone(&c)?;
    assert!(!a.zone && a.keys[1].is_none());
    assert!(a.tag_ui.entries.is_empty());
    a.pw = pass.into();
    a.auth(true, false)?;
    a.old = pass.into();
    a.pw = "updated passphrase".into();
    a.repeat = a.pw.clone();
    a.auth(true, true)?;
    a.pw = "updated passphrase".into();
    a.auth(true, false)?;
    assert!(a.tag_ui.info("secret_tag_value").1);
    Ok(())
}
#[test]
fn formatting_edges() {
    let c = Context::default();
    let p = palette(&c, 9);
    let opts = Options::get(&memory());
    let mut s = "Название\nвап\n\n".to_string();
    let span = markdown::wrap(&mut s, 9..14, 3);
    assert_eq!(s, "Название\n**вап**\n\n");
    assert_eq!(
        &s[markdown::byte(&s, span.start)..markdown::byte(&s, span.end)],
        "вап"
    );
    markdown::wrap(&mut s, span, 3);
    assert_eq!(s, "Название\nвап\n\n");
    for text in [
        "**вап\n\n**",
        "**вап**",
        "==g:Привет==",
        "__Текст__",
        "~~Текст~~",
    ] {
        let job = markdown::job(text, p, 500., opts);
        assert_eq!(job.text, text);
        assert_eq!(
            job.sections
                .iter()
                .filter(|v| v.format.color == Color32::TRANSPARENT)
                .count(),
            2
        );
    }
    let mut heading = String::from("строка");
    for level in 1..=6 {
        markdown::wrap(&mut heading, 1..1, 9 + level);
        assert_eq!(heading, format!("{} строка", "#".repeat(level)))
    }
    assert_eq!(markdown::snippet("Test\n==sdfsdfsdf=="), "sdfsdfsdf");
    assert_eq!(markdown::plain("[сайт](https://example.com)"), "сайт");
}
#[test]
fn grids_and_code() {
    let mut g = grid::GridEdit::blank();
    g.cells[1][0] = "тест".into();
    g.op(1);
    g.op(3);
    g.op(4);
    g.op(6);
    assert_eq!(g.cells.len(), 3);
    assert_eq!(g.align.len(), 3);
    g.align[0] = 1;
    g.align[2] = 2;
    let text = format!("До\n{}\nПосле", g.markdown());
    let (check, r) = grid::GridEdit::detect(&text, "До\n".len()).unwrap();
    assert_eq!(check.markdown(), g.markdown());
    assert_eq!(check.markdown(), text[r].to_string());
    assert_eq!(grid::rows(&text).len(), 4);
    assert!(grid::rows(&format!("```\n{text}\n```")).is_empty());
    let ctx = Context::default();
    let palette = palette(&ctx, 9);
    let o = Options::get(&memory());
    for s in [
        "```rust\nlet name = \"Я\";\n```",
        "\n```\n-- $foo # пример\n```",
    ] {
        assert_eq!(markdown::job(s, palette, 510., o).text, s)
    }
}

#[test]
fn icon_coverage() {
    let c = Context::default();
    fonts(&c);
    let _ = c.run(RawInput::default(), |ctx| {
        ctx.fonts(|f| {
            let font = FontId::proportional(17.);
            for g in [
                ic::AIRPLANE,
                ic::ANDROID_LOGO,
                ic::APPLE_LOGO,
                ic::ARCHIVE,
                ic::ARROWS_IN,
                ic::ARROW_ELBOW_DOWN_LEFT,
                ic::ARROW_LEFT,
                ic::BOOK_OPEN,
                ic::BRIEFCASE,
                ic::CALENDAR,
                ic::CAMERA,
                ic::CAR,
                ic::CARET_DOWN,
                ic::CARET_RIGHT,
                ic::CHAT,
                ic::CHECK,
                ic::CHECK_CIRCLE,
                ic::CHECK_SQUARE,
                ic::CLOCK,
                ic::CLOUD,
                ic::CODE,
                ic::CODE_BLOCK,
                ic::COFFEE,
                ic::COPY,
                ic::CPU,
                ic::DATABASE,
                ic::DEVICE_MOBILE,
                ic::DOTS_THREE_VERTICAL,
                ic::ENVELOPE,
                ic::EYE_SLASH,
                ic::FOLDER_OPEN,
                ic::FRAME_CORNERS,
                ic::GAME_CONTROLLER,
                ic::GEAR,
                ic::GITHUB_LOGO,
                ic::GLOBE,
                ic::HARD_DRIVES,
                ic::HASH,
                ic::HEART,
                ic::HIGHLIGHTER,
                ic::HOUSE,
                ic::IMAGES,
                ic::INFO,
                ic::KEY,
                ic::LAPTOP,
                ic::LIGHTBULB,
                ic::LIGHTNING,
                ic::LINE_SEGMENT,
                ic::LINK,
                ic::LINUX_LOGO,
                ic::LIST_BULLETS,
                ic::LIST_NUMBERS,
                ic::LOCK,
                ic::LOCK_KEY,
                ic::LOCK_OPEN,
                ic::MAGNIFYING_GLASS,
                ic::MAP_PIN,
                ic::MATH_OPERATIONS,
                ic::MONITOR,
                ic::MOON,
                ic::MUSIC_NOTE,
                ic::NETWORK,
                ic::NOTE,
                ic::NOTEBOOK,
                ic::NOTE_PENCIL,
                ic::NUMBER_SQUARE_FIVE,
                ic::NUMBER_SQUARE_FOUR,
                ic::NUMBER_SQUARE_ONE,
                ic::NUMBER_SQUARE_SIX,
                ic::NUMBER_SQUARE_THREE,
                ic::NUMBER_SQUARE_TWO,
                ic::PAINT_BRUSH,
                ic::PALETTE,
                ic::PENCIL_SIMPLE,
                ic::PUSH_PIN,
                ic::QUOTES,
                ic::SHIELD,
                ic::SIDEBAR,
                ic::SLIDERS_HORIZONTAL,
                ic::SQUARE,
                ic::STACK,
                ic::STAR,
                ic::TABLE,
                ic::TERMINAL,
                ic::TEXT_AA,
                ic::TEXT_B,
                ic::TEXT_H,
                ic::TEXT_ITALIC,
                ic::TEXT_STRIKETHROUGH,
                ic::TEXT_SUPERSCRIPT,
                ic::TEXT_UNDERLINE,
                ic::TRASH,
                ic::TREE,
                ic::WARNING_CIRCLE,
                ic::WIFI_HIGH,
                ic::WINDOWS_LOGO,
                ic::WRENCH,
                "…",
                "—",
            ] {
                assert!(f.has_glyphs(&font, g), "Missing {g:?}");
            }
        });
    });
}
#[test]
fn editor_keyboard_and_caption() {
    let c = Context::default();
    let mut app = App::init(&c, memory()).unwrap();
    app.create().unwrap();
    let id = Id::new(("document", app.id, app.epoch));
    app.notes[0].text = "Test\nПривет".into();
    let frame = |app: &mut App, events: Vec<Event>| {
        c.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(950., 600.))),
                events,
                ..Default::default()
            },
            |ctx| app.draw(ctx).unwrap(),
        )
    };
    frame(&mut app, vec![]);
    frame(&mut app, vec![]);
    markdown::cursor(&c, id, 5..11);
    let key = |key, pressed, modifiers| Event::Key {
        key,
        pressed,
        modifiers,
        repeat: false,
        physical_key: Some(key),
    };
    frame(&mut app, vec![key(eg::Key::B, true, Modifiers::CTRL)]);
    assert_eq!(app.notes[0].text, "Test\n**Привет**");
    markdown::cursor(&c, id, 13..13);
    frame(&mut app, vec![key(eg::Key::Enter, true, Modifiers::NONE)]);
    assert_eq!(app.notes[0].text, "Test\n**Привет**\n");
    markdown::cursor(&c, id, 7..13);
    frame(&mut app, vec![key(eg::Key::K, true, Modifiers::CTRL)]);
    assert!(app.tools.busy());
    assert_eq!(app.notes[0].text, "Test\n**Привет**\n");
    app.tools = Default::default();
    let pos = pos2(926., 15.);
    let ptr = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    frame(&mut app, vec![Event::PointerMoved(pos), ptr(true)]);
    let o = frame(&mut app, vec![ptr(false)]);
    assert!(o.viewport_output[&ViewportId::ROOT]
        .commands
        .contains(&ViewportCommand::Close));
}
#[test]
fn lists_and_heading_menu() {
    let c = Context::default();
    let mut app = App::init(&c, memory()).unwrap();
    app.create().unwrap();
    let id = Id::new(("document", app.id, app.epoch));
    app.notes[0].text = "Test\n1. шаг".into();
    let mut frame = |events: Vec<Event>| {
        c.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(950., 600.))),
                events,
                ..Default::default()
            },
            |ctx| app.draw(ctx).unwrap(),
        )
    };
    frame(vec![]);
    frame(vec![]);
    markdown::cursor(&c, id, 11..11);
    let enter = |pressed| Event::Key {
        key: eg::Key::Enter,
        physical_key: Some(eg::Key::Enter),
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    frame(vec![enter(true)]);
    frame(vec![enter(false)]);
    let pos = pos2(585., 572.);
    let ptr = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    frame(vec![Event::PointerMoved(pos), ptr(true)]);
    frame(vec![ptr(false)]);
    frame(vec![]);
    let out = frame(vec![]);
    assert_eq!(app.notes[0].text, "Test\n1. шаг\n2. ");
    assert!(out.shapes.iter().any(
        |shape| matches!(&shape.shape,epaint::Shape::Text(t) if t.galley.text()=="Заголовок 6")
    ));
}

#[test]
fn inline_table_input_and_selection() {
    let c = Context::default();
    let mut a = App::init(&c, memory()).unwrap();
    a.create().unwrap();
    a.notes[0].text = format!("Заметка\n{}\nКонец", grid::GridEdit::blank().markdown());
    let id = Id::new(("document", a.id, a.epoch));
    let frame = |a: &mut App, events: Vec<Event>| {
        c.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1240., 780.))),
                events,
                ..Default::default()
            },
            |ctx| a.draw(ctx).unwrap(),
        )
    };
    frame(&mut a, vec![]);
    frame(&mut a, vec![]);
    let cell = grid::cell_id(id, 0, 1, 0);
    let pos = c.read_response(cell).unwrap().rect.center();
    let click = |pressed| Event::PointerButton {
        pos,
        pressed,
        button: PointerButton::Primary,
        modifiers: Modifiers::NONE,
    };
    frame(&mut a, vec![Event::PointerMoved(pos), click(true)]);
    frame(&mut a, vec![click(false)]);
    assert!(c.memory(|m| m.has_focus(cell)));
    frame(&mut a, vec![Event::Text("Привет".into())]);
    assert!(a.notes[0].text.contains("| Привет |"));
    markdown::cursor(&c, cell, 0..6);
    let press = |key, modifiers| Event::Key {
        key,
        modifiers,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
    };
    frame(&mut a, vec![press(eg::Key::B, Modifiers::CTRL)]);
    assert!(a.notes[0].text.contains("| **Привет** |"));
    frame(&mut a, vec![press(eg::Key::Tab, Modifiers::NONE)]);
    frame(&mut a, vec![Event::Text("42".into())]);
    assert!(
        a.notes[0].text.contains("| **Привет** | 42 |"),
        "{}",
        a.notes[0].text
    );
    frame(&mut a, vec![press(eg::Key::Enter, Modifiers::NONE)]);
    frame(&mut a, vec![Event::Text("43".into())]);
    assert!(
        a.notes[0].text.ends_with("|  | 43 |\nКонец"),
        "{}",
        a.notes[0].text
    );
    assert!(!a.tools.busy());
    frame(&mut a, vec![]);
    for (r, col, m) in [(1, 0, Modifiers::NONE), (2, 1, Modifiers::SHIFT)] {
        let pos = c
            .read_response(grid::cell_id(id, 0, r, col))
            .unwrap()
            .rect
            .center();
        let click = |pressed| Event::PointerButton {
            pos,
            pressed,
            button: PointerButton::Primary,
            modifiers: m,
        };
        for pressed in [true, false] {
            let _ = c.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1240., 780.))),
                    events: vec![Event::PointerMoved(pos), click(pressed)],
                    modifiers: m,
                    ..Default::default()
                },
                |ctx| a.draw(ctx).unwrap(),
            );
        }
    }
    let out = frame(&mut a, vec![Event::Copy]);
    assert!(out
        .platform_output
        .commands
        .iter()
        .any(|cmd| matches!(cmd,OutputCommand::CopyText(t) if t=="**Привет**\t42\n\t43")));
}

#[test]
fn search_utf8_and_column_width() {
    let t = "İ_МЁД и мёд";
    let hits = find::occurrences(t, "мЁд");
    assert_eq!(hits.len(), 2);
    assert_eq!(&t[hits[1].clone()], "мёд");
    assert_eq!(markdown::plain("> ⚠️ **Важно**"), "⚠ Важно");
    assert_eq!(THEMES.len(), 32);
    assert!(THEMES.iter().all(|t| t.0.is_ascii()));
    let c = Context::default();
    let mut a = App::init(&c, memory()).unwrap();
    a.create().unwrap();
    a.focus = true;
    a.options.width = 510.;
    a.notes[0].text = "Заголовок\nСтрока".into();
    let id = Id::new(("document", a.id, a.epoch));
    for size in [1200., 2100.] {
        for _ in 0..2 {
            let _ = c.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(size, 780.))),
                    ..Default::default()
                },
                |ctx| a.draw(ctx).unwrap(),
            );
        }
        let rect = c.read_response(id).unwrap().rect;
        assert!((rect.center().x - size * 0.5).abs() < 2., "{rect:?}");
        assert!((rect.width() - 510.).abs() < 2., "{rect:?}");
    }
}

#[test]
fn drop_reopen_and_rekey() -> Res<()> {
    let base = std::env::temp_dir().join(format!("photo-{}", new_note(false).id));
    let file = base.with_extension("png");
    let path = base.with_extension("sqlite");
    let bytes = include_bytes!("../icon.png");
    std::fs::write(&file, bytes).unwrap();
    let c = Context::default();
    let mut a = App::init(&c, Db::open(&path)?)?;
    a.create()?;
    a.notes[0].text = "Фото".into();
    let _ = c.run(
        RawInput {
            dropped_files: vec![DroppedFile {
                path: Some(file.clone()),
                ..Default::default()
            }],
            ..Default::default()
        },
        |ctx| a.draw(ctx).unwrap(),
    );
    std::fs::remove_file(file).unwrap();
    assert!(a.notes[0].text.starts_with("Фото\n![Фото](ktilhuhu:"));
    drop(a);
    let mut db = Db::open(&path)?;
    let first = db.password(false, "photo password", None)?;
    let second = db.password(false, "changed password", Some(&first))?;
    assert!(db.load(false, Some(&first)).is_err());
    let mut notes = db.load(false, Some(&second))?;
    assert_eq!(notes[0].images.values().next().unwrap().as_slice(), bytes);
    assert!(!std::fs::read(&path)
        .unwrap()
        .windows(24)
        .any(|w| w == &bytes[..24]));
    notes[0].text.clear();
    db.save(&notes[0], Some(&second))?;
    assert!(db.load(false, Some(&second))?[0].images.is_empty());
    drop(db);
    std::fs::remove_file(path).unwrap();
    assert!(media::unpack(b"\xffKTI1\x01".to_vec()).is_err());
    Ok(())
}

#[test]
fn copy_code_reports_write_result() {
    let c = Context::default();
    let mut a = App::init(&c, memory()).unwrap();
    a.create().unwrap();
    let command = format!("echo {}\n    echo проверка", "строка ".repeat(45));
    a.notes[0].text = format!("Тест\n```sh\n{command}\n```\n");
    let button = Id::new(("document", a.id, a.epoch)).with(("copy", 0usize));
    let frame = |a: &mut App, events: Vec<Event>| {
        c.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1240., 780.))),
                events,
                ..Default::default()
            },
            |ctx| a.draw(ctx).unwrap(),
        )
    };
    frame(&mut a, vec![]);
    frame(&mut a, vec![]);
    let pos = c.read_response(button).unwrap().rect.center();
    let click = |pressed| Event::PointerButton {
        pos,
        pressed,
        button: PointerButton::Primary,
        modifiers: Modifiers::NONE,
    };
    for ok in [true, false] {
        frame(&mut a, vec![Event::PointerMoved(pos), click(true)]);
        let mut output = frame(&mut a, vec![click(false)]);
        let mut writes = 0;
        assert!(a
            .tools
            .feedback
            .dispatch(&mut output.platform_output.commands, |text| {
                assert_eq!(text, command);
                writes += 1;
                ok
            }));
        assert_eq!(writes, 1);
        assert!(output.platform_output.commands.is_empty());
        assert_eq!(a.tools.feedback.status(button), Some(ok));
        assert_eq!(a.tools.feedback.status(button.with("other")), None);
    }
}

#[test]
fn overview_follows_visible_list() {
    let c = Context::default();
    let mut a = App::init(&c, memory()).unwrap();
    for t in ["Яблоко\n#еда", "Хлеб\n#еда", "Дорога\n#планы"] {
        a.create().unwrap();
        a.notes[0].text = t.into();
    }
    let frame = |a: &mut App| {
        let _ = c.run(RawInput::default(), |ctx| a.draw(ctx).unwrap());
    };
    a.filter = 3;
    frame(&mut a);
    assert_eq!(a.overview.count, 0);
    assert!(a.current().is_none());
    a.overview.deselected = true;
    a.filter = 0;
    a.tag = "еда".into();
    frame(&mut a);
    assert_eq!(a.overview.count, 2);
    a.query = "хлеб".into();
    frame(&mut a);
    assert_eq!(a.overview.count, 1);
    assert!(a.current().is_none());
    a.create().unwrap();
    frame(&mut a);
    assert!(a.current().is_some());
}

#[test]
fn editor_toolbar_hover_geometry() {
    let c = Context::default();
    let mut a = App::init(&c, memory()).unwrap();
    a.create().unwrap();
    let mut frame = |x| {
        c.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1240., 780.))),
                events: vec![Event::PointerMoved(pos2(x, 60.))],
                ..Default::default()
            },
            |ctx| a.draw(ctx).unwrap(),
        )
    };
    frame(0.);
    frame(0.);
    for x in [1040., 1080., 1120., 1160., 1200.] {
        let out = frame(x);
        let highlight = out
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Rect(r)
                    if r.rect.contains(pos2(x, 60.)) && r.rect.width() < 50. && r.fill.a() > 0 =>
                {
                    Some(r)
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("missing highlight at {x}"));
        assert_eq!(highlight.rect.size(), vec2(38., 30.));
        assert_eq!(highlight.corner_radius, CornerRadius::same(10));
    }
}

#[test]
fn wrapped_code_keeps_its_inset() {
    let ctx = Context::default();
    fonts(&ctx);
    let options = Options::get(&memory());
    let _ = ctx.run(RawInput::default(), |c| {
        let p = palette(c, 9);
        let sample = format!("```sh\n{}\n```", "printf пример ".repeat(9));
        let g = c.fonts(|f| f.layout_job(markdown::job(&sample, p, 154., options)));
        assert!(g.rows.len() > 4);
        for row in &g.rows[1..g.rows.len() - 1] {
            assert!(row.rect.left().abs() < 0.1);
        }
        assert_eq!(g.job.text, sample);
    });
}

#[test]
#[ignore = "Renders four UHD preview files for visual inspection"]
fn overview_uhd() {
    for scale in [1., 1.25, 1.5, 2.] {
        let ctx = Context::default();
        let mut a = App::init(&ctx, memory()).unwrap();
        a.theme = 18;
        a.filter = 4;
        let mut output = FullOutput::default();
        for _ in 0..2 {
            let mut raw = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(3840., 2160.) / scale)),
                ..Default::default()
            };
            raw.viewports
                .get_mut(&ViewportId::ROOT)
                .unwrap()
                .native_pixels_per_point = Some(scale);
            output.append(ctx.run(raw, |c| a.draw(c).unwrap()));
        }
        let mut pixels = vec![0; 3840 * 2160];
        cpu::Painter::default().paint(&ctx, output, 3840, 2160, &mut pixels);
        image::RgbImage::from_fn(3840, 2160, |x, y| {
            let [_, r, g, b] = pixels[(x + y * 3840) as usize].to_be_bytes();
            image::Rgb([r, g, b])
        })
        .save(std::env::temp_dir().join(format!("uhd-{}.png", scale * 100.)))
        .unwrap();
    }
}

#[test]
fn lock_screen_routes_and_isolates_sections() -> Res<()> {
    let c = Context::default();
    let mut a = App::init(&c, memory())?;
    let normal = "main password";
    let secret = "private password";
    a.pw = normal.into();
    a.repeat = normal.into();
    a.auth(false, true)?;
    a.lock(&c)?;
    let press = |a: &mut App, key, modifiers| {
        let mut result = Ok(());
        let _ = c.run(
            RawInput {
                modifiers,
                events: [true, false]
                    .into_iter()
                    .map(|pressed| Event::Key {
                        key,
                        physical_key: Some(key),
                        pressed,
                        repeat: false,
                        modifiers,
                    })
                    .collect(),
                ..Default::default()
            },
            |ctx| result = a.draw(ctx),
        );
        result
    };
    let setup = Modifiers::CTRL | Modifiers::SHIFT;
    a.unlocking = true;
    a.pw = "bad".into();
    assert!(press(&mut a, eg::Key::Enter, setup).is_err());
    assert!(a.page == Page::Password(false, false) && a.pw.is_empty());
    a.pw = normal.into();
    press(&mut a, eg::Key::Enter, setup)?;
    assert!(a.page == Page::Enroll && a.keys.iter().all(Option::is_none));
    press(&mut a, eg::Key::Escape, Modifiers::NONE)?;
    assert!(a.page == Page::Password(false, false) && !a.configured[1]);
    a.unlocking = true;
    a.pw = normal.into();
    press(&mut a, eg::Key::Enter, setup)?;
    a.pw = normal.into();
    a.repeat = normal.into();
    assert!(a.auth(true, true).is_err());
    a.pw = secret.into();
    a.repeat = secret.into();
    press(&mut a, eg::Key::Enter, Modifiers::NONE)?;
    assert!(a.zone && a.keys[0].is_none());
    a.create()?;
    a.notes[0].text = "private content".into();
    a.dirty = true;
    a.lock(&c)?;
    a.unlocking = true;
    a.pw = "bad".into();
    assert!(press(&mut a, eg::Key::Enter, Modifiers::NONE).is_err());
    assert!(a.notes.is_empty() && a.keys.iter().all(Option::is_none));
    a.pw = secret.into();
    press(&mut a, eg::Key::Enter, Modifiers::NONE)?;
    assert!(a.zone && a.keys[0].is_none() && a.keys[1].is_some());
    assert_eq!(a.notes[0].text, "private content");
    a.pw = "bad".into();
    assert!(a.reveal_note().is_err());
    a.pw = normal.into();
    a.reveal_note()?;
    assert!(a.notes.is_empty() && a.keys[0].is_none());
    a.toggle_zone(&c)?;
    assert!(a.page == Page::Password(false, false));
    a.unlocking = true;
    a.pw = normal.into();
    press(&mut a, eg::Key::Enter, Modifiers::NONE)?;
    assert!(!a.zone && a.keys[1].is_none());
    assert_eq!(a.notes[0].text, "private content");
    Ok(())
}

#[test]
fn hidden_fence_keyboard_and_pointer() {
    let c = Context::default();
    fonts(&c);
    let id = Id::new("fence-test");
    let mut opt = Options::get(&memory());
    let mut t = tools::Tools::default();
    let mut n = new_note(false);
    let original = "До\n```sh\nпример\n```\n## После\n```\nдва\n```";
    n.text = original.into();
    let start = "До\n```sh\n".chars().count();
    let end = start + 6;
    let mut frame = |n: &mut Note, events: Vec<Event>, hide| {
        opt.hide = hide;
        c.run(
            RawInput {
                events,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(640., 480.))),
                ..Default::default()
            },
            |ctx| {
                let p = palette(ctx, 15);
                CentralPanel::default().show(ctx, |u| {
                    markdown::edit(u, n, id, p, opt, false, &mut t);
                });
            },
        )
    };
    let key = |key| {
        vec![Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]
    };
    frame(&mut n, vec![], true);
    let output = frame(&mut n, vec![], true);
    let bottom = output
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text() == original => {
                Some(t.pos.y + t.galley.rows[3].rect.center().y)
            }
            _ => None,
        })
        .unwrap();
    let pos = pos2(45., bottom);
    for pressed in [true, false] {
        frame(
            &mut n,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
            true,
        );
    }
    let sel = || markdown::selection(&c, id, original);
    assert_eq!(sel(), end..end);
    for (at, k) in [
        (end, eg::Key::Delete),
        (start, eg::Key::Backspace),
        (end + 5, eg::Key::Backspace),
        (2, eg::Key::Delete),
    ] {
        markdown::cursor(&c, id, at..at);
        frame(&mut n, key(k), true);
        assert_eq!(n.text, original);
        assert_eq!(sel(), at..at);
    }
    markdown::cursor(&c, id, end..end);
    frame(&mut n, key(eg::Key::ArrowRight), true);
    assert_eq!(sel(), end + 5..end + 5);
    frame(&mut n, key(eg::Key::ArrowLeft), true);
    assert_eq!(sel(), end..end);
    frame(&mut n, key(eg::Key::Backspace), true);
    assert_eq!(n.text, original.replace("пример", "приме"));
    n.text = original.into();
    markdown::cursor(&c, id, end + 4..end + 4);
    frame(&mut n, key(eg::Key::Backspace), false);
    assert_eq!(n.text, original.replace("```\n##", "``\n##"));
}

fn list_frame(c: &Context, n: &mut Note, events: Vec<Event>) -> FullOutput {
    let o = Options::get(&memory());
    let modifiers = events
        .iter()
        .find_map(|e| {
            if let Event::Key { modifiers, .. } = e {
                Some(*modifiers)
            } else {
                None
            }
        })
        .unwrap_or_default();
    c.run(
        RawInput {
            events,
            modifiers,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(620., 560.))),
            ..Default::default()
        },
        |ctx| {
            let p = palette(ctx, 16);
            CentralPanel::default().show(ctx, |u| {
                markdown::edit(u, n, Id::new("lists"), p, o, false, &mut Default::default());
            });
        },
    )
}
fn list_click(c: &Context, n: &mut Note, pos: Pos2) -> FullOutput {
    let ptr = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let hovered = list_frame(c, n, vec![Event::PointerMoved(pos)]);
    assert_eq!(
        hovered.platform_output.cursor_icon,
        CursorIcon::PointingHand,
        "{pos:?}"
    );
    list_frame(c, n, vec![ptr(true)]);
    list_frame(c, n, vec![ptr(false)])
}

#[test]
fn clickable_links_and_nested_tasks() {
    let c = Context::default();
    fonts(&c);
    let mut n = new_note(false);
    n.text="Задачи\n[Обзор](https://example.org/a_(b))\n\n| Задача | Ссылка |\n| --- | --- |\n| Сервер | [Тикет](https://example.org/2) |\n\n  - [ ] Проверка\nhttps://example.org/a_b?q=5.".into();
    list_frame(&c, &mut n, vec![]);
    let out = list_frame(&c, &mut n, vec![]);
    let centers = out
        .shapes
        .iter()
        .filter_map(|s| {
            if let Shape::Text(t) = &s.shape {
                Some(t)
            } else {
                None
            }
        })
        .flat_map(|t| {
            t.galley.rows.iter().flat_map(move |r| {
                r.glyphs
                    .iter()
                    .filter(|g| matches!(g.chr, 'О' | 'Т' | 'П' | 'h') && g.font_height > 5.)
                    .map(move |g| (g.chr, g.logical_rect().center() + t.pos.to_vec2()))
            })
        })
        .collect::<std::collections::HashMap<_, _>>();
    for (ch, expected) in [
        ('О', "https://example.org/a_(b)"),
        ('Т', "https://example.org/2"),
        ('h', "https://example.org/a_b?q=5"),
    ] {
        let result = list_click(&c, &mut n, centers[&ch]);
        assert!(
            result
                .platform_output
                .commands
                .iter()
                .any(|cmd| matches!(cmd,OutputCommand::OpenUrl(url) if url.url==expected)),
            "{ch} {:?}",
            result.platform_output.commands
        );
    }
    let check = centers[&'П'] - vec2(18., 0.);
    list_click(&c, &mut n, check);
    assert!(n.text.contains("  - [x] Проверка"));
    assert!(!lists::pending(&n.text));
    list_click(&c, &mut n, check);
    assert!(lists::pending(&n.text));
}

#[test]
fn task_keyboard_indent_enter() {
    let c = Context::default();
    fonts(&c);
    let mut n = new_note(false);
    n.text = "Задачи\n- [x] Один".into();
    let id = Id::new("lists");
    let end = n.text.chars().count();
    list_frame(&c, &mut n, vec![]);
    markdown::cursor(&c, id, end..end);
    list_frame(&c, &mut n, vec![]);
    let press = |n: &mut Note, key, modifiers| {
        let events = [true, false]
            .into_iter()
            .map(|pressed| Event::Key {
                key,
                physical_key: Some(key),
                pressed,
                repeat: false,
                modifiers,
            })
            .collect();
        list_frame(&c, n, events);
    };
    press(&mut n, eg::Key::Enter, Modifiers::NONE);
    assert!(n.text.ends_with("\n- [ ] "));
    press(&mut n, eg::Key::Tab, Modifiers::NONE);
    assert!(n.text.ends_with("\n  - [ ] "), "{:?}", n.text);
    list_frame(&c, &mut n, vec![Event::Text("Два".into())]);
    press(&mut n, eg::Key::Enter, Modifiers::NONE);
    assert!(n.text.ends_with("  - [ ] Два\n  - [ ] "), "{:?}", n.text);
    press(&mut n, eg::Key::Tab, Modifiers::SHIFT);
    assert!(n.text.ends_with("\n- [ ] "));
    press(&mut n, eg::Key::Enter, Modifiers::NONE);
    assert!(n.text.ends_with("Два\n"), "{:?}", n.text);
    n.text = "Задачи\n- один\n- два".into();
    let end = n.text.chars().count();
    markdown::cursor(&c, id, 7..end);
    press(&mut n, eg::Key::Tab, Modifiers::NONE);
    assert_eq!(n.text, "Задачи\n  - один\n  - два");
    press(&mut n, eg::Key::Tab, Modifiers::SHIFT);
    assert_eq!(n.text, "Задачи\n- один\n- два");
    markdown::cursor(&c, id, end..end);
    press(&mut n, eg::Key::Enter, Modifiers::NONE);
    assert!(n.text.ends_with("два\n- "));
    press(&mut n, eg::Key::Backspace, Modifiers::NONE);
    assert!(n.text.ends_with("два\n"));
    list_frame(&c, &mut n, vec![Event::Text("- [ ] ".into())]);
    press(&mut n, eg::Key::Backspace, Modifiers::NONE);
    assert!(n.text.ends_with("два\n"), "{:?}", n.text);
    let mut s = "  - пункт".to_owned();
    markdown::wrap(&mut s, 3..3, 1);
    assert_eq!(s, "  - [ ] пункт");
    assert!(!lists::pending("```\n- [ ] код\n```"));
}

#[test]
fn card_context_menu_targets_clicked_note() -> Res<()> {
    let c = Context::default();
    let mut a = App::init(&c, memory())?;
    for (name, stamp) in [("Черновик", 1), ("Открытая запись", 2)] {
        a.create()?;
        a.notes[0].text = name.into();
        a.notes[0].stamp = stamp;
        a.dirty = true;
        a.save()?;
    }
    let open = a.id;
    let other = a.notes[1].id;
    let frame = |a: &mut App, events| {
        c.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1240., 780.))),
                events,
                ..Default::default()
            },
            |ctx| a.draw(ctx).unwrap(),
        )
    };
    let center = |out: &FullOutput, label: &str| {
        out.shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text() == label => Some(t.pos + t.galley.size() / 2.),
                _ => None,
            })
            .unwrap_or_else(|| panic!("Missing {label}"))
    };
    let click = |a: &mut App, pos, button| {
        frame(a, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                a,
                vec![Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    modifiers: Modifiers::NONE,
                }],
            );
        }
    };
    let choose = |a: &mut App, command: &str| {
        frame(a, vec![]);
        let card = center(&frame(a, vec![]), "Черновик");
        click(a, card, PointerButton::Secondary);
        frame(a, vec![]);
        let item = center(&frame(a, vec![]), command);
        click(a, item, PointerButton::Primary);
    };
    choose(&mut a, "Закрепить");
    assert!(a.notes[1].pin && !a.notes[0].pin);
    choose(&mut a, "В корзину");
    assert_eq!(a.id, open);
    assert_eq!(a.notes[0].state, 0);
    assert_eq!(a.notes[1].state, 2);
    a.load(false)?;
    a.filter = 4;
    choose(&mut a, "Восстановить");
    assert!(a.notes.iter().all(|n| n.state == 0));
    a.filter = 0;
    choose(&mut a, "В корзину");
    a.filter = 4;
    choose(&mut a, "Удалить навсегда");
    assert!(a.page == Page::Delete(other));
    let out = frame(&mut a, vec![]);
    click(&mut a, center(&out, "Отмена"), PointerButton::Primary);
    assert_eq!(a.notes.len(), 2);
    choose(&mut a, "Удалить навсегда");
    let out = frame(&mut a, vec![]);
    click(&mut a, center(&out, "Удалить"), PointerButton::Primary);
    a.load(false)?;
    assert_eq!(a.notes.len(), 1);
    assert_eq!(a.notes[0].id, open);
    Ok(())
}
