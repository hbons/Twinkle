//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use gtk4::Window;

use libadwaita::prelude::*;
use libadwaita::{
    Dialog,
    HeaderBar,
    ToolbarView,
};

use crate::gtk::pages::versions;


pub fn show_dialog(parent: &Window) {
    let versions = Dialog::new();
    let bar = HeaderBar::new();
    versions.set_title("Version History");
    let toolbar = ToolbarView::new();
    let page = versions::page();
    versions.set_content_height(480);

    toolbar.add_top_bar(&bar);
    toolbar.set_content(Some(&page));
    versions.set_child(Some(&toolbar));
    versions.present(Some(parent));
}
