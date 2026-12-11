# RFM — Rust File Manager

A small GTK4 file manager written in Rust. It is not tied to GNOME, KDE, XFCE,
a particular window manager, or a particular desktop session.

## Features

- Browse local directories.
- Open files through the system's registered default application.
- Navigate to a directory by entering its path (supports `~` and `~/...`).
- Parent-directory and refresh controls.
- Toggle hidden files.
- Create directories.
- Sort folders before files, then alphabetically.
- Uses Rust standard library filesystem APIs for local browsing and directory creation.

## X11 and Wayland

GTK4 selects its available display backend. The same Linux binary can run on
X11 or Wayland when a compatible GTK4 runtime is installed. It is independent
of any specific desktop environment or window manager.

## Build

Install Rust/Cargo, pkg-config, a C toolchain, and GTK4 development files, then:

```sh
cargo build --release
./target/release/rfm
```

On Debian/Ubuntu:

```sh
sudo apt install build-essential pkg-config libgtk-4-dev
```

## Runtime requirements

This is a native GTK application, not a zero-dependency static executable.
GTK4 and its runtime libraries must be available on the target system. The
application does not require GVFS for basic local browsing; opening a file uses
GIO's default-application integration.

## Current scope

This initial build includes directory browsing, file opening, hidden-file
visibility, path entry, refresh, parent navigation, and new-folder creation.
Copy/move, trash, rename, tabs, bookmarks, thumbnails, and archive handling
are not implemented yet.

## License

MIT
