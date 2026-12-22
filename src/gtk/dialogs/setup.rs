//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use gtk4::Window;

use libadwaita::prelude::*;
use libadwaita::PreferencesDialog;

use crate::gtk::pages::setup;


pub fn show_dialog(parent: &Window) {
    let setup = PreferencesDialog::new();
    let page = setup::page();

    setup.add(&page);
    setup.present(Some(parent));
}
