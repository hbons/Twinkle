//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use gtk4::{
    pango::EllipsizeMode,
    Align,
    Button,
    CheckButton,
    Label,
    Orientation,
    // Spinner,
    Window,
};

use libadwaita::prelude::*;
use libadwaita::{
    ActionRow,
    ButtonContent,
    Dialog,
    EntryRow,
    HeaderBar,
    PreferencesGroup,
    PreferencesPage,
};


pub fn show_setup_dialog(parent: &Window) {
    let dialog = Dialog::builder()
        .title("Sync Remote Repository")
        // .width_request(450)
        .build();

    let group = PreferencesGroup::builder()
        // .separate_rows(true)
        .build();

    let group2 = PreferencesGroup::builder()
        .build();

    let group3 = PreferencesGroup::builder()
        .build();

    group.add(&row_local_folder());

    group2.add(&row_remote_url());
    // group2.add(&row_trust());
    group2.add(&row_trusted());
    // group2.add(&row_fingerprint());

    group3.add(&row_public_key());

    let button = Button::builder()
        .label("Sync")
        .css_classes(["pill", "suggested-action"])
        .halign(Align::Center)
        .width_request(150)
        .hexpand(false)
        .build();

    group3.add(&label_hint());
    group3.add(&button);

    let page = PreferencesPage::new();
    page.add(&group);
    page.add(&group2);
    page.add(&group3);

    let header = HeaderBar::builder()
        .css_classes(["flat"])
        .build();

    let layout = gtk4::Box::new(Orientation::Vertical, 0);
    layout.append(&header);
    layout.append(&page);

    dialog.set_child(Some(&layout));
    dialog.present(Some(parent));
}


fn row_local_folder() -> ActionRow {
    let row = ActionRow::builder()
        .title("Local Folder")
        .subtitle("~/Projects/SparkleShare")
        .build();

    let folder_button = Button::builder()
        .icon_name("folder-symbolic")
        .valign(Align::Center)
        .vexpand(false)
        .tooltip_text("Change Local Folder…")
        .css_classes(["flat"])
        .build();

    row.add_css_class("property");
    row.add_suffix(&folder_button);
    row
}


fn row_remote_url() -> EntryRow {
    let row = EntryRow::builder()
        .title("Remote URL")
        .text("ssh://")
        .show_apply_button(true)
        .build();

    // let paste_button = Button::builder()
    //     .icon_name("edit-paste-symbolic")
    //     .css_classes(["flat"])
    //     .vexpand(false)
    //     .valign(Align::Center)
    //     .build();

    // let spinner = Spinner::new();
    // spinner.start();

    // row.add_suffix(&spinner);
    row
}


fn row_trust() -> ActionRow {
    let checkbox = CheckButton::builder()
        .label(" Trust code.sparkleshare.org")
        // .label(" github.com is trusted")
        // .sensitive(false)
        .active(true)
        .hexpand(false)
        // .halign(Align::Start)
        .margin_end(80)
        .build();

    let content = ButtonContent::builder()
        .icon_name("auth-fingerprint-symbolic")
        .label("Verify")
        // .label("Fingerprint")
        .build();

    let button = Button::builder()
        // .icon_name("dialog-information-symbolic")
        // .icon_name("help-about-symbolic")
        .child(&content)
        // .use_markup(true)
        .valign(Align::Center)
        .vexpand(false)
        .tooltip_text("SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU")
        // .tooltip_text("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIBCpNokIu3OwOogU2O00/99GGKYc84TTo62F1S7kyK7j")
        .css_classes(["regular"])
        .build();

    let row = ActionRow::new();
    row.add_prefix(&checkbox);
    // row.add_suffix(&label);
    row.add_suffix(&button);
    row
}


fn row_trusted() -> ActionRow {
    let checkbox = CheckButton::builder()
        // .label(" Trust code.sparkleshare.org")
        .label(" code.sparkleshare.org is trusted")
        // .sensitive(false)
        .can_target(false)
        .can_focus(false)
        .active(true)
        .hexpand(false)
        .css_classes(["success"])
        // .halign(Align::Start)
        .margin_end(80)
        .build();

    let content = ButtonContent::builder()
        .icon_name("auth-fingerprint-symbolic")
        // .label("Verify")
        // .label("Fingerprint")
        .build();

    let button = Button::builder()
        // .icon_name("dialog-information-symbolic")
        // .icon_name("help-about-symbolic")
        // .child(&content)
        // .use_markup(true)
        .valign(Align::Center)
        .vexpand(false)
        .tooltip_text("SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU")
        // .tooltip_text("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIBCpNokIu3OwOogU2O00/99GGKYc84TTo62F1S7kyK7j")
        .css_classes(["flat"])
        .build();

    let row = ActionRow::new();
    row.add_prefix(&checkbox);
    // row.add_suffix(&label);
    row.add_suffix(&button);
    row
}


fn row_fingerprint() -> ActionRow {
    let content = ButtonContent::builder()
        .icon_name("auth-fingerprint-symbolic")
        // .label("+DiY3wvv…r4UvCOqU")
        .can_shrink(true)
        // .label("SHA256:+DiY3wvv…r4UvCOqU")
        .label("+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU")
        .build();

    let button = Button::builder()
        // .icon_name("dialog-information-symbolic")
        // .icon_name("help-about-symbolic")
        .child(&content)
        // .use_markup(true)
        .valign(Align::Center)
        .vexpand(false)
        .tooltip_text("SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU")
        // .tooltip_text("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIBCpNokIu3OwOogU2O00/99GGKYc84TTo62F1S7kyK7j")
        .css_classes(["caption-heading"])
        .build();

    let row = ActionRow::new();
    // row.add_suffix(&label);
    row.set_child(Some(&button));
    row
}


fn row_public_key() -> ActionRow {
    let row = ActionRow::builder()
        .title("Public Key")
        // .subtitle("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIBCpNokIu3OwOogU2O00/99GGKYc84TTo62F1S7kyK7j")
        .subtitle("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIB…")
        // .css_classes(["monospace"])
        // TODO: Placeholder: Anonymous
        .build();

    let content = ButtonContent::builder()
        .icon_name("edit-copy-symbolic")
        .label("Copy")
        .build();

    let copy_button = Button::builder()
        .child(&content)
        .css_classes(["regular"])
        .tooltip_text("Copy Key to Clipboard")
        .valign(Align::Center)
        .vexpand(false)
        .build();

    row.add_suffix(&copy_button);
    row
}


fn label_hint() -> Label {
    Label::builder()
        .label("Copy this <b>Public Key</b> to <a title='https://github.com/settings/keys' href='https://github.com/settings/keys'><b>GitHub’s settings</b></a>
and you are ready to <b>Sync</b>")
        // .css_classes(["dimmed", "monospace"])
        .hexpand(true)
        .use_markup(true)
        .margin_top(18) // TODO: Use separator
        .margin_bottom(24) // TODO: Use separator
        .halign(Align::Center)
        .justify(gtk4::Justification::Center)
        .ellipsize(EllipsizeMode::End)
        .build()
}
