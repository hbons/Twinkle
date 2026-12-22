//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use gtk4::prelude::*;
use gtk4::{
    Align,
    Button,
    Orientation,
};

use libadwaita::{
    Clamp,
    NavigationPage,
    StatusPage,
};


pub fn page() -> NavigationPage {
    let button_remote = pill_button("Remote Repository…");
    let button_local = pill_button("Local Folder…");

    button_remote.set_action_name(Some("app.setup"));
    button_local.set_action_name(Some("app.setup")); // TODO

    let layout = gtk4::Box::new(Orientation::Vertical, 0);
    layout.append(&button_remote);
    layout.append(&button_local);

    let clamp = Clamp::new();
    clamp.set_maximum_size(200);
    clamp.set_child(Some(&layout));

    let page = StatusPage::builder()
        .icon_name("studio.planetpeanut.SparkleShare") // TODO
        .title("Let’s sync!")
        .description("Choose a location to start syncing")
        .child(&clamp)
        .hexpand(false) // TODO: Still needed?
        .vexpand(true)
        .build();

    NavigationPage::new(&page, "SparkleShare")
}


fn pill_button(label: &str) -> Button {
    Button::builder()
        .label(label)
        .css_classes(["pill"])
        .halign(Align::Fill)
        .build()
}
