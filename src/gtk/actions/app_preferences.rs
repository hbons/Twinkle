//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use gio::{ Settings, SimpleAction };
use gtk4::prelude::*;
use libadwaita::Application;

use crate::gtk::dialogs::preferences::show_preferences_dialog;


pub fn preferences_action(app: &Application) -> SimpleAction {
    app.set_accels_for_action("app.preferences", &["<Primary>comma"]);

    let action = SimpleAction::new("preferences", None);
    let app = app.clone();

    action.connect_activate(move |_, _| {
        let Some(active_window) = app.active_window() else {
            return;
        };

        let settings = Settings::new("studio.planetpeanut.SparkleShare"); // TODO
        show_preferences_dialog(&active_window, &settings);
    });

    action
}
