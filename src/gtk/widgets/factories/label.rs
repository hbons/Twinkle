//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use std::error::Error;
use std::path::Path;

use gtk4::prelude::*;
use gtk4::{
    glib::BoxedAnyObject,
    glib::Object,
    // pango::EllipsizeMode,
    Align,
    Label,
    ListItem,
    SignalListItemFactory,
};

use crate::gtk::widgets::content::FileModel;
use super::super::content::Column;

pub fn new(column: Column) -> SignalListItemFactory {
    let factory = SignalListItemFactory::new();

    let column1 = column.clone();
    factory.connect_setup(move |_factory, obj| {
        if let Err(e) = label_item_setup(obj, column1.clone()) {
            eprintln!("Failed to set up list item: {e}");
        }
    });

    let column2 = column.clone();
    factory.connect_bind(move |_factory, obj| {
        if let Err(e) = label_item_bind(obj, column2.clone()) {
            eprintln!("Failed to bind index list item: {e}");
        }
    });

    factory
}


fn label_item_setup(
    obj: &Object,
    column: Column,
) -> Result<(), Box<dyn Error>>
{
    let item = obj
        .downcast_ref::<ListItem>()
        .ok_or("Object is not a gtk4::ListItem")?;

    let label = Label::builder()
        .hexpand(true)
        .halign(Align::Start)
        .use_markup(true)
        .build();

    if column == Column::Size {
        label.set_halign(Align::End);
        label.add_css_class("numeric");
    }

    if column == Column::Version {
        label.set_halign(Align::Center);
        label.add_css_class("numeric");
    }

    if column == Column::LastSync {
        label.add_css_class("numeric");
    }

    item.set_child(Some(&label));

    Ok(())
}


pub fn label_item_bind(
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

    let label = item
        .child()
        .and_downcast::<Label>()
        .ok_or("Object is not a gtk4::Label")?;

    let file_model = boxed.borrow::<FileModel>();

    // check column type here and use right field
    // label.set_text(&file_model.path.to_string_lossy());
    let text = match column {
        Column::File => {
            label.set_tooltip_text(Some(&file_model.path.to_string_lossy().to_string()));
            file_model.path.to_string_lossy().to_string()
        },
        Column::Size => {
            label.add_css_class("dimmed");
            format!("{:.1} KB", ((file_model.size as f64 / 1024.0) as f64)).to_string()
        },
        Column::Version => {
            label.add_css_class("dimmed");
            file_model.version.to_string()
        },
        Column::LastSync => {
            label.set_tooltip_text(Some(&file_model.last_sync.to_string()));
            file_model.last_sync.to_string()
        },
        _ => "".to_string(),
    };

    label.set_markup(&text);
    // TODO: Possible cell reuse

    Ok(())
}
