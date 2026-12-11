use gtk::gio;
use gtk::prelude::*;
use gtk::{
    Application, ApplicationWindow, Box as GtkBox, Button, Entry, FlowBox, Image, Label,
    Orientation, Paned, ScrolledWindow, SelectionMode,
};
use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const APP_CSS: &str = r#"
.app-shell {
    background: #121019;
    color: #f5eef7;
}
.topbar {
    background: #191622;
    border-bottom: 1px solid #302a3b;
    padding: 12px 14px;
}
.brand {
    color: #ff72c6;
    font-size: 17px;
    font-weight: 800;
}
.location-entry {
    background: #24202e;
    color: #f6eff7;
    border: 1px solid #40374c;
    border-radius: 9px;
    padding: 7px 11px;
    min-height: 22px;
}
.toolbar-button {
    background: #292435;
    color: #f5eef7;
    border: 1px solid #3b3348;
    border-radius: 9px;
    padding: 7px 11px;
}
.toolbar-button:hover {
    background: #393047;
}
.main-area {
    background: #121019;
    padding: 14px;
}
.section-title {
    color: #f5eef7;
    font-size: 15px;
    font-weight: 700;
}
.muted {
    color: #a39aae;
    font-size: 11px;
}
.file-grid {
    background: transparent;
    padding: 6px;
}
.file-card {
    background: transparent;
    color: #eee7f2;
    border: 1px solid transparent;
    border-radius: 12px;
    padding: 13px 7px 10px 7px;
    min-width: 108px;
    min-height: 146px;
}
.file-card:hover {
    background: #282235;
    border-color: #40364d;
}
.file-card:active {
    background: #392a42;
}
.folder-icon {
    color: #f05ab8;
}
.document-icon {
    color: #aeb8d2;
}
.file-name {
    color: #eee7f2;
    font-size: 12px;
}
.right-rail {
    background: #191622;
    border-left: 1px solid #302a3b;
    padding: 7px 6px;
    min-width: 88px;
    max-width: 260px;
}
 .sidebar-splitter separator {
    min-width: 7px;
    background: #302a3b;
}
.sidebar-splitter separator:hover {
    background: #ff72c6;
}
.rail-heading {
    color: #8f879d;
    font-size: 9px;
    font-weight: 800;
    letter-spacing: 0.7px;
    padding: 5px 4px 3px 4px;
}
.rail-button {
    background: transparent;
    color: #d9d0e1;
    border: 0;
    border-radius: 7px;
    padding: 4px 5px;
    min-height: 18px;
}
.rail-button:hover {
    background: #2b2537;
    color: #ffffff;
}
.rail-button image {
    color: #c5b8d1;
}
.rail-button label {
    font-size: 12px;
}
.rail-action {
    background: #282235;
    color: #e9deed;
    border: 1px solid #3c3348;
    border-radius: 8px;
    padding: 7px 8px;
}
.rail-action:hover {
    background: #392d43;
}
.statusbar {
    color: #91899a;
    background: #15131d;
    border-top: 1px solid #2d2737;
    padding: 6px 10px;
    font-size: 10px;
}
"#;


#[derive(Clone, Copy)]
struct AppSettings {
    sidebar_width: i32,
    font_size: i32,
}

fn settings_path() -> PathBuf {
    let root = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".config"));
    root.join("rfm").join("settings.conf")
}

fn load_settings() -> AppSettings {
    let mut settings = AppSettings {
        sidebar_width: 112,
        font_size: 12,
    };
    if let Ok(contents) = fs::read_to_string(settings_path()) {
        for line in contents.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            match key.trim() {
                "sidebar_width" => {
                    if let Ok(value) = value.trim().parse::<i32>() {
                        settings.sidebar_width = value.clamp(88, 260);
                    }
                }
                "font_size" => {
                    if let Ok(value) = value.trim().parse::<i32>() {
                        settings.font_size = value.clamp(9, 22);
                    }
                }
                _ => {}
            }
        }
    }
    settings
}

fn save_settings(settings: &AppSettings) {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        if fs::create_dir_all(parent).is_err() {
            return;
        }
    }
    let content = format!(
        "sidebar_width={}\\nfont_size={}\\n",
        settings.sidebar_width, settings.font_size
    );
    let temporary = path.with_extension("conf.tmp");
    if fs::write(&temporary, content).is_ok() {
        let _ = fs::rename(temporary, path);
    }
}

