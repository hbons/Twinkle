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
    let dialog = Dialog::new();
    dialog.set_title("Version History");
    dialog.set_content_height(480);
    dialog.set_content_width(360);

    let page = versions::page();

    let toolbar = ToolbarView::new();
    toolbar.add_top_bar(&HeaderBar::new());
    toolbar.set_content(Some(&page));

    dialog.set_child(Some(&toolbar));
    dialog.present(Some(parent));
}
