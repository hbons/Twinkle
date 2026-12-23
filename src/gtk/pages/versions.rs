//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use gtk4::{
    pango::EllipsizeMode,
    Align,
    Button,
    Justification,
    Label,
    ListBox,
    MenuButton,
};

use libadwaita::prelude::*;
use libadwaita::{
    ActionRow,
    Avatar,
    EntryRow,
    StatusPage,
};


pub fn page() -> StatusPage {
    // let settings = Settings::new("studio.planetpeanut.SparkleShare");
    // let group = settings_repository::group_sync(&settings);

    // let page = PreferencesPage::new(); // TODO: remove
    // page.add(&group);
    // page.add(&group_cancel);

    let list = ListBox::new();
    list.add_css_class("boxed-list");

    for n in (1..=16).rev() {
        list.append(&row_version(n));
    }

    let page = StatusPage::builder()
        .icon_name("text-x-generic")
        .title("README.md")
        // TODO: path
        .description("4 authors  •  16 versions")
        .child(&list)
        .hexpand(false) // TODO: Still needed?
        .vexpand(true)
        .build();

    page
}


fn row_version(version: usize) -> ActionRow {
    let row = ActionRow::builder()
        .title("Jan 1, 2027 14:32")
        .subtitle("“This is a commit message”")
        .build();

    let avatar = Avatar::builder()
        .text(&version.to_string())
        .size(24)
        .build();

    let label = Label::builder()
        .label(&version.to_string())
        .css_classes(["numeric"])
        .width_request(32)
        .build();

    let menu = MenuButton::builder()
        .icon_name("view-more-symbolic")
        .css_classes(["flat"])
        .build();

    row.add_suffix(&menu);
    row.add_prefix(&avatar);
    row.add_prefix(&label);

    row
}
