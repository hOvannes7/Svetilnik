use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use anyhow::{anyhow, bail, Result};
use argon2::{Algorithm, Argon2, Params, Version};
use rand::rngs::OsRng;
use rand::RngCore;
use std::path::{Path, PathBuf};

use crate::model::AppData;

const MAGIC: &[u8; 4] = b"SVTL";
const VERSION: u8 = 1;
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;
const HEADER_LEN: usize = 4 + 1 + SALT_LEN + NONCE_LEN;

pub struct Vault {
    path: PathBuf,
    key: [u8; 32],
    salt: [u8; SALT_LEN],
    pub data: AppData,
}

impl Vault {
    pub fn create(path: &Path, password: &str) -> Result<Self> {
        let mut salt = [0u8; SALT_LEN];
        OsRng.fill_bytes(&mut salt);
        let key = derive_key(password, &salt)?;
        let vault = Self {
            path: path.to_path_buf(),
            key,
            salt,
            data: AppData::new(),
        };
        vault.save()?;
        Ok(vault)
    }

    pub fn open(path: &Path, password: &str) -> Result<Self> {
        let bytes = std::fs::read(path)?;
        if bytes.len() < HEADER_LEN + 16 {
            bail!("Файл хранилища повреждён или слишком мал.");
        }
        if &bytes[0..4] != MAGIC {
            bail!("Это не файл Светильника.");
        }
        if bytes[4] != VERSION {
            bail!("Неподдерживаемая версия формата.");
        }
        let salt: [u8; SALT_LEN] = bytes[5..5 + SALT_LEN].try_into()?;
        let nonce: [u8; NONCE_LEN] = bytes[5 + SALT_LEN..HEADER_LEN].try_into()?;
        let ciphertext = &bytes[HEADER_LEN..];

        let key = derive_key(password, &salt)?;
        let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key));
        let plaintext = cipher
            .decrypt(Nonce::from_slice(&nonce), ciphertext)
            .map_err(|_| anyhow!("Неверный пароль или повреждённые данные."))?;
        let data: AppData = serde_json::from_slice(&plaintext)?;

        Ok(Self {
            path: path.to_path_buf(),
            key,
            salt,
            data,
        })
    }

    pub fn save(&self) -> Result<()> {
        let plaintext = serde_json::to_vec(&self.data)?;
        let mut nonce = [0u8; NONCE_LEN];
        OsRng.fill_bytes(&mut nonce);

        let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&self.key));
        let ciphertext = cipher
            .encrypt(Nonce::from_slice(&nonce), plaintext.as_slice())
            .map_err(|_| anyhow!("Не удалось зашифровать данные."))?;

        let mut out = Vec::with_capacity(HEADER_LEN + ciphertext.len());
        out.extend_from_slice(MAGIC);
        out.push(VERSION);
        out.extend_from_slice(&self.salt);
        out.extend_from_slice(&nonce);
        out.extend_from_slice(&ciphertext);

        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = self.path.with_extension("tmp");
        std::fs::write(&tmp, &out)?;
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }

    pub fn change_password(&mut self, new_password: &str) -> Result<()> {
        let mut salt = [0u8; SALT_LEN];
        OsRng.fill_bytes(&mut salt);
        let new_key = derive_key(new_password, &salt)?;

        let old_key = self.key;
        let old_salt = self.salt;
        self.key = new_key;
        self.salt = salt;
        if let Err(err) = self.save() {
            self.key = old_key;
            self.salt = old_salt;
            return Err(err);
        }
        Ok(())
    }
}

fn derive_key(password: &str, salt: &[u8]) -> Result<[u8; 32]> {
    let params = Params::new(19_456, 2, 1, Some(32))
        .map_err(|e| anyhow!("Параметры Argon2: {e}"))?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = [0u8; 32];
    argon
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .map_err(|e| anyhow!("Ошибка выработки ключа: {e}"))?;
    Ok(key)
}
