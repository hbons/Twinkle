//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use gio::Settings;
use gtk4::Window;

use libadwaita::prelude::*;
use libadwaita::PreferencesDialog;

use crate::gtk::pages::preferences;


pub const K_AUTHOR_AVATAR: &str = "author-avatar";
pub const K_AUTHOR_NAME: &str   = "author-name";
pub const K_AUTHOR_EMAIL: &str  = "author-email";
pub const K_POLLING_INTERVAL: &str = "polling-interval";
pub const K_SYNC_IN_BACKGROUND: &str = "sync-in-background";
pub const K_SYNC_ON_STARTUP: &str = "sync-on-startup";


pub fn show(parent: &Window, settings: &Settings) {
    let preferences = PreferencesDialog::new();
    let page = preferences::page(parent, settings);

    preferences.add(&page);
    preferences.present(Some(parent));
}
