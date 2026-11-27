//! Filesystem-related data models (`models/filesystem.py`).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::exceptions::InvalidArgumentException;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryInfo {
    pub path: String,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub entry_type: Option<String>,
    pub mode: u32,
    pub owner: String,
    pub group: String,
    pub size: u64,
    pub modified_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

/// Content payload accepted by `write_file` (str / bytes / open file).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteData {
    Text(String),
    Bytes(Vec<u8>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteEntry {
    pub path: String,
    pub data: Option<WriteData>,
    pub mode: u32,
    pub owner: Option<String>,
    pub group: Option<String>,
    pub encoding: String,
}

impl WriteEntry {
    pub fn new(path: impl Into<String>, data: WriteData) -> Self {
        Self {
            path: path.into(),
            data: Some(data),
            mode: 0o755,
            owner: None,
            group: None,
            encoding: "utf-8".into(),
        }
    }

    pub fn validate(&self) -> Result<(), InvalidArgumentException> {
        if self.path.trim().is_empty() {
            return Err(InvalidArgumentException::new("Path cannot be blank"));
        }
        if self.encoding.trim().is_empty() {
            return Err(InvalidArgumentException::new("Encoding cannot be blank"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectoryListEntry {
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth: Option<i64>,
}

impl DirectoryListEntry {
    pub fn validate(&self) -> Result<(), InvalidArgumentException> {
        if self.path.trim().is_empty() {
            return Err(InvalidArgumentException::new("Path cannot be blank"));
        }
        if let Some(depth) = self.depth {
            if depth < 0 {
                return Err(InvalidArgumentException::new("Depth must be non-negative"));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveEntry {
    #[serde(rename = "source")]
    pub src: String,
    #[serde(rename = "destination")]
    pub dest: String,
}

impl MoveEntry {
    pub fn validate(&self) -> Result<(), InvalidArgumentException> {
        if self.src.trim().is_empty() {
            return Err(InvalidArgumentException::new("Source path cannot be blank"));
        }
        if self.dest.trim().is_empty() {
            return Err(InvalidArgumentException::new(
                "Destination path cannot be blank",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetPermissionEntry {
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(default = "default_mode")]
    pub mode: u32,
}

fn default_mode() -> u32 {
    0o755
}

impl SetPermissionEntry {
    pub fn validate(&self) -> Result<(), InvalidArgumentException> {
        if self.path.trim().is_empty() {
            return Err(InvalidArgumentException::new("Path cannot be blank"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentReplaceEntry {
    pub path: String,
    pub old_content: String,
    pub new_content: String,
}

impl ContentReplaceEntry {
    pub fn validate(&self) -> Result<(), InvalidArgumentException> {
        if self.path.trim().is_empty() {
            return Err(InvalidArgumentException::new("Path cannot be blank"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentReplaceResult {
    pub path: String,
    pub replaced_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchEntry {
    pub path: String,
    pub pattern: String,
}

impl SearchEntry {
    pub fn validate(&self) -> Result<(), InvalidArgumentException> {
        if self.path.trim().is_empty() {
            return Err(InvalidArgumentException::new("Path cannot be blank"));
        }
        if self.pattern.trim().is_empty() {
            return Err(InvalidArgumentException::new("Pattern cannot be blank"));
        }
        Ok(())
    }
}
