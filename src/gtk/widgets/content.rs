//   Bobby, browse SQLite files
//   Copyright (C) 2025  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.


use std::error::Error;

use gio::ListStore;

use gtk4::prelude::*;
use gtk4::{
    glib::BoxedAnyObject,
    ColumnView,
    ColumnViewColumn,
    ListTabBehavior,
    ScrolledWindow,
    SignalListItemFactory,
    SingleSelection,
};

use super::item::{
    bind_list_item,
    setup_list_item,
};


// TODO: move to models/
pub struct FileModel {
    pub status: String,
    pub path: String,
    pub size: usize,
    pub lfs: bool,
    pub version: usize,
    pub author: String,
    pub last_sync: String,
}


pub fn content_new() -> Result<ScrolledWindow, Box<dyn Error>> {
    let model = ListStore::new::<BoxedAnyObject>();

    model.append(&BoxedAnyObject::new(
        FileModel {
            status: "bla".into(),
            path: "/".into(),
            size: 2424,
            lfs: true,
            version: 1,
            author: "dsfdsfds".into(),
            last_sync: "ffdvf".into(),
        }
    ));

    model.append(&BoxedAnyObject::new(
        FileModel {
            status: "bla".into(),
            path: "/".into(),
            size: 2424,
            lfs: true,
            version: 1,
            author: "dsfdsfds".into(),
            last_sync: "ffdvf".into(),
        }
    ));

    model.append(&BoxedAnyObject::new(
        FileModel {
            status: "bla".into(),
            path: "/".into(),
            size: 2424,
            lfs: true,
            version: 1,
            author: "dsfdsfds".into(),
            last_sync: "ffdvf".into(),
        }
    ));

    let selection = SingleSelection::new(Some(model));

    let column_view = ColumnView::builder()
        .enable_rubberband(true)
        .focusable(true)
        .has_tooltip(true)
        .model(&selection)
        .reorderable(false)
        .show_column_separators(false)
        .show_row_separators(true)
        .tab_behavior(ListTabBehavior::Cell)
        .hexpand(true)
        .halign(gtk4::Align::Fill)
        .build();

    // TODO create different factories here

    let columns = &[
        ColumnViewColumn::new(Some("status"), icon_factory),
        ColumnViewColumn::new(Some("file"), label_factory),
        ColumnViewColumn::new(Some("size"), label_factory),
        ColumnViewColumn::new(Some("lfs"), icon_factory),
        ColumnViewColumn::new(Some("version"), label_factory),
        ColumnViewColumn::new(Some("avatar"), avatar_factory),
        ColumnViewColumn::new(Some("last_sync"), label_factory),
        ColumnViewColumn::new(Some("menu"), menu_factory),
    ];

    for (column_index, id) in columns.iter().enumerate() {
        let is_last_column = column_index == columns.len() - 1;
        let factory = SignalListItemFactory::new();

        factory.connect_setup(move |_factory, obj| {
            if let Err(e) = setup_list_item(obj) {
                eprintln!("Failed to set up list item: {e}");
            }
        });

        factory.connect_bind(move |_factory, obj| {
            if let Err(e) = bind_list_item(obj, "AAA") {
                eprintln!("Failed to bind index list item: {e}");
            }
        });

        let view_column = ColumnViewColumn::builder()
            .id(column_index.to_string())
            .factory(&factory)
            .resizable(true)
            .expand(is_last_column)
            .build();

        match id {
            ColumnId::Status |
            ColumnId::LFS |
            ColumnId::Avatar |
            ColumnId::Menu => view_column.set_title(Some("")),
            ColumnId::File => view_column.set_title(Some("File")),
            ColumnId::Size => view_column.set_title(Some("Size")),
            ColumnId::Version => view_column.set_title(Some("Version")),
            ColumnId::LastSync => view_column.set_title(Some("Last Sync")),
        };

        if *id == ColumnId::File {
            view_column.set_fixed_width(200);
        }

        column_view.append_column(&view_column);
    }

    column_view.set_widget_name("column_view");
    column_view.grab_focus();

    let scrolled_window = ScrolledWindow::builder()
        .child(&column_view)
        .name("content")
        .vexpand(true)
        .build();

    Ok(scrolled_window)
}


// pub fn get_row(column_view: ColumnView, position: usize) -> Option<Row> {
//     let model = column_view.model()?;
//     let selection = model.downcast_ref::<SingleSelection>()?;
//
//     let item = selection
//         .item(position as u32)
//         .and_then(|o| o.downcast::<BoxedAnyObject>().ok())?;
//
//     let row: Ref<Row> = item.borrow();
//     let row = row.clone();
//
//     Some(row)
// }
