# Dynamic Info

Windows notifications, but in a Dynamic Island.

![A notification drops down from the top of the screen. Clicking it opens the app that sent it.](docs/demo.webp)

**[Download for Windows 11](https://github.com/renvx-0/Dynamic-Info/releases/latest)**

When something arrives, the island drops from the top edge of the screen, shows it for about
five seconds and hides again. If several arrive at once, they wait their turn.

Left click opens the app. Right click dismisses the notification.

## Installing it

Get the `.exe` from the link above. It isn't signed, so Windows will probably complain:
click **More info**, then **Run anyway**. The last page has an **Open on startup** checkbox.

Then turn on Do Not Disturb. Otherwise you'll see every notification twice, once in the
island and once in the usual Windows banner. Don't turn notifications off completely, because
then the island gets nothing either.

To close it, right click its icon next to the clock and choose **Quit**.

## Icon colors

The icons in the animation are tinted because that PC uses
[iOS-style Tinted Icons](https://github.com/gesteral/ios-tinted-icons), a Windhawk mod.
If you have it, the island uses the same palette. If you don't, icons keep their normal colors.

## Building it

It's made with Tauri, Rust and React. You need [Node.js](https://nodejs.org) and the
[Tauri prerequisites](https://tauri.app/start/prerequisites/).

```powershell
npm install
npm run tauri dev
```

With that running, send yourself something from another terminal:

```powershell
npm run notify "Hello" "This is a test"
```

`npm run tauri build` leaves the installer in `src-tauri\target\release\bundle\nsis`.

## Privacy

Your notifications stay on your PC. They aren't saved or sent anywhere. The only thing the app
downloads is the Inter font, from Google Fonts.

## License

[MIT](LICENSE). The icon tinting is based on someone else's work, credited in
[THIRD_PARTY.md](THIRD_PARTY.md).
