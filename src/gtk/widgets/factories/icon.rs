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
    Image,
    ListItem,
    SignalListItemFactory,
};

use crate::gtk::widgets::content::{Column, FileModel};


pub fn new(column: Column) -> SignalListItemFactory {
    let factory = SignalListItemFactory::new();

    let column1 = column.clone();
    factory.connect_setup(move |_factory, obj| {
        if let Err(e) = item_setup(obj, column1.clone()) {
            eprintln!("Failed to set up list item: {e}");
        }
    });

    let column2 = column.clone();
    factory.connect_bind(move |_factory, obj| {
        if let Err(e) = item_bind(obj, column2.clone()) {
            eprintln!("Failed to bind index list item: {e}");
        }
    });

    factory
}


fn item_setup(
    obj: &Object,
    column: Column,
) -> Result<(), Box<dyn Error>>
{
    let item = obj
        .downcast_ref::<ListItem>()
        .ok_or("Object is not a gtk4::ListItem")?;

    let icon = Image::builder()
        // .icon_name("text-x-generic-symbolic")
        .icon_name("audio-x-generic-symbolic")
        .pixel_size(16)
        .build();

    if column == Column::Status {
        icon.add_css_class("accent");
        icon.set_margin_start(12);
    }

    if column == Column::LFS {
        icon.add_css_class("dimmed");
        // icon.set_icon_name(Some("dialog-information"));
        icon.set_icon_name(Some("package-x-generic-symbolic"));
        icon.set_tooltip_text(Some("Large File Storage"));
    }

    item.set_child(Some(&icon));

    Ok(())
}


fn item_bind(
    obj: &Object,
    column: Column,
) -> Result<(), Box<dyn Error>>
{
    let item = obj
        .downcast_ref::<ListItem>()
        .ok_or("Object is not a gtk4::ListItem")?;

    let boxed = item
        .item()
        .and_downcast::<BoxedAnyObject>()
        .ok_or("Object is not a glib::BoxedAnyObject")?;

    let icon = item
        .child()
        .and_downcast::<Image>()
        .ok_or("Object is not a gtk4::Image")?;

    // let file_model = boxed.borrow::<FileModel>();

    // icon.set_icon_name(Some("folder"));
    // TODO: Possible cell reuse

    Ok(())
}
