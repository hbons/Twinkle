//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use gio::{
    // File,
    Settings,
};

use gtk4::{
    // gdk::Texture,
    Adjustment,
    Align,
    Button,
    Window,
};

use libadwaita::prelude::*;
use libadwaita::{
    ActionRow,
    Avatar,
    ButtonContent,
    ButtonRow,
    ExpanderRow,
    PreferencesDialog,
    PreferencesGroup,
    PreferencesPage,
    SpinRow,
    SwitchRow,
};

use crate::ssh::keys::fingerprint;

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


fn group_host_key(_settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::builder()
        .build();

    // group.add(&row_host_key(settings));
    // group.add(&row_public_key(settings));
    // group.add(&row_private_key(settings));
    group
}

fn group_keys(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::builder()
        .title("SSH Keys")
        // .title("SSH Keys")
        .build();

    // group.set_separate_rows(true);

    // group.add(&row_host_key(settings));
    group.add(&row_public_key(settings));
    group.add(&row_private_key(settings));
    group
}


fn group_lfs(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::new();

    group.add(&row_lfs(settings));
    group.add(&row_lfs_threshold(settings));
    group
}


fn row_address(_settings: &Settings) -> ExpanderRow {
    let row = ExpanderRow::builder()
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

    // let button2 = Button::builder()
    //     .icon_name("dialog-password")
    //     .valign(Align::Center)
    //     .vexpand(false)
    //     .tooltip_text("Host Key: SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU")
    //     .css_classes(["flat"])
    //     .build();

    row.add_prefix(&button);
    // row.add_suffix(&button2);

    row.add_row(
        &row_fingerprint(&"SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU", Some("Fingerprint (ED25519)"))
    );

    row.add_css_class("property");
    row
}


fn row_folder(_settings: &Settings) -> ActionRow {
    let row = ActionRow::builder()
        .title("Local Folder")
        .subtitle("~/Projects/SparkleShare/Project")
        // .sensitive(false)
        .build();

    let button = Button::builder()
        .icon_name("folder-symbolic") // TODO: open folder on clicl
        .valign(Align::Center)
        .vexpand(false)
        // .tooltip_text("Change Local Folder…")
        .css_classes(["flat"])
        .build();

    row.add_prefix(&button);
    row.add_css_class("property");
    row
}


fn row_lfs(_settings: &Settings) -> SwitchRow { // TODO: expanderrow
    let switch = SwitchRow::builder()
        .title("Large File Storage")
        .subtitle("Track files using Git LFS")
        .active(true)
        .build();

    switch
}


fn row_lfs_threshold(_settings: &Settings) -> SpinRow {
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

    // let unit = Label::new(Some("MB"));
    // unit.add_css_class("dimmed");

    // spin.add_suffix(&unit);
    spin
}


fn row_deactivate(_settings: &Settings) -> ButtonRow {
    let row = ButtonRow::builder()
        .title("Deactivate Sync")
        .build();

    row.add_css_class("destructive-action");
    row
}


fn row_author(_settings: &Settings) -> ActionRow {
    let row = ActionRow::builder()
        .title("Hylke Bons")
        .subtitle("hello@planetpeanut.studio")
        .build();

    let avatar = Avatar::builder()
        .valign(Align::Center)
        .vexpand(false)
        .size(32)
        .css_classes(["flat"])
        .build();

    let button = Button::builder()
        .label("Preferences")
        .valign(Align::Center)
        .vexpand(false)
        .build();

    row.add_prefix(&avatar);
    row.add_suffix(&button);
    row
}


fn row_author_add(_settings: &Settings) -> ButtonRow {
    let row = ButtonRow::builder()
        .start_icon_name("list-add")
        .title("New Identity…")
        .sensitive(false)
        .build();

    row.add_css_class("flat");
    row
}



fn row_private_key(_settings: &Settings) -> ExpanderRow {
    let row = ExpanderRow::builder()
        .title("Private Key")
        .subtitle("Keep it secret, keep it safe")
        .build();

    let icon = Button::builder()
        .icon_name("dialog-password")
        .valign(Align::Center)
        .vexpand(false)
        .css_classes(["flat"])
        .build();


    let button = ButtonContent::builder()
        .icon_name("object-select-symbolic")
        .label("Stored Securely")
        .build();

    let button = Button::builder()
        .css_classes(["success"])
        .valign(Align::Center)
        .vexpand(false)
        .child(&button)
        .build();

    row.add_suffix(&button);

    row.add_prefix(&icon);


    row.add_row(
        &row_fingerprint(&"SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU", None)
    );

    row
}


fn row_fingerprint(fingerprint: &str, title: Option<&str>) -> ActionRow {
    let row = ActionRow::builder()
        .title(title.unwrap_or("Fingerprint"))
        .subtitle(fingerprint)
        // .subtitle_selectable(true)
        .build();

    row.add_css_class("monospace");
    row.add_css_class("property");
    row
}


fn row_public_key(_settings: &Settings) -> ExpanderRow {
    let row = ExpanderRow::builder() // TODO: make this an expander row
        .title("Public Key")
        .subtitle("Copy this key to the host")
        // .subtitle("SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU")
        .build();

    let content = ButtonContent::builder()
        .icon_name("edit-copy")
        .label("Copy")
        .tooltip_text("Copy to Clipboard")
        .build();

    // let button = Button::builder()
    //     .valign(Align::Center)
    //     .css_classes(["flat"])
    //     .vexpand(false)
    //     .child(&content)
    //     .build();

    let button = ButtonContent::builder()
        .icon_name("object-select-symbolic")
        .label("Copied to github.com")
        .build();

    let button = Button::builder()
        .css_classes(["success"])
        .valign(Align::Center)
        .vexpand(false)
        .child(&button)
        .build();

    row.add_suffix(&button);

    let button = Button::builder()
        .icon_name("dialog-password")
        .valign(Align::Center)
        .vexpand(false)
        // .tooltip_text("Change Local Folder…")
        .css_classes(["flat"])
        .build();

    row.add_prefix(&button);


    row.add_row(
        &row_fingerprint(&"SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU", None)
    );

    row
}
