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

    let page = StatusPage::builder()
        .icon_name("text-x-generic")
        .title("README.md")
        .tooltip_text("gnome-design/README.md")
        .description("4 authors  •  16 versions")
        .margin_bottom(0)
        .child(&list)
        .hexpand(false) // TODO: Still needed?
        .vexpand(true)
        .build();

    page
}


fn row_version(version: usize) -> ActionRow {
    let row = ActionRow::builder()
        .title("January 1 • 2027 • 14:32")
        .subtitle("“This is a commit message”")
        .build();

    let avatar = Avatar::builder()
        .text(&version.to_string())
        .size(24)
        .build();

    let label = Label::builder()
        .label(&version.to_string())
        .css_classes(["numeric"])
        .max_width_chars(128)
        .justify(Justification::Center)
        .ellipsize(EllipsizeMode::End)
        .width_request(32) // TODO: base on digits string length
        .build();

    row.add_suffix(&menu_button_new());
    row.add_prefix(&avatar);
    row.add_prefix(&label);
    row
}


pub fn menu_button_new() -> MenuButton {
    let button = MenuButton::new();
    button.set_icon_name("view-more-symbolic");
    button.add_css_class("flat");
    button.set_vexpand(false);
    button.set_valign(Align::Center);


    let menu = Menu::new();
    menu.append(Some("View"), Some("app.versions"));
    menu.append(Some("Restore…"), Some("app.versions"));

    let popover = PopoverMenu::from_model(Some(&menu));

    button.set_popover(Some(&popover));
    button
}
