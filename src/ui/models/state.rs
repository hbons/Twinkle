//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


pub enum StateModel {
    Idle,
    Paused,
    Cloning(u8),
    Syncing(u8),
    Error(String),
    Missing,
}
