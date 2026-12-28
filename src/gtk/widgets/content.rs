//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use std::error::Error;
use std::path::PathBuf;

use gio::ListStore;

use gtk4::{
    glib::BoxedAnyObject,
    Align,
    ColumnView,
    ColumnViewColumn,
    ListTabBehavior,
    ScrolledWindow,
    SingleSelection,
};

use crate::gtk::widgets::factories;


#[derive(Clone, PartialEq, Eq)]
pub enum Column {
    Status,
    File,
    Size,
    LFS,
    Version,
    Avatar,
    LastSync,
    Menu,
}

// TODO: move to models/
pub struct FileModel {
    pub status: String,
    pub path: PathBuf,
    pub size: usize,
    pub lfs: bool,
    pub version: usize,
    pub author: String,
    pub last_sync: String,
}


pub fn content_new() -> Result<ScrolledWindow, Box<dyn Error>> {
    let column_view = ColumnView::builder()
        .enable_rubberband(true)
        .focusable(true)
        .has_tooltip(true)
        .model(&SingleSelection::new(Some(get_model())))
        .name("column_view")
        .reorderable(false)
        .show_column_separators(false)
        .show_row_separators(true)
        .tab_behavior(ListTabBehavior::Cell)
        .hexpand(true)
        .halign(Align::Fill)
        .build();

    let columns = &[
        ColumnViewColumn::builder()
            .factory(&factories::icon::new(Column::Status))
            .id("Status")
            .title("")
            .resizable(true)
            .build(),
        ColumnViewColumn::builder()
            .expand(true)
            .factory(&factories::label::new(Column::File))
            .id("File")
            .title("File")
            .resizable(true)
            .build(),
        ColumnViewColumn::builder()
            .factory(&factories::label::new(Column::Size))
            .id("Size")
            .title("Size")
            .resizable(true)
            .build(),
        ColumnViewColumn::builder()
            .factory(&factories::icon::new(Column::LFS))
            .id("LFS")
            .title("")
            .resizable(true)
            .build(),
        ColumnViewColumn::builder()
            .factory(&factories::label::new(Column::Version))
            .id("Version")
            .title("Version")
            .resizable(true)
            .build(),
        ColumnViewColumn::builder()
            .factory(&factories::avatar::new())
            .id("Avatar")
            .title("")
            .resizable(true)
            .build(),
        ColumnViewColumn::builder()
            .factory(&factories::label::new(Column::LastSync))
            .id("Last Sync")
            .title("Last Sync")
            .resizable(true)
            .build(),
        ColumnViewColumn::builder()
            .factory(&factories::menu::new())
            .id("Menu")
            .title("")
            .resizable(true)
            .build(),
    ];

    for column in columns {
        column_view.append_column(&column);
    }

    let scrolled_window = ScrolledWindow::builder()
        .child(&column_view)
        .name("content")
        .vexpand(true)
        .build();

    Ok(scrolled_window)
}


fn get_model() -> ListStore {
    let model = ListStore::new::<BoxedAnyObject>();

    model.append(&BoxedAnyObject::new(
        FileModel {
            status: "bla".into(),
            path: "README.md".into(),
            size: 6424,
            lfs: true,
            version: 2,
            author: "Allan Day".into(),
            last_sync: "14:32".into(),
        }
    ));

    model.append(&BoxedAnyObject::new(
        FileModel {
            status: "bla2".into(),
            path: ".gitignore".into(),
            size: 22424,
            lfs: true,
            version: 12,
            author: "Hylke Bons".into(),
            last_sync: "10:00".into(),
        }
    ));

    model.append(&BoxedAnyObject::new(
        FileModel {
            status: "bla3".into(),
            path: "Cargo.toml".into(),
            size: 2524,
            lfs: true,
            version: 1,
            author: "Jakub Steiner".into(),
            last_sync: "09:00".into(),
        }
    ));

    model.append(&BoxedAnyObject::new(
        FileModel {
            status: "bla4".into(),
            path: "SparkleShare.txt".into(),
            size: 131424,
            lfs: true,
            version: 1,
            author: "Gnoman".into(),
            last_sync: "Yesterday".into(),
        }
    ));

    model.append(&BoxedAnyObject::new(
        FileModel {
            status: "bla5".into(),
            path: "stuff.zip".into(),
            size: 124,
            lfs: true,
            version: 11,
            author: "Tobias Bernard".into(),
            last_sync: "Tuesday".into(),
        }
    ));

    model.append(&BoxedAnyObject::new(
        FileModel {
            status: "bla5".into(),
            path: "stuff3.zip".into(),
            size: 3464,
            lfs: true,
            version: 42,
            author: "Jakub Steiner".into(),
            last_sync: "August 15".into(),
        }
    ));

    model.append(&BoxedAnyObject::new(
        FileModel {
            status: "bla5".into(),
            path: "stuff2.zip".into(),
            size: 6424,
            lfs: true,
            version: 1,
            author: "Hylke Bons".into(),
            last_sync: "2025".into(),
        }
    ));

    model
}
