# Dynamic Info

A Dynamic Island for Windows that shows your notifications at the top of the screen.

> **Early version.** There is no installer yet. To receive notifications you have to build
> the app and register its identity by hand, as explained below.

## What it does

- Shows Windows notifications in an animated island that hides when there is nothing to show.
- Left click opens the app that sent the notification. Right click dismisses it.
- Glass background that blurs whatever is behind it.
- If you use the Windhawk mod [iOS-style Tinted Icons](https://github.com/gesteral/ios-tinted-icons),
  the icons follow your palette. Without it, they keep their original colors.

## Requirements

- Windows 11 (the only version tested)
- [Node.js](https://nodejs.org) and the [Tauri prerequisites](https://tauri.app/start/prerequisites/)
- Developer Mode turned on in Windows settings

## Run it

Windows only lets apps with a package identity listen to notifications.
Register it once, from the project folder:

```powershell
Add-AppxPackage -Register .\src-tauri\identity\AppxManifest.xml
```

Do not move or delete `src-tauri\identity` afterwards. Then:

```powershell
npm install
npm run tauri dev
```

Send a test notification from another terminal:

```powershell
npm run notify "Hello" "This is a test"
```

Turn on Do Not Disturb so Windows does not show its own banners too. Keep notifications
themselves on: if you turn them off, the island gets nothing.

To undo the registration:

```powershell
Get-AppxPackage DynamicInfo | Remove-AppxPackage
```

## Privacy

Notifications are read and shown on your PC. The app does not store them or send them anywhere.
The Inter font is loaded from Google Fonts.

## License

[MIT](LICENSE). See [THIRD_PARTY.md](THIRD_PARTY.md) for third-party code.
