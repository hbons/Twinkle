//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use std::path::PathBuf;

use crate::ui::models::file_version::FileVersionModel;
use super::state::StateModel;


pub struct FileModel {
    pub path: PathBuf,
    pub state: StateModel,
    pub last_sync: i64,

    pub mime_type: String,
    pub size: usize,
    pub lfs: bool,

    pub versions: Vec<FileVersionModel>,

    pub pinned: bool,
    pub ignored: bool,
    pub deleted: bool,
    pub hidden: bool,
}
