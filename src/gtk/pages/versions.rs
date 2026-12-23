//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use gtk4::{
    pango::EllipsizeMode,
    Align,
    Button,
    Justification,
    Label,
};

use libadwaita::prelude::*;
use libadwaita::{
    ActionRow,
    ButtonContent,
    Clamp,
    EntryRow,
    // NavigationPage,
    PreferencesGroup,
    StatusPage,
};



pub fn page() -> StatusPage {
    let group_cancel = PreferencesGroup::new();
    // group.set_hexpand(true);
    // group.set_separate_rows(true);
    // group.add(&row_local_folder());
    // group.add(&row_local_folder());
    // group_cancel.add(&row_cancel());

    // let settings = Settings::new("studio.planetpeanut.SparkleShare");
    // let group = settings_repository::group_sync(&settings);

    // let page = PreferencesPage::new(); // TODO: remove
    // page.add(&group);
    // page.add(&group_cancel);

    let clamp = Clamp::new();
    clamp.set_maximum_size(480);
    // clamp.set_child(Some(&page));

    let page = StatusPage::builder()
        // .icon_name("dialog-warning-symbolic") // TODO: Custom folder icon with "?"
        .icon_name("text-x-generic")
        .title("README.md")

        .description("2 authors  •  4 versions")
        .child(&clamp)
        .hexpand(false) // TODO: Still needed?
        .vexpand(true)
        // .width_request(300)
        // .height_request(480)
        .build();

    page
    // NavigationPage::new(&page, "Versions")
}
