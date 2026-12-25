//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use gio::Menu;

use gtk4::{
    Align,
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
    let list = ListBox::builder()
        .css_classes(["boxed-list"])
        .build();

    for n in (1..=256).rev() {
        list.append(&row_version(n));
    }

    StatusPage::builder()
        .child(&list)
        .description("4 authors  •  16 versions")
        .icon_name("text-x-generic")
        .title("README.md")
        .tooltip_text("gnome-design/README.md")
        .build()
}


fn row_version(version: usize) -> ActionRow {
    let row = ActionRow::builder()
        .subtitle("“This is a long commit message”")
        .subtitle_lines(1)
        .title("January 1 • 2027 • 14:32") // TODO: hide year if current year
        .title_lines(1)
        .tooltip_text("“This is as long commit message”")
        .build();

    let version = Label::builder()
        .css_classes(["numeric"])
        .label(&version.to_string())
        .width_request(32) // TODO: base on digits string length
        .build();

    let avatar = Avatar::builder()
        .margin_start(4)
        .show_initials(true)
        .size(28)
        .text("Hylke Bons")
        .tooltip_text("Hylke Bons • hello@planetpeanut.studio")
        .build();

    let menu = Menu::new();
    menu.append(Some("Restore"), Some("app.versions"));

    let button = MenuButton::builder()
        .css_classes(["flat"])
        .icon_name("view-more-symbolic")
        .popover(&PopoverMenu::from_model(Some(&menu)))
        .valign(Align::Center)
        .build();

    row.add_prefix(&avatar);
    row.add_prefix(&version);
    row.add_suffix(&button);
    row.set_activatable_widget(Some(&button));
    row
}
