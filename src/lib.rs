use std::collections::HashMap;
use std::io::{BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use serde::{Serialize, Deserialize};

#[derive(thiserror::Error, Debug)]
pub enum KvError {
    #[error("Key not found")]
    KeyNotFound,
    #[error("Unexpected error")]
    UnexpectedError,
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}
pub type Result<T> = std::result::Result<T, KvError>;

#[derive(Debug, Clone)]
pub struct LogPointer {
    offset: u64,
    len: u64,
}

pub struct KvStore {
    path: PathBuf,
    file: File,
    log_path: PathBuf,
    map: HashMap<String, LogPointer>,
    cur_offset: u64,
}

#[derive(Serialize, Deserialize, Debug)]
enum Command {
    Set(String, String),
    Get(String),
    Rm(String),
}

impl KvStore {
    pub fn open(path: &Path) -> Result<KvStore> {
        let log_path = path.join("kvs.log");
        let file = OpenOptions::new().create(true).append(true).open(&log_path)?;
        let mut map: HashMap<String, LogPointer>= HashMap::new();
        let mut reader = BufReader::new(File::open(&log_path)?);

        let mut line = String::new();
        let mut offset: u64 = 0;
        loop {
            let bytes_read = reader.read_line(&mut line)?;
            if bytes_read <= 1 {
                break;
            }
            let command: Command = serde_json::from_str(&line)?;
            match command {
                Command::Set(k, _) => {
                    map.insert(k, LogPointer { offset, len: bytes_read as u64 });
                }
                Command::Rm(k) => {
                    map.remove(&k);
                }
                _ => {}
            }
            offset += bytes_read as u64;
            line.clear();
        }

        Ok(KvStore{path: path.to_path_buf(), file, log_path, map, cur_offset: offset})
    }
    pub fn set(&mut self, key: String, value: String) -> Result<()> {
        let command = Command::Set(key.clone(), value.clone());
        let serialize = serde_json::to_string(&command)?;
        self.map.insert(key.clone(),
                        LogPointer { offset: self.cur_offset, len: serialize.len() as u64 });
        let mut writer = BufWriter::new(&self.file);
        writer.seek(SeekFrom::Start(self.cur_offset))?;
        writer.write(serialize.as_bytes())?;
        writer.write(b"\n")?;
        self.cur_offset += serialize.len() as u64 + 1;
        drop(writer);
        if self.cur_offset > 100000 {
            let new_log_path = self.path.join("kvs.log.1");
            let new_file = OpenOptions::new().create(true).append(true).open(&new_log_path)?;
            let mut writer = BufWriter::new(&new_file);
            let mut reader = BufReader::new(File::open(&self.log_path)?);
            let mut offset: u64 = 0;
            let mut map: HashMap<String, LogPointer> = HashMap::new();
            for (k, ptr) in &self.map {
                reader.seek(SeekFrom::Start(ptr.offset)).expect("seek failed");
                let mut buf = vec![0u8; ptr.len as usize];
                reader.read_exact(&mut buf).expect("read exact failed");
                writer.write(buf.as_slice())?;
                writer.write(b"\n")?;
                map.insert(k.clone(), LogPointer{offset, len: ptr.len});
                offset += ptr.len + 1;
            }
            self.map = map;
            self.cur_offset = offset;
            writer.flush()?;
            drop(writer);
            drop(new_file);
            std::fs::remove_file(&self.log_path)?;
            std::fs::rename(&new_log_path, &self.log_path)?;
            self.file = OpenOptions::new().append(true).open(&self.log_path)?;
        }
        Ok(())
    }
    pub fn get(&self, key: String) -> Result<Option<String>> {
        match self.map.get(&key) {
            None => Ok(None),
            Some(ptr) => {
                let mut reader = BufReader::new(File::open(&self.log_path)?);
                reader.seek(SeekFrom::Start(ptr.offset)).expect("seek failed");
                let mut buf = vec![0u8; ptr.len as usize];
                reader.read_exact(&mut buf).expect("read exact failed");
                let command: Command = serde_json::from_slice(&buf).expect("deserialize json failed");
                match command {
                    Command::Set(_, v) => Ok(Some(v)),
                    _ => Err(KvError::UnexpectedError),
                }
            }
        }
    }
    pub fn remove(&mut self, key: String) -> Result<()> {
        let command = Command::Rm(key.clone());
        let serialize = serde_json::to_string(&command)?;
        let result;
        match self.map.remove(&key) {
            Some(_) => {result = Ok(()); },
            None => {result = Err(KvError::KeyNotFound);},
        }
        let mut writer = BufWriter::new(&self.file);
        writer.seek(SeekFrom::Start(self.cur_offset))?;
        writer.write(serialize.as_bytes())?;
        self.cur_offset += serialize.len() as u64;
        result
    }
}

