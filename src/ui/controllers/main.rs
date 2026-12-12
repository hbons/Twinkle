//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use crate::ui::controllers::setup::SetupController;
use crate::ui::models::folder::FolderModel;


pub struct MainController {
    pub folders: Vec<FolderModel>,

    pub setup_controller: SetupController,
}


impl MainController {
    // TODO: Fill the model here
}
