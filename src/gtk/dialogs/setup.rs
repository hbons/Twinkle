//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use gtk4::{
    Button,
    CheckButton,
    Orientation,
    Window,
};

use libadwaita::prelude::*;
use libadwaita::{
    ActionRow,
    Dialog,
    EntryRow,
    HeaderBar,
    PreferencesGroup,
    PreferencesPage,
};


pub fn show_setup_dialog(parent: &Window) {
    let dialog = Dialog::builder()
        .title("Sync Remote Repository")
        .width_request(400)

        // .parent(parent)
        .build();


    let header = HeaderBar::new();

    let entry = ActionRow::builder()
        .title("Local Path")
        .subtitle("~/Projects/SparkleShare")
        // TODO: Placeholder: Anonymous
        .build();


    let folder_button = Button::builder()
        .icon_name("folder-symbolic")
        // .label("Copy")
        .build();

    folder_button.set_valign(gtk4::Align::Center);
    folder_button.set_vexpand(false);
    folder_button.add_css_class("flat");

    let entry2 = EntryRow::builder()
        .title("Remote Url")
        .text("ssh://git@github.com/hbons/SparkleShare")

        // TODO: Placeholder: Anonymous
        .build();

    let copy_button = Button::builder()
        .icon_name("edit-copy-symbolic")
        .label("Copy")
        .css_classes(["regular"])
        .build();

    copy_button.set_valign(gtk4::Align::Center);
    copy_button.set_vexpand(false);
    copy_button.add_css_class("flat");

    let paste_button = Button::builder()
        .icon_name("edit-paste-symbolic")
        .build();

    paste_button.set_valign(gtk4::Align::Center);
    paste_button.set_vexpand(false);
    paste_button.add_css_class("flat");

    entry.add_suffix(&folder_button);
    entry2.add_suffix(&paste_button);

    let row = ActionRow::builder()
        .title("Public Key")
        // .subtitle("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIBCpNokIu3OwOogU2O00/99GGKYc84TTo62F1S7kyK7j")
        .subtitle("ssh-ed25519 AAAAC3NzaC1l…")
        // TODO: Placeholder: Anonymous
        .build();

    row.add_suffix(&copy_button);



    let checkbox = CheckButton::builder()
        .label(" Trust github.com")
        // .use_markup(true)
        .margin_end(80)
        .build();

    let trust_row = ActionRow::new();
    trust_row.add_prefix(&checkbox);


    let group = PreferencesGroup::builder()
        // .title("Author")
        .separate_rows(true)
        .build();
//
//     let rows = ListBox::new();
//     rows.add_css_class("boxed-list");
//     rows.set_valign(Align::Start);
//     rows.set_hexpand(true);
//     rows.set_vexpand(false);
    group.add(&entry);
    group.add(&entry2);
    group.add(&trust_row);
    group.add(&row);

    let page = PreferencesPage::builder()
        .title("Preferences")
        .icon_name("org.gnome.Settings-system-symbolic")
        .build();


    let group2 = PreferencesGroup::builder()
        // .title("Author")
        .build();

    let button = Button::builder()
        .label("Sync")
        .css_classes(["pill", "suggested-action"])
        .halign(gtk4::Align::Center)
        .width_request(150)
        .build();

    button.set_hexpand(false);
    group2.add(&button);

    page.add(&group);
    page.add(&group2);

    let layout = gtk4::Box::new(Orientation::Vertical, 0);

    layout.append(&header);
    layout.append(&page);

    dialog.set_child(Some(&layout));
    header.add_css_class("flat");

    dialog.present(Some(parent));
}
