//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use std::error::Error;

use gtk4::prelude::*;
use gtk4::{
    glib::BoxedAnyObject,
    glib::Object,
    ListItem,
    MenuButton,
    SignalListItemFactory,
};

use libadwaita::Avatar;

use crate::gtk::widgets::content::FileModel;


pub fn new() -> SignalListItemFactory {
    let factory = SignalListItemFactory::new();

    factory.connect_setup(move |_factory, obj| {
        if let Err(e) = menu_item_setup(obj) {
            eprintln!("Failed to set up list item: {e}");
        }
    });

    factory.connect_bind(move |_factory, obj| {
        if let Err(e) = menu_item_bind(obj) {
            eprintln!("Failed to bind index list item: {e}");
        }
    });

    factory
}


fn menu_item_setup(obj: &Object) -> Result<(), Box<dyn Error>> {
    let item = obj
        .downcast_ref::<ListItem>()
        .ok_or("Object is not a gtk4::ListItem")?;

    let avatar = Avatar::builder()
        .size(24)
        .margin_bottom(0)
        .margin_end(0)
        .margin_top(0)
        .margin_start(0)
        .show_initials(true)
        // .icon_name("view-more-symbolic")
        .build();

    item.set_child(Some(&avatar));

    Ok(())
}



pub fn menu_item_bind(obj: &Object) -> Result<(), Box<dyn Error>>
{
    let item = obj
        .downcast_ref::<ListItem>()
        .ok_or("Object is not a gtk4::ListItem")?;

    let boxed = item
        .item()
        .and_downcast::<BoxedAnyObject>()
        .ok_or("Object is not a glib::BoxedAnyObject")?;

    let avatar = item
        .child()
        .and_downcast::<Avatar>()
        .ok_or("Object is not a libadwaita::Avatar")?; // TODO: dedupe this stuff

    let file_model = boxed.borrow::<FileModel>();
    avatar.set_text(Some(&file_model.author));
    avatar.set_tooltip_text(Some(&file_model.author));

    Ok(())
}
