//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use gio::{
    File,
    Settings,
};

use gtk4::{
    gdk::Texture,
    gdk::BUTTON_PRIMARY,
    gdk::BUTTON_SECONDARY,
    Adjustment,
    Align,
    Button,
    GestureClick,
    Label,
    ListBox,
    Orientation,
    Window,
};

use libadwaita::prelude::*;
use libadwaita::{
    ActionRow,
    Avatar,
    ButtonRow,
    EntryRow,
    PreferencesDialog,
    PreferencesGroup,
    PreferencesPage,
    SpinRow,
    SwitchRow,
};

use super::avatar;


pub const K_AUTHOR_AVATAR: &str = "author-avatar";
pub const K_AUTHOR_NAME: &str = "author-name";
pub const K_AUTHOR_EMAIL: &str = "author-email";
pub const K_POLLING_INTERVAL: &str = "polling-interval";
pub const K_SYNC_IN_BACKGROUND: &str = "sync-in-background";
pub const K_SYNC_ON_STARTUP: &str = "sync-on-startup";

pub const AVATAR_SPACING: i32 = 24;


pub fn show_settings_dialog(parent: &Window, settings: &Settings) {
    let page = PreferencesPage::builder()
        .title("Repository")
        .icon_name("org.gnome.Settings-system-symbolic")
        .build();

    // page.add(&group_author(parent, settings));
    page.add(&group_sync(settings));
    page.add(&group_lfs(settings));
    page.add(&group_deactivate(settings));
    // page.add(&group_polling_interval(settings));

    let preferences = PreferencesDialog::new();
    preferences.add(&page);
    preferences.present(Some(parent));
}


fn group_sync(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::builder()
        // .title("Sync")
        .build();

    group.add(&row_url(settings));
    group.add(&row_folder(settings));
    group
}


fn group_deactivate(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::builder()
        // .title("Sync")
        .build();

    group.add(&row_deactivate(settings));
    group
}




fn group_polling_interval(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::new();

    group.add(&row_polling_interval(settings));
    group
}


fn group_lfs(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::new();

    group.add(&row_lfs(settings));
    group.add(&row_lfs_threshold(settings));
    group
}


fn row_url(settings: &Settings) -> ActionRow {
    let row = ActionRow::builder()
        .title("Remote Repository")
        .subtitle("git@github.com:hbons/Project")
        // .sensitive(false)
        .build();

    let folder_button = Button::builder()
        .icon_name("folder-symbolic")
        .valign(Align::Center)
        .vexpand(false)
        // .tooltip_text("Change Local Folder…")
        .css_classes(["flat"])
        .build();

    row.add_prefix(&folder_button);
    row.add_css_class("property");
    row
}


fn row_folder(settings: &Settings) -> ActionRow {
    let row = ActionRow::builder()
        .title("Local Folder")
        .subtitle("~/Projects/SparkleShare/Project")
        // .sensitive(false)
        .build();

    let folder_button = Button::builder()
        .icon_name("folder-symbolic")
        .valign(Align::Center)
        .vexpand(false)
        // .tooltip_text("Change Local Folder…")
        .css_classes(["flat"])
        .build();

    row.add_prefix(&folder_button);
    row.add_css_class("property");
    row
}


fn row_lfs(settings: &Settings) -> SwitchRow {
    let switch = SwitchRow::builder()
        .title("Large File Storage")
        .subtitle("Track files using Git LFS")
        .active(true)
        .build();

    // settings.bind(
    //     K_SYNC_IN_BACKGROUND,
    //     &switch,
    //     "active"
    // ).build();

    switch
}


fn row_lfs_threshold(settings: &Settings) -> SpinRow {
    let adjustment = Adjustment::builder()
        .lower(0.1)
        .upper(128.0)
        .step_increment(0.1)
        .value(3.0)
        .build();

    let spin = SpinRow::builder()
        .title("Size Threshold")
        .subtitle("Track files larger than this using LFS")
        .adjustment(&adjustment)
        .build();

    // settings.bind(
    //     K_POLLING_INTERVAL,
    //     &spin,
    //     "value"
    // ).build();

    // let unit = Label::new(Some("MB"));
    // unit.add_css_class("dimmed");

    // spin.add_suffix(&unit);
    spin
}


fn row_deactivate(settings: &Settings) -> ButtonRow {
    let row = ButtonRow::builder()
        .title("Deactivate Sync")
        // .css_classes([])
        // .subtitle("Keep syncing after closing the app")
        // .active(true)
        .build();

    row.add_css_class("destructive-action");

    // settings.bind(
    //     K_SYNC_IN_BACKGROUND,
    //     &switch,
    //     "active"
    // ).build();

    row
}


fn row_sync_in_background(settings: &Settings) -> SwitchRow {
    let switch = SwitchRow::builder()
        .title("Sync in Background")
        .subtitle("Keep syncing after closing the app")
        .build();

    settings.bind(
        K_SYNC_IN_BACKGROUND,
        &switch,
        "active"
    ).build();

    switch
}


fn row_sync_on_startup(settings: &Settings) -> SwitchRow {
    let switch = SwitchRow::builder()
        .title("Sync on Startup")
        .subtitle("On startup run the app in the background")
        .build();

    settings.bind(
        K_SYNC_ON_STARTUP,
        &switch,
        "active"
    ).build();

    switch
}


fn row_polling_interval(settings: &Settings) -> SpinRow {
    let adjustment = Adjustment::builder()
        .lower(30.0)
        .upper(3600.0)
        .step_increment(10.0)
        .build();

    let spin = SpinRow::builder()
        .title("Polling Interval")
        .subtitle("How often to check for remote changes")
        .adjustment(&adjustment)
        .build();

    settings.bind(
        K_POLLING_INTERVAL,
        &spin,
        "value"
    ).build();

    let unit = Label::new(Some("sec."));
    unit.add_css_class("dimmed");

    spin.add_suffix(&unit);
    spin
}
