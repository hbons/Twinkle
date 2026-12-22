//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


pub mod lib;

pub mod actions {
    pub mod prelude;
    pub mod app_about;
    pub mod app_setup;
    pub mod app_preferences;
    pub mod app_settings;
}

pub mod dialogs {
    pub mod about;
    pub mod avatar;
    pub mod settings;
    pub mod setup;
    pub mod preferences;
}

pub mod pages;

pub mod widgets {
    pub mod sidebar;
}

pub mod windows {
    pub mod main;
}
