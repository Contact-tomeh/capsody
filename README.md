# Capsody

![Capsody open in its wide version, with a small pill in the Windows taskbar](docs/capsody.png)

**A floating music pill for Windows, in the spirit of the iPhone's.**

Capsody shows what is playing on your PC and lets you control it without leaving what you are doing. It works with Apple Music, Spotify and videos in your browser, sits on any screen, on any edge or right inside the taskbar, and can be customized down to the corner radius. One small file, nothing to install.

[Version française](README.fr.md)

![Demo: the pill opens under the mouse, the volume unfolds, then it closes](docs/demo.gif)

<sub>Images made with the app's own renderer, invented songs and a drawn desktop.</sub>

## Features

- Title, artist, album, cover and progress of whatever is playing: Apple Music, Spotify, YouTube and any app that uses the Windows media controls
- Play, pause, previous, next and seek, including in Apple Music
- Volume of the playing app only, or of the whole PC, with the slider or the mouse wheel
- Two open versions: compact, or wide with a large cover, shuffle and repeat
- Up to four shortcuts, out of ten: mute the mic, screenshot, show desktop, lock, quick settings, notifications, clipboard, files, all windows, emojis
- Click the cover or title to open the song in Apple Music, or to go back to the tab of your video
- Eight positions per screen, plus the taskbar, with several monitors and different scalings
- Adapts to Windows 10 and 11 taskbars, centered or left aligned, hidden or not
- A keyboard shortcut of your choice to show or hide it, even over a borderless game
- Can hide when nothing is playing, and come back with the sound
- Hides in full screen games and movies, and has a performance mode without animations
- English and French, following Windows

## Make it yours

The pill takes the color of the cover, or stays black.

![Four songs, four colors](docs/covers.png)

Pill, card or tab, wide or narrow down to the cover alone, on the side or in the taskbar.

![Shapes: pill, card, black, narrow, round, vertical and tab](docs/shapes.png)

Shape, size, width, corners, opacity, shadow, animation speed, content and shortcuts are all in the settings, with a live preview.

![Settings: appearance and position](docs/settings.png)

### Share your style

In **General**, **Copy my style** gives you a short code such as `V1.eyJz...`. Whoever pastes it gets your look, and keeps their own position and screen.

## Installation

1. Download `capsody.exe` from the [Releases](../../releases) page.
2. Put it in a folder that will not move, for example `Documents\Capsody`.
3. Run it. A short welcome window shows how it works.

Windows may show a warning because the app is not signed: click **More info**, then **Run anyway**.

Requirements: Windows 10 or 11, 64-bit. **Nothing else is needed, not even Rust**, which is only for people who want to modify the code.

Settings are kept in `%APPDATA%\Capsody`. To uninstall, turn off startup and shortcuts in **General**, quit Capsody, then delete the file and that folder.

## Compatible apps

| App | What works |
| --- | --- |
| Apple Music (Microsoft Store) | Everything. Seeking, shuffle and repeat go through its own window, which must be open, even minimized |
| Spotify and other music apps | Playback, cover, volume. Seeking, shuffle and repeat if the app allows it |
| Videos in Chrome, Edge, Opera, Brave, Firefox | Playback, thumbnail, seeking, volume. Going back to the right tab depends on the browser |

Tested another app? Please [open an issue](https://github.com/Contact-tomeh/capsody/issues/new/choose) so it can be added.

## Privacy

Capsody has no account, no tracking and no server. It collects nothing, and everything stays on your PC. It only connects to the internet in two cases, and both can be turned off:

| When | To | What is sent |
| --- | --- | --- |
| You click a song playing in Apple Music | Apple's public search | The title and artist, to find the page |
| Every 6 hours | GitHub | A request for the latest version number, nothing about you |

The code is open, so anyone can check.

## Help

**I can't see Capsody anymore.** Start the app again, or click its icon near the clock. It is sometimes tucked behind the small arrow. If **Hide when nothing is playing** is on, it also comes back as soon as something plays.

**My music is playing but nothing shows up.** Restart the music app, then try a video. If the video shows up, the app is not reporting anything to Windows.

**The Apple Music volume slider doesn't move.** That's expected: Capsody sets the app volume in Windows, and the two combine. With 100% on one side and 50% on the other, you hear 50%.

**It gets in the way in games.** Turn on **Hide in full screen** in **Position**.

More answers in the **Help** tab of the app and in the [Q&A](https://github.com/Contact-tomeh/capsody/discussions/categories/q-a).

## Support

- A question: ask it in the [Q&A](https://github.com/Contact-tomeh/capsody/discussions/categories/q-a), anyone can answer.
- A bug or an idea: [open an issue](https://github.com/Contact-tomeh/capsody/issues/new/choose), in English or French. Give a thumbs up to the ones you want most.
- A security problem: report it privately, see [SECURITY.md](SECURITY.md).

## Translations

All the texts live in one table, in `src/langue.rs`: French on the left, English on the right. Corrections are welcome through a pull request. A test checks that nothing is missing and that every text fits.

## Building

Only needed if you want to change the code.

1. Install [Rust](https://rustup.rs).
2. Run `cargo build --release`.
3. The app is in `target\release\capsody.exe`.

| File | Role |
| --- | --- |
| `src/ui.rs` | Drawing of the pill, without any Windows call |
| `src/regl.rs` | Drawing of the settings window |
| `src/langue.rs` | Texts and translations |
| `src/media.rs` | What is playing, volume, microphone |
| `src/liens.rs` | Finding the right Apple Music page, version check |
| `src/win.rs` | Window, screens, taskbar, mouse |

`cargo test` checks the drawing, the texts and the style codes.

## Support the project

Capsody is free and will stay free. If you use it every day, you can support its development:

[![Support me on Ko-fi](https://img.shields.io/badge/Ko--fi-Support%20me-3d7af5?logo=kofi&logoColor=white)](https://ko-fi.com/tomehdev)
[![Donate on Liberapay](https://img.shields.io/badge/Liberapay-Donate-3d7af5?logo=liberapay&logoColor=white)](https://liberapay.com/TomehDev/)

Ko-fi is for one-off donations, Liberapay for regular ones.

## Credits

Made by [Contact-tomeh](https://github.com/Contact-tomeh), with the help of [Claude](https://claude.ai) by Anthropic. Also by the same author: [Camerist](https://github.com/Contact-tomeh/camerist), to control a DJI Osmo Pocket 3 from OBS.

Capsody is not affiliated with Apple, Spotify or Microsoft. Their names belong to them.

## License

[MIT](LICENSE). Includes the [Inter](https://rsms.me/inter/) font (SIL Open Font License) and the libraries listed in [LICENCES-TIERS.txt](LICENCES-TIERS.txt).
