//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use std::path::PathBuf;

use crate::git::objects::user::GitUser;
use crate::ssh::objects::url::SshUrl;
use crate::ssh::keys::host_key::HostKey;
use crate::ssh::keys::key_pair::KeyPair;

use super::file::FileModel;
use super::state::StateModel;


pub struct FolderModel {
    pub path: PathBuf,
    pub remote: SshUrl,
    pub state: StateModel,
    pub files: Vec<FileModel>,

    pub lfs: bool,
    pub lfs_threshold: usize,

    pub size: Option<usize>,
    pub max_size: Option<usize>,
    pub file_count: Option<usize>,
    pub max_file_size: Option<usize>,

    pub host_key: HostKey,
    pub key_pair: KeyPair,

    pub polling_interval: usize,

    pub user: GitUser,
}
