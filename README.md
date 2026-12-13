<h1 align="center">Lightkey - Text Prediction and Autocomplete Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0a65c2?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>Lightkey - text prediction, autocomplete, personal dictionary, writing assistant</i></p>

<p align="center"><img src="./assets/cover.png" alt="Lightkey on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Windows 10/11 Setup Guide</h2>

<p align="center">
  <a href="https://duhidayat.github.io/lightkey/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Lightkey

Lightkey is a text prediction and autocomplete application from Lightkey Implications that suggests words and phrases as you type in Windows applications. It maintains a personal dictionary that adapts to your writing style and offers app-specific predictions across email clients, browsers, and document editors.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz or faster |
| RAM | 4 GB | 8 GB |
| Network | Internet for activation and updates | Always-on connection for cloud sync |
| Storage | 500 MB free space | 1 GB free space |
| Dictionary | English language pack | Additional language packs as needed |

## Recipes

### Recipe 1: Enable prediction for a specific application

Restrict or enable Lightkey suggestions inside one program.

1. Open the Lightkey tray icon and select Settings.
2. Go to the Applications tab and locate the target program in the list.
3. Toggle prediction on or off for that application.
4. Click Save, then restart the target program to apply.

**Gotcha:** Apps not yet launched once will not appear in the Applications list until Windows registers them.
​
### Recipe 2: Teach the personal dictionary a new word

Add a custom term so Lightkey stops miscorrecting it.

1. Right-click the Lightkey tray icon and choose Personal Dictionary.
2. Click Add Entry and type the word or phrase exactly as you want it.
3. Set the category and confirm the spelling.
4. Click OK and test it in any text field.

**Gotcha:** Entries with leading or trailing spaces are silently trimmed, so recheck the saved form.

### Recipe 3: Import a word list from a text file

Bulk-load names, jargon, or abbreviations into the dictionary.

1. Open Personal Dictionary from the tray menu.
2. Select Import and choose a plain .txt file with one entry per line.
3. Preview the parsed list and deselect unwanted items.
4. Confirm the import and check the entry count.

**Gotcha:** Files saved in UTF-16 encoding fail to parse; re-save as UTF-8 first.

### Recipe 4: Adjust the number of suggestions shown

Change how many candidate words appear in the prediction bar.

1. Open Settings and select the Prediction tab.
2. Locate the Suggestions per word control.
3. Pick a value between one and five.
4. Apply the change and type in Notepad to preview.
​
**Gotcha:** Values above three can overlap the caret in narrow input fields of some apps.

### Recipe 5: Pause prediction during a screen share

Stop the prediction bar from appearing while presenting.

1. Click the Lightkey tray icon.
2. Choose Pause Prediction from the menu.
3. Confirm the paused state indicator on the icon.
4. Resume from the same menu when the session ends.

**Gotcha:** Pause resets after a reboot, so re-enable it before the next meeting.

### Recipe 6: Back up and restore your dictionary

Keep a copy of learned words before reinstalling Windows.

1. Open Personal Dictionary and select Export.
2. Save the file as a .txt or .csv to a location outside the app folder.
3. After reinstalling, open Import and select the saved file.
4. Verify entry counts before and after.
​
**Gotcha:** Export omits per-application exceptions; note those manually before wiping the system.

## FAQ

### How does Lightkey decide which words to suggest?

It combines a built-in language model with your personal dictionary and recent typing patterns. Words you use often and confirm via prediction rank higher over time.

### Can Lightkey predict in languages other than English?

Yes, additional language packs are available from the Settings language panel. Each pack must be downloaded separately and can run alongside English.

### Does Lightkey store what I type?

Predictions are processed locally; the personal dictionary stays on your machine unless you enable cloud sync. Review the privacy settings before turning sync on.
​
### Why does the prediction bar not appear in some apps?

Some programs use custom input controls that block external prediction overlays. Check the Applications tab and confirm the app is enabled and already running.

## Notes

Lightkey is a product of Lightkey Implications. Windows is a trademark of Microsoft Corporation. Feature names, menus, and file formats referenced here reflect the current Windows release and may differ in earlier builds.

<!-- m:fd59d15fc9 -->

