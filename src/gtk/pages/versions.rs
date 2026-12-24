//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use gio::Menu;

use gtk4::{
    pango::EllipsizeMode,
    Align,
    Justification,
    Label,
    ListBox,
    MenuButton,
    PopoverMenu,
};

use libadwaita::prelude::*;
use libadwaita::{
    ActionRow,
    Avatar,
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

    for n in (1..=1024).rev() {
        list.append(&row_version(n));
    }

    StatusPage::builder()
        .icon_name("text-x-generic")
        .title("README.md")
        .tooltip_text("gnome-design/README.md")
        .description("4 authors  •  16 versions")
        .margin_bottom(0)
        .child(&list)
        .hexpand(false) // TODO: Still needed?
        .vexpand(true)
        .build()
}


fn row_version(version: usize) -> ActionRow {
    let row = ActionRow::builder()
        .title("January 1 • 2027 • 14:32")
        .subtitle_lines(1)
        .subtitle("“This is a long commit message”")
        .tooltip_text("“This is a long commit message”")
        .build();

    let avatar = Avatar::builder()
        .text(&version.to_string())
        .size(28)
        .text("Hylke Bons")
        .show_initials(true)
        .margin_start(4)
        .tooltip_text("Hylke Bons • hello@planetpeanut.studio")
        .build();

    let version = Label::builder()
        .label(&version.to_string())
        .css_classes(["numeric"])
        .width_request(32) // TODO: base on digits string length
        .build();

    row.add_suffix(&menu_button_new());
    row.add_prefix(&avatar);
    row.add_prefix(&version);
    row
}


fn menu_button_new() -> MenuButton {
    let menu = Menu::new();
    menu.append(Some("Restore"), Some("app.versions"));

    MenuButton::builder()
        .icon_name("view-more-symbolic")
        .css_classes(["flat"])
        .vexpand(false)
        .valign(Align::Center)
        .popover(&PopoverMenu::from_model(Some(&menu)))
        .build()
}
