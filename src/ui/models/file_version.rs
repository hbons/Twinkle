//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use std::path::PathBuf;

use crate::git::objects::status::GitFileStatus;
use crate::git::objects::user::GitUser;


pub struct FileVersionModel {
    pub path: PathBuf,

    pub id: String,
    pub timestamp: i64,

    pub user: GitUser,
    pub status: GitFileStatus,
}
