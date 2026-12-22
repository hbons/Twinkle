//   SparkleShare, sync files with Git
//   Copyright (C) 2026  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.

//   ～ Lovingly Handcrafted Code ～


use std::error::Error;

use gio::{
    Menu,
    SimpleAction,
};

use gtk4::AccessibleRole::Navigation;
use gtk4::{Image, prelude::*};
use gtk4::{
    Align,
    Button,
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
    Clamp,
    HeaderBar,
    Layout,
    LayoutSlot,
    MultiLayoutView,
    NavigationPage,
    NavigationSplitView,
    Sidebar,
    SidebarItem,
    SidebarSection,
    StatusPage,
    ToolbarStyle,
    ToolbarView,
};



pub fn window_new(
    application: &Application,
) -> Result<ApplicationWindow, Box<dyn Error>>
{
    let window = ApplicationWindow::builder()
        .application(application)
        .default_width(640)
        .default_height(540)
        .build();

    let header = HeaderBar::new();
    header.set_widget_name("header_bar");
    header.pack_start(&add_menu_new(application));
    header.pack_end(&main_menu_new(application));


    let split_view = NavigationSplitView::builder()
        .build();

    let sidebar = Sidebar::new();


    let section = SidebarSection::new();
    // section.set_title(Some("gitlab.gnome.org")); // TODO: only show when there are multiple remotes

    for n in 1..8 {
        let item = SidebarItem::new("gnome-design");
        item.set_subtitle(Some("Last synced 14:11"));
        item.set_icon_name(Some(&"folder"));
        // item.set_tooltip(Some(&"git@github.com:hbons/SparkleShare"));

        let icon = Image::from_icon_name("folder");
        icon.set_pixel_size(16);
        icon.add_css_class("accent");
        item.set_suffix(Some(&icon)); // not yet in libadwaita-rs (needs v1_10)
        section.append(item);
    }


    sidebar.append(section);


    let hd = HeaderBar::new();
    hd.set_widget_name("header_bar");
    hd.pack_start(&add_menu_new(application));
    hd.pack_end(&main_menu_new(application));

    let tv = ToolbarView::new();
    // tv.set_widget_name("toolbar_view");
    tv.add_top_bar(&hd);
    tv.set_top_bar_style(ToolbarStyle::Flat);
    tv.set_content(Some(&sidebar));

    let nav_page = NavigationPage::new(&tv, "SparkleShare");

    sidebar.set_width_request(250);
    split_view.set_sidebar(Some(&nav_page));


    let toolbar_view = ToolbarView::new();
    toolbar_view.set_widget_name("toolbar_view");
    toolbar_view.add_top_bar(&header);
    toolbar_view.set_top_bar_style(ToolbarStyle::Flat);
    window.add_css_class("flat");





    // Wide layout: main content and side panel are horizontal.
          let wide_box = gtk4::Box::new(Orientation::Horizontal, 0);
          wide_box.append(&LayoutSlot::new("main"));
          wide_box.append(&LayoutSlot::new("side"));

          let wide = Layout::new(&wide_box);
          wide.set_name(Some("wide"));

          // Narrow layout: the same slots are stacked vertically.
          let narrow_box = gtk4::Box::new(Orientation::Vertical, 0);
          narrow_box.append(&LayoutSlot::new("main"));
          narrow_box.append(&LayoutSlot::new("side"));

          let narrow = Layout::new(&narrow_box);
          narrow.set_name(Some("narrow"));

          let view = MultiLayoutView::new();
          view.add_layout(wide);
          view.add_layout(narrow);

          // Set the actual widgets for the slot IDs.
          view.set_child("main", &Label::new(Some("Main content")));
          view.set_child("side", &Label::new(Some("side content")));
          view.set_layout_name("wide");




    let nav_page2 = NavigationPage::new(&view, "test2");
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

    let button = Button::builder()
        .label("Remote Repository…")
        .css_classes(["pill", "suggested-action"])
        .halign(Align::Fill)
        .build();

    button.set_action_name(Some("app.setup"));

    let button2 = Button::builder()
        .label("Local Folder…")
        .css_classes(["pill"])
        .halign(Align::Fill)
        .build();

    let layout = gtk4::Box::new(Orientation::Vertical, 0);
    layout.append(&button);
    layout.append(&button2);

    let clamp = Clamp::new();
    clamp.set_maximum_size(200);
    clamp.set_child(Some(&layout));

    let page = StatusPage::builder()
        .icon_name("studio.planetpeanut.SparkleShare")
        .title("Let’s sync!")
        .description("Choose a location to start syncing")
        .child(&clamp)
        .hexpand(false)
        .vexpand(true)
        .build();

    window.set_title(Some(&title));
    // window_set_child(window, &page)?;

    Ok(())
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


pub fn add_menu_new(app: &Application) -> MenuButton {
    let button = MenuButton::new();
    button.set_icon_name("list-add-symbolic");
    button.set_tooltip_text(Some("Add"));
    button.set_always_show_arrow(true);

    let button_clone = button.clone();

    let action = SimpleAction::new("open-menu", None);

    action.connect_activate(move |_, _| {
        button_clone.activate();
    });

    app.add_action(&action);

    let menu = Menu::new();
    menu.append(Some("_Remote Repository…"), Some("app.setup"));
    menu.append(Some("_Local Folder…"), Some("app.setup"));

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
