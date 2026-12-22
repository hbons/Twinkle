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

use crate::gtk::pages::{
    settings_repository,
    settings_author,
};


pub fn show_dialog(parent: &Window, settings: &Settings) {
    let dialog = PreferencesDialog::new();

    let page_author = settings_repository::page(settings);
    let page_repository = settings_author::page(settings);

    dialog.add(&page_author);
    dialog.add(&page_repository);
    dialog.present(Some(parent));
}
