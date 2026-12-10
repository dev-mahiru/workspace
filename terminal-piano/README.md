# Terminal Piano

A terminal-based virtual piano written in Rust. The sound engine uses **RustySynth** and the **GeneralUser GS** SoundFont, including its sampled acoustic grand piano preset (GM program 0).

## Features

- Sample-based acoustic piano timbre from a real SoundFont, not generated sine/triangle oscillators.
- Polyphonic chords with up to 128 synthesizer voices, stereo rendering, reverb and chorus.
- Tap-to-play input: every fresh key press triggers a note immediately; no key hold is needed. Live notes use a short 160 ms gate, then the sampled piano's natural release/reverb tail continues.
- Rapid same-key tapping is supported: each new press retriggers the note immediately, even while the previous tap's gate is active.
- OS key-autorepeat events are filtered, so holding one computer key does not create accidental machine-gun repeats.
- Live terminal keyboard: active/recently pressed notes are highlighted in green.
- Falling-note Water Drop view for upcoming MIDI note events.
- Standard MIDI playback, tempo adjustment and loop mode.
- Record keyboard performances and export to `recording.mid`.
- Octave shifting and 17-note computer-keyboard layout.

## Required audio asset

The application expects `GeneralUser-GS.sf2` next to the executable. This is the GeneralUser GS v2.0.3 SoundFont by S. Christian Collins. Its original licence is included as `LICENSE-GENERALUSER-GS.txt`. See <https://www.schristiancollins.com/generaluser>.

The build workflow downloads the pinned upstream file and checks its SHA-256 before packaging it with the executable.

## Build on Linux x86_64

Prerequisites (Debian/Ubuntu):

```sh
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libasound2-dev curl
```

Install Rust stable with <https://rustup.rs>, then run:

```sh
./build-linux-x86_64.sh
```

The script builds a release executable, validates the SoundFont, and writes `dist/terminal-piano-linux-x86_64.tar.gz`.

## Run

Extract the full package, then run:

```sh
tar -xzf terminal-piano-linux-x86_64.tar.gz
chmod +x terminal-piano-linux-x86_64
./terminal-piano-linux-x86_64
```

Play a MIDI file:

```sh
./terminal-piano-linux-x86_64 song.mid
```

Run the sampler check without starting the terminal UI:

```sh
./terminal-piano-linux-x86_64 --self-test
```

The SoundFont can also be stored elsewhere by setting `TERMINAL_PIANO_SF2=/path/to/GeneralUser-GS.sf2`.

## Controls

| Key | Action |
|---|---|
| `Z S X D C V G B H N J M , K . ; /` | Tap repeatedly to play/retrigger notes (no hold) |
| `+` / `-` | Shift octave |
| `P` | Play / pause MIDI |
| `Space` | Stop MIDI |
| `O` | Open MIDI file by path |
| `[` / `]` | Decrease / increase tempo |
| `L` | Toggle looping |
| `R` | Start / stop recording |
| `W` | Save recording to `recording.mid` |
| `Q` / `Esc` | Quit |

## Notes

- The default General MIDI program (program 0 / Acoustic Grand Piano) is used for the keyboard and MIDI channels.
- Each fresh press retriggers its pitch even if the preceding 160 ms gate has not expired. Terminal/OS autorepeat events are ignored; make separate taps to retrigger quickly.
- This is a sampled piano preset, not an individually recorded 88-key library such as a multi-gigabyte studio piano plugin.
- Linux output currently requires a default audio device exposing F32 samples and ALSA development/runtime support.

## SoundFont credits and licensing

GeneralUser GS by S. Christian Collins. The SoundFont is redistributed under the accompanying GeneralUser GS License v2.0; consult `LICENSE-GENERALUSER-GS.txt`.
