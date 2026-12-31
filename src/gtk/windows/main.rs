//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use std::error::Error;

use gio::{
    Menu,
    Settings,
    SimpleAction,
};

use gtk4::prelude::*;
use gtk4::{
    Image,
    Label,
    MenuButton,
    Orientation,
    PopoverMenu,
    Widget,
    Window,
};

use libadwaita::prelude::*;
use libadwaita::{
    Application,
    ApplicationWindow,
    HeaderBar,
    Layout,
    LayoutSlot,
    MultiLayoutView,
    NavigationPage,
    NavigationSplitView,
    Sidebar,
    SidebarItem,
    SidebarSection,
    ToolbarStyle,
    ToolbarView,
    WindowTitle,
};

use crate::gtk::pages::{folder_missing, folder_sync, folder_sync_error, settings_author};
use crate::gtk::widgets::{
    menu_main,
    menu_sync,
    menu_folder,
};


pub fn window_new(
    application: &Application,
) -> Result<ApplicationWindow, Box<dyn Error>>
{
    let window = ApplicationWindow::builder()
        .application(application)
        .default_width(800)
        .default_height(540)
        .build();



    let path = "/studio/planetpeanut/SparkleShare/audio-x-generic-symbolic.svg";

    match gio::resources_lookup_data(path, gio::ResourceLookupFlags::NONE) {
        Ok(_) => println!("Resource found: {path}"),
        Err(err) => eprintln!("Not found: {err}"),
    }


    let header = HeaderBar::new();
    header.set_widget_name("header_bar");

    // hd.pack_start(&menu_sync::new(application));
    header.pack_end(&menu_folder::new());

    let split_view = NavigationSplitView::new();
    let sidebar = Sidebar::new();

    let section = SidebarSection::new();
    section.set_title(Some("gitlab.gnome.org")); // TODO: only show when there are multiple remotes?

    for _n in 1..=3 {
        let item = SidebarItem::new("gnome-design");
        item.set_subtitle(Some("✓ Yesterday"));
        item.set_icon_name(Some(&"folder-symbolic"));
        item.set_tooltip(Some("~/SparkleShare/gnome-design\ngit@github.com:hbons/gnome-design"));
        // item.set_tooltip(Some(&"git@github.com:hbons/SparkleShare"));
        let icon = Image::from_icon_name("folder-symbolic");
        icon.set_pixel_size(24);
        icon.add_css_class("accent");
        // item.set_prefix(Some(&icon)); // prefix not yet in libadwaita-rs (needs v1_10)
        section.append(item);

    }

    sidebar.append(section);

    let section = SidebarSection::new();
    section.set_title(Some("github.com")); // TODO: only show when there are multiple remotes?

    for _n in 1..=3 {
        let item = SidebarItem::new("stuff");
        item.set_subtitle(Some("✓ 14:11"));
        item.set_icon_name(Some(&"folder-symbolic"));
        item.set_tooltip(Some("~/SparkleShare/gnome-design\ngit@github.com:hbons/gnome-design"));
        // item.set_tooltip(Some(&"git@github.com:hbons/SparkleShare"));
        let icon = Image::from_icon_name("folder-symbolic");
        icon.set_pixel_size(24);
        icon.add_css_class("accent");
        // item.set_prefix(Some(&icon)); // prefix not yet in libadwaita-rs (needs v1_10)
        section.append(item);
    }

    sidebar.append(section);

    let hd = HeaderBar::new();
    hd.set_widget_name("header_bar");
    hd.pack_start(&menu_sync::new());
    hd.pack_end(&menu_main::new(application));

    let tv = ToolbarView::new();
    // tv.set_widget_name("toolbar_view");
    tv.add_top_bar(&hd);
    tv.set_top_bar_style(ToolbarStyle::Flat);
    tv.set_content(Some(&sidebar));

    let nav_page = NavigationPage::new(&tv, "SparkleShare");

    sidebar.set_width_request(256);
    split_view.set_sidebar(Some(&nav_page));

    let toolbar_view = ToolbarView::new();
    toolbar_view.set_widget_name("toolbar_view");
    toolbar_view.add_top_bar(&header);
    toolbar_view.set_top_bar_style(ToolbarStyle::Flat);
    window.add_css_class("flat");


    let content = crate::gtk::widgets::content::content_new();

    toolbar_view.set_content(Some(&content));
    // toolbar_view.set_content(Some(&folder_sync_error::page()));
    toolbar_view.set_top_bar_style(ToolbarStyle::RaisedBorder);


    let title = WindowTitle::new("gnome-design", "✓ 14:32 • Synced");

    header.set_title_widget(Some(&title));

    let nav_page2 =
        NavigationPage::builder()
            .child(&toolbar_view)
            .title("gnome-design")
            // .child(&folder_sync::page())
            // .child(&folder_missing::page())
            // .child(&settings_author::page(&Settings::new("studio.planetpeanut.SparkleShare")))
            .build();

    split_view.set_content(Some(&nav_page2));

    // toolbar_view.set_content(Some(&view));
    window.set_content(Some(&split_view));
    // window.add_action(&close_action(&window));

    let app_window = window.clone();
    let window = window.upcast::<Window>();

    // window.set_child(Some(&split_view));
    // window.present();
    // window_show_empty_state(&window)?;
    // window_set_child(&window, &split_view);

    // window.connect_close_request({
    //     // TODO: Remove views and Database from memory on close
    // });

    Ok(app_window)
}


pub fn window_show_empty_state(
    window: &Window,
) -> Result<(), Box<dyn Error>>
{
    let title = "SparkleShare".to_string();
    let page = crate::gtk::pages::welcome::page();

    window.set_title(Some(&title));
    window_set_child(window, &page)
}


pub fn main_menu_new(app: &Application) -> MenuButton {
    let button = MenuButton::new();
    button.set_icon_name("open-menu-symbolic");
    button.set_tooltip_text(Some("Main Menu"));

    let button_clone = button.clone();
    let action = SimpleAction::new("open-menu", None);

    action.connect_activate(move |_, _| {
        button_clone.activate();
    });

    app.add_action(&action);
    app.set_accels_for_action("app.open-menu", &["F10"]);

    let menu = Menu::new();
    menu.append(Some("Preferences"), Some("app.preferences"));
    menu.append(Some("Settings"), Some("app.settings"));
    // menu.append(Some("Keyboard Shortcuts"), Some("app.shortcuts"));
    // menu.append(Some("What’s New"), Some("app.shortcuts"));
    menu.append(Some("About SparkleShare"), Some("app.about"));
    menu.append(Some("Close"), Some("app.about"));

    button.set_popover(
        Some(&PopoverMenu::from_model(Some(&menu)))
    );

    button
}


pub fn widget_by_name<T>(
    name: &str, // TODO: swap order
    parent: &impl IsA<Widget>,
) -> Option<T>
where
    T: IsA<Widget>,
{
    let widget = parent.upcast_ref::<Widget>();

    if widget.widget_name() == name {
        return widget.downcast_ref::<T>()
            .cloned();
    }

    let mut child = parent.first_child();

    while let Some(widget) = child {
        if let Some(found) = widget_by_name(name, &widget) {
            return Some(found);
        }

        child = widget.next_sibling();
    }

    None
}


fn window_set_child(
    window: &Window,
    child: &impl IsA<Widget>,
) -> Result<(), Box<dyn Error>>
{
    let toolbar_view =
        widget_by_name::<ToolbarView>(
            "toolbar_view",
            window,
        ).ok_or("Missing ToolbarView named 'toolbar_view'")?;

    toolbar_view.set_content(Some(child));

    Ok(())
}
