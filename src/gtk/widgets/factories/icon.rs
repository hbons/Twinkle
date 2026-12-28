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
    Image,
    ListItem,
    SignalListItemFactory,
};

use crate::gtk::widgets::content::{Column, FileModel};


pub fn new(column: Column) -> SignalListItemFactory {
    let factory = SignalListItemFactory::new();

    let column1 = column.clone();
    factory.connect_setup(move |_factory, obj| {
        if let Err(e) = icon_item_setup(obj, column1.clone()) {
            eprintln!("Failed to set up list item: {e}");
        }
    });

    let column2 = column.clone();
    factory.connect_bind(move |_factory, obj| {
        if let Err(e) = icon_item_bind(obj, column2.clone()) {
            eprintln!("Failed to bind index list item: {e}");
        }
    });

    factory
}


fn icon_item_setup(obj: &Object, column: Column) -> Result<(), Box<dyn Error>> {
    let item = obj
        .downcast_ref::<ListItem>()
        .ok_or("Object is not a gtk4::ListItem")?;

    let icon = Image::builder()
        .icon_name("text-x-generic")
        .margin_bottom(0)
        .margin_end(0)
        .margin_top(0)
        .margin_start(0)
        .build();

    if column == Column::Status {
        icon.add_css_class("accent");
        icon.set_margin_start(12);
    }

    if column == Column::LFS {
        icon.add_css_class("dimmed");
        icon.set_icon_name(Some("dialog-information"));
        icon.set_tooltip_text(Some("Large File Storage"));
    }

    item.set_child(Some(&icon));

    Ok(())
}



pub fn icon_item_bind(obj: &Object, column: Column) -> Result<(), Box<dyn Error>>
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


//
// pub fn setup_list_item(obj: &Object) -> Result<(), Box<dyn Error>> {
//     let list_item = obj
//         .downcast_ref::<ListItem>()
//         .ok_or("Object is not a gtk4::ListItem")?;
//
//     let label = Label::builder()
//         .css_classes(["numeric"])
//         // .ellipsize(EllipsizeMode::End) // TODO: Still a bit slow...
//         .xalign(0.0)
//         .has_tooltip(true)
//         // .margin_start(MARGIN)
//         .single_line_mode(true)
//         .build();
//
//     list_item.set_child(Some(&label));
//
//     Ok(())
// }
//
//
// pub fn bind_list_item(
//     obj: &Object,
// ) -> Result<(), Box<dyn Error>>
// {
//     let list_item = obj
//         .downcast_ref::<ListItem>()
//         .ok_or("Object is not a gtk4::ListItem")?;
//
//     // dbg!(&list_item.item());
//
//     let boxed = list_item
//         .item()
//         .and_downcast::<BoxedAnyObject>()
//         .ok_or("Object is not a glib::BoxedAnyObject")?;
//
//     let label = list_item
//         .child()
//         .and_downcast::<Label>()
//         .ok_or("Object is not a gtk4::Label")?;
//
//     let file_model = boxed.borrow::<FileModel>();
//
//     let text = file_model.author.to_string();
//
//     // Possible cell reuse
//     if label.text() != text {
//         label.set_text(&text);
//
//         // TODO: Use a separate list item binding for search results
//         label.remove_css_class("accent");
//         label.remove_css_class("heading");
//
//         // if let Some(f) = filter {
//         //     if !f.is_empty() && text.to_lowercase().contains(&f.to_lowercase()) {
//         //         label.add_css_class("accent");
//         //         label.add_css_class("heading");
//         //     }
//         // }
//     }
//
// //     let name = column_index.to_string();
// //
// //     // Possible cell reuse
// //     if label.widget_name() != name {
// //         label.set_widget_name(&name);
// //     }
//
//     Ok(())
// }
