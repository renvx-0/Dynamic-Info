# Dynamic Info

A Dynamic Island for Windows that shows your notifications at the top of the screen.

## What it does

- Shows Windows notifications in an animated island that hides when there is nothing to show.
- Left click opens the app that sent the notification. Right click dismisses it.
- Glass background that blurs whatever is behind it.
- If you use the Windhawk mod [iOS-style Tinted Icons](https://github.com/gesteral/ios-tinted-icons),
  the icons follow your palette. Without it, they keep their original colors.

## Install

1. Download the `.exe` from [Releases](https://github.com/renvx-0/Dynamic-Info/releases/latest) and open it.
2. The installer is not signed, so Windows may warn you. Click **More info**, then **Run anyway**.
3. Check **Open on startup** on the last page if you want the island every time you turn on your PC.

Turn on Do Not Disturb so Windows does not show its own banners too. Keep notifications
themselves on: if you turn them off, the island gets nothing.

To close the island, right click its icon next to the clock and choose **Quit**.
To remove it, uninstall it from Windows settings.

Only tested on Windows 11.

## Build it yourself

You need [Node.js](https://nodejs.org) and the [Tauri prerequisites](https://tauri.app/start/prerequisites/).

```powershell
npm install
npm run tauri dev
```

Send a test notification from another terminal:

```powershell
npm run notify "Hello" "This is a test"
```

`npm run tauri build` creates the installer in `src-tauri\target\release\bundle\nsis`.

## Privacy

Notifications are read and shown on your PC. The app does not store them or send them anywhere.
The Inter font is loaded from Google Fonts.

## License

[MIT](LICENSE). See [THIRD_PARTY.md](THIRD_PARTY.md) for third-party code.
