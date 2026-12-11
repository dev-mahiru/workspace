use gtk::gio;
use gtk::prelude::*;
use gtk::{
    Application, ApplicationWindow, Box as GtkBox, Button, Entry, Label, ListBox,
    ListBoxRow, Orientation, ScrolledWindow, SelectionMode,
};
use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KiB", "MiB", "GiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

fn refresh_list(list: &ListBox, path: &Path, show_hidden: bool, status: &Label) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }

    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) => {
            status.set_text(&format!("Cannot read directory: {error}"));
            return;
        }
    };

    let mut items = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !show_hidden && name.starts_with('.') {
            continue;
        }

        let item_path = entry.path();
        let metadata = match fs::metadata(&item_path) {
            Ok(metadata) => metadata,
            Err(_) => continue,
        };
        items.push((metadata.is_dir(), name, item_path, metadata.len()));
    }

    items.sort_by(|a, b| {
        (!a.0)
            .cmp(&(!b.0))
            .then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase()))
    });

    let count = items.len();
    for (is_dir, name, item_path, size) in items {
        let row = ListBoxRow::new();
        row.set_tooltip_text(Some(&item_path.to_string_lossy()));

        let line = GtkBox::new(Orientation::Horizontal, 12);
        line.set_margin_top(6);
        line.set_margin_bottom(6);
        line.set_margin_start(10);
        line.set_margin_end(10);

        let kind = Label::new(Some(if is_dir { "[DIR]" } else { "[FILE]" }));
        kind.add_css_class("dim-label");

        let filename = Label::new(Some(&name));
        filename.set_xalign(0.0);
        filename.set_hexpand(true);
        filename.set_ellipsize(gtk::pango::EllipsizeMode::Middle);

        let details_text = if is_dir {
            "Folder".to_string()
        } else {
            format_size(size)
        };
        let details = Label::new(Some(&details_text));
        details.add_css_class("dim-label");

        line.append(&kind);
        line.append(&filename);
        line.append(&details);
        row.set_child(Some(&line));
        list.append(&row);
    }

    status.set_text(&format!("{count} items"));
}

fn next_folder_path(parent: &Path) -> PathBuf {
    let first = parent.join("New Folder");
    if !first.exists() {
        return first;
    }
    for number in 2..10_000 {
        let candidate = parent.join(format!("New Folder {number}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    parent.join("New Folder (new)")
}

fn expand_home(input: &str) -> PathBuf {
    if input == "~" {
        return std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/"));
    }
    if let Some(rest) = input.strip_prefix("~/") {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(rest);
        }
    }
    PathBuf::from(input)
}

fn build_ui(app: &Application) {
    let initial_path = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
    let current_path = Rc::new(RefCell::new(initial_path));
    let show_hidden = Rc::new(Cell::new(false));

    let window = ApplicationWindow::builder()
        .application(app)
        .title("RFM — File Manager")
        .default_width(850)
        .default_height(580)
        .build();

    let root = GtkBox::new(Orientation::Vertical, 8);
    root.set_margin_top(10);
    root.set_margin_bottom(10);
    root.set_margin_start(10);
    root.set_margin_end(10);

    let toolbar = GtkBox::new(Orientation::Horizontal, 6);
    let parent_button = Button::with_label("↑");
    parent_button.set_tooltip_text(Some("Parent directory"));
    let refresh_button = Button::with_label("↻");
    refresh_button.set_tooltip_text(Some("Refresh"));
    let location = Entry::new();
    location.set_hexpand(true);
    location.set_placeholder_text(Some("Enter a directory path"));
    let new_folder_button = Button::with_label("+ Folder");
    let hidden_button = Button::with_label("Show hidden");

    toolbar.append(&parent_button);
    toolbar.append(&refresh_button);
    toolbar.append(&location);
    toolbar.append(&new_folder_button);
    toolbar.append(&hidden_button);
    root.append(&toolbar);

    let list = ListBox::new();
    list.set_selection_mode(SelectionMode::Single);
    list.add_css_class("boxed-list");

    let scroller = ScrolledWindow::builder()
        .vexpand(true)
        .child(&list)
        .build();
    root.append(&scroller);

    let status = Label::new(None);
    status.set_xalign(0.0);
    status.add_css_class("dim-label");
    root.append(&status);
    window.set_child(Some(&root));

    let refresh_view: Rc<dyn Fn()> = {
        let current_path = current_path.clone();
        let show_hidden = show_hidden.clone();
        let list = list.clone();
        let location = location.clone();
        let status = status.clone();
        Rc::new(move || {
            let path = current_path.borrow().clone();
            location.set_text(&path.to_string_lossy());
            refresh_list(&list, &path, show_hidden.get(), &status);
        })
    };
    refresh_view();

    {
        let current_path = current_path.clone();
        let refresh_view = refresh_view.clone();
        parent_button.connect_clicked(move |_| {
            let parent = current_path.borrow().parent().map(Path::to_path_buf);
            if let Some(parent) = parent {
                *current_path.borrow_mut() = parent;
                refresh_view();
            }
        });
    }

    {
        let refresh_view = refresh_view.clone();
        refresh_button.connect_clicked(move |_| refresh_view());
    }

    {
        let current_path = current_path.clone();
        let refresh_view = refresh_view.clone();
        let status = status.clone();
        new_folder_button.connect_clicked(move |_| {
            let folder = next_folder_path(&current_path.borrow());
            match fs::create_dir(&folder) {
                Ok(()) => refresh_view(),
                Err(error) => status.set_text(&format!("Cannot create folder: {error}")),
            }
        });
    }

    {
        let show_hidden = show_hidden.clone();
        let refresh_view = refresh_view.clone();
        hidden_button.connect_clicked(move |button| {
            let next = !show_hidden.get();
            show_hidden.set(next);
            button.set_label(if next { "Hide hidden" } else { "Show hidden" });
            refresh_view();
        });
    }

    {
        let current_path = current_path.clone();
        let refresh_view = refresh_view.clone();
        let status = status.clone();
        location.connect_activate(move |entry| {
            let target = expand_home(entry.text().as_str());
            if target.is_dir() {
                *current_path.borrow_mut() = target;
                refresh_view();
            } else {
                status.set_text("Directory does not exist or cannot be accessed.");
            }
        });
    }

    {
        let current_path = current_path.clone();
        let refresh_view = refresh_view.clone();
        let status = status.clone();
        list.connect_row_activated(move |_, row| {
            let Some(raw_path) = row.tooltip_text() else {
                return;
            };
            let target = PathBuf::from(raw_path.as_str());

            if target.is_dir() {
                *current_path.borrow_mut() = target;
                refresh_view();
            } else {
                let file = gio::File::for_path(&target);
                if let Err(error) = gio::AppInfo::launch_default_for_uri(
                    &file.uri(),
                    None::<&gio::AppLaunchContext>,
                ) {
                    status.set_text(&format!("Cannot open file: {error}"));
                }
            }
        });
    }

    window.present();
}

fn main() {
    let app = Application::builder()
        .application_id("org.rfm.FileManager")
        .build();
    app.connect_activate(build_ui);
    app.run();
}