fn apply_font_size(provider: &gtk::CssProvider, font_size: i32) {
    let font_size = font_size.clamp(9, 22);
    let extra = format!(
        "\\n.file-name, .rail-button label, .toolbar-button, .location-entry, .statusbar {{ font-size: {font_size}px; }}\\n.section-title {{ font-size: {}px; }}\\n.brand {{ font-size: {}px; }}\\n.muted {{ font-size: {}px; }}\\n.rail-heading {{ font-size: {}px; }}",
        font_size + 3,
        font_size + 5,
        (font_size - 1).max(8),
        (font_size - 3).max(8),
    );
    provider.load_from_data(&format!("{APP_CSS}{extra}"));
}

fn install_css() -> gtk::CssProvider {
    let provider = gtk::CssProvider::new();
    provider.load_from_data(APP_CSS);
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
    provider
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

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
        return home_dir();
    }
    if let Some(rest) = input.strip_prefix("~/") {
        return home_dir().join(rest);
    }
    PathBuf::from(input)
}

fn file_icon(is_dir: bool, path: &Path) -> &'static str {
    if is_dir {
        return "folder";
    }
    match path.extension().and_then(|ext| ext.to_str()).unwrap_or("").to_lowercase().as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" => "image-x-generic",
        "mp3" | "wav" | "flac" | "ogg" | "m4a" => "audio-x-generic",
        "mp4" | "mkv" | "webm" | "avi" | "mov" => "video-x-generic",
        "pdf" => "application-pdf",
        "zip" | "tar" | "gz" | "xz" | "7z" | "rar" => "package-x-generic",
        "sh" | "py" | "rs" | "c" | "h" | "cpp" | "js" | "ts" | "toml" | "json" | "xml" | "md" => "text-x-script",
        _ => "text-x-generic",
    }
}

fn open_path(
    target: &Path,
    current_path: &Rc<RefCell<PathBuf>>,
    refresh_view: &Rc<dyn Fn()>,
    status: &Label,
) {
    if target.is_dir() {
        *current_path.borrow_mut() = target.to_path_buf();
        refresh_view();
    } else {
        let file = gio::File::for_path(target);
        if let Err(error) = gio::AppInfo::launch_default_for_uri(
            &file.uri(),
            None::<&gio::AppLaunchContext>,
        ) {
            status.set_text(&format!("Cannot open file: {error}"));
        }
    }
}

fn populate_grid(
    grid: &FlowBox,
    path: &Path,
    show_hidden: bool,
    status: &Label,
    current_path: Rc<RefCell<PathBuf>>,
    refresh_view: Rc<dyn Fn()>,
) {
    while let Some(child) = grid.first_child() {
        grid.remove(&child);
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
        let card = Button::new();
        card.add_css_class("file-card");
        card.set_has_frame(false);
        let item_detail = if is_dir {
            "Folder".to_string()
        } else {
            format_size(size)
        };
        card.set_tooltip_text(Some(&format!(
            "{} · {}",
            item_path.display(),
            item_detail
        )));

        let content = GtkBox::new(Orientation::Vertical, 7);
        content.set_halign(gtk::Align::Center);
        content.set_valign(gtk::Align::Center);

        let image = Image::from_icon_name(file_icon(is_dir, &item_path));
        image.set_pixel_size(if is_dir { 84 } else { 68 });
        image.add_css_class(if is_dir { "folder-icon" } else { "document-icon" });

        let filename = Label::new(Some(&name));
        filename.add_css_class("file-name");
        filename.set_max_width_chars(18);
        filename.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
        filename.set_xalign(0.5);

        content.append(&image);
        content.append(&filename);
        card.set_child(Some(&content));

        let target = item_path.clone();
        let current_path = current_path.clone();
        let refresh_view = refresh_view.clone();
        let status = status.clone();
        card.connect_clicked(move |_| {
            open_path(&target, &current_path, &refresh_view, &status);
        });

        grid.insert(&card, -1);
    }

    status.set_text(&format!(
        "{} items  ·  {}",
        count,
        path.file_name().and_then(|name| name.to_str()).unwrap_or("/")
    ));
}

fn rail_button(icon_name: &str, title: &str) -> Button {
    let button = Button::new();
    button.add_css_class("rail-button");

    let row = GtkBox::new(Orientation::Horizontal, 8);
    let icon = Image::from_icon_name(icon_name);
    icon.set_pixel_size(14);
    let label = Label::new(Some(title));
    label.set_xalign(0.0);
    label.set_ellipsize(gtk::pango::EllipsizeMode::End);
    label.set_hexpand(true);

    row.append(&icon);
    row.append(&label);
    button.set_child(Some(&row));
    button
}

fn add_place_button(
    rail: &GtkBox,
    icon_name: &str,
    title: &str,
    target: PathBuf,
    current_path: Rc<RefCell<PathBuf>>,
    refresh_view: Rc<dyn Fn()>,
    status: Label,
) {
    let button = rail_button(icon_name, title);
    button.set_tooltip_text(Some(&target.display().to_string()));
    button.connect_clicked(move |_| {
        if target.is_dir() {
            *current_path.borrow_mut() = target.clone();
            refresh_view();
        } else {
            status.set_text(&format!("{} is not available.", target.display()));
        }
    });
    rail.append(&button);
}

