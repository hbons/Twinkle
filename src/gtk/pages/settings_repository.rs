//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use gio::Settings;

use gtk4::{
    Adjustment,
    Align,
    Button,
    Image,
    Label,
    LevelBar,
    ListBox,
    Orientation,
    Switch,
};

use libadwaita::prelude::*;
use libadwaita::{
    ActionRow,
    ButtonContent,
    ButtonRow,
    EntryRow,
    ExpanderRow,
    PreferencesGroup,
    PreferencesPage,
    SpinRow,
};


pub fn page(settings: &Settings) -> PreferencesPage {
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
    page
}


pub fn group_sync(settings: &Settings) -> PreferencesGroup {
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


fn group_deactivate(settings: &Settings) -> PreferencesGroup {
    let group = PreferencesGroup::new();
    group.add(&row_deactivate(settings));
    group
}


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
    let list = ListBox::builder()
        .css_classes(["boxed-list"])
        .build();

    let title = Label::builder()
        .label("Usage")
        .halign(Align::Start)
        .css_classes(["heading"])
        .build();

    let subtitle = Label::builder()
        .label("80% of 2,048 MB")
        .halign(Align::End)
        .hexpand(true)
        .css_classes(["dimmed", "numeric"])
        .focusable(true)
        .sensitive(true)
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

    let horizontal = gtk4::Box::new(Orientation::Horizontal, 4);
    horizontal.append(&title);
    horizontal.append(&subtitle);
    horizontal.append(&button);

    let vertical = gtk4::Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(2)
        .margin_top(8)
        .margin_start(24)
        .margin_end(24)
        .margin_bottom(8)
        .build();

    vertical.append(&horizontal);
    vertical.append(&bar);

    list.append(&vertical);
    list
}


fn row_lfs(_settings: &Settings) -> ExpanderRow {
    let switch = Switch::builder()
        .active(true)
        .valign(Align::Center)
        .build();

    let row = ExpanderRow::builder()
        .expanded(false) // TODO: only expand by default if not default value
        .title("Large File Storage")
        .subtitle("Use Git LFS to track large files")
        .build();

    switch.bind_property("active", &row, "expanded").build();

    row.add_suffix(&switch);
    row
}


fn row_push(_settings: &Settings) -> ExpanderRow {
    let switch = Switch::builder()
        .active(true)
        .valign(Align::Center)
        .build();

    let row = ExpanderRow::builder()
        .expanded(false) // TODO: only expand by default if not default value
        .title("Push Notifications")
        .subtitle("Skip interval polling and sync immediately")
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


fn image(icon_name: &str) -> Image {
    Image::builder()
        .icon_name(icon_name)
        .margin_start(12)
        .margin_end(4)
        .build()
}


fn row_fingerprint( // TODO: dedupe in _repository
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
