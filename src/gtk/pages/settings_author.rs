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
    Align,
    Button,
    Image,
};

use libadwaita::prelude::*;
use libadwaita::{
    ActionRow,
    Avatar,
    ButtonContent,
    ButtonRow,
    ExpanderRow,
    PreferencesGroup,
    PreferencesPage,
    SwitchRow,
};

use crate::gtk::dialogs::preferences::{
    K_AUTHOR_NAME,
    K_AUTHOR_EMAIL,
    K_AUTHOR_AVATAR,
};


pub fn page(settings: &Settings) -> PreferencesPage {
    let page = PreferencesPage::builder()
        .title("Author")
        .icon_name("face-smile-symbolic")
        // .icon_name("emote-smile-symbolic")
        .build();

    page.add(&group_author(settings));
    page.add(&group_keys(settings));
    page.add(&group_sign_commits(settings));
    page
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
    row.set_activatable_widget(Some(&button));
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
