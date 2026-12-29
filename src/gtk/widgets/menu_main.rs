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
    let menu = Menu::new();
    menu.append(Some("Preferences"), Some("app.preferences"));
    // menu.append(Some("Keyboard Shortcuts"), Some("app.shortcuts"));
    menu.append(Some("About SparkleShare"), Some("app.about"));

    let button = MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .popover(&PopoverMenu::from_model(Some(&menu)))
        .tooltip_text("Main Menu")
        .build();

    let action = SimpleAction::new("open-menu", None);
    let button_clone = button.clone();

    action.connect_activate(move |_, _| {
        button_clone.activate();
    });

    app.add_action(&action);
    app.set_accels_for_action("app.open-menu", &["F10"]);

    button
}
