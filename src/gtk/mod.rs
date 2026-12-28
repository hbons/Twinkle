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
    pub mod app_versions;
}

pub mod dialogs {
    pub mod about;
    pub mod avatar;
    pub mod settings;
    pub mod setup;
    pub mod preferences;
    pub mod versions;
}

pub mod pages {
    pub mod folder_missing;
    pub mod folder_sync;
    pub mod folder_sync_error;
    pub mod preferences;
    pub mod settings_repository;
    pub mod settings_author;
    pub mod setup;
    pub mod welcome;
    pub mod versions;
}

pub mod widgets {
    pub mod factories {
        pub mod avatar;
        pub mod icon;
        pub mod label;
        pub mod menu;
    }
    pub mod content;
    pub mod item;
    pub mod menu_file;
    pub mod menu_folder;
    pub mod menu_main;
    pub mod menu_sync;
    pub mod sidebar;
}

pub mod windows {
    pub mod main;
}
