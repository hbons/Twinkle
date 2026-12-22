//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use gio::{
    Menu,
    SimpleAction,
};

use gtk4::prelude::*;
use gtk4::{
    MenuButton,
    PopoverMenu,
};

use libadwaita::Application;


pub fn new(app: &Application) -> MenuButton {
    let button = MenuButton::new();
    button.set_icon_name("list-add-symbolic");
    button.set_tooltip_text(Some("Add"));
    button.set_always_show_arrow(true);

    let button_clone = button.clone();

    let action = SimpleAction::new("open-menu", None);

    action.connect_activate(move |_, _| {
        button_clone.activate();
    });

    app.add_action(&action);

    let menu = Menu::new();
    menu.append(Some("_Remote Repository…"), Some("app.setup"));
    menu.append(Some("_Local Folder…"), Some("app.setup"));

    button.set_popover(
        Some(&PopoverMenu::from_model(Some(&menu)))
    );

    button
}
