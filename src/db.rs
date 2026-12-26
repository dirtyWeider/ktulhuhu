use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{
    aead::{rand_core::RngCore, Aead, OsRng, Payload},
    KeyInit, XChaCha20Poly1305, XNonce,
};
use rusqlite::{params, Connection, OptionalExtension};
use zeroize::Zeroizing;
pub type Key = Zeroizing<[u8; 32]>;
pub type Res<T> = Result<T, String>;
pub struct Note {
    pub id: i64,
    pub secret: bool,
    pub images: crate::media::Images,
    pub text: String,
    pub pin: bool,
    pub state: i32,
    pub stamp: i64,
}
impl Drop for Note {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.text.zeroize()
    }
}
pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}
fn derive(p: &str, s: &[u8]) -> Res<Key> {
    let mut k = Key::default();
    Argon2::new(
        Algorithm::Argon2id,
        Version::V0x13,
        Params::new(65536, 3, 4, Some(32)).unwrap(),
    )
    .hash_password_into(p.as_bytes(), s, &mut *k)
    .map_err(|e| e.to_string())?;
    Ok(k)
}
fn crypt(k: &Key, id: i64, input: &[u8], seal: bool) -> Res<Vec<u8>> {
    let c = XChaCha20Poly1305::new((&**k).into());
    let aad = id.to_le_bytes();
    if seal {
        let mut v = vec![0; 24];
        OsRng.fill_bytes(&mut v);
        let data = c
            .encrypt(
                XNonce::from_slice(&v),
                Payload {
                    msg: input,
                    aad: &aad,
                },
            )
            .map_err(|_| "Ошибка шифрования")?;
        v.extend(data);
        Ok(v)
    } else {
        if input.len() < 40 {
            return Err("Повреждены данные".into());
        }
        c.decrypt(
            XNonce::from_slice(&input[..24]),
            Payload {
                msg: &input[24..],
                aad: &aad,
            },
        )
        .map_err(|_| "Неверный пароль или повреждены данные".into())
    }
}
fn err(e: rusqlite::Error) -> String {
    e.to_string()
}
pub struct Db(pub Connection);
impl Db {
    pub fn open(path: &std::path::Path) -> Res<Self> {
        let c = Connection::open(path).map_err(err)?;
        c.execute_batch("PRAGMA secure_delete=ON;PRAGMA journal_mode=DELETE;PRAGMA synchronous=FULL;PRAGMA temp_store=MEMORY;
 CREATE TABLE IF NOT EXISTS notes(id INTEGER PRIMARY KEY,secret INTEGER,body BLOB,pin INTEGER,state INTEGER,stamp INTEGER);
 CREATE TABLE IF NOT EXISTS locks(zone INTEGER PRIMARY KEY,salt BLOB,proof BLOB);
 CREATE TABLE IF NOT EXISTS tag_data(zone INTEGER PRIMARY KEY,body BLOB);
 CREATE TABLE IF NOT EXISTS prefs(id INTEGER PRIMARY KEY,theme INTEGER);").map_err(err)?;
        Ok(Self(c))
    }
    pub fn locked(&self, z: bool) -> Res<bool> {
        self.0
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM locks WHERE zone=?)",
                [z],
                |r| r.get(0),
            )
            .map_err(err)
    }
    pub fn unlock(&self, z: bool, p: &str) -> Res<Key> {
        let (s, b): (Vec<u8>, Vec<u8>) = self
            .0
            .query_row("SELECT salt,proof FROM locks WHERE zone=?", [z], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .map_err(err)?;
        let k = derive(p, &s)?;
        if crypt(&k, if z { -2 } else { -1 }, &b, false)? != b"ktilhuhu-v1" {
            return Err("Ошибка проверки".into());
        }
        Ok(k)
    }
    pub fn load(&self, z: bool, k: Option<&Key>) -> Res<Vec<Note>> {
        if self.locked(z)? != k.is_some() || (z && k.is_none()) {
            return Err("Раздел закрыт".into());
        }
        let mut q=self.0.prepare("SELECT id,body,pin,state,stamp FROM notes WHERE secret=? ORDER BY pin DESC,stamp DESC,id DESC").map_err(err)?;
        let mut rows = q.query([z]).map_err(err)?;
        let mut v = vec![];
        while let Some(r) = rows.next().map_err(err)? {
            let id = r.get(0).map_err(err)?;
            let mut b: Vec<u8> = r.get(1).map_err(err)?;
            if let Some(key) = k {
                b = crypt(key, id, &b, false)?
            }
            let (text, images) = crate::media::unpack(b)?;
            v.push(Note {
                id,
                secret: z,
                text,
                images,
                pin: r.get(2).map_err(err)?,
                state: r.get(3).map_err(err)?,
                stamp: r.get(4).map_err(err)?,
            })
        }
        Ok(v)
    }
    fn put(c: &Connection, n: &Note, k: Option<&Key>) -> Res<()> {
        let body = crate::media::pack(n);
        let b = match k {
            Some(key) => crypt(key, n.id, &body, true)?,
            None if !n.secret => body.to_vec(),
            _ => return Err("Раздел закрыт".into()),
        };
        c.execute(
            "INSERT OR REPLACE INTO notes VALUES(?,?,?,?,?,?)",
            params![n.id, n.secret, b, n.pin, n.state, n.stamp],
        )
        .map_err(err)?;
        Ok(())
    }
    pub fn save(&self, n: &Note, k: Option<&Key>) -> Res<()> {
        if self.locked(n.secret)? != k.is_some() {
            return Err("Раздел закрыт".into());
        }
        Self::put(&self.0, n, k)
    }
    pub fn metadata(&self, z: bool, k: Option<&Key>) -> Res<String> {
        let b: Option<Vec<u8>> = self
            .0
            .query_row("SELECT body FROM tag_data WHERE zone=?", [z], |r| r.get(0))
            .optional()
            .map_err(err)?;
        let Some(b) = b else { return Ok(String::new()) };
        let data = match k {
            Some(key) => crypt(key, if z { -4 } else { -3 }, &b, false)?,
            None if !z => b,
            _ => return Err("Раздел закрыт".into()),
        };
        String::from_utf8(data).map_err(|_| "Ошибка чтения тегов".into())
    }
    fn put_meta(c: &Connection, z: bool, k: Option<&Key>, data: &str) -> Res<()> {
        let bytes = match k {
            Some(key) => crypt(key, if z { -4 } else { -3 }, data.as_bytes(), true)?,
            None if !z => data.as_bytes().to_vec(),
            _ => return Err("Раздел закрыт".into()),
        };
        c.execute(
            "INSERT OR REPLACE INTO tag_data VALUES(?,?)",
            params![z, bytes],
        )
        .map_err(err)?;
        Ok(())
    }
    pub fn apply_tags(
        &mut self,
        z: bool,
        k: Option<&Key>,
        data: &str,
        changes: &[(usize, Note)],
    ) -> Res<()> {
        if self.locked(z)? != k.is_some() {
            return Err("Раздел закрыт".into());
        }
        let tx = self.0.transaction().map_err(err)?;
        Self::put_meta(&tx, z, k, data)?;
        for (_, note) in changes {
            if note.secret != z {
                return Err("Другой раздел".into());
            }
            Self::put(&tx, note, k)?;
        }
        tx.commit().map_err(err)
    }
    pub fn password(&mut self, z: bool, p: &str, old: Option<&Key>) -> Res<Key> {
        if p.chars().count() < 10 {
            return Err("Минимум 10 символов".into());
        }
        let mut salt = [0; 16];
        OsRng.fill_bytes(&mut salt);
        let key = derive(p, &salt)?;
        let proof = crypt(&key, if z { -2 } else { -1 }, b"ktilhuhu-v1", true)?;
        let notes = if self.locked(z)? || !z {
            self.load(z, old)?
        } else {
            vec![]
        };
        let meta = self.metadata(z, old)?;
        let t = self.0.transaction().map_err(err)?;
        Self::put_meta(&t, z, Some(&key), &meta)?;
        for n in notes {
            Self::put(&t, &n, Some(&key))?
        }
        t.execute(
            "INSERT OR REPLACE INTO locks VALUES(?,?,?)",
            params![z, salt, proof],
        )
        .map_err(err)?;
        t.commit().map_err(err)?;
        Ok(key)
    }
}
pub fn new_note(secret: bool) -> Note {
    Note {
        id: (OsRng.next_u64() >> 1) as i64,
        secret,
        text: String::new(),
        images: Default::default(),
        pin: false,
        state: 0,
        stamp: now(),
    }
}
