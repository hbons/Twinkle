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
    Image,
    Label,
    LevelBar,
    ListBox,
    Orientation,
    Switch,
    Window,
};

use libadwaita::prelude::*;
use libadwaita::{
    ActionRow,
    Avatar,
    ButtonContent,
    ButtonRow,
    EntryRow,
    ExpanderRow,
    PreferencesDialog,
    PreferencesGroup,
    PreferencesPage,
    SpinRow,
    SwitchRow,
};

use super::preferences::{
    K_AUTHOR_NAME,
    K_AUTHOR_EMAIL,
    K_AUTHOR_AVATAR,
};



pub fn show_settings_dialog(parent: &Window, settings: &Settings) {
    let page = PreferencesPage::builder()
        .title("Repository")
        .icon_name("network-server-symbolic")
        // .icon_name("cloud-symbolic")
        .build();

    page.add(&group_sync(settings));
    page.add(&group_usage(settings));
    page.add(&group_lfs(settings));
    // page.add(&group_push(settings));
    page.add(&group_deactivate(settings));


    let page2 = PreferencesPage::builder()
        .title("Author")
        .icon_name("face-smile-symbolic")
        // .icon_name("emote-smile-symbolic")
        .build();

    page2.add(&group_author(settings));
    page2.add(&group_keys(settings));
    page2.add(&group_sign_commits(settings));

    let preferences = PreferencesDialog::new();
    preferences.add(&page);
    preferences.add(&page2);
    preferences.present(Some(parent));
}


fn group_sync(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::new();
    group.add(&row_address(settings));
    group.add(&row_folder(settings));
    group
}


fn group_usage(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::new();
    group.add(&row_usage(settings));
    group
}


fn group_deactivate(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::new();
    group.add(&row_deactivate(settings));
    group
}


fn group_lfs(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::new();

    let row_lfs = row_lfs(settings);
    group.add(&row_lfs);
    group.add(&row_lfs_threshold(settings, &row_lfs));

    let row_push = row_push(settings);
    group.add(&row_push);
    group.add(&row_push_url(settings, &row_push));

    group
}


// fn group_push(settings: &Settings) -> PreferencesGroup {
//     let group = PreferencesGroup::new();
//
//     let row_push = row_push(settings);
//     group.add(&row_push);
//     group.add(&row_push_url(settings, &row_push));
//     group
// }



