# freemail

A native mail client written in Rust, shaped like Gmail.

![freemail](assets/screenshot.png)

No browser, no Electron, one window: folders on the left, the message list in
the middle, the message itself on the right.

## Status

This is milestone 1: the window. It runs today on a small demo mailbox so the
layout can be judged before any account is connected. Everything you see is
drawn by `eframe`/`egui`, and the code that decides which messages to show is
already separated from the drawing code, which is where IMAP plugs in next.

Working now:

- folder list with counts and unread badges
- message list with avatars, unread weight and stars
- reading pane
- search across sender, subject and preview

Next:

- IMAP fetch for Gmail and any other IMAP server
- messages grouped into threads, like Gmail
- SMTP send and reply
- a local cache so it opens without the network
- calendar and contacts, the way Thunderbird has them

## Build and run

You need a Rust toolchain (stable) and the usual X11/Wayland development
libraries that `egui` links against.

```sh
cargo run --release
```

On Arch Linux the libraries are already there with a normal desktop install;
on Debian or Ubuntu:

```sh
sudo apt install libxkbcommon-dev libwayland-dev libx11-dev libxi-dev libgl1-mesa-dev
```

## Tests

```sh
cargo test
```

## License

MIT. See [LICENSE](LICENSE).
