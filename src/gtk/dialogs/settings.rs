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
    Adjustment,
    Align,
    Button,
    Switch,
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

// use super::avatar;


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
    page2.add(&group_sign_commits(settings));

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



fn group_sign_commits(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::builder()
        // .title("Sync")
        .build();

    group.add(&row_sign_commits(settings));
    group
}


fn row_sign_commits(settings: &Settings) -> SwitchRow {
    let switch = SwitchRow::builder()
        .title("Sign Commits")
        .subtitle("Let others verify you are the author")
        .active(true)
        .build();

    switch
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

    let row_lfs = row_lfs(settings);
    group.add(&row_lfs);
    group.add(&row_lfs_threshold(settings, &row_lfs));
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
        &row_fingerprint(
            &"SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU",
            Some("Fingerprint (ED25519)"),
            true,
        )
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


fn row_lfs(_settings: &Settings) -> ExpanderRow {
    let switch = Switch::builder()
        .valign(Align::Center)
        .vexpand(false)
        .active(true)
        .build();

    let row = ExpanderRow::builder()
        .title("Large File Storage")
        .subtitle("Track files using Git LFS")
        .build();

    row.add_suffix(&switch);
    row
}


fn row_lfs_threshold(_settings: &Settings, parent: &ExpanderRow) -> SpinRow {
    let adjustment = Adjustment::builder()
        .step_increment(1.0)
        .value(1.0)
        .build();

    let spin = SpinRow::builder()
        .title("Size Threshold")
        .subtitle("Track files larger than this using LFS")
        .adjustment(&adjustment)
        .numeric(true)
        .digits(2)
        // .value(1.0)
        .build();

    spin.set_range(0.0, 32.0);
    // let unit = Label::new(Some("MB"));
    // unit.add_css_class("dimmed");

    // spin.add_suffix(&unit);
    parent.add_row(&spin);
    spin
}


fn row_deactivate(_settings: &Settings) -> ButtonRow {
    let row = ButtonRow::builder()
        .title("Deactivate Sync")
        .build();

    row.add_css_class("destructive-action");
    row
}



use super::preferences::{
    K_AUTHOR_NAME,
    K_AUTHOR_EMAIL,
    K_AUTHOR_AVATAR,
};

fn row_author(settings: &Settings) -> ActionRow {
    let name = settings.string(K_AUTHOR_NAME).to_string();
    let email = settings.string(K_AUTHOR_EMAIL).to_string();

    let row = ActionRow::builder()
        .title(&name)
        .subtitle(&email)
        .build();


    let avatar = Avatar::builder()
        .valign(Align::Center)
        .vexpand(false)
        .text(&name)
        .show_initials(true)
        .size(32)
        .css_classes(["flat"])
        .build();

    let file = File::for_uri(
        &settings.string(K_AUTHOR_AVATAR)
    );

    match Texture::from_file(&file) {
        Ok(texture) => avatar.set_custom_image(Some(&texture)),
        Err(e) => {
            avatar.set_custom_image(None::<Texture>.as_ref());
            eprintln!("Could not load avatar image: {e}")
        },
    };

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
        .title("New Identity")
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
        &row_fingerprint(&"SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU", None, false)
    );

    row
}


fn row_fingerprint(fingerprint: &str, title: Option<&str>, icon: bool) -> ActionRow {
    let row = ActionRow::builder()
        .title(title.unwrap_or("Fingerprint: ED25519"))
        .subtitle(fingerprint)
        // .subtitle_selectable(true)
        .build();

    if icon {
        let icon = Button::builder()
            .icon_name("dialog-password")
            .valign(Align::Center)
            .vexpand(false)
            .css_classes(["flat"])
            .build();

        row.add_prefix(&icon);
    }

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

    let badge = ButtonContent::builder()
        .icon_name("object-select-symbolic")
        .label("Copied to github.com")
        .build();

    let badge = Button::builder()
        .css_classes(["success"])
        .valign(Align::Center)
        .vexpand(false)
        .child(&badge)
        .build();



    let icon = Button::builder()
        .icon_name("dialog-password")
        .valign(Align::Center)
        .vexpand(false)
        // .tooltip_text("Change Local Folder…")
        .css_classes(["flat"])
        .build();

    row.add_prefix(&icon);
    row.add_suffix(&badge);

    row.add_row(
        &row_fingerprint(&"SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU", None, false)
    );

    row
}
