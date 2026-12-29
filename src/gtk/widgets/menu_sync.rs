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
    let menu = Menu::new();
    menu.append(Some("_Remote Repository…"), Some("app.setup"));
    menu.append(Some("_Local Folder…"), Some("app.setup"));

    MenuButton::builder()
        .icon_name("list-add-symbolic")
        .popover(&PopoverMenu::from_model(Some(&menu)))
        .tooltip_text("Set Up Sync")
        .build()
}
