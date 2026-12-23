//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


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
    StatusPage,
};


pub fn page() -> NavigationPage {
    let group = PreferencesGroup::new();
    group.set_hexpand(true);
    group.set_separate_rows(true);
    group.add(&row_local_folder());
    group.add(&row_local_folder());
    group.add(&row_cancel());

    let clamp = Clamp::new();
    clamp.set_maximum_size(480);
    clamp.set_child(Some(&group));

    let page = StatusPage::builder()
        // .icon_name("dialog-warning-symbolic") // TODO: Custom folder icon with "?"
        .icon_name("folder-symbolic")
        .title("Syncing…")

        .description("This may take a while depending\non the size of the repository.")
        .child(&clamp)
        .hexpand(false) // TODO: Still needed?
        .vexpand(true)
        .build();

    NavigationPage::new(&page, "SparkleShare")
}


fn row_local_folder() -> ActionRow { // TODO: Move to widgets/?
    let row = ActionRow::builder()
        .title("Local Folder")
        .subtitle("~/Projects/SparkleShare")
        .build();

    let button = ButtonContent::builder()
        .icon_name("folder-symbolic")
        .label("Select")
        .build();

    let button = Button::builder()
        .valign(Align::Center)
        .child(&button)
        .tooltip_text("Change Local Folder…")
        .build();

    row.add_css_class("property");
    row.add_suffix(&button);
    row
}


fn row_cancel() -> ButtonRow {
    let row = ButtonRow::builder()
        .title("Cancel")
        .build();

    row.add_css_class("destructive-action");
    row
}
