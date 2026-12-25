//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use gio::Menu;

use gtk4::{
    MenuButton,
    PopoverMenu,
};


pub fn new() -> MenuButton {
    let menu_open = Menu::new();
    menu_open.append(Some("Open"), None);
    menu_open.append(Some("Open Folder"), None);

    let menu_versions = Menu::new();
    menu_versions.append(Some("Version History"), Some("app.versions"));

    let menu = Menu::new();
    menu.append_section(None, &menu_open);
    menu.append_section(None, &menu_versions);

    MenuButton::builder()
        .icon_name("view-more-symbolic")
        .popover(&PopoverMenu::from_model(Some(&menu)))
        .build()
}
