# terminal-piano

A terminal-based virtual piano written in Rust. It synthesizes audio locally and provides MIDI playback, a falling-note (water-drop) view, looping, and MIDI recording.

## Features

- Realtime terminal piano keyboard (Z/S/X/D... layout), octave shift, and simple synthesized tone.
- Load Standard MIDI Files (`.mid` / `.midi`) from the command line or with `O` inside the app.
- Water-drop visualization of upcoming MIDI note-on events.
- Playback speed control (50%–200%), play/pause, stop, and loop.
- Record keyboard performances and save them as `recording.mid`.

The built-in sound is a lightweight synthesized piano-like tone, not a sampled acoustic piano. MIDI SMPTE timing is not currently supported; standard PPQ MIDI files are supported. Audio output uses the default system output device through CPAL/ALSA.

## Linux x86_64 build

Prerequisites on Debian/Ubuntu:

```sh
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libasound2-dev
```

Install Rust using <https://rustup.rs>, then build:

```sh
cargo build --release --target x86_64-unknown-linux-gnu
```

Run with an optional MIDI file:

```sh
./target/x86_64-unknown-linux-gnu/release/terminal-piano ./song.mid
```

## Controls

| Key | Action |
|---|---|
| `Z S X D C V G B H N J M , K . ; /` | Play notes |
| `+` / `-` | Shift octave |
| `P` | Start / restart MIDI playback |
| `Space` | Stop playback and clear voices |
| `O` | Open a MIDI file by entering its path |
| `[` / `]` | Decrease / increase playback speed |
| `L` | Toggle loop |
| `R` | Start / stop recording |
| `W` | Save recording to `recording.mid` |
| `Q` | Quit |

## Automated build

GitHub Actions builds the Linux x86_64 binary on pushes and uploads it as an Actions artifact named `terminal-piano-linux-x86_64`.
