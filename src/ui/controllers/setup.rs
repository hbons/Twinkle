//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use std::path::PathBuf;
use crate::ssh::objects::url::SshUrl;


pub struct SetupController {
    pub local_folder: Option<PathBuf>,
    pub remote_url: Option<SshUrl>,
}


impl SetupController {
    pub fn local_folder_changed(path: String) {
    }


    pub fn remote_url_changed(url: String) {
    }


    pub fn close_clicked(&mut self) {
        self.local_folder = None;
        self.remote_url = None;
    }


    pub fn sync_clicked() {
    }
}
