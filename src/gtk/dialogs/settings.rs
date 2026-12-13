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
    ButtonContent,
    ButtonRow,
    EntryRow,
    PreferencesDialog,
    PreferencesGroup,
    PreferencesPage,
    SpinRow,
    SwitchRow,
};

// use super::avatar;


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
        .icon_name("network-server")
        .build();

    // page.add(&group_author(parent, settings));
    page.add(&group_sync(settings));
    page.add(&group_lfs(settings));
    page.add(&group_deactivate(settings));
    // page.add(&group_polling_interval(settings));


    let page2 = PreferencesPage::builder()
        .title("Author")
        .icon_name("face-smile")
        .build();

    page2.add(&group_author(settings));
    // page2.add(&group_host_key(settings));
    page2.add(&group_keys(settings));

    let preferences = PreferencesDialog::new();
    preferences.add(&page);
    preferences.add(&page2);
    preferences.present(Some(parent));
}


fn group_sync(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::builder()
        // .title("Sync")
        .build();

    group.add(&row_address(settings));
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


fn group_author(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::builder()
        // .title("Sync")
        .build();

    group.add(&row_author(settings)); // TODO: user preferences including avatar
    // group.add(&row_author(settings));
    group.add(&row_author_add(settings));
    group
}


fn group_host_key(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::builder()
        .build();

    group.add(&row_host_key(settings));
    // group.add(&row_public_key(settings));
    // group.add(&row_private_key(settings));
    group
}

fn group_keys(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::builder()
        .title("SSH Keys (ED25519)")
        // .title("SSH Keys")
        .build();


    // group.add(&row_host_key(settings));
    group.add(&row_public_key(settings));
    group.add(&row_private_key(settings));
    group
}


fn row_host_key(settings: &Settings) -> ActionRow {
    let row = ActionRow::builder()
        .title("Host Key")
        .subtitle("SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU")
        // .sensitive(false)
        .build();


    let pill = Button::builder()
        .label("Trusted")
        .css_classes(["pill", "success", "caption-heading"])
        .valign(Align::Center)
        .vexpand(false)
        .build();

    let content = ButtonContent::builder()
        .icon_name("edit-copy")
        .label("Copy")
        .tooltip_text("Copy to Clipboard")
        .build();

    let button = Button::builder()
        .css_classes(["flat"])
        .child(&content)
        .build();

    row.add_suffix(&pill);

    // row.add_css_class("property");
    row
}


fn row_private_key(settings: &Settings) -> ActionRow {
    let row = ActionRow::builder()
        .title("Private Key")
        // .subtitle("Stored in Secrets")
        .build();


    let pill = Button::builder()
        .label("Stored in Secrets")
        .css_classes(["pill", "success", "caption-heading"])
        .valign(Align::Center)
        .vexpand(false)
        .build();
    let button = Button::builder()
        .icon_name("dialog-password")
        .valign(Align::Center)
        .vexpand(false)
        // .tooltip_text("Change Local Folder…")
        .css_classes(["flat"])
        .build();

    row.add_prefix(&button);
    row.add_suffix(&pill);
    row
}


fn row_public_key(settings: &Settings) -> ActionRow {
    let row = ActionRow::builder()
        .title("Public Key")
        .subtitle("SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU")
        .build();

    let content = ButtonContent::builder()
        .icon_name("edit-copy")
        .label("Copy")
        .tooltip_text("Copy to Clipboard")
        .build();

    let button = Button::builder()
        .valign(Align::Center)
        .css_classes(["flat"])
        .vexpand(false)
        .child(&content)
        .build();

    // row.add_suffix(&button);


    let pill = Button::builder()
        .label("Added to github.com")
        .css_classes(["pill", "success", "caption-heading"])
        .valign(Align::Center)
        .vexpand(false)
        .build();

    row.add_suffix(&pill);
    let button = Button::builder()
        .icon_name("dialog-password")
        .valign(Align::Center)
        .vexpand(false)
        // .tooltip_text("Change Local Folder…")
        .css_classes(["flat"])
        .build();

    row.add_prefix(&button);
    // row.add_css_class("property");
    row
}


fn group_lfs(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::new();

    group.add(&row_lfs(settings));
    group.add(&row_lfs_threshold(settings));
    group
}


fn row_address(settings: &Settings) -> ActionRow {
    let row = ActionRow::builder()
        .title("Remote Address")
        .subtitle("git@github.com:hbons/Project")
        // .sensitive(false)
        .build();

    let button = Button::builder()
        .icon_name("network-server")
        .valign(Align::Center)
        .vexpand(false)
        // .tooltip_text("Change Local Folder…")
        .css_classes(["flat"])
        .build();

    row.add_prefix(&button);
    row.add_css_class("property");
    row
}


fn row_folder(settings: &Settings) -> ActionRow {
    let row = ActionRow::builder()
        .title("Local Folder")
        .subtitle("~/Projects/SparkleShare/Project")
        // .sensitive(false)
        .build();

    let button = Button::builder()
        .icon_name("folder-symbolic")
        .valign(Align::Center)
        .vexpand(false)
        // .tooltip_text("Change Local Folder…")
        .css_classes(["flat"])
        .build();

    row.add_prefix(&button);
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



fn row_author(settings: &Settings) -> ActionRow {
    let row = ActionRow::builder()
        .title("Hylke Bons")
        .subtitle("hello@planetpeanut.studio")
        // .sensitive(false)
        .build();

    let avatar = Avatar::builder()
        // .icon_name("folder-symbolic")
        .valign(Align::Center)
        .vexpand(false)
        .size(32)

        // .tooltip_text("Change Local Folder…")
        .css_classes(["flat"])
        .build();

    let label = Label::builder()
        .label("From Preferences")
        .build();

    row.add_prefix(&avatar);
    row.add_suffix(&label);
    // row.add_css_class("property");
    row
}


fn row_author_add(settings: &Settings) -> ButtonRow {
    let row = ButtonRow::builder()
        .start_icon_name("list-add")
        .title("New Identity…")
        // .css_classes(["flat"])
        // .subtitle("Keep syncing after closing the app")
        // .active(true)
        .build();

    row.add_css_class("flat");



    // settings.bind(
    //     K_SYNC_IN_BACKGROUND,
    //     &switch,
    //     "active"
    // ).build();

    row
}
