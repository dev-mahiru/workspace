use gtk::prelude::*;
use gtk::{gdk, gio, glib, pango};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::process::Command;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{fs, io};

// Dark graphite surfaces with a compact Places sidebar.
const CSS: &str = "
* { border-radius: 0; box-shadow: none; text-shadow: none; background-image: none; transition: none;
    background-color: transparent; color: #f4f4f6;
    font-family: \"Figtree\", \"Inter\", \"Noto Sans\", sans-serif;
    font-size: 9pt; }
window { background-color: #131315; }
.rail { background-color: #1c1c20; padding: 5px 4px; }
button { border: none; min-width: 30px; min-height: 30px; padding: 0;
    transition: none; }
button:hover { background-color: #202025; }
button.on *, button:checked * { color: #3584e4; }
button, gridview > child { outline-style: none; }
entry { background-color: #101014; border: 0.5px solid #303039; min-height: 28px;
    margin: 5px 6px 3px; padding: 0 8px; caret-color: #a9caff;
    transition: none; }
entry:focus-within { border-color: #7899c8; }
.address-entry { background-color: #09090d; border: 0.5px solid #383843;
    min-height: 30px; margin: 2px 3px; padding: 0 10px; caret-color: #b7d4ff; }
.address-entry:focus-within { background-color: #07070b; border-color: #86a9da; }
.rename-frame { background-color: #1c1c20; border: 0.5px solid #232329; padding: 4px; }
.rename-frame > label { color: #f4f4f6; font-size: 9pt; font-weight: 600; padding: 0 5px; }
.rename-entry { background-color: #131315; border: 0.5px solid #232329; min-height: 28px; margin: 6px 6px 4px; padding: 4px 10px; }
.rename-entry:focus-within { border-color: #6e8eb8; }
.key-hint { background-color: #131315; border: 0.5px solid #232329; border-radius: 0;
    color: #f4f4f6; font-family: monospace; font-size: 8pt; font-weight: 500;
    line-height: 1; padding: 2px 6px; }
.hint-text { color: #8e8e99; font-size: 8pt; }
.command-suggestions { background-color: #24242a; border: 0.5px solid #3a3a44; padding: 3px; }
.command-input { background-color: #101014; border: 0.5px solid #f4f4f6;
    min-height: 32px; padding: 0 8px; }
.command-input:focus-within { border-color: #ffffff; }
.command-prefix { color: #f4f4f6; font-family: monospace; font-size: 9pt; padding-right: 1px; }
.command-input entry { background-color: transparent; border: none;
    outline-style: none; outline-width: 0; box-shadow: none; min-height: 30px;
    margin: 0; padding: 0 2px; }
.command-input entry:focus-within { background-color: transparent; border: none;
    outline-style: none; outline-width: 0; box-shadow: none; }

.command-suggestion { min-height: 23px; padding: 0 7px; border-radius: 0;
    transition: none; }
.command-suggestion:hover { background-color: #303039; }
.command-suggestion match { color: #78aef5; font-weight: 700; }
.command-suggestion-active { background-color: #303039; }
gridview { padding: 4px; }
gridview > child { padding: 0; }
gridview > child:hover { background-color: #202025; }
gridview > child:selected { background-color: #24242a; }
gridview > child:selected label { color: #f4f4f6; }
.cell { padding: 6px; }
popovers { background-color: #1c1c20; }
popover > contents { background-color: #1c1c20; border: 0.5px solid #232329; padding: 3px; }
popover button { min-height: 28px; padding: 0 10px; }
popover separator { background-color: #232329; min-height: 1px; margin: 3px 0; }
.file { color: #8e8e99; }
.cap { font-size: 8pt; color: #8e8e99; }
.rail button { padding: 4px 2px; }
.rail separator { background-color: #232329; min-height: 1px; }
.dim { color: #8e8e99; font-size: 8pt; }
selection { background-color: #3584e4; }
tooltip { background-color: #24242a; border: 0.5px solid #232329; }
scrollbar slider { background-color: #2b2b33; }

/* New layout surfaces, using the previous build's original palette. */
.main-area { background-color: #131315; }
.header { background-color: #1c1c20; border-bottom: 0.5px solid #232329; padding: 5px 8px; }
.toolbar-button { border: none; min-width: 30px; min-height: 30px; padding: 0;
    transition: none; }
.place-button, .menu-row, gridview > child {
    transition: none;
}
paned > separator { background-color: #131315; min-width: 5px; }
paned > separator:hover { background-color: #53535e; }
.file-area { border: 0.5px solid transparent; transition: none; }
.file-area.drop-active { border: 0.5px dashed #7899c8; }
.statusbar { background-color: #1c1c20; border-top: 0.5px solid #232329; padding: 5px 10px; }
.sidebar { background-color: #1c1c20; border-left: 0.5px solid #232329;
    min-width: 190px; padding: 8px 8px 0; }
.sidebar-title { color: #f4f4f6; font-size: 10pt; font-weight: 600; padding: 2px 8px 8px; }
.section-label { color: #8e8e99; font-size: 8pt; font-weight: 600; padding: 8px 8px 4px; }
.favorites-separator { background-color: #383840; min-height: 1px; margin: 4px 0; }
.place-button { border: none; min-width: 30px; min-height: 30px; padding: 0 8px; }
.place-button.on { background-color: #24242a; }
.place-button.on label, .place-button.on image { color: #3584e4; }
.detail-panel { background-color: #1c1c20; border: 1px solid #232329; padding: 8px; }
.sidebar-bottom-title { color: #8e8e99; font-size: 8pt; font-weight: 600; padding: 4px 2px; }
.sidebar-bottom-separator { background-color: #383840; min-width: 1px; }
.detail-title { color: #f4f4f6; font-weight: 600; }
.detail-meta { color: #8e8e99; font-size: 8pt; }
.detail-preview-image { background-color: #131315; border: 1px solid #232329; }
.detail-preview-image.detail-folder-icon { background-color: transparent; border: none; }
.menu-row { border: none; min-height: 30px; padding: 0 8px; }
.menu-row:hover { background-color: #202025; }
button:focus, .menu-row:focus {
    outline-style: none;
    outline-width: 0;
    box-shadow: none;
}
";
fn css_for_font_size(size: i32) -> String {
    let scale = size as f32 / 9.0;
    CSS.replace("10pt", &format!("{:.2}pt", 10.0 * scale))
        .replace("9pt", &format!("{:.2}pt", 9.0 * scale))
        .replace("8pt", &format!("{:.2}pt", 8.0 * scale))
}

struct Item {
    name: String,
    path: PathBuf,
    dir: bool,
    size: u64,
    time: i64,
}

struct Fm {
    win: gtk::ApplicationWindow,
    css: gtk::CssProvider,
    font_size: Cell<i32>,
    paned: gtk::Paned,
    sidebar_revealer: gtk::Revealer,
    sidebar_width: Rc<Cell<i32>>,
    leader_pending: Cell<bool>,
    store: gio::ListStore,
    sel: gtk::MultiSelection,
    grid: gtk::GridView,
    path_label: gtk::Label,
    status: gtk::Label,
    places: RefCell<Vec<(PathBuf, gtk::Button)>>,
    favorites_box: gtk::Box,
    favorites: RefCell<Vec<PathBuf>>,
    load_generation: Cell<u64>,
    usb: gtk::Box,
    area: gtk::Box,
    preview_icon: gtk::Image,
    preview_title: gtk::Label,
    preview_meta: gtk::Label,
    at: Cell<(i32, i32)>,
    seen: RefCell<Vec<Drive>>,
    hidden: gtk::ToggleButton,
    dir: RefCell<PathBuf>,
    history: RefCell<Vec<PathBuf>>,
    forward: RefCell<Vec<PathBuf>>,
    clip: RefCell<(Vec<PathBuf>, bool)>, // files, is_cut
    busy: Cell<bool>,
}

impl Fm {
    fn adjust_font(&self, step: i32) {
        let size = (self.font_size.get() + step).clamp(7, 16);
        if size == self.font_size.get() {
            return;
        }
        self.font_size.set(size);
        self.css.load_from_data(&css_for_font_size(size));
        self.status.set_text(&format!("UI font size: {size} pt"));
    }

    fn toggle_sidebar(&self) {
        let showing = self.sidebar_revealer.reveals_child();
        if showing {
            let available = self.paned.width();
            let width = available - self.paned.position();
            if width >= 180 {
                self.sidebar_width.set(width);
            }
            self.sidebar_revealer.set_reveal_child(false);
            self.status.set_text("Sidebar hidden");
        } else {
            self.sidebar_revealer.set_reveal_child(true);
            self.status.set_text("Sidebar shown");
            let paned = self.paned.clone();
            let sidebar_width = self.sidebar_width.clone();
            glib::timeout_add_local_once(Duration::from_millis(140), move || {
                let available = paned.width();
                if available > sidebar_width.get() + 320 {
                    paned.set_position(available - sidebar_width.get());
                }
            });
        }
    }

    fn drop_destination(&self, x: f64, y: f64) -> PathBuf {
        let mut widget = self.area.pick(x, y, gtk::PickFlags::DEFAULT);
        while let Some(w) = widget {
            if w.has_css_class("cell") {
                if let Ok(index) = w.widget_name().parse::<u32>() {
                    if let Some(object) = self.store.item(index).and_downcast::<glib::BoxedAnyObject>() {
                        let item = object.borrow::<Item>();
                        if item.dir {
                            return item.path.clone();
                        }
                    }
                }
                break;
            }
            widget = w.parent();
        }
        self.dir.borrow().clone()
    }

    fn drop_paths(self: &Rc<Self>, files: Vec<PathBuf>, destination: PathBuf, move_files: bool) {
        let mut seen = HashSet::new();
        let files: Vec<PathBuf> = files.into_iter().filter(|path| seen.insert(path.clone())).collect();
        if files.is_empty() {
            return;
        }
        if self.busy.replace(true) {
            self.status.set_text("Another file operation is running");
            return;
        }
        self.status.set_text(if move_files { "Moving dropped files…" } else { "Copying dropped files…" });
        let fm = self.clone();
        glib::spawn_future_local(async move {
            let result = gio::spawn_blocking(move || {
                files.iter().try_for_each(|path| transfer(path, &destination, move_files))
            }).await;
            fm.busy.set(false);
            fm.done(result.unwrap_or_else(|_| Err(io::Error::other("Drop operation failed"))));
        });
    }

    fn load(self: &Rc<Self>) {
        let dir = self.dir.borrow().clone();
        let show_hidden = self.hidden.is_active();
        let ticket = self.load_generation.get().wrapping_add(1);
        self.load_generation.set(ticket);
        self.path_label.set_text(&dir.to_string_lossy());
        self.status.set_text("Loading directory…");
        self.sel.unselect_all();
        let empty: [glib::Object; 0] = [];
        self.store.splice(0, self.store.n_items(), &empty);
        self.mark();
        self.update_preview();

        // Directory enumeration, metadata queries and sorting stay off the GTK thread.
        // A generation ticket prevents an older slow load replacing a newer directory.
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let result = gio::spawn_blocking(move || {
                let entries = match fs::read_dir(&dir) {
                    Ok(entries) => entries,
                    Err(error) => return (Vec::new(), error.to_string()),
                };
                let mut items = Vec::new();
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    if !show_hidden && name.starts_with('.') {
                        continue;
                    }
                    let path = entry.path();
                    // Follow directory symlinks such as /bin, /sbin and /lib*.
                    let Ok(meta) = fs::metadata(&path).or_else(|_| fs::symlink_metadata(&path)) else {
                        continue;
                    };
                    let time = meta.modified().ok()
                        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                        .map_or(0, |d| d.as_secs() as i64);
                    items.push(Item { name, path, dir: meta.is_dir(), size: meta.len(), time });
                }
                items.sort_by_cached_key(|item| (!item.dir, item.name.to_lowercase()));
                let message = format!("{} items", items.len());
                (items, message)
            }).await;

            let Some(fm) = weak.upgrade() else { return };
            if fm.load_generation.get() != ticket {
                return;
            }
            let (items, message) = result.unwrap_or_else(|error| {
                (Vec::new(), format!("Directory load failed: {error:?}"))
            });
            let total = items.len();
            let mut pending = items.into_iter().map(glib::BoxedAnyObject::new);
            let batch_fm = fm.clone();
            glib::timeout_add_local(Duration::from_millis(1), move || {
                if batch_fm.load_generation.get() != ticket {
                    return glib::ControlFlow::Break;
                }

                let batch: Vec<_> = pending.by_ref().take(64).collect();
                if !batch.is_empty() {
                    let position = batch_fm.store.n_items();
                    batch_fm.store.splice(position, 0, &batch);
                }

                let loaded = batch_fm.store.n_items() as usize;
                if loaded >= total {
                    batch_fm.status.set_text(&message);
                    batch_fm.mark();
                    batch_fm.update_preview();
                    glib::ControlFlow::Break
                } else {
                    batch_fm.status.set_text(&format!("Loading {loaded}/{total}…"));
                    glib::ControlFlow::Continue
                }
            });
        });
    }

    fn add_favorite(self: &Rc<Self>) {
        let target = self.selected().into_iter().next()
            .filter(|path| path.is_dir())
            .unwrap_or_else(|| self.dir.borrow().clone());
        if self.add_favorite_path(target, true) {
            self.status.set_text("Added to Favorites");
        } else {
            self.status.set_text("Already in Favorites or unavailable");
        }
    }

    fn add_favorite_path(self: &Rc<Self>, path: PathBuf, persist: bool) -> bool {
        if !path.is_dir() || self.places.borrow().iter().any(|(saved, _)| saved == &path) {
            return false;
        }
        let caption = path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| path.display().to_string());
        let button = sidebar_button("folder-symbolic", &caption, &path.to_string_lossy());
        let weak = Rc::downgrade(self);
        let destination = path.clone();
        button.connect_clicked(move |_| {
            if let Some(fm) = weak.upgrade() {
                fm.go(destination.clone());
            }
        });
        self.bind_favorite_menu(&button, path.clone());

        // Insert new favorites immediately before Trash. If Trash was removed,
        // use Computer as the stable lower boundary; otherwise append as fallback.
        let mut places = self.places.borrow_mut();
        let trash = trash_files_dir();
        let insert_at = places.iter().position(|(saved, _)| saved == &trash)
            .or_else(|| places.iter().position(|(saved, _)| saved.as_path() == Path::new("/")))
            .unwrap_or(places.len());
        let sibling = insert_at.checked_sub(1)
            .and_then(|index| places.get(index).map(|(_, button)| button.clone()));
        self.favorites_box.insert_child_after(&button, sibling.as_ref());
        places.insert(insert_at, (path.clone(), button));
        drop(places);

        let mut favorites = self.favorites.borrow_mut();
        let favorite_index = insert_at.min(favorites.len());
        favorites.insert(favorite_index, path);
        if persist {
            save_favorites(&favorites);
        }
        true
    }

    fn bind_favorite_menu(self: &Rc<Self>, button: &gtk::Button, path: PathBuf) {
        let gesture = gtk::GestureClick::new();
        gesture.set_button(gdk::BUTTON_SECONDARY);
        let fm = self.clone();
        let anchor = button.clone();
        gesture.connect_pressed(move |gesture, _, _, _| {
            gesture.set_state(gtk::EventSequenceState::Claimed);
            fm.favorite_context_menu(&anchor, path.clone());
        });
        button.add_controller(gesture);
    }

    fn favorite_context_menu(self: &Rc<Self>, anchor: &gtk::Button, path: PathBuf) {
        let list = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let remove = menu_row("Remove from Favorites", "");
        let fm = self.clone();
        remove.connect_clicked(move |button| {
            close(button);
            if fm.remove_favorite(&path) {
                fm.status.set_text("Removed from Favorites");
            }
        });
        list.append(&remove);

        let popover = gtk::Popover::builder()
            .has_arrow(false)
            .halign(gtk::Align::Start)
            .child(&list)
            .build();
        popover.set_parent(anchor);
        popover.connect_closed(|popover| {
            let popover = popover.clone();
            glib::idle_add_local_once(move || popover.unparent());
        });
        popover.popup();
    }

    fn remove_favorite(&self, path: &Path) -> bool {
        let mut places = self.places.borrow_mut();
        let Some(index) = places.iter().position(|(saved, _)| saved == path) else {
            return false;
        };
        let (_, button) = places.remove(index);
        self.favorites_box.remove(&button);

        let mut favorites = self.favorites.borrow_mut();
        favorites.retain(|saved| saved != path);
        save_favorites(&favorites);
        drop(favorites);
        drop(places);
        self.mark();
        true
    }

    /// Highlight the rail button for the current folder.
    fn mark(&self) {
        let dir = self.dir.borrow();
        let set = |b: &gtk::Widget, on: bool| {
            if on { b.add_css_class("on") } else { b.remove_css_class("on") }
        };
        for (p, b) in self.places.borrow().iter() {
            set(b.upcast_ref(), *p == *dir);
        }
        let mut child = self.usb.first_child();
        for d in self.seen.borrow().iter() {
            let Some(b) = child else { break };
            set(&b, d.mount.as_ref() == Some(&*dir));
            child = b.next_sibling();
        }
    }

    fn update_preview(&self) {
        if let Some(path) = self.selected().into_iter().next() {
            let name = path.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.to_string_lossy().into_owned());
            let meta = fs::metadata(&path).ok();
            let dir = meta.as_ref().is_some_and(|m| m.is_dir());
            let size = meta.as_ref().map_or(0, |m| m.len());
            let modified = meta.as_ref()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs() as i64);
            let item = Item { name: name.clone(), path: path.clone(), dir, size, time: modified };
            let (content_type, _) = guess_type(&name);
            let is_image = !dir && content_type.starts_with("image/")
                && meta.as_ref().is_some_and(|m| m.is_file());
            let kind = if dir {
                "Folder".to_string()
            } else {
                gio::content_type_get_description(&content_type).to_string()
            };
            let detail = if dir {
                format!(
                    "Items: …\nModified: {}",
                    date(modified)
                )
            } else if is_image {
                let format = path.extension()
                    .map(|e| e.to_string_lossy().to_uppercase())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "Unknown".to_string());
                format!(
                    "Format: {format}\nType: {kind}\nSize: {}\nModified: {}",
                    human(size),
                    date(modified)
                )
            } else {
                format!(
                    "Type: {kind}\nSize: {}\nModified: {}",
                    human(size),
                    date(modified)
                )
            };

            self.preview_title.set_text(&name);
            self.preview_meta.set_text(&detail);
            if dir {
                let count_path = path.clone();
                let image = self.preview_icon.clone();
                let metadata = self.preview_meta.clone();
                let tag = path.to_string_lossy().into_owned();
                glib::spawn_future_local(async move {
                    let count = gio::spawn_blocking(move || {
                        fs::read_dir(count_path).map_or(0, |entries| entries.count())
                    }).await.unwrap_or(0);
                    if image.widget_name() == tag {
                        metadata.set_text(&format!("Items: {count}\nModified: {}", date(modified)));
                    }
                });
                self.preview_icon.add_css_class("detail-folder-icon");
            } else {
                self.preview_icon.remove_css_class("detail-folder-icon");
            }
            self.preview_icon.set_widget_name(&path.to_string_lossy());
            self.preview_icon.set_from_gicon(&icon_for(&item));
            if is_image {
                self.preview_icon.set_pixel_size(96);
                self.preview_icon.set_size_request(96, 96);
                let key = (path.clone(), modified);
                if let Some(texture) = THUMBS.with(|cache| cache.borrow().get(&key).cloned()) {
                    self.preview_icon.set_paintable(Some(&texture));
                } else {
                    let image = self.preview_icon.clone();
                    let tag = path.to_string_lossy().into_owned();
                    glib::spawn_future_local(async move {
                        let source = key.0.clone();
                        let Ok(Some((data, w, h, stride, alpha))) =
                            gio::spawn_blocking(move || thumb(&source)).await
                        else {
                            return;
                        };
                        let format = if alpha {
                            gdk::MemoryFormat::R8g8b8a8
                        } else {
                            gdk::MemoryFormat::R8g8b8
                        };
                        let texture: gdk::Texture =
                            gdk::MemoryTexture::new(w, h, format, &data, stride as usize).upcast();
                        THUMBS.with(|cache| {
                            let mut cache = cache.borrow_mut();
                            if cache.len() > 1500 {
                                cache.clear();
                            }
                            cache.insert(key, texture.clone());
                        });
                        if image.widget_name() == tag {
                            image.set_paintable(Some(&texture));
                        }
                    });
                }
            } else {
                self.preview_icon.set_pixel_size(if dir { 76 } else { 64 });
                self.preview_icon.set_size_request(76, 76);
            }
        } else {
            let dir = self.dir.borrow().clone();
            let name = dir.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Computer".to_string());
            let item = Item { name: name.clone(), path: dir.clone(), dir: true, size: 0, time: 0 };
            self.preview_icon.add_css_class("detail-folder-icon");
            self.preview_icon.set_widget_name(&dir.to_string_lossy());
            self.preview_icon.set_from_gicon(&icon_for(&item));
            self.preview_icon.set_pixel_size(76);
            self.preview_icon.set_size_request(76, 76);
            self.preview_title.set_text(&name);
            self.preview_meta.set_text(&format!(
                "Current folder\nItems: {}\n{}",
                self.store.n_items(),
                dir.display()
            ));
        }
    }

    fn refresh_drives(self: &Rc<Self>) {
        let list = drives();
        if *self.seen.borrow() == list {
            return;
        }
        while let Some(c) = self.usb.first_child() {
            self.usb.remove(&c);
        }
        for d in &list {
            let tip = format!("{} ({})\nRight-click to eject", d.name, d.dev);
            let b = sidebar_button("drive-removable-media-symbolic", &d.name, &tip);
            let (fm, drive) = (self.clone(), d.clone());
            b.connect_clicked(move |_| fm.open_drive(drive.clone()));
            let right = gtk::GestureClick::new();
            right.set_button(gdk::BUTTON_SECONDARY);
            let (fm, drive) = (self.clone(), d.clone());
            right.connect_pressed(move |_, _, _, _| fm.eject(drive.clone()));
            b.add_controller(right);
            self.usb.append(&b);
        }
        *self.seen.borrow_mut() = list;
        self.mark();
    }

    fn open_drive(self: &Rc<Self>, d: Drive) {
        if let Some(m) = d.mount {
            return self.go(m);
        }
        self.status.set_text("Mounting…");
        let fm = self.clone();
        glib::spawn_future_local(async move {
            let dev = d.dev.clone();
            let result = gio::spawn_blocking(move || udisks("mount", &dev)).await;
            fm.refresh_drives();
            if let Ok(Err(e)) = result {
                return fm.status.set_text(&e);
            }
            let mount = fm.seen.borrow().iter().find(|x| x.dev == d.dev).and_then(|x| x.mount.clone());
            if let Some(m) = mount {
                fm.go(m);
            }
        });
    }

    fn eject(self: &Rc<Self>, d: Drive) {
        let Some(mount) = d.mount else { return };
        if self.busy.get() {
            return self.status.set_text("Paste still running");
        }
        if self.dir.borrow().starts_with(&mount) {
            self.go(glib::home_dir());
        }
        self.status.set_text("Unmounting…");
        let fm = self.clone();
        glib::spawn_future_local(async move {
            let result = gio::spawn_blocking(move || udisks("unmount", &d.dev)).await;
            fm.refresh_drives();
            match result {
                Ok(Ok(())) => fm.status.set_text("Unmounted, safe to remove"),
                Ok(Err(e)) => fm.status.set_text(&e),
                Err(_) => fm.status.set_text("Unmount failed"),
            }
        });
    }

    fn open(self: &Rc<Self>, path: PathBuf) {
        if path.is_dir() {
            return self.go(path);
        }
        let uri = gio::File::for_path(path).uri();
        if let Err(e) = gio::AppInfo::launch_default_for_uri(&uri, None::<&gio::AppLaunchContext>) {
            self.status.set_text(&e.to_string());
        }
    }

    fn popup(&self, child: &impl IsA<gtk::Widget>) {
        let pop = gtk::Popover::builder().has_arrow(false).halign(gtk::Align::Start).child(child).build();
        let (x, y) = self.at.get();
        pop.set_parent(&self.area);
        pop.set_pointing_to(Some(&gdk::Rectangle::new(x, y, 1, 1)));
        pop.connect_closed(|p| {
            let p = p.clone();
            glib::idle_add_local_once(move || p.unparent());
        });
        pop.popup();
    }

    fn menu(self: &Rc<Self>, on_item: bool) {
        type Act = fn(&Rc<Fm>);
        let normal_item: &[(&str, &str, Act)] = &[
            ("Open", "Enter", |f| {
                if let Some(p) = f.selected().into_iter().next() {
                    f.open(p)
                }
            }),
            ("Open with…", "", |f| f.open_with()),
            ("Open in terminal", "", |f| f.terminal()),
            ("", "", |_| {}),
            ("Cut", "Ctrl+X", |f| f.copy(true)),
            ("Copy", "Ctrl+C", |f| f.copy(false)),
            ("Copy path", "", |f| f.copy_path()),
            ("", "", |_| {}),
            ("Rename", "F2", |f| f.rename()),
            ("Move to Trash", "Del", |f| f.trash()),
            ("Delete permanently", "Shift+Del", |f| f.confirm_delete()),
            ("", "", |_| {}),
            ("Properties", "", |f| f.properties()),
        ];
        let trash_item: &[(&str, &str, Act)] = &[
            ("Open", "Enter", |f| {
                if let Some(p) = f.selected().into_iter().next() {
                    f.open(p)
                }
            }),
            ("Open with…", "", |f| f.open_with()),
            ("Open in terminal", "", |f| f.terminal()),
            ("", "", |_| {}),
            ("Restore", "", |f| f.restore()),
            ("Remove from Trash", "Shift+Del", |f| f.confirm_delete()),
            ("Empty Trash", "", |f| f.confirm_empty_trash()),
            ("", "", |_| {}),
            ("Properties", "", |f| f.properties()),
        ];
        let item = if self.is_trash_dir() { trash_item } else { normal_item };
        let normal_space: &[(&str, &str, Act)] = &[
            ("New folder", "Ctrl+Shift+N", |f| f.mkdir()),
            ("New file", "", |f| f.mkfile()),
            ("Paste", "Ctrl+V", |f| f.paste()),
            ("", "", |_| {}),
            ("Open terminal here", "", |f| f.terminal()),
            ("Select all", "Ctrl+A", |f| {
                f.sel.select_all();
            }),
            ("Hidden files", "Ctrl+Shift+H", |f| f.hidden.set_active(!f.hidden.is_active())),
            ("Refresh", "F5", |f| f.load()),
        ];
        let trash_space: &[(&str, &str, Act)] = &[
            ("Empty Trash", "", |f| f.confirm_empty_trash()),
            ("Refresh", "F5", |f| f.load()),
        ];
        let space = if self.is_trash_dir() { trash_space } else { normal_space };
        let list = gtk::Box::new(gtk::Orientation::Vertical, 0);
        for &(label, hint, act) in if on_item { item } else { space } {
            if label.is_empty() {
                list.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
                continue;
            }
            let row = menu_row(label, hint);
            let fm = self.clone();
            row.connect_clicked(move |b| {
                close(b);
                act(&fm);
            });
            list.append(&row);
        }
        self.popup(&list);
    }

    fn open_with(self: &Rc<Self>) {
        let Some(path) = self.selected().into_iter().next() else { return };
        let file = gio::File::for_path(&path);
        let flags = gio::FileQueryInfoFlags::NONE;
        let info = file.query_info("standard::content-type", flags, gio::Cancellable::NONE);
        let kind = info.ok().and_then(|i| i.content_type()).unwrap_or_default();
        let mut apps = gio::AppInfo::all_for_type(&kind);
        if apps.is_empty() {
            apps = gio::AppInfo::all().into_iter().filter(|a| a.should_show()).collect();
        }
        let list = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let command = gtk::Entry::builder().placeholder_text("command, e.g. mpv").build();
        list.append(&command);
        for app in apps {
            let row = menu_row(&app.name(), "");
            let (fm, file) = (self.clone(), file.clone());
            row.connect_clicked(move |b| {
                close(b);
                if let Err(e) = app.launch(&[file.clone()], None::<&gio::AppLaunchContext>) {
                    fm.status.set_text(&e.to_string());
                }
            });
            list.append(&row);
        }
        let fm = self.clone();
        command.connect_activate(move |e| {
            let text = e.text();
            let mut words = text.split_whitespace();
            let Some(program) = words.next() else { return };
            close(e);
            if !run(Command::new(program).args(words).arg(&path)) {
                fm.status.set_text("Command not found");
            }
        });
        let scroll = gtk::ScrolledWindow::builder()
            .child(&list)
            .propagate_natural_height(true)
            .max_content_height(300)
            .min_content_width(240)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .build();
        self.popup(&scroll);
    }

    fn terminal(&self) {
        let picked = self.selected().into_iter().next().filter(|p| p.is_dir());
        let dir = picked.unwrap_or_else(|| self.dir.borrow().clone());
        let env = std::env::var("TERMINAL").ok();
        let mut names = env.iter().map(String::as_str).chain(["st", "alacritty", "kitty", "urxvt", "xterm"]);
        if !names.any(|t| run(Command::new(t).current_dir(&dir))) {
            self.status.set_text("No terminal found, set $TERMINAL");
        }
    }

    fn mkfile(self: &Rc<Self>) {
        let fm = self.clone();
        prompt(&self.win, "New file", "", move |name| {
            let target = fm.dir.borrow().join(name);
            fm.done(fs::File::create_new(target).map(drop));
        });
    }

    fn copy_path(&self) {
        let paths: Vec<_> = self.selected().iter().map(|p| p.to_string_lossy().into_owned()).collect();
        self.win.clipboard().set_text(&paths.join("\n"));
    }

    fn confirm_delete(self: &Rc<Self>) {
        let files = self.selected();
        if files.is_empty() {
            return;
        }
        let question = format!("Permanently delete {} item(s)?", files.len());
        let yes = menu_row("Delete", "");
        let ask = gtk::Box::new(gtk::Orientation::Vertical, 4);
        ask.append(&gtk::Label::new(Some(&question)));
        ask.append(&yes);
        let fm = self.clone();
        yes.connect_clicked(move |b| {
            close(b);
            fm.delete(files.clone());
        });
        self.popup(&ask);
    }

    fn delete(self: &Rc<Self>, files: Vec<PathBuf>) {
        if self.busy.replace(true) {
            return;
        }
        self.status.set_text("Deleting…");
        let fm = self.clone();
        glib::spawn_future_local(async move {
            let job = move || {
                files.iter().try_for_each(|p| -> io::Result<()> {
                    if p.symlink_metadata()?.is_dir() {
                        fs::remove_dir_all(p)
                    } else {
                        fs::remove_file(p)
                    }
                })
            };
            let result = gio::spawn_blocking(job).await;
            fm.busy.set(false);
            fm.done(result.unwrap_or_else(|_| Err(io::Error::other("Delete failed"))));
        });
    }

    fn properties(&self) {
        use std::os::unix::fs::MetadataExt;
        let Some(p) = self.selected().into_iter().next() else { return };
        let Ok(m) = p.symlink_metadata() else { return };
        let size = if m.is_dir() {
            format!("{} items", fs::read_dir(&p).map_or(0, |d| d.count()))
        } else {
            human(m.len())
        };
        let mode = m.mode() & 0o7777;
        let text = format!("{}\nSize: {size}\nModified: {}\nPermissions: {mode:o}", p.display(), date(m.mtime()));
        let label = gtk::Label::builder()
            .label(text)
            .xalign(0.0)
            .wrap(true)
            .wrap_mode(pango::WrapMode::WordChar)
            .max_width_chars(40)
            .build();
        self.popup(&label);
    }


    fn go(self: &Rc<Self>, to: PathBuf) {
        if !to.is_dir() { return self.status.set_text("Not a directory"); }
        let from = self.dir.replace(to);
        self.history.borrow_mut().push(from);
        self.forward.borrow_mut().clear();
        self.load();
        self.grid.grab_focus();
    }

    fn back(self: &Rc<Self>) {
        let Some(prev) = self.history.borrow_mut().pop() else { return };
        let current = self.dir.replace(prev);
        self.forward.borrow_mut().push(current);
        self.load();
        self.grid.grab_focus();
    }

    fn forward(self: &Rc<Self>) {
        let Some(next) = self.forward.borrow_mut().pop() else { return };
        let current = self.dir.replace(next);
        self.history.borrow_mut().push(current);
        self.load();
        self.grid.grab_focus();
    }

    fn move_selection(&self, delta: i32) {
        let count = self.store.n_items() as i32;
        if count == 0 { return; }
        let selected = (0..count).find(|&i| self.sel.is_selected(i as u32));
        let next = match selected {
            Some(current) => (current + delta).clamp(0, count - 1),
            None if delta >= 0 => 0,
            None => count - 1,
        } as u32;
        self.sel.unselect_all();
        self.sel.select_item(next, true);
        self.grid.grab_focus();
    }

    fn command(self: &Rc<Self>, input: &str) {
        let raw = input.trim().trim_start_matches(':').trim();
        if raw.is_empty() {
            self.status.set_text("Empty command");
            return;
        }

        // Absolute paths and home/environment expressions navigate directly.
        // A simple :/name remains the existing in-folder filename search.
        let home_expression = raw.starts_with('~')
            || raw.starts_with("$HOME")
            || raw.starts_with("${HOME}")
            || raw.starts_with("$USER")
            || raw.starts_with("${USER}");
        let absolute_path = raw.starts_with('/');
        let expanded_path = expand_command_path(raw);
        let nested_absolute_path = absolute_path && raw.trim_start_matches('/').contains('/');
        if home_expression || nested_absolute_path || (absolute_path && expanded_path.is_dir()) {
            if expanded_path.is_dir() {
                self.go(expanded_path);
            } else {
                self.status.set_text(&format!("Not a directory: {}", expanded_path.display()));
            }
            return;
        }

        let mut parts = raw.splitn(2, char::is_whitespace);
        let cmd = parts.next().unwrap_or("").trim_start_matches(':');
        let arg = parts.next().unwrap_or("").trim();
        if cmd.starts_with('/') {
            let query = cmd.trim_start_matches('/').to_lowercase();
            if query.is_empty() {
                self.status.set_text("Usage: :/filename");
                return;
            }
            let found = (0..self.store.n_items()).find(|&i| self.store.item(i)
                .and_downcast::<glib::BoxedAnyObject>()
                .is_some_and(|o| o.borrow::<Item>().name.to_lowercase().contains(&query)));
            if let Some(i) = found {
                self.sel.unselect_all();
                self.sel.select_item(i, true);
                self.grid.grab_focus();
                self.status.set_text(&format!("Found: {query}"));
            } else {
                self.status.set_text(&format!("No match: {query}"));
            }
            return;
        }
        match cmd {
            "back" => self.back(),
            "forward" => self.forward(),
            "up" => self.up(),
            "home" => self.go(glib::home_dir()),
            "refresh" => self.load(),
            "hidden" => self.hidden.set_active(!self.hidden.is_active()),
            "mkdir" | "new" => self.mkdir(),
            "rename" => self.rename(),
            "trash" => self.open_trash(),
            "delete" => self.confirm_delete(),
            "restore" => self.restore(),
            "empty-trash" => self.confirm_empty_trash(),
            "open" => if let Some(p) = self.selected().into_iter().next() { self.open(p); },
            "search" | "find" => {
                if arg.is_empty() {
                    self.status.set_text("Usage: :search <filename>");
                } else {
                    let query = arg.to_lowercase();
                    let found = (0..self.store.n_items()).find(|&i| self.store.item(i)
                        .and_downcast::<glib::BoxedAnyObject>()
                        .is_some_and(|o| o.borrow::<Item>().name.to_lowercase().contains(&query)));
                    if let Some(i) = found {
                        self.sel.unselect_all();
                        self.sel.select_item(i, true);
                        self.grid.grab_focus();
                        self.status.set_text(&format!("Found: {arg}"));
                    } else {
                        self.status.set_text(&format!("No match: {arg}"));
                    }
                }
            }
            "keymap" | "help" => self.show_keymap(),
            _ => self.status.set_text(&format!("Unknown command: {cmd}  (:keymap for help)")),
        }
    }

    fn command_prompt(self: &Rc<Self>) {
        const COMMANDS: &[&str] = &[
            "back", "delete", "empty-trash", "find", "forward", "help", "hidden",
            "home", "keymap", "mkdir", "new", "open", "refresh", "rename",
            "restore", "search", "trash", "up",
        ];

        let win = gtk::Window::builder()
            .title("Command")
            .transient_for(&self.win)
            .modal(true)
            .resizable(false)
            .default_width(460)
            .build();

        let content = gtk::Box::new(gtk::Orientation::Vertical, 8);
        content.set_margin_top(12);
        content.set_margin_bottom(12);
        content.set_margin_start(12);
        content.set_margin_end(12);

        let heading = gtk::Label::new(Some("COMMAND"));
        heading.set_xalign(0.0);
        heading.add_css_class("dim");
        content.append(&heading);

        let row = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        row.add_css_class("command-input");
        let prefix = gtk::Label::new(Some(":"));
        prefix.add_css_class("command-prefix");
        let entry = gtk::Entry::builder()
            .hexpand(true)
            .build();
        row.append(&prefix);
        row.append(&entry);
        content.append(&row);

        // Compact tooltip-style completion, anchored to the command entry.
        // It overlays the dialog instead of adding another row/section to its layout.
        let suggestions = gtk::Box::new(gtk::Orientation::Vertical, 1);
        suggestions.add_css_class("command-suggestions");
        let completion = gtk::Popover::builder()
            .has_arrow(false)
            .position(gtk::PositionType::Bottom)
            .autohide(false)
            .child(&suggestions)
            .build();
        completion.set_parent(&entry);

        win.set_child(Some(&content));

        let completion_prefix = Rc::new(RefCell::new(String::new()));
        let completion_index = Rc::new(Cell::new(0usize));
        let completing = Rc::new(Cell::new(false));

        let list = suggestions.clone();
        let prefix_state = completion_prefix.clone();
        let index_state = completion_index.clone();
        let completing_state = completing.clone();
        let completion_for_changed = completion.clone();
        entry.connect_changed(move |e| {
            let text = e.text().to_string();
            if !completing_state.get() {
                let token = text.trim().split_whitespace().next().unwrap_or("").to_string();
                *prefix_state.borrow_mut() = token;
                index_state.set(0);
            }

            while let Some(child) = list.first_child() {
                list.remove(&child);
            }

            let trimmed = text.trim();
            let has_argument = trimmed.chars().any(char::is_whitespace);
            let token = trimmed.split_whitespace().next().unwrap_or("");
            if token.is_empty() || has_argument || token.starts_with('/') || token.starts_with('~') || token.starts_with('$') {
                completion_for_changed.popdown();
                return;
            }

            let matches: Vec<&str> = COMMANDS.iter().copied()
                .filter(|name| name.starts_with(token))
                .collect();

            for candidate in matches {
                let button = gtk::Button::new();
                button.add_css_class("command-suggestion");
                let label = gtk::Label::new(None);
                let prefix_len = token.len().min(candidate.len());
                let prefix = glib::markup_escape_text(&candidate[..prefix_len]);
                let suffix = glib::markup_escape_text(&candidate[prefix_len..]);
                label.set_markup(&format!("<span foreground=\"#78aef5\" weight=\"bold\">{prefix}</span>{suffix}"));
                label.set_xalign(0.0);
                button.set_child(Some(&label));
                let target = e.clone();
                let name = candidate.to_string();
                button.connect_clicked(move |_| {
                    let suffix = if name == "search" || name == "find" { " " } else { "" };
                    target.set_text(&format!("{name}{suffix}"));
                    target.set_position(-1);
                    target.grab_focus();
                });
                list.append(&button);
            }
            if list.first_child().is_some() {
                // Anchor the suggestions to the current caret, not the whole entry.
                // Recalculate this on every edit so the popup follows character-by-character.
                let cursor = e.position().max(0) as usize;
                let before_cursor: String = text.chars().take(cursor).collect();
                let layout = e.create_pango_layout(Some(&before_cursor));
                let (caret_x, _) = layout.pixel_size();
                let point = gdk::Rectangle::new(8 + caret_x, (e.height() - 1).max(0), 1, 1);
                completion_for_changed.set_pointing_to(Some(&point));
                completion_for_changed.popup();
            } else {
                completion_for_changed.popdown();
            }
        });

        let fm = self.clone();
        let w = win.clone();
        entry.connect_activate(move |e| {
            let value = e.text().to_string();
            w.close();
            if !value.trim().is_empty() {
                fm.command(&format!(":{value}"));
            }
            fm.grid.grab_focus();
        });

        let keys = gtk::EventControllerKey::new();
        // Capture at the window level so Escape works even while the entry has focus.
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let w = win.clone();
        let grid = self.grid.clone();
        let target = entry.clone();
        let prefix_state = completion_prefix.clone();
        let index_state = completion_index.clone();
        let completing_state = completing.clone();
        keys.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape {
                w.close();
                grid.grab_focus();
                return glib::Propagation::Stop;
            }

            if key == gdk::Key::Tab {
                let prefix = prefix_state.borrow().clone();
                let matches: Vec<&str> = COMMANDS.iter().copied()
                    .filter(|name| name.starts_with(&prefix))
                    .collect();
                if matches.is_empty() {
                    return glib::Propagation::Proceed;
                }

                let index = index_state.get() % matches.len();
                let candidate = matches[index];
                index_state.set(index + 1);

                let current = target.text().to_string();
                let rest = current.split_once(char::is_whitespace)
                    .map(|(_, rest)| rest.trim_start().to_string())
                    .unwrap_or_default();
                let suffix = if !rest.is_empty() {
                    format!(" {rest}")
                } else if candidate == "search" || candidate == "find" {
                    " ".to_string()
                } else {
                    String::new()
                };

                completing_state.set(true);
                target.set_text(&format!("{candidate}{suffix}"));
                target.set_position(-1);
                completing_state.set(false);
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        win.add_controller(keys);

        win.present();
        entry.grab_focus();
        let completion = completion.clone();
        win.connect_close_request(move |_| {
            completion.popdown();
            completion.unparent();
            glib::Propagation::Proceed
        });
    }

    fn show_keymap(self: &Rc<Self>) {
        let win = gtk::Window::builder()
            .title("SQFM keybindings")
            .transient_for(&self.win)
            .modal(true)
            .resizable(false)
            .default_width(500)
            .build();

        let content = gtk::Box::new(gtk::Orientation::Vertical, 8);
        content.set_margin_top(12);
        content.set_margin_bottom(12);
        content.set_margin_start(12);
        content.set_margin_end(12);

        let heading = gtk::Label::new(Some("KEYBINDINGS"));
        heading.set_xalign(0.0);
        heading.add_css_class("dim");
        content.append(&heading);

        for (key, desc) in [
            ("j / k", "Select next / previous item"),
            ("Enter", "Open selected item"),
            ("Backspace", "Parent directory"),
            ("Ctrl+h / Ctrl+l", "Back / forward directory"),
            ("Ctrl+Shift+h", "Toggle hidden files"),
            ("Ctrl+Shift++ / -", "Increase / decrease UI font size"),
            ("Space, then b", "Toggle Places sidebar"),
            ("Drag files", "Move to a folder or current directory"),
            ("Mouse 8 / 9", "Back / forward directory"),
            (":/NAME", "Find filename; use :/absolute/path to navigate"),
            (":search NAME", "Alias for :/NAME"),
            (":back / :forward / :up", "Directory history / parent"),
            (":home / :refresh / :hidden", "Navigate / reload / toggle hidden"),
            (":mkdir / :rename / :trash", "File operations"),
            (":restore / :empty-trash", "Trash operations"),
            (":keymap", "Show this keymap"),
            ("Esc", "Close command/keymap popup"),
        ] {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 18);
            let k = gtk::Label::builder().label(key).width_chars(24).xalign(0.0).build();
            k.add_css_class("dim");
            row.append(&k);
            row.append(&gtk::Label::builder().label(desc).xalign(0.0).build());
            content.append(&row);
        }

        let footer = gtk::Label::new(Some("Press Esc to close"));
        footer.set_halign(gtk::Align::End);
        footer.add_css_class("dim");
        content.append(&footer);
        win.set_child(Some(&content));

        let keys = gtk::EventControllerKey::new();
        let w = win.clone();
        let grid = self.grid.clone();
        keys.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape {
                w.close();
                grid.grab_focus();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        win.add_controller(keys);
        win.present();
    }

    fn up(self: &Rc<Self>) {
        let parent = self.dir.borrow().parent().map(Path::to_path_buf);
        if let Some(p) = parent {
            self.go(p);
        }
    }

    fn selected(&self) -> Vec<PathBuf> {
        (0..self.store.n_items())
            .filter(|&i| self.sel.is_selected(i))
            .filter_map(|i| self.store.item(i).and_downcast::<glib::BoxedAnyObject>())
            .map(|o| {
                let path = o.borrow::<Item>().path.clone();
                path
            })
            .collect()
    }

    fn done(self: &Rc<Self>, result: io::Result<()>) {
        self.load();
        if let Err(e) = result {
            self.status.set_text(&e.to_string());
        }
    }

    fn mkdir(self: &Rc<Self>) {
        let fm = self.clone();
        prompt(&self.win, "New folder", "", move |name| {
            let target = fm.dir.borrow().join(name);
            fm.done(fs::create_dir(target));
        });
    }

    fn rename(self: &Rc<Self>) {
        let Some(old) = self.selected().into_iter().next() else { return };
        let name = old.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let fm = self.clone();
        prompt(&self.win, "Rename", &name, move |new| {
            let to = old.with_file_name(new);
            let result = if to == old {
                Ok(())
            } else if to.symlink_metadata().is_ok() {
                Err(io::Error::other("Name already exists"))
            } else {
                fs::rename(&old, &to)
            };
            fm.done(result);
        });
    }

    fn open_trash(self: &Rc<Self>) {
        let dir = trash_files_dir();
        if let Err(e) = fs::create_dir_all(&dir) {
            return self.status.set_text(&format!("Cannot open Trash: {e}"));
        }
        self.go(dir);
    }

    fn is_trash_dir(&self) -> bool {
        *self.dir.borrow() == trash_files_dir()
    }

    fn restore(self: &Rc<Self>) {
        let files = self.selected();
        if files.is_empty() || self.busy.replace(true) {
            return;
        }
        self.status.set_text("Restoring…");
        let fm = self.clone();
        glib::spawn_future_local(async move {
            let result = gio::spawn_blocking(move || {
                files.iter().try_for_each(|path| restore_from_trash(path))
            }).await;
            fm.busy.set(false);
            fm.done(result.unwrap_or_else(|_| Err(io::Error::other("Restore failed"))));
        });
    }

    fn confirm_empty_trash(self: &Rc<Self>) {
        let ask = gtk::Box::new(gtk::Orientation::Vertical, 4);
        ask.append(&gtk::Label::new(Some(
            "Permanently delete every item in Trash? This cannot be undone."
        )));
        let yes = menu_row("Empty Trash", "");
        ask.append(&yes);
        let fm = self.clone();
        yes.connect_clicked(move |b| {
            close(b);
            fm.empty_trash();
        });
        self.popup(&ask);
    }

    fn empty_trash(self: &Rc<Self>) {
        if self.busy.replace(true) {
            return self.status.set_text("Another file operation is running");
        }
        self.status.set_text("Emptying Trash…");
        let fm = self.clone();
        glib::spawn_future_local(async move {
            let result = gio::spawn_blocking(empty_trash_contents).await;
            fm.busy.set(false);
            match result {
                Ok(Ok(count)) => {
                    if fm.is_trash_dir() { fm.load(); }
                    fm.status.set_text(&format!("Trash emptied: {count} item(s) removed"));
                }
                Ok(Err(e)) => fm.status.set_text(&format!("Empty Trash failed: {e}")),
                Err(_) => fm.status.set_text("Empty Trash task failed"),
            }
        });
    }

    fn trash(self: &Rc<Self>) {
        let mut result = Ok(());
        for p in self.selected() {
            if let Err(e) = gio::File::for_path(p).trash(gio::Cancellable::NONE) {
                result = Err(io::Error::other(e.to_string()));
            }
        }
        self.done(result);
    }

    fn copy(&self, cut: bool) {
        let files = self.selected();
        let verb = if cut { "cut" } else { "copied" };
        self.status.set_text(&format!("{} {verb}", files.len()));
        *self.clip.borrow_mut() = (files, cut);
    }

    fn paste(self: &Rc<Self>) {
        if self.busy.replace(true) {
            return;
        }
        let (files, cut) = self.clip.borrow().clone();
        if cut {
            self.clip.borrow_mut().0.clear();
        }
        let dir = self.dir.borrow().clone();
        self.status.set_text("Working…");
        let fm = self.clone();
        glib::spawn_future_local(async move {
            let job = move || files.iter().try_for_each(|f| transfer(f, &dir, cut));
            let result = gio::spawn_blocking(job).await;
            fm.busy.set(false);
            fm.done(result.unwrap_or_else(|_| Err(io::Error::other("Paste failed"))));
        });
    }
}

const TRASH_RETENTION_SECS: i64 = 7 * 24 * 60 * 60;

fn trash_data_dir() -> PathBuf {
    let data_home = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| glib::home_dir().join(".local/share"));
    data_home.join("Trash")
}

fn trash_files_dir() -> PathBuf {
    trash_data_dir().join("files")
}

fn trash_info_dir() -> PathBuf {
    trash_data_dir().join("info")
}

/// Decode the percent-encoded absolute path stored in a .trashinfo file.
fn decode_trash_path(encoded: &str) -> io::Result<PathBuf> {
    use std::os::unix::ffi::OsStringExt;

    let bytes = encoded.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "Invalid Trash path encoding"));
            }
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3])
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Invalid Trash path encoding"))?;
            let value = u8::from_str_radix(hex, 16)
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Invalid Trash path encoding"))?;
            decoded.push(value);
            i += 3;
        } else {
            decoded.push(bytes[i]);
            i += 1;
        }
    }
    Ok(PathBuf::from(std::ffi::OsString::from_vec(decoded)))
}

/// Restore one item using the original path recorded by the freedesktop Trash spec.
fn restore_from_trash(src: &Path) -> io::Result<()> {
    let name = src.file_name().ok_or_else(|| io::Error::other("Invalid Trash item"))?;
    let info_path = trash_info_dir().join(format!("{}.trashinfo", name.to_string_lossy()));
    let info = fs::read_to_string(&info_path)?;
    let encoded = info
        .lines()
        .find_map(|line| line.strip_prefix("Path="))
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Original path missing from .trashinfo"))?;
    let original = decode_trash_path(encoded)?;
    if !original.is_absolute() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Original Trash path is not absolute"));
    }
    if src.symlink_metadata().is_err() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "Trash item no longer exists"));
    }
    if original.symlink_metadata().is_ok() {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, "Restore destination already exists"));
    }
    let parent = original.parent().ok_or_else(|| io::Error::other("Invalid restore destination"))?;
    fs::create_dir_all(parent)?;

    match fs::rename(src, &original) {
        Ok(()) => {}
        Err(e) if e.raw_os_error() == Some(18) => {
            copy_all(src, &original)?;
            if let Err(e) = remove_path(src) {
                let _ = remove_path(&original);
                return Err(e);
            }
        }
        Err(e) => return Err(e),
    }

    let _ = fs::remove_file(info_path);
    Ok(())
}

fn remove_path(path: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

/// Empty the same home Trash directories displayed by the file manager.
fn empty_trash_contents() -> io::Result<usize> {
    let files_dir = trash_files_dir();
    let info_dir = trash_info_dir();
    fs::create_dir_all(&files_dir)?;
    fs::create_dir_all(&info_dir)?;

    let mut removed = 0;
    for entry in fs::read_dir(&files_dir)? {
        let entry = entry?;
        remove_path(&entry.path())?;
        removed += 1;
    }

    // Remove the corresponding .trashinfo records and any orphaned records.
    for entry in fs::read_dir(&info_dir)? {
        remove_path(&entry?.path())?;
    }

    Ok(removed)
}

/// Delete a file or directory tree through GIO, including items on other volumes.
fn delete_gio_tree(file: &gio::File) -> Result<(), glib::Error> {
    let info = file.query_info(
        "standard::type",
        gio::FileQueryInfoFlags::NOFOLLOW_SYMLINKS,
        gio::Cancellable::NONE,
    )?;
    if info.file_type() == gio::FileType::Directory {
        let children = file.enumerate_children(
            "standard::name,standard::type",
            gio::FileQueryInfoFlags::NOFOLLOW_SYMLINKS,
            gio::Cancellable::NONE,
        )?;
        while let Some(child) = children.next_file(gio::Cancellable::NONE)? {
            delete_gio_tree(&children.child(&child))?;
        }
    }
    file.delete(gio::Cancellable::NONE)
}

/// Permanently remove entries whose GIO deletion date is at least seven days old.
fn purge_expired_trash() -> io::Result<usize> {
    let trash = gio::File::for_uri("trash:///");
    let entries = trash
        .enumerate_children(
            "standard::name,trash::deletion-date",
            gio::FileQueryInfoFlags::NONE,
            gio::Cancellable::NONE,
        )
        .map_err(|e| io::Error::other(e.to_string()))?;

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    let cutoff = now.saturating_sub(TRASH_RETENTION_SECS);
    let mut removed = 0;

    while let Some(info) = entries
        .next_file(gio::Cancellable::NONE)
        .map_err(|e| io::Error::other(e.to_string()))?
    {
        if info.deletion_date().is_some_and(|date| date.to_unix() <= cutoff) {
            delete_gio_tree(&entries.child(&info))
                .map_err(|e| io::Error::other(e.to_string()))?;
            removed += 1;
        }
    }
    Ok(removed)
}

fn cleanup_trash(fm: &Rc<Fm>) {
    let fm = fm.clone();
    glib::spawn_future_local(async move {
        match gio::spawn_blocking(purge_expired_trash).await {
            Ok(Ok(count)) if count > 0 => {
                if *fm.dir.borrow() == trash_files_dir() {
                    fm.load();
                }
                fm.status.set_text(&format!(
                    "Removed {count} expired item(s) from Trash"
                ));
            }
            Ok(Err(e)) => fm.status.set_text(&format!("Trash cleanup failed: {e}")),
            Err(_) => fm.status.set_text("Trash cleanup task failed"),
            _ => {}
        }
    });
}

/// Copy or move `src` into `dir`. Never overwrites: clashes get " (n)".
fn transfer(src: &Path, dir: &Path, cut: bool) -> io::Result<()> {
    let name = src.file_name().ok_or_else(|| io::Error::other("Bad path"))?;
    let destination_dir = dir.canonicalize()?;
    let source_path = src.canonicalize()?;
    let source_parent = src.parent().and_then(|parent| parent.canonicalize().ok());

    // Dropping into the source's own directory must never create "file (1)".
    // Treat it as a no-op for both MOVE and COPY, including symlinked paths.
    if source_path == destination_dir
        || source_parent.as_deref() == Some(destination_dir.as_path())
    {
        return Ok(());
    }

    if src.is_dir() && !src.is_symlink() && destination_dir.starts_with(&source_path) {
        return Err(io::Error::other("Cannot paste a folder into itself"));
    }

    let mut dst = destination_dir.join(name);
    let mut n = 1;
    while dst.symlink_metadata().is_ok() {
        let p = Path::new(name);
        let stem = p.file_stem().unwrap_or(name).to_string_lossy();
        let ext = p.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
        dst = destination_dir.join(format!("{stem} ({n}){ext}"));
        n += 1;
    }
    if cut {
        match fs::rename(src, &dst) {
            Ok(()) => return Ok(()),
            Err(e) if e.raw_os_error() != Some(18) => return Err(e),
            Err(_) => {}
        }
    }
    copy_all(src, &dst)?;
    if cut {
        if src.symlink_metadata()?.is_dir() {
            fs::remove_dir_all(src)?;
        } else {
            fs::remove_file(src)?;
        }
    }
    Ok(())
}

fn copy_all(src: &Path, dst: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(src)?;
    if meta.is_symlink() {
        std::os::unix::fs::symlink(fs::read_link(src)?, dst)
    } else if meta.is_dir() {
        fs::create_dir(dst)?;
        for e in fs::read_dir(src)? {
            let e = e?;
            copy_all(&e.path(), &dst.join(e.file_name()))?;
        }
        fs::set_permissions(dst, meta.permissions())
    } else if meta.is_file() {
        fs::copy(src, dst).map(drop)
    } else {
        Err(io::Error::other("Special file, not copied"))
    }
}

fn expand_command_path(input: &str) -> PathBuf {
    let home = glib::home_dir().to_string_lossy().into_owned();
    let user = std::env::var("USER").unwrap_or_default();
    let mut expanded = input
        .replace("${HOME}", &home)
        .replace("$HOME", &home)
        .replace("${USER}", &user)
        .replace("$USER", &user);
    if expanded == "~" {
        expanded = home.clone();
    } else if let Some(rest) = expanded.strip_prefix("~/") {
        expanded = format!("{home}/{rest}");
    }
    let path = PathBuf::from(expanded);
    if path.is_absolute() { path } else { glib::home_dir().join(path) }
}

fn human(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut v = bytes as f64 / 1024.0;
    let mut unit = 0;
    while v >= 1024.0 && unit < 3 {
        v /= 1024.0;
        unit += 1;
    }
    format!("{v:.1} {}", ["KiB", "MiB", "GiB", "TiB"][unit])
}

fn date(secs: i64) -> String {
    glib::DateTime::from_unix_local(secs)
        .and_then(|d| d.format("%Y-%m-%d %H:%M"))
        .map_or(String::new(), Into::into)
}

/// Guess by name. One NUL byte, because empty data means "empty file" to GLib,
/// which then wins over ambiguous extensions such as .png (also APNG).
fn guess_type(name: &str) -> (glib::GString, bool) {
    gio::content_type_guess(Some(name), &[0])
}

fn icon_for(item: &Item) -> gio::Icon {
    if item.dir {
        return gio::ThemedIcon::new("folder-symbolic").upcast();
    }
    let (kind, _) = guess_type(&item.name);
    gio::content_type_get_symbolic_icon(&kind)
}

fn menu_row(label: &str, hint: &str) -> gtk::Button {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 24);
    row.append(&gtk::Label::builder().label(label).xalign(0.0).hexpand(true).build());
    let key = gtk::Label::new(Some(hint));
    key.add_css_class("dim");
    row.append(&key);
    let button = gtk::Button::builder().child(&row).build();
    button.add_css_class("menu-row");
    button
}

fn close(w: &impl IsA<gtk::Widget>) {
    if let Some(p) = w.ancestor(gtk::Popover::static_type()).and_downcast::<gtk::Popover>() {
        p.popdown();
    }
}

/// Start a program and reap it when it exits.
fn run(cmd: &mut Command) -> bool {
    cmd.spawn().map(|mut child| std::thread::spawn(move || child.wait())).is_ok()
}

#[derive(Clone, PartialEq)]
struct Drive {
    dev: String,
    name: String,
    mount: Option<PathBuf>,
}

/// Hotplug filesystems (USB sticks, external disks), mounted or not.
fn drives() -> Vec<Drive> {
    let args = ["-Pno", "PATH,HOTPLUG,FSTYPE,MOUNTPOINT,LABEL"];
    let Ok(out) = Command::new("lsblk").args(args).output() else { return Vec::new() };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| {
            let get = |key: &str| {
                let rest = line.split_once(&format!("{key}=\""));
                unescape(rest.and_then(|(_, r)| r.split_once('"')).map_or("", |(v, _)| v))
            };
            let (dev, fs_type, mount) = (get("PATH"), get("FSTYPE"), get("MOUNTPOINT"));
            let system = mount == "/" || mount.starts_with("/boot");
            if get("HOTPLUG") != "1" || system || ["", "swap", "crypto_LUKS"].contains(&fs_type.as_str()) {
                return None;
            }
            let label = get("LABEL");
            let name = if label.is_empty() { dev.trim_start_matches("/dev/").to_string() } else { label };
            let mount = (!mount.is_empty()).then(|| PathBuf::from(mount));
            Some(Drive { dev, name, mount })
        })
        .collect()
}

/// lsblk writes unsafe bytes as \xHH.
fn unescape(s: &str) -> String {
    let (b, mut out, mut i) = (s.as_bytes(), Vec::new(), 0);
    while i < b.len() {
        if b[i..].starts_with(b"\\x") {
            if let Some(v) = s.get(i + 2..i + 4).and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(v);
                i += 4;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn udisks(action: &str, dev: &str) -> Result<(), String> {
    let args = [action, "-b", dev, "--no-user-interaction"];
    match Command::new("udisksctl").args(args).output() {
        Ok(o) if o.status.success() => Ok(()),
        Ok(o) => Err(String::from_utf8_lossy(&o.stderr).trim().to_string()),
        Err(_) => Err("udisksctl not found: install udisks2".into()),
    }
}

fn favorites_config_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| glib::home_dir().join(".config"))
        .join("sqfm")
}

fn favorites_file() -> PathBuf {
    favorites_config_dir().join("favorites-v2")
}

fn legacy_favorites_file() -> PathBuf {
    favorites_config_dir().join("favorites")
}

fn read_favorites() -> Option<Vec<PathBuf>> {
    fs::read_to_string(favorites_file()).ok().map(|content| {
        content.lines().map(PathBuf::from).filter(|path| path.is_dir()).collect()
    })
}

fn read_legacy_favorites() -> Vec<PathBuf> {
    fs::read_to_string(legacy_favorites_file())
        .map(|content| content.lines().map(PathBuf::from).filter(|path| path.is_dir()).collect())
        .unwrap_or_default()
}

fn save_favorites(paths: &[PathBuf]) {
    let file = favorites_file();
    if let Some(parent) = file.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let content = paths.iter().map(|path| path.to_string_lossy()).collect::<Vec<_>>().join("\n");
    let _ = fs::write(file, content);
}

fn sidebar_button(icon: &str, caption: &str, tip: &str) -> gtk::Button {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    row.set_valign(gtk::Align::Center);
    let image = gtk::Image::from_icon_name(icon);
    image.set_pixel_size(19);
    row.append(&image);
    let label = gtk::Label::builder()
        .label(caption)
        .xalign(0.0)
        .hexpand(true)
        .ellipsize(pango::EllipsizeMode::End)
        .build();
    row.append(&label);
    let button = gtk::Button::builder()
        .child(&row)
        .tooltip_text(tip)
        .focus_on_click(false)
        .build();
    button.add_css_class("place-button");
    button
}



thread_local!(static THUMBS: RefCell<HashMap<(PathBuf, i64), gdk::Texture>> = Default::default());

/// Decode a small preview off the UI thread: pixels, width, height, stride, alpha.
fn thumb(path: &Path) -> Option<(glib::Bytes, i32, i32, i32, bool)> {
    let pix = gdk::gdk_pixbuf::Pixbuf::from_file_at_scale(path, 128, 128, true).ok()?;
    let pix = pix.apply_embedded_orientation().unwrap_or(pix);
    Some((pix.read_pixel_bytes(), pix.width(), pix.height(), pix.rowstride(), pix.has_alpha()))
}

/// Type icon, replaced by a preview for image files.
fn show_icon(image: &gtk::Image, item: &Item, icon_size: i32, preview_size: i32) {
    // Cells are recycled, so remember which file this image is for.
    let tag = item.path.to_string_lossy().into_owned();
    image.set_widget_name(&tag);
    image.set_pixel_size(icon_size);
    image.set_from_gicon(&icon_for(item));
    let (kind, _) = guess_type(&item.name);
    if item.dir || !kind.starts_with("image/") || !item.path.is_file() {
        return;
    }
    let key = (item.path.clone(), item.time);
    if let Some(t) = THUMBS.with(|c| c.borrow().get(&key).cloned()) {
        image.set_pixel_size(preview_size);
        return image.set_paintable(Some(&t));
    }
    let image = image.clone();
    glib::spawn_future_local(async move {
        let path = key.0.clone();
        let Ok(Some((data, w, h, stride, alpha))) = gio::spawn_blocking(move || thumb(&path)).await else {
            return;
        };
        let format = if alpha { gdk::MemoryFormat::R8g8b8a8 } else { gdk::MemoryFormat::R8g8b8 };
        let texture: gdk::Texture = gdk::MemoryTexture::new(w, h, format, &data, stride as usize).upcast();
        THUMBS.with(|c| {
            let mut cache = c.borrow_mut();
            if cache.len() > 1500 {
                cache.clear();
            }
            cache.insert(key, texture.clone());
        });
        if image.widget_name() == tag {
            image.set_pixel_size(preview_size);
            image.set_paintable(Some(&texture));
        }
    });
}

/// One grid cell: icon above a two-line name.
fn grid_factory(store: &gio::ListStore) -> gtk::SignalListItemFactory {
    let factory = gtk::SignalListItemFactory::new();
    let store = store.clone();
    factory.connect_setup(move |_, o| {
        let cell = gtk::Box::new(gtk::Orientation::Vertical, 4);
        cell.set_size_request(120, -1);
        cell.add_css_class("cell");
        let image = gtk::Image::new();
        image.set_size_request(-1, 96);
        image.set_vexpand(true);
        image.set_valign(gtk::Align::End);
        let label = gtk::Label::builder()
            .wrap(true)
            .wrap_mode(pango::WrapMode::WordChar)
            .lines(2)
            .ellipsize(pango::EllipsizeMode::End)
            .justify(gtk::Justification::Center)
            .max_width_chars(11)
            .vexpand(true)
            .valign(gtk::Align::Start)
            .build();
        cell.append(&image);
        cell.append(&label);

        let drag = gtk::DragSource::new();
        drag.set_actions(gdk::DragAction::COPY | gdk::DragAction::MOVE);
        let store_for_drag = store.clone();
        let drag_cell = cell.clone();
        drag.connect_prepare(move |_, _, _| {
            let index = drag_cell.widget_name().parse::<u32>().ok()?;
            let object = store_for_drag.item(index)?.downcast::<glib::BoxedAnyObject>().ok()?;
            let item = object.borrow::<Item>();
            let file = gio::File::for_path(&item.path);
            let files = gdk::FileList::from_array(std::slice::from_ref(&file));
            let list_provider = gdk::ContentProvider::for_value(&files.to_value());
            let file_provider = gdk::ContentProvider::for_value(&file.to_value());
            let uri_bytes = glib::Bytes::from_owned(format!("{}\r\n", file.uri()).into_bytes());
            let uri_provider = gdk::ContentProvider::for_bytes("text/uri-list", &uri_bytes);
            Some(gdk::ContentProvider::new_union(&[
                list_provider,
                file_provider,
                uri_provider,
            ]))
        });
        cell.add_controller(drag);
        o.downcast_ref::<gtk::ListItem>().unwrap().set_child(Some(&cell));
    });
    factory.connect_bind(|_, o| {
        let li = o.downcast_ref::<gtk::ListItem>().unwrap();
        let obj = li.item().and_downcast::<glib::BoxedAnyObject>().unwrap();
        let item = obj.borrow::<Item>();
        let cell = li.child().unwrap();
        let image = cell.first_child().and_downcast::<gtk::Image>().unwrap();
        show_icon(&image, &item, if item.dir { 88 } else { 56 }, 78);
        if item.dir {
            image.remove_css_class("file");
        } else {
            image.add_css_class("file");
        }
        cell.last_child().and_downcast::<gtk::Label>().unwrap().set_text(&item.name);
        cell.set_tooltip_text(Some(&item.name));
        cell.set_widget_name(&li.position().to_string());
    });
    factory
}

/// Small modal for entering a file name. Enter accepts, Escape cancels.
fn prompt(parent: &gtk::ApplicationWindow, title: &str, text: &str, done: impl Fn(String) + 'static) {
    let entry = gtk::Entry::builder()
        .text(text)
        .width_chars(34)
        .margin_top(6)
        .margin_bottom(6)
        .margin_start(8)
        .margin_end(8)
        .build();

    let content = gtk::Box::new(gtk::Orientation::Vertical, 4);
    content.append(&entry);

    let win = gtk::Window::builder()
        .title(title)
        .transient_for(parent)
        .modal(true)
        .resizable(false)
        .build();

    if title == "Rename" {
        // GtkFrame's label interrupts the top border at the upper-left.
        let heading = gtk::Label::new(Some(" rename "));
        heading.set_halign(gtk::Align::Start);
        let frame = gtk::Frame::new(None);
        frame.set_label_widget(Some(&heading));
        frame.set_label_align(0.0);
        frame.add_css_class("rename-frame");
        entry.add_css_class("rename-entry");

        // Match MoLow's compact keyboard keycap: ESC + a muted action hint.
        let footer = gtk::Box::new(gtk::Orientation::Horizontal, 5);
        let key = gtk::Label::new(Some("ESC"));
        key.add_css_class("key-hint");
        let hint = gtk::Label::new(Some("to close"));
        hint.add_css_class("hint-text");
        footer.append(&key);
        footer.append(&hint);
        footer.set_halign(gtk::Align::End);
        footer.set_margin_end(6);
        footer.set_margin_bottom(4);
        content.append(&footer);
        frame.set_child(Some(&content));
        win.set_child(Some(&frame));
    } else {
        win.set_child(Some(&content));
    }

    let w = win.clone();
    entry.connect_activate(move |e| {
        let t = e.text();
        if !(t.is_empty() || t.contains('/') || t == "." || t == "..") {
            done(t.to_string());
            w.close();
        }
    });
    let keys = gtk::EventControllerKey::new();
    let w = win.clone();
    keys.connect_key_pressed(move |_, key, _, _| {
        if key == gdk::Key::Escape {
            w.close();
        }
        glib::Propagation::Proceed
    });
    win.add_controller(keys);
    win.present();
    entry.grab_focus();
    entry.set_position(-1);
}

fn build(app: &gtk::Application) {
    let css = gtk::CssProvider::new();
    let initial_font_size = 9;
    css.load_from_data(&css_for_font_size(initial_font_size));
    if let Some(settings) = gtk::Settings::default() {
        settings.set_property("gtk-enable-animations", false);
        settings.set_property("gtk-cursor-blink", false);
        settings.set_property("gtk-cursor-aspect-ratio", 0.08f64);
    }
    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().expect("no display"),
        &css,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let store = gio::ListStore::new::<glib::BoxedAnyObject>();
    let sel = gtk::MultiSelection::new(Some(store.clone()));
    let grid = gtk::GridView::new(Some(sel.clone()), Some(grid_factory(&store)));
    // Let GTK calculate the column count from the available window width.
    grid.set_min_columns(1);
    grid.set_max_columns(u32::MAX);

    let button = |icon: &str, tip: &str| {
        let b = gtk::Button::from_icon_name(icon);
        b.add_css_class("toolbar-button");
        b.set_tooltip_text(Some(tip));
        b.set_focus_on_click(false);
        b.set_size_request(34, 34);
        b.set_halign(gtk::Align::Start);
        b
    };
    let new = button("folder-new-symbolic", "New folder (Ctrl+Shift+N)");
    let trash_action = button("user-trash-symbolic", "Open Trash");
    let favorite_action = button("starred-symbolic", "Add selected folder to Favorites");
    let hidden = gtk::ToggleButton::builder()
        .icon_name("view-reveal-symbolic")
        .tooltip_text("Hidden files (Ctrl+Shift+H)")
        .focus_on_click(false)
        .build();
    hidden.add_css_class("toolbar-button");
    hidden.set_size_request(34, 34);
    hidden.set_halign(gtk::Align::Start);

    // Main file grid.
    let scroll = gtk::ScrolledWindow::builder()
        .child(&grid)
        .hexpand(true)
        .vexpand(true)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build();
    let area = gtk::Box::new(gtk::Orientation::Vertical, 0);
    area.add_css_class("file-area");
    area.append(&scroll);

    let path_label = gtk::Label::builder()
        .xalign(0.0)
        .ellipsize(pango::EllipsizeMode::End)
        .hexpand(true)
        .build();
    path_label.add_css_class("dim");
    path_label.set_selectable(false);

    let status = gtk::Label::builder()
        .xalign(1.0)
        .ellipsize(pango::EllipsizeMode::End)
        .max_width_chars(32)
        .build();
    status.add_css_class("dim");

    let statusbar = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    statusbar.add_css_class("statusbar");
    statusbar.append(&path_label);
    statusbar.append(&status);

    let main = gtk::Box::new(gtk::Orientation::Vertical, 0);
    main.add_css_class("main-area");
    main.set_hexpand(true);
    main.set_vexpand(true);
    main.append(&area);
    main.append(&statusbar);

    // Right-side Places panel, sized like a compact conversation sidebar.
    let sidebar = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    sidebar.add_css_class("sidebar");
    // Keep the same compact startup width as the previous build.
    sidebar.set_size_request(236, -1);
    sidebar.set_hexpand(false);
    let places_column = gtk::Box::new(gtk::Orientation::Vertical, 3);
    places_column.set_hexpand(true);
    places_column.set_vexpand(true);

    let title = gtk::Label::new(Some("Places"));
    title.set_xalign(0.0);
    title.add_css_class("sidebar-title");
    places_column.append(&title);

    let favorites_title = gtk::Label::new(Some("FAVORITES"));
    favorites_title.set_xalign(0.0);
    favorites_title.add_css_class("section-label");
    places_column.append(&favorites_title);

    use glib::{user_special_dir as xdg, UserDirectory as U};
    let trash_dir = trash_files_dir();
    let _ = fs::create_dir_all(&trash_dir);
    let wanted = [
        (Some(glib::home_dir()), "user-home-symbolic", "Home"),
        (xdg(U::Documents), "folder-documents-symbolic", "Documents"),
        (xdg(U::Downloads), "folder-download-symbolic", "Downloads"),
        (xdg(U::Music), "folder-music-symbolic", "Music"),
        (xdg(U::Pictures), "folder-pictures-symbolic", "Pictures"),
        (xdg(U::Videos), "folder-videos-symbolic", "Videos"),
        (Some(trash_dir), "user-trash-symbolic", "Trash"),
        (Some(PathBuf::from("/")), "drive-harddisk-symbolic", "Computer"),
    ];

    let favorites_box = gtk::Box::new(gtk::Orientation::Vertical, 2);
    places_column.append(&favorites_box);
    let defaults: Vec<(PathBuf, String, String)> = wanted.into_iter()
        .filter_map(|(path, icon, caption)| {
            path.map(|path| (path, icon.to_string(), caption.to_string()))
        })
        .collect();

    // A v2 file is the complete Places list, including explicit removals of built-ins.
    // When absent, preserve custom favorites saved by the previous version.
    let initial_favorites: Vec<(PathBuf, String, String)> = if let Some(saved) = read_favorites() {
        saved.into_iter().map(|path| {
            let known = defaults.iter().find(|(default, _, _)| default == &path);
            let (icon, caption) = known
                .map(|(_, icon, caption)| (icon.clone(), caption.clone()))
                .unwrap_or_else(|| {
                    let caption = path.file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                        .filter(|name| !name.is_empty())
                        .unwrap_or_else(|| path.display().to_string());
                    ("folder-symbolic".to_string(), caption)
                });
            (path, icon, caption)
        }).filter(|(path, _, _)| path.is_dir()).collect()
    } else {
        let mut initial = defaults;
        for path in read_legacy_favorites() {
            if initial.iter().any(|(saved, _, _)| saved == &path) {
                continue;
            }
            let caption = path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| path.display().to_string());
            initial.push((path, "folder-symbolic".to_string(), caption));
        }
        initial
    };

    let mut places = Vec::new();
    for (path, icon, caption) in initial_favorites {
        let button = sidebar_button(&icon, &caption, &path.to_string_lossy());
        favorites_box.append(&button);
        places.push((path, button));
    }

    let favorites_separator = gtk::Separator::new(gtk::Orientation::Horizontal);
    favorites_separator.add_css_class("favorites-separator");
    places_column.append(&favorites_separator);
    let devices_title = gtk::Label::new(Some("DEVICES"));
    devices_title.set_xalign(0.0);
    devices_title.add_css_class("section-label");
    places_column.append(&devices_title);

    let usb = gtk::Box::new(gtk::Orientation::Vertical, 2);
    places_column.append(&usb);

    let spacer = gtk::Box::new(gtk::Orientation::Vertical, 0);
    spacer.set_vexpand(true);
    places_column.append(&spacer);

    places_column.append(&gtk::Separator::new(gtk::Orientation::Horizontal));

    let preview_icon = gtk::Image::new();
    preview_icon.set_pixel_size(96);
    preview_icon.set_size_request(96, 96);
    preview_icon.set_valign(gtk::Align::Center);
    preview_icon.set_halign(gtk::Align::Center);
    preview_icon.add_css_class("detail-preview-image");

    let preview_title = gtk::Label::builder()
        .xalign(0.0)
        .ellipsize(pango::EllipsizeMode::End)
        .max_width_chars(14)
        .build();
    preview_title.add_css_class("detail-title");
    let preview_meta = gtk::Label::builder()
        .xalign(0.0)
        .wrap(true)
        .wrap_mode(pango::WrapMode::WordChar)
        .max_width_chars(16)
        .build();
    preview_meta.add_css_class("detail-meta");

    let preview_text = gtk::Box::new(gtk::Orientation::Vertical, 5);
    preview_text.set_hexpand(true);
    preview_text.set_size_request(84, -1);
    preview_text.append(&preview_title);
    preview_text.append(&preview_meta);
    let preview_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    preview_row.append(&preview_text);
    preview_row.append(&preview_icon);
    let detail_panel = gtk::Box::new(gtk::Orientation::Vertical, 0);
    detail_panel.add_css_class("detail-panel");
    detail_panel.append(&preview_row);

    let details_column = gtk::Box::new(gtk::Orientation::Vertical, 2);
    details_column.set_hexpand(true);
    details_column.set_valign(gtk::Align::End);
    let details_title = gtk::Label::new(Some("DETAILS"));
    details_title.set_xalign(0.0);
    details_title.add_css_class("section-label");
    details_column.append(&details_title);
    details_column.append(&detail_panel);
    places_column.append(&details_column);
    sidebar.append(&places_column);

    // Keep compact icon-sized Action Center buttons anchored to the bottom.
    let action_group = gtk::Box::new(gtk::Orientation::Vertical, 2);
    action_group.set_hexpand(false);
    action_group.set_vexpand(true);
    action_group.set_valign(gtk::Align::Fill);
    let action_spacer = gtk::Box::new(gtk::Orientation::Vertical, 0);
    action_spacer.set_vexpand(true);
    action_group.append(&action_spacer);
    for action in [&new, &trash_action, &favorite_action] {
        action.set_hexpand(false);
        action.set_halign(gtk::Align::Start);
        action.set_size_request(34, 34);
        action_group.append(action);
    }
    hidden.set_hexpand(false);
    hidden.set_halign(gtk::Align::Start);
    hidden.set_size_request(34, 34);
    action_group.append(&hidden);

    let actions_column = gtk::Box::new(gtk::Orientation::Vertical, 0);
    actions_column.set_size_request(34, -1);
    actions_column.set_hexpand(false);
    actions_column.set_vexpand(true);
    actions_column.set_valign(gtk::Align::Fill);
    actions_column.append(&action_group);

    // Full-height vertical divider between Places/Details and the Action Center.
    let action_divider = gtk::Separator::new(gtk::Orientation::Vertical);
    action_divider.add_css_class("sidebar-bottom-separator");
    action_divider.set_vexpand(true);
    action_divider.set_margin_top(-8);
    sidebar.append(&action_divider);

    // Preserve the previous flush-right alignment for the icon-sized action buttons.
    actions_column.set_margin_end(-8);
    sidebar.append(&actions_column);

    // Keep sidebar visibility changes immediate; no reveal animation.
    let sidebar_revealer = gtk::Revealer::new();
    sidebar_revealer.set_transition_type(gtk::RevealerTransitionType::None);
    sidebar_revealer.set_transition_duration(0);
    sidebar_revealer.set_reveal_child(true);
    sidebar_revealer.set_child(Some(&sidebar));
    sidebar_revealer.set_hexpand(false);

    let paned = gtk::Paned::new(gtk::Orientation::Horizontal);
    paned.set_wide_handle(true);
    paned.set_resize_start_child(true);
    paned.set_resize_end_child(false);
    paned.set_shrink_start_child(false);
    paned.set_shrink_end_child(true);
    paned.set_start_child(Some(&main));
    paned.set_end_child(Some(&sidebar_revealer));
    // Set the initial divider relative to the allocated width, not an absolute
    // x-coordinate. This keeps the sidebar at 236px on wider displays too.
    paned.set_position(-1);
    let sidebar_width = Rc::new(Cell::new(236));
    let initial_sidebar_width = sidebar_width.clone();
    paned.connect_map(move |p| {
        let width = p.width();
        if width > initial_sidebar_width.get() + 320 {
            p.set_position(width - initial_sidebar_width.get());
        }
    });
    let saved_sidebar_width = sidebar_width.clone();
    let revealer_for_position = sidebar_revealer.clone();
    paned.connect_position_notify(move |p| {
        if revealer_for_position.reveals_child() && p.width() > 0 {
            let width = p.width() - p.position();
            if width >= 180 {
                saved_sidebar_width.set(width);
            }
        }
    });

    let win = gtk::ApplicationWindow::builder()
        .application(app)
        .title("SQFM")
        .default_width(880)
        .default_height(540)
        .child(&paned)
        .build();

    let initial_favorite_paths: Vec<PathBuf> = places.iter()
        .map(|(path, _)| path.clone())
        .collect();

    let fm = Rc::new(Fm {
        win: win.clone(),
        css: css.clone(),
        font_size: Cell::new(initial_font_size),
        paned: paned.clone(),
        sidebar_revealer: sidebar_revealer.clone(),
        sidebar_width,
        leader_pending: Cell::new(false),
        store,
        sel,
        grid: grid.clone(),
        path_label,
        status,
        places: RefCell::new(places),
        favorites_box: favorites_box.clone(),
        favorites: RefCell::new(initial_favorite_paths),
        load_generation: Cell::new(0),
        usb,
        area: area.clone(),
        preview_icon,
        preview_title,
        preview_meta,
        at: Cell::default(),
        seen: RefCell::default(),
        hidden,
        dir: RefCell::new(glib::home_dir()),
        history: RefCell::default(),
        forward: RefCell::default(),
        clip: RefCell::default(),
        busy: Cell::new(false),
    });

    // Place click and right-click handlers.
    let favorite_buttons: Vec<(PathBuf, gtk::Button)> = fm.places.borrow().iter()
        .map(|(path, button)| (path.clone(), button.clone()))
        .collect();
    for (path, button) in favorite_buttons {
        let (f, p) = (fm.clone(), path.clone());
        button.connect_clicked(move |_| {
            if p == trash_files_dir() {
                f.open_trash();
            } else {
                f.go(p.clone());
            }
        });
        fm.bind_favorite_menu(&button, path);
    }
    let f = fm.clone();
    new.connect_clicked(move |_| f.mkdir());
    let f = fm.clone();
    trash_action.connect_clicked(move |_| f.open_trash());
    let f = fm.clone();
    favorite_action.connect_clicked(move |_| f.add_favorite());
    let f = fm.clone();
    fm.hidden.connect_toggled(move |_| f.load());

    let f = fm.clone();
    fm.sel.connect_selection_changed(move |_, _, _| f.update_preview());

    let f = fm.clone();
    grid.connect_activate(move |_, pos| {
        let Some(o) = f.store.item(pos).and_downcast::<glib::BoxedAnyObject>() else { return };
        let path = o.borrow::<Item>().path.clone();
        f.open(path);
    });

    // Accept drops from this file manager and external GTK file managers.
    let drop_target = gtk::DropTarget::new(
        glib::Type::INVALID,
        gdk::DragAction::COPY | gdk::DragAction::MOVE,
    );
    drop_target.set_types(&[
        gio::File::static_type(),
        gdk::FileList::static_type(),
    ]);
    let drop_area = area.clone();
    drop_target.connect_enter(move |target, _, _| {
        drop_area.add_css_class("drop-active");
        let actions = target.actions();
        if actions.contains(gdk::DragAction::MOVE) {
            gdk::DragAction::MOVE
        } else {
            gdk::DragAction::COPY
        }
    });
    let drop_area = area.clone();
    drop_target.connect_leave(move |_| drop_area.remove_css_class("drop-active"));
    let f = fm.clone();
    let drop_area = area.clone();
    drop_target.connect_drop(move |target, value, x, y| {
        drop_area.remove_css_class("drop-active");
        let files = if let Ok(list) = value.get::<gdk::FileList>() {
            list.files()
        } else if let Ok(file) = value.get::<gio::File>() {
            vec![file]
        } else {
            return false;
        };
        let paths: Vec<PathBuf> = files.into_iter().filter_map(|file| file.path()).collect();
        if paths.is_empty() {
            return false;
        }
        let destination = f.drop_destination(x, y);
        let move_files = target.current_drop()
            .and_then(|drop| drop.drag())
            .is_some_and(|drag| drag.selected_action() == gdk::DragAction::MOVE);
        f.drop_paths(paths, destination, move_files);
        true
    });
    area.add_controller(drop_target);

    // Right click: select what is under the pointer, then show the menu.
    let right = gtk::GestureClick::new();
    right.set_button(gdk::BUTTON_SECONDARY);
    right.set_propagation_phase(gtk::PropagationPhase::Capture);
    let f = fm.clone();
    right.connect_pressed(move |g, _, x, y| {
        g.set_state(gtk::EventSequenceState::Claimed);
        let mut widget = f.area.pick(x, y, gtk::PickFlags::DEFAULT);
        let mut hit = None;
        while let Some(w) = widget {
            if w.has_css_class("cell") {
                hit = w.widget_name().parse::<u32>().ok();
                break;
            }
            widget = w.parent();
        }
        match hit {
            Some(i) if !f.sel.is_selected(i) => {
                f.sel.select_item(i, true);
            }
            Some(_) => {}
            None => {
                f.sel.unselect_all();
            }
        }
        f.at.set((x as i32, y as i32));
        f.menu(hit.is_some());
    });
    area.add_controller(right);

    let keys = gtk::EventControllerKey::new();
    let f = fm.clone();
    keys.connect_key_pressed(move |_, key, _, mods| {
        use gdk::Key as K;
        let ctrl = mods.contains(gdk::ModifierType::CONTROL_MASK);
        let shift = mods.contains(gdk::ModifierType::SHIFT_MASK);

        // Global font scaling: Ctrl+Shift++ / Ctrl+Shift+-.
        if ctrl && shift {
            match key {
                K::plus | K::equal | K::KP_Add => {
                    f.adjust_font(1);
                    return glib::Propagation::Stop;
                }
                K::minus | K::underscore | K::KP_Subtract => {
                    f.adjust_font(-1);
                    return glib::Propagation::Stop;
                }
                _ => {}
            }
        }

        if gtk::prelude::GtkWindowExt::focus(&f.win).is_some_and(|w| w.is::<gtk::Text>()) {
            return glib::Propagation::Proceed;
        }

        // Neovim-style leader sequence: press Space, then b.
        if f.leader_pending.replace(false) {
            if key == K::b {
                f.toggle_sidebar();
            } else {
                f.status.set_text("Leader cancelled");
            }
            return glib::Propagation::Stop;
        }
        if key == K::space && !ctrl {
            f.leader_pending.set(true);
            f.status.set_text("Leader: press b to toggle sidebar");
            let weak = Rc::downgrade(&f);
            glib::timeout_add_local_once(Duration::from_millis(900), move || {
                if let Some(fm) = weak.upgrade() {
                    if fm.leader_pending.replace(false) {
                        fm.status.set_text("Leader timeout");
                    }
                }
            });
            return glib::Propagation::Stop;
        }

        if ctrl {
            match key {
                K::h if mods.contains(gdk::ModifierType::SHIFT_MASK) => {
                    f.hidden.set_active(!f.hidden.is_active());
                    return glib::Propagation::Stop;
                }
                K::h => { f.back(); return glib::Propagation::Stop; }
                K::l => { f.forward(); return glib::Propagation::Stop; }
                K::c => f.copy(false),
                K::x => f.copy(true),
                K::v => f.paste(),
                K::N => f.mkdir(),
                _ => return glib::Propagation::Proceed,
            }
            return glib::Propagation::Stop;
        }
        match key {
            K::colon => f.command_prompt(),
            K::j => f.move_selection(1),
            K::k => f.move_selection(-1),
            K::F2 => f.rename(),
            K::F5 => f.load(),
            K::Delete if mods.contains(gdk::ModifierType::SHIFT_MASK) => f.confirm_delete(),
            K::Delete => f.trash(),
            K::BackSpace => f.up(),
            _ => return glib::Propagation::Proceed,
        }
        glib::Propagation::Stop
    });
    win.add_controller(keys);

    // X11 side buttons: button 8 = back, button 9 = forward.
    for (button, is_back) in [(8, true), (9, false)] {
        let mouse = gtk::GestureClick::new();
        mouse.set_button(button);
        let f = fm.clone();
        mouse.connect_pressed(move |gesture, _, _, _| {
            gesture.set_state(gtk::EventSequenceState::Claimed);
            if is_back { f.back(); } else { f.forward(); }
        });
        win.add_controller(mouse);
    }

    fm.load();
    fm.refresh_drives();
    cleanup_trash(&fm);
    let cleanup = fm.clone();
    glib::timeout_add_seconds_local(3600, move || {
        cleanup_trash(&cleanup);
        glib::ControlFlow::Continue
    });
    let f = fm.clone();
    glib::timeout_add_seconds_local(2, move || {
        f.refresh_drives();
        glib::ControlFlow::Continue
    });
    win.present();
    grid.grab_focus();
}

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder().application_id("dev.local.sqfm").build();
    app.connect_activate(build);
    app.run()
}