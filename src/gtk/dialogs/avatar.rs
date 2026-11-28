//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use gio::prelude::*;
use gio::{
    Cancellable,
    File,
    ListStore,
    Menu,
    Settings,
    SimpleAction,
    SimpleActionGroup,
};

use gtk4::prelude::*;
use gtk4::{
    gdk::Rectangle,
    gdk::Texture,
    glib::Error,
    FileDialog,
    FileFilter,
    GestureClick,
    PopoverMenu,
    Window,
};

use libadwaita::Avatar;

use super::preferences::K_AUTHOR_AVATAR;
use super::preferences::K_AUTHOR_NAME;


pub fn show_dialog(
    parent: &Window,
    settings: &Settings,
    avatar: &Avatar,
) {
    let dialog = FileDialog::builder()
        .filters(&filters())
        .modal(true)
        .build();

    let settings = settings.clone();
    let avatar = avatar.clone();

    dialog.open(
        Some(&parent.clone()),
        Some(&Cancellable::new()),
        move |result| {
            if let Err(e) = handle_avatar(result, &settings, &avatar) {
                eprintln!("Could not handle avatar: {e}");
            }
        },
    );
}

fn filters() -> ListStore {
    let filters = ListStore::new::<FileFilter>();
    filters.append(&filter_image_files());
    filters.append(&filter_all_files());
    filters
}

fn filter_image_files() -> FileFilter {
    let filter = FileFilter::new();
    filter.set_name(Some("Images"));
    filter.add_mime_type("image/*");
    filter
}

fn filter_all_files() -> FileFilter {
    let filter = FileFilter::new();
    filter.set_name(Some("All Files"));
    filter.add_pattern("*");
    filter
}


fn handle_avatar(
    result: Result<File, Error>,
    settings: &Settings,
    avatar: &Avatar,
) -> Result<(), Box<dyn std::error::Error>>
{
    let file = result?;

    let texture = Texture::from_file(&file)?;
    avatar.set_custom_image(Some(&texture));
    settings.set_string(K_AUTHOR_AVATAR, &file.uri())?;

    let name = &settings.string(K_AUTHOR_NAME);
    avatar.set_text(Some(name));

    Ok(())
}


const RESET_CONTEXT: &str = "context";
const RESET_ACTION: &str = "reset-avatar";

pub fn show_context_menu(
    gesture: &GestureClick,
    x: f64,
    y: f64,
    settings: &Settings,
    avatar: &Avatar,
) {
    let Some(widget) = gesture.widget() else {
        return;
    };

    let group = SimpleActionGroup::new();
    let action = SimpleAction::new(RESET_ACTION, None);
    let avatar = avatar.clone();
    let settings = settings.clone();

    action.connect_activate(move |_action, _parameter| {
        _ = settings.set_string(K_AUTHOR_AVATAR, "",);
        avatar.set_custom_image(None::<Texture>.as_ref());
    });

    group.add_action(&action);
    widget.insert_action_group(RESET_CONTEXT, Some(&group));

    let menu = Menu::new();

    menu.append(
        Some("Reset"),
        Some(&format!("{RESET_CONTEXT}.{RESET_ACTION}")),
    );

    let popover = PopoverMenu::builder()
        .has_arrow(false)
        .menu_model(&menu)
        .pointing_to(&Rectangle::new(x as i32, y as i32, 0, 0))
        .build();

    popover.set_parent(&widget);
    popover.popup();
}
