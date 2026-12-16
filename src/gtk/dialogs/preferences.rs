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
    GestureClick,
    Label,
    ListBox,
    Orientation,
    Window,
};

use libadwaita::prelude::*;
use libadwaita::{
    Avatar,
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


pub fn show_preferences_dialog(parent: &Window, settings: &Settings) {
    let page = PreferencesPage::builder()
        .title("Preferences")
        .icon_name("org.gnome.Settings-system-symbolic")
        .build();

    page.add(&group_author(parent, settings));
    page.add(&group_sync(settings));
    page.add(&group_polling_interval(settings));

    let preferences = PreferencesDialog::new();
    preferences.add(&page);
    preferences.present(Some(parent));
}


fn group_author(parent: &Window, settings: &Settings) -> PreferencesGroup {
    let group_author = PreferencesGroup::builder()
        .title("Author")
        .build();

    let gesture = GestureClick::new();
    gesture.set_button(0); // Any button

    let avatar = avatar(settings);

    let settings_clone = settings.clone();
    let avatar_clone = avatar.clone();
    let window = parent.clone();

    gesture.connect_pressed(move |gesture, _n_clicks, x, y|
        match gesture.current_button() {
            BUTTON_PRIMARY   => avatar::show_dialog(&window, &settings_clone, &avatar_clone),
            BUTTON_SECONDARY => avatar::show_context_menu(gesture, x, y, &settings_clone, &avatar_clone),
            _ => (),
        }
    );

    avatar.add_controller(gesture);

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

    let rows = ListBox::new();
    rows.add_css_class("boxed-list");
    rows.set_valign(Align::Start);
    rows.set_hexpand(true);
    rows.set_vexpand(false);
    rows.append(&row_name(settings));
    rows.append(&row_email(settings));

    let content = gtk4::Box::new(Orientation::Horizontal, AVATAR_SPACING);
    content.append(&avatar);
    content.append(&rows);

    // let button = Button::builder()
    //     .icon_name("info-outline-symbolic")
    //     .css_classes(["flat"])
    //     .build();

    group_author.add(&content);
    // group_author.set_header_suffix(Some(&button));
    group_author
}


fn group_sync(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::builder()
        .title("Sync")
        .build();

    group.add(&row_sync_in_background(settings));
    group.add(&row_sync_on_startup(settings));
    group
}


fn group_polling_interval(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::new();

    group.add(&row_polling_interval(settings));
    group
}


pub fn avatar(settings: &Settings) -> Avatar {
    let name = &settings.string(K_AUTHOR_NAME);
    let avatar = Avatar::new(96, Some(name), true);

    settings.bind(
        K_AUTHOR_NAME,
        &avatar,
        "text"
    ).build();

    avatar.set_cursor_from_name(Some("pointer"));
    avatar
}


fn row_name(settings: &Settings) -> EntryRow {
    let entry = EntryRow::builder()
        .title("Name")
        .enable_emoji_completion(true)
        // TODO: Placeholder: Anonymous
        .build();

    settings.bind(
        K_AUTHOR_NAME,
        &entry,
        "text"
    ).build();

    entry
}


fn row_email(settings: &Settings) -> EntryRow {
    let entry = EntryRow::builder()
        .title("Email")
        .build();

    settings.bind(
        K_AUTHOR_EMAIL,
        &entry,
        "text"
    ).build();

    entry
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
        .subtitle("On startup, run the app in the background")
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
