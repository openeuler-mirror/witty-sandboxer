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
