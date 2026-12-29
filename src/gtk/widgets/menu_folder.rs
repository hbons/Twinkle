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
    let menu_sync = Menu::new();
    menu_sync.append(Some("Sync Now"), None); // TODO: Retry Sync
    menu_sync.append(Some("Pause"), None); // TODO: Unpause/Resume

    let menu_view = Menu::new(); // TODO: Checkmarks
    menu_view.append(Some("Show Ignored Files"), Some("app.show-ignored-files"));
    menu_view.append(Some("Show Deleted Files"), Some("app.show-deleted-files"));
    menu_view.append(Some("Show Hidden Files"),  Some("app.show-hidden-files"));

    let menu_repo = Menu::new();
    menu_repo.append(Some("Repository Settings"), Some("app.settings"));

    let menu = Menu::new();
    menu.append_section(None, &menu_sync);
    menu.append_section(None, &menu_view);
    menu.append_section(None, &menu_repo);

    MenuButton::builder()
        .icon_name("view-more-symbolic")
        .popover(&PopoverMenu::from_model(Some(&menu)))
        .tooltip_text("Folder Menu")
        .build()
}
