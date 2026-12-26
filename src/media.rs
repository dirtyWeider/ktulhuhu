use super::*;
use std::io::Read;
use std::sync::Arc;
use zeroize::Zeroizing;
pub type Images = std::collections::BTreeMap<u64, Arc<Zeroizing<Vec<u8>>>>;
const MAGIC: &[u8] = b"\xffKTI1";
const LIMIT: usize = 16 * 1024 * 1024;
fn marker(id: u64) -> String {
    format!("![Фото](ktilhuhu:{id:016x})")
}

// Old plain UTF-8 bodies stay unchanged. Attachments share the note's authenticated envelope.
pub fn pack(n: &Note) -> Zeroizing<Vec<u8>> {
    let mut bytes = Zeroizing::new(Vec::new());
    for (&id, data) in &n.images {
        if !n.text.contains(&marker(id)) {
            continue;
        }
        if bytes.is_empty() {
            bytes.extend_from_slice(MAGIC)
        }
        bytes.extend_from_slice(&id.to_le_bytes());
        bytes.extend_from_slice(&(data.len() as u64).to_le_bytes());
        bytes.extend_from_slice(data);
    }
    if !bytes.is_empty() {
        bytes.extend_from_slice(&0u64.to_le_bytes())
    }
    bytes.extend_from_slice(n.text.as_bytes());
    bytes
}
pub fn unpack(data: Vec<u8>) -> Res<(String, Images)> {
    let mut images = Images::new();
    if !data.starts_with(MAGIC) {
        return Ok((
            String::from_utf8(data).map_err(|_| "Неверный формат")?,
            images,
        ));
    }
    let data = Zeroizing::new(data);
    let mut tail = &data[MAGIC.len()..];
    let read = |b: &mut &[u8]| -> Res<u64> {
        let mut a = [0; 8];
        b.read_exact(&mut a).map_err(|_| "Повреждено вложение")?;
        Ok(u64::from_le_bytes(a))
    };
    loop {
        let id = read(&mut tail)?;
        if id == 0 {
            break;
        }
        let len = usize::try_from(read(&mut tail)?).map_err(|_| "Размер вложения")?;
        if len > LIMIT || len > tail.len() || images.len() >= 32 || images.contains_key(&id) {
            return Err("Повреждено вложение".into());
        }
        images.insert(id, Arc::new(Zeroizing::new(tail[..len].to_vec())));
        tail = &tail[len..];
    }
    Ok((
        std::str::from_utf8(tail)
            .map_err(|_| "Неверный формат")?
            .into(),
        images,
    ))
}
fn decode(bytes: &[u8]) -> Res<ColorImage> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(128 << 20);
    reader.limits(limits);
    let im = reader.decode().map_err(|_| {
        "Не удалось открыть изображение. Поддерживаются PNG, JPEG, WebP и BMP до 8192 × 8192."
    })?;
    let im = if im.width() > 1024 || im.height() > 720 {
        im.thumbnail(1024, 720)
    } else {
        im
    }
    .into_rgba8();
    Ok(ColorImage::from_rgba_unmultiplied(
        [im.width() as usize, im.height() as usize],
        &im,
    ))
}
#[derive(Default)]
pub struct Cache {
    note: Option<Id>,
    textures: std::collections::BTreeMap<String, Option<TextureHandle>>,
}
impl Cache {
    pub fn prepare(&mut self, c: &Context, id: Id, n: &Note) {
        if self.note != Some(id) {
            self.note = Some(id);
            self.textures.clear()
        }
        self.textures.retain(|tag, _| n.text.contains(tag));
        for (&key, bytes) in &n.images {
            let tag = marker(key);
            if n.text.contains(&tag) {
                self.textures.entry(tag).or_insert_with(|| {
                    decode(bytes)
                        .ok()
                        .map(|im| c.load_texture("photo", im, TextureOptions::LINEAR))
                });
            }
        }
    }
    pub fn picture(&self, line: &str, w: f32) -> Option<(TextureId, Vec2)> {
        let tex = self.textures.get(line.trim())?.as_ref()?;
        let size = tex.size_vec2();
        Some((tex.id(), size * (w / size.x).min(440. / size.y).min(1.)))
    }
}
pub fn insert(n: &mut Note, at: usize, files: Vec<DroppedFile>) -> Res<usize> {
    n.images.retain(|&id, _| n.text.contains(&marker(id)));
    let mut added = Vec::new();
    let mut total = n.images.values().map(|v| v.len()).sum::<usize>();
    for f in files {
        let data = if let Some(path) = f.path {
            let mut v = vec![];
            std::fs::File::open(path)
                .and_then(|file| file.take(LIMIT as u64 + 1).read_to_end(&mut v))
                .map_err(|e| e.to_string())?;
            v
        } else {
            f.bytes.ok_or("Нет данных")?.to_vec()
        };
        total += data.len();
        if data.len() > LIMIT || total > 32 << 20 || added.len() + n.images.len() >= 32 {
            return Err("Лимит 16 МБ на изображение, 32 МБ и 32 изображения на заметку".into());
        }
        decode(&data)?;
        added.push(data);
    }
    let mut block = String::new();
    if at > 0 && !n.text[..at].ends_with('\n') {
        block.push('\n')
    }
    for data in added {
        let id = loop {
            let k = new_note(false).id as u64;
            if k != 0 && !n.images.contains_key(&k) {
                break k;
            }
        };
        n.images.insert(id, Arc::new(Zeroizing::new(data)));
        block.push_str(&marker(id));
        block.push('\n');
    }
    n.text.insert_str(at, &block);
    Ok(n.text[..at + block.len()].chars().count())
}
