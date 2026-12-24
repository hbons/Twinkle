//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use gio::Settings;

use gtk4::prelude::*;
use gtk4::{
    Align,
    Button,
    Orientation,
};

use libadwaita::prelude::*;
use libadwaita::{
    ActionRow,
    ButtonContent,
    ButtonRow,
    Clamp,
    NavigationPage,
    PreferencesGroup,
    PreferencesPage,
    StatusPage,
};

use crate::gtk::pages::settings_repository;


pub fn page() -> NavigationPage {
    let group_cancel = PreferencesGroup::new();
    // group.set_hexpand(true);
    // group.set_separate_rows(true);
    // group.add(&row_local_folder());
    // group.add(&row_local_folder());
    group_cancel.add(&row_cancel());

    let settings = Settings::new("studio.planetpeanut.SparkleShare");
    let group = settings_repository::group_sync(&settings);

    let page = PreferencesPage::new(); // TODO: remove
    page.add(&group);
    page.add(&group_cancel);

    let clamp = Clamp::new();
    clamp.set_maximum_size(480);
    clamp.set_child(Some(&page));

    let page = StatusPage::builder()
        // .icon_name("dialog-warning-symbolic") // TODO: Custom folder icon with "?"
        .icon_name("dialog-error-symbolic")
        .title("Sync Error")

        .description("There was a problem syncing the repository.")
        .child(&clamp)
        .hexpand(false) // TODO: Still needed?
        .vexpand(true)
        .build();

    // TODO: wrap in toolbarview+headerbar?

    NavigationPage::new(&page, "SparkleShare")
}


fn row_cancel() -> ButtonRow {
    let row = ButtonRow::builder()
        .title("Cancel")
        .build();

    row.add_css_class("destructive-action");
    row
}