fn build_ui(app: &Application) {
    let css_provider = install_css();
    let settings = Rc::new(RefCell::new(load_settings()));
    apply_font_size(&css_provider, settings.borrow().font_size);

    let initial_path = home_dir();
    let current_path = Rc::new(RefCell::new(initial_path));
    let show_hidden = Rc::new(Cell::new(false));

    let window = ApplicationWindow::builder()
        .application(app)
        .title("RFM — File Manager")
        .default_width(1160)
        .default_height(740)
        .build();

    let shell = GtkBox::new(Orientation::Horizontal, 0);
    shell.add_css_class("app-shell");

    let main = GtkBox::new(Orientation::Vertical, 0);
    main.set_hexpand(true);

    let topbar = GtkBox::new(Orientation::Horizontal, 9);
    topbar.add_css_class("topbar");

    let brand = Label::new(Some("RFM"));
    brand.add_css_class("brand");

    let parent_button = Button::with_label("↑");
    parent_button.add_css_class("toolbar-button");
    parent_button.set_tooltip_text(Some("Parent directory"));

    let refresh_button = Button::with_label("↻");
    refresh_button.add_css_class("toolbar-button");
    refresh_button.set_tooltip_text(Some("Refresh"));

    let location = Entry::new();
    location.add_css_class("location-entry");
    location.set_hexpand(true);
    location.set_placeholder_text(Some("Type a location…"));

    let new_folder_button = Button::with_label("+ Folder");
    new_folder_button.add_css_class("toolbar-button");

    let font_down_button = Button::with_label("A−");
    font_down_button.add_css_class("toolbar-button");
    font_down_button.set_tooltip_text(Some("Decrease font size"));
    let font_up_button = Button::with_label("A+");
    font_up_button.add_css_class("toolbar-button");
    font_up_button.set_tooltip_text(Some("Increase font size"));

    topbar.append(&brand);
    topbar.append(&parent_button);
    topbar.append(&refresh_button);
    topbar.append(&location);
    topbar.append(&new_folder_button);
    topbar.append(&font_down_button);
    topbar.append(&font_up_button);
    main.append(&topbar);

    let content_header = GtkBox::new(Orientation::Horizontal, 8);
    content_header.set_margin_top(14);
    content_header.set_margin_bottom(4);
    content_header.set_margin_start(18);
    content_header.set_margin_end(18);

    let page_title = Label::new(Some("Files"));
    page_title.add_css_class("section-title");
    page_title.set_xalign(0.0);
    page_title.set_hexpand(true);

    let count_hint = Label::new(Some("GRID VIEW"));
    count_hint.add_css_class("muted");

    content_header.append(&page_title);
    content_header.append(&count_hint);
    main.append(&content_header);

    let grid = FlowBox::new();
    grid.add_css_class("file-grid");
    grid.set_selection_mode(SelectionMode::None);
    grid.set_homogeneous(true);
    grid.set_min_children_per_line(3);
    grid.set_max_children_per_line(7);
    grid.set_row_spacing(12);
    grid.set_column_spacing(12);
    grid.set_activate_on_single_click(false);

    let scroller = ScrolledWindow::builder()
        .hexpand(true)
        .vexpand(true)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(&grid)
        .build();

    let body = GtkBox::new(Orientation::Vertical, 0);
    body.add_css_class("main-area");
    body.set_hexpand(true);
    body.set_vexpand(true);
    body.append(&scroller);
    main.append(&body);

    let status = Label::new(None);
    status.add_css_class("statusbar");
    status.set_xalign(0.0);
    main.append(&status);

    let rail = GtkBox::new(Orientation::Vertical, 4);
    rail.add_css_class("right-rail");

    let places_heading = Label::new(Some("PLACES"));
    places_heading.add_css_class("rail-heading");
    places_heading.set_xalign(0.0);
    rail.append(&places_heading);

    let home = home_dir();
    let refresh_holder: Rc<RefCell<Option<Rc<dyn Fn()>>>> =
        Rc::new(RefCell::new(None));
    let refresh_view: Rc<dyn Fn()> = {
        let current_path = current_path.clone();
        let show_hidden = show_hidden.clone();
        let grid = grid.clone();
        let status = status.clone();
        let location = location.clone();
        let refresh_holder = refresh_holder.clone();
        Rc::new(move || {
            let path = current_path.borrow().clone();
            location.set_text(&path.to_string_lossy());
            let callback = refresh_holder
                .borrow()
                .as_ref()
                .expect("refresh callback is initialized before use")
                .clone();
            populate_grid(
                &grid,
                &path,
                show_hidden.get(),
                &status,
                current_path.clone(),
                callback,
            );
        })
    };
    *refresh_holder.borrow_mut() = Some(refresh_view.clone());

    // The right rail intentionally stays narrow: it acts as a compact places strip.
    add_place_button(
        &rail,
        "user-home",
        "Home",
        home.clone(),
        current_path.clone(),
        refresh_view.clone(),
        status.clone(),
    );

    for (folder, icon) in [
        ("Desktop", "user-desktop"),
        ("Documents", "folder-documents"),
        ("Downloads", "folder-download"),
        ("Pictures", "folder-pictures"),
        ("Music", "folder-music"),
        ("Videos", "folder-videos"),
    ] {
        add_place_button(
            &rail,
            icon,
            folder,
            home.join(folder),
            current_path.clone(),
            refresh_view.clone(),
            status.clone(),
        );
    }

    let rail_separator = gtk::Separator::new(Orientation::Horizontal);
    rail_separator.set_margin_top(5);
    rail_separator.set_margin_bottom(3);
    rail.append(&rail_separator);

    let tools_heading = Label::new(Some("VIEW"));
    tools_heading.add_css_class("rail-heading");
    tools_heading.set_xalign(0.0);
    rail.append(&tools_heading);

    let hidden_button = Button::with_label("◉  Hidden files");
    hidden_button.add_css_class("rail-button");
    {
        let show_hidden = show_hidden.clone();
        let refresh_view = refresh_view.clone();
        hidden_button.connect_clicked(move |button| {
            let next = !show_hidden.get();
            show_hidden.set(next);
            button.set_label(if next { "◉  Hide hidden" } else { "◉  Hidden files" });
            refresh_view();
        });
    }
    rail.append(&hidden_button);

    let refresh_rail = rail_button("view-refresh", "Refresh");
    {
        let refresh_view = refresh_view.clone();
        refresh_rail.connect_clicked(move |_| refresh_view());
    }
    rail.append(&refresh_rail);

    let spacer = GtkBox::new(Orientation::Vertical, 0);
    spacer.set_vexpand(true);
    rail.append(&spacer);

    let rail_footer = Label::new(Some("RFM 0.2"));
    rail_footer.add_css_class("muted");
    rail_footer.set_xalign(0.5);
    rail.append(&rail_footer);

    // Drag the separator to resize the places rail. GTK keeps the end pane fixed
    // when the window changes size; the selected width is persisted in config.
    let paned = Paned::new(Orientation::Horizontal);
    paned.add_css_class("sidebar-splitter");
    paned.set_wide_handle(true);
    paned.set_resize_start_child(true);
    paned.set_shrink_start_child(false);
    paned.set_resize_end_child(false);
    paned.set_shrink_end_child(false);
    paned.set_start_child(Some(&main));
    paned.set_end_child(Some(&rail));
    paned.set_position((1160 - settings.borrow().sidebar_width - 7).max(0));
    paned.set_hexpand(true);
    paned.set_vexpand(true);
    shell.append(&paned);
    window.set_child(Some(&shell));

    {
        let settings = settings.clone();
        paned.connect_notify_local(Some("position"), move |pane, _| {
            let available = pane.width();
            if available > 0 {
                let width = (available - pane.position()).clamp(88, 260);
                let mut config = settings.borrow_mut();
                if config.sidebar_width != width {
                    config.sidebar_width = width;
                    save_settings(&config);
                }
            }
        });
    }

    {
        let settings = settings.clone();
        let provider = css_provider.clone();
        font_down_button.connect_clicked(move |_| {
            let mut config = settings.borrow_mut();
            config.font_size = (config.font_size - 1).clamp(9, 22);
            apply_font_size(&provider, config.font_size);
            save_settings(&config);
        });
    }

    {
        let settings = settings.clone();
        let provider = css_provider.clone();
        font_up_button.connect_clicked(move |_| {
            let mut config = settings.borrow_mut();
            config.font_size = (config.font_size + 1).clamp(9, 22);
            apply_font_size(&provider, config.font_size);
            save_settings(&config);
        });
    }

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

    // Refresh once after all widgets and the compact side rail are in place.
    let path = current_path.borrow().clone();
    location.set_text(&path.to_string_lossy());
    populate_grid(
        &grid,
        &path,
        show_hidden.get(),
        &status,
        current_path.clone(),
        refresh_view.clone(),
    );

    window.present();
}

fn main() {
    let app = Application::builder()
        .application_id("org.rfm.FileManager")
        .build();
    app.connect_activate(build_ui);
    app.run();
}
