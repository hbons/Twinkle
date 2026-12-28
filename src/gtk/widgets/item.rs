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
    // pango::EllipsizeMode,
    // Align,
    Label,
    ListItem,
};

use super::content::FileModel;


// U+25C7 "White Diamond"
pub const SYMBOL_KEY: &str = "◇";

pub fn setup_list_item(obj: &Object) -> Result<(), Box<dyn Error>> {
    let list_item = obj
        .downcast_ref::<ListItem>()
        .ok_or("Object is not a gtk4::ListItem")?;

    let label = Label::builder()
        .css_classes(["numeric"])
        // .ellipsize(EllipsizeMode::End) // TODO: Still a bit slow...
        .xalign(0.0)
        .has_tooltip(true)
        // .margin_start(MARGIN)
        .single_line_mode(true)
        .build();

    list_item.set_child(Some(&label));

    Ok(())
}


pub fn bind_list_item(
    obj: &Object,
) -> Result<(), Box<dyn Error>>
{
    let list_item = obj
        .downcast_ref::<ListItem>()
        .ok_or("Object is not a gtk4::ListItem")?;

    // dbg!(&list_item.item());

    let boxed = list_item
        .item()
        .and_downcast::<BoxedAnyObject>()
        .ok_or("Object is not a glib::BoxedAnyObject")?;

    let label = list_item
        .child()
        .and_downcast::<Label>()
        .ok_or("Object is not a gtk4::Label")?;

    let file_model = boxed.borrow::<FileModel>();

    let text = file_model.author.to_string();

    // Possible cell reuse
    if label.text() != text {
        label.set_text(&text);

        // TODO: Use a separate list item binding for search results
        label.remove_css_class("accent");
        label.remove_css_class("heading");

        // if let Some(f) = filter {
        //     if !f.is_empty() && text.to_lowercase().contains(&f.to_lowercase()) {
        //         label.add_css_class("accent");
        //         label.add_css_class("heading");
        //     }
        // }
    }

//     let name = column_index.to_string();
//
//     // Possible cell reuse
//     if label.widget_name() != name {
//         label.set_widget_name(&name);
//     }

    Ok(())
}


// TODO:
// icon_factory
// label_factory
// avatar_factory
// menu_factory
