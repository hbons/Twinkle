//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use std::path::{ Path, PathBuf };

use crate::core::keys::keypair_new;
use crate::git::objects::user::GitUser;
use crate::ssh::keys::key_type::KeyType;
use crate::ssh::keys::known_hosts::github::ssh_hostkey_github;
use crate::ssh::objects::url::SshUrl;
use crate::ssh::keys::host_key::HostKey;
use crate::ssh::keys::key_pair::KeyPair;

use super::file::FileModel;
use super::state::StateModel;


pub struct FolderModel {
    pub path: PathBuf,
    pub url: SshUrl,

    pub state: StateModel,
    pub files: Vec<FileModel>,

    pub lfs_enabled: bool,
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


impl FolderModel {
    pub fn mock() -> Self {
        Self {
            path: PathBuf::from("~/Projects/SparkleShare"),
            url: "git@github.com:hbons/SparkleShare".parse::<SshUrl>().unwrap(),

            state: StateModel::Idle,
            files: Vec::new(),

            lfs_enabled: true,
            lfs_threshold: 3000,

            size: None,
            max_size: None,
            max_file_size: None,
            file_count: None,

            host_key: ssh_hostkey_github(),
            key_pair: keypair_new(&"github.com".to_string(), KeyType::ED25519, Path::new("/tmp")).unwrap(),

            polling_interval: 90,
            user: GitUser::default(),
        }
    }
}
