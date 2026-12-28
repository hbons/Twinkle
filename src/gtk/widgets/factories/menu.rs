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

    let button = MenuButton::builder()
        .icon_name("view-more-symbolic")
        .css_classes(["flat"])
        .margin_bottom(0)
        .margin_end(0)
        .margin_top(0)
        .margin_start(0)
        .valign(gtk4::Align::Center)
        .vexpand(false)
        .build();

    item.set_child(Some(&button));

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

    let button = item
        .child()
        .and_downcast::<MenuButton>()
        .ok_or("Object is not a gtk4::Image")?;

    // let file_model = boxed.borrow::<FileModel>();

    // icon.set_icon_name(Some("folder"));
    // TODO: Possible cell reuse

    Ok(())
}
