//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


pub mod controllers {
    pub mod history;
    pub mod main;
    pub mod settings;
    pub mod setup;
}

pub mod models {
    pub mod file;
    pub mod file_version;
    pub mod folder;
    pub mod state;
}