fn row_address(_settings: &Settings) -> ExpanderRow {
    let row = ExpanderRow::builder()
        .title("Remote Address")
        .subtitle("git@github.com:hbons/Project")
        .build();

    row.add_prefix(&image("network-server-symbolic"));

    row.add_row(
        &row_fingerprint(
            &"SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU",
            Some("Host Key Fingerprint"),
        )
    );

    row.add_css_class("property");
    row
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


fn group_keys(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::builder()
        .title("SSH Keys")
        .build();

    group.add(&row_public_key(settings));
    group.add(&row_private_key(settings));
    group
}


fn group_sign_commits(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::new();
    group.add(&row_sign_commits(settings));
    group
}



fn row_folder(_settings: &Settings) -> ActionRow {
    let row = ActionRow::builder()
        .title("Local Folder")
        .subtitle("~/Projects/SparkleShare/Project")
        .build();

    row.add_prefix(&image("folder-symbolic"));
    row.add_css_class("property");
    row
}


fn row_usage(_settings: &Settings) -> ListBox {
    let list = ListBox::new();
    list.add_css_class("boxed-list");

    let bx = gtk4::Box::new(Orientation::Vertical, 2);
    bx.set_margin_top(8);
    bx.set_margin_start(24);
    bx.set_margin_end(24);
    bx.set_margin_bottom(8);

    let layout = gtk4::Box::new(Orientation::Horizontal, 4);
    layout.set_hexpand(true);


    let label = Label::builder()
        .label("Usage")
        .halign(Align::Start)
        .css_classes(["heading"])
        .build();

    let label2 = Label::builder()
        .label("80% of 2,048 MB")
        .halign(Align::End)
        .hexpand(true)
        .css_classes(["dimmed", "numeric"])
        .build();

    let button = ButtonContent::builder()
        .icon_name("emblem-important")
        .tooltip_text("Usage Info")
        .build();

    let button = Button::builder()
        .valign(Align::Center)
        .vexpand(false)
        .child(&button)
        .css_classes(["flat", "warning"])
        .build();

    let bar = LevelBar::builder()
        .min_value(0.0)
        .max_value(2000.0)
        .value(1600.0)
        .margin_bottom(12)
        .build();

    bar.add_css_class("warning");

    layout.append(&label);
    layout.append(&label2);
    layout.append(&button);

    bx.append(&layout);
    bx.append(&bar);

    list.append(&bx);
    list
}


fn row_lfs(_settings: &Settings) -> ExpanderRow {
    let switch = Switch::builder()
        .valign(Align::Center)
        .vexpand(false)
        .active(true)
        .build();

    let row = ExpanderRow::builder()
        .title("Large File Storage")
        .subtitle("Use Git LFS to track large files")
        .expanded(false) // TODO: only expand by default if not default value
        .build();

    switch.bind_property("active", &row, "expanded").build();

    row.add_suffix(&switch);
    row
}


fn row_push(_settings: &Settings) -> ExpanderRow {
    let switch = Switch::builder()
        .valign(Align::Center)
        .vexpand(false)
        .active(true)
        .build();

    let row = ExpanderRow::builder()
        .title("Push Notifications")
        .subtitle("Skip interval polling and sync immediately")
        .expanded(false) // TODO: only expand by default if not default value
        .build();

    let image = image("folder-symbolic");
    image.set_margin_end(12);
    image.add_css_class("accent"); // TODO

    switch.bind_property("active", &row, "expanded").build();

    row.add_suffix(&switch);
    row.add_suffix(&image);
    row
}


fn row_push_url(_settings: &Settings, parent: &ExpanderRow) -> EntryRow {
    let row = EntryRow::builder()
        .title("Service Address")
        .text("wss://push.sparkleshare.org")
        .build();

    parent.add_row(&row);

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

    parent.add_row(&spin);

    spin.set_range(0.0, 32.0);
    spin
}


fn row_deactivate(_settings: &Settings) -> ButtonRow {
    let row = ButtonRow::builder()
        .title("Deactivate Sync")
        .build();

    row.add_css_class("destructive-action");
    row
}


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
    ButtonRow::builder()
        .start_icon_name("list-add")
        .title("New Author")
        .build()
}


fn row_private_key(_settings: &Settings) -> ExpanderRow {
    let row = ExpanderRow::builder()
        .title("Private Key")
        .subtitle("Keep it secret, keep it safe")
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

    row.add_prefix(&image("dialog-password"));
    row.add_suffix(&button);

    row.add_row(
        &row_fingerprint(
            &"SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU",
            None,
        )
    );

    row
}


fn row_public_key(_settings: &Settings) -> ExpanderRow {
    let row = ExpanderRow::builder()
        .title("Public Key")
        .subtitle("Copy this key to the host")
        .build();

    let button = ButtonContent::builder()
        .icon_name("edit-copy")
        .label("Copy")
        .tooltip_text("Copy to Clipboard")
        .build();

    let button = Button::builder()
        .valign(Align::Center)
        .vexpand(false)
        .child(&button)
        .build();

    let badge = ButtonContent::builder()
        .icon_name("object-select-symbolic")
        .label("Copied to github.com")
        .build();

    let _badge = Button::builder()
        .css_classes(["success"])
        .valign(Align::Center)
        .vexpand(false)
        .child(&badge)
        .build();

    row.add_prefix(&image("dialog-password"));
    row.add_suffix(&button);
    // row.add_suffix(&badge);

    row.add_row(
        &row_fingerprint(&"SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU", None)
    );

    row
}


fn row_fingerprint(
    fingerprint: &str,
    title: Option<&str>,
) -> ActionRow {
    let row = ActionRow::builder()
        .title(title.unwrap_or("Fingerprint"))
        .subtitle(fingerprint)
        .build();

    row.add_css_class("monospace");
    row.add_css_class("property");
    row
}


fn row_sign_commits(_settings: &Settings) -> SwitchRow {
    SwitchRow::builder()
        .title("Sign Commits")
        .subtitle("Let others verify you are the author")
        .active(true)
        .build()
}


fn image(icon_name: &str) -> Image {
    Image::builder()
        .icon_name(icon_name)
        .margin_start(12)
        .margin_end(4)
        .build()
}
