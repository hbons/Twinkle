//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use gio::{ Settings, SimpleAction };
use gtk4::prelude::*;
use libadwaita::Application;

use crate::gtk::dialogs::settings::show_settings_dialog;


pub fn settings_action(app: &Application) -> SimpleAction {
    app.set_accels_for_action("app.settings", &["<Primary>period"]);

    let action = SimpleAction::new("settings", None);
    let app = app.clone();

    action.connect_activate(move |_, _| {
        let Some(active_window) = app.active_window() else {
            return;
        };

        let settings = Settings::new("studio.planetpeanut.SparkleShare"); // TODO
        show_settings_dialog(&active_window, &settings);
    });

    action
}
