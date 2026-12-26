# Changelog

All notable changes to lisdir are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

When you tag a release `vX.Y.Z`, the release workflow publishes the matching `## [X.Y.Z]` section below as the
release notes, and fails if that section is missing. Add changes under **Unreleased** as you go, then rename it
when releasing.

## [Unreleased]

### Fixed
- Prevent unbounded memory growth when resolving cyclic NTFS file ancestry during search.

## [0.18.14] - 2026-12-22

### Added
- Tray menu → **Status…**: a report in Notepad that says whether the helper runs and how many items it holds, and for
  each network folder its items, its last full walk and how long it took, and in capitals when it cannot be reached
  or was last walked more than a day ago.

## [0.18.13] - 2026-12-22

### Fixed
- A network share written to all the time (a program saving files on the NAS every second) was never walked again:
  the wait for the next walk ended only at a quiet moment, which never came. The walk is now made when it is due, and
  many changes during a walk no longer start another walk at once.
- A network folder that cannot be reached (an unplugged drive) was retried every minute for days, adding two lines a
  minute to `walk.log`. It is now retried after 1, 2, 4… up to 32 minutes.

### Changed
- Equal names: copies inside `AppData`, the Cargo, NuGet, Gradle and Maven caches, `testdata` folders and package
  folders named `name@version` (Go modules, pnpm) also come after your own folders.

## [0.18.12] - 2026-12-10

### Changed
- Many results with the same name (1,500 folders called `src`) are no longer listed in no particular order: the one
  modified most recently comes first, then the ones fewer folders deep, and copies inside package and cache folders
  (`node_modules`, `.venv`, `site-packages`, `vendor`, `.git`, `__pycache__`, `target`…) come last. Search is as fast
  as before.

## [0.18.11] - 2026-12-09

### Fixed
- A network share could stop updating for days: a walk stuck on a folder that never answered (a share gone after
  a sleep) held everything back, including the changes the share reported. A walk now gives up after 3 hours and
  starts again, and the changes a share reports during a walk are applied at once instead of after it.

## [0.18.10] - 2026-12-09

### Added
- Each walk of a network share writes a line to `walk.log` in the data folder when it starts and when it ends (folders
  read, folders that failed, time taken, kept or rejected), so a share whose results stop updating shows why.

## [0.18.9] - 2026-12-09

### Fixed
- The first search after lisdir sat idle took about half a second, because Windows had paged the helper's index
  out of memory. Opening the bar now brings it back while you start typing.

## [0.18.8] - 2026-11-20

### Changed
- Internal only, nothing you can see: `engine.rs` is split into one file per job (`src-tauri/src/engine/`), the text
  formatting and the thread-to-window hand-off shared by the windows have their own files, and the folder rules use a
  `Verdict` type instead of three numbers.

## [0.18.7] - 2026-11-19

### Fixed
- Network folders: a share that reports its changes was still walked again every 10 minutes when little changed on
  it (a home folder, for example), because lisdir trusted the reports only after the first one arrived since it
  started. lisdir now remembers that a share has reported a change (a `.watch` file next to its index) and walks it
  once an hour, with changes still arriving within seconds.
- When the watch on a share dropped (a VPN that blinked, a server restart), lisdir stopped listening until the next
  walk. It now listens again after a minute.

### Changed
- A share that takes long to walk (big, or reached over a VPN) is walked at most a tenth of the time: the wait before
  the next walk is at least 9 times the last walk. A 20-minute walk over a VPN now waits 3 hours instead of 10
  minutes, so the server is no longer read almost without a pause.

## [0.18.6] - 2026-11-13

### Fixed
- When the elevated helper stopped (it had crashed), searches on the local NTFS disks silently found nothing until
  lisdir was restarted. lisdir now checks the helper every 10 seconds and starts it again if it is gone.
- A panic in the helper is now written to `helper.log` in lisdir's data folder (`%LOCALAPPDATA%\lisdir`), so a crash
  leaves a trace. (The cause of the crashes seen on 2026-11-11, exit code `0xC0000409`, is still being looked for.)

### Changed
- The shortcut list in the settings now covers picking several results in the search window.

## [0.18.5] - 2026-11-11

### Added
- The search window can pick several results: `Shift+click` for a range, `Ctrl+click` to add or remove one,
  `Shift+Up/Down/PageUp/PageDown` to extend, `Ctrl+Shift+A` for all. On the picked files `Ctrl+C` and `Ctrl+X` copy and
  cut them as Explorer does, `Ctrl+Shift+C` copies their paths (one per line), `Ctrl+Delete` moves them to the Recycle
  Bin (asking first when there are several), `Enter` opens them (up to 10), and dragging them out of the window drops
  them in Explorer or any program that takes files. Results from other PCs and applications are left out of copy, cut,
  delete and drag; their paths can still be copied.

## [0.18.4] - 2026-11-03

### Fixed
- A search for several words, or for part of a word, no longer buries the files named like it behind loose folder
  matches: `the termina list` now finds `the.terminal.list.v2.txt` ahead of unrelated folders. A name that begins with
  the words typed (`.`, `_`, `-` and space separate words, and a word may be unfinished) comes right after the exact
  names, folders before files, and before every other match. The same holds for apps.

## [0.18.2] - 2026-11-03

### Changed
- A search for one word now lists the folders (and apps) named exactly that first, then the files named exactly that
  (the extension does not count: `report` finds `report.pdf`), and only then everything else, folders before files as
  before.

## [0.18.1] - 2026-11-02

### Added
- The settings list every keyboard shortcut, grouped: anywhere, in the search bar and in the search window.

### Fixed
- Opening the search window while it was already open, or minimised, could leave it behind other windows when Windows
  refused to bring it forward; it now uses the same way as the bar to get to the front.
- The search window had a light band of about 7 pixels all around it, the resizing edge of Windows, because the frame
  was taken away only after the first resize and the window was already the right size. It is now taken away from the
  start, so the window is as frameless as the bar.

## [0.18.0] - 2026-11-02

### Added
- A search window: a window without a frame, like the bar, that stays open for comparing results. It moves by its top
  row, resizes from its edges (and snaps and maximises like any window) and has its own reduce and close buttons.
  Open it from the tray menu (*Search window*) or with `Ctrl+W` in the bar, which carries the text you typed. It searches as you type, lists up to 1,000
  results with their folder, size and modified time, and sorts them when you click a column title (a second click
  reverses the order, a third goes back to the best match first). The arrows, `PageUp`/`PageDown`, `Enter`,
  `Ctrl+Enter`, `Ctrl+C`/`Ctrl+X` and the other keys of the bar work in it, and a double click opens a result. It is
  made when you open it and gone when you close it: nothing of it stays in memory.
- The results carry the time of their last change, so the modified time can be shown and sorted. It comes with the
  index service of this version; with an older one the column stays empty until the service is restarted.

## [0.17.8] - 2026-11-01

0.17.7 was never published: its build stopped on a test that depended on timing.

### Changed
- Network folders: changes the server reports reach the results within seconds, instead of waiting for the next walk.
  A share that has reported changes is walked once an hour as a safety net; one that has not stays at every 10 minutes.
- The peak memory of the index service at start drops from about 400 MB to about 230 MB on a disk with 1.7 million
  entries, because the cache is written to disk piece by piece. Each entry also takes 12 bytes less.
- A start no longer rewrites the cache: what changed since the last run goes in the log, about 0.1 s saved.
- Folder totals are recounted in the background, so a disk can be searched about 0.2 s sooner.
- Disks load at the same time rather than one after the other, and the bar no longer waits for network caches to load.
- A new walk of a share reserves the memory it needs, so its peak is lower: 199 MB instead of 227 MB for 1.2 million
  entries.
- With exclusion rules, applying them at start takes less memory.

## [0.17.6] - 2026-11-01

### Changed
- A folder opened from the results replaces the visible tab of the Explorer window in front. A new window opens only
  when no Explorer window is open.

### Fixed
- The tray menu offers "Install index service" only while the service is not running.

## [0.17.5] - 2026-10-31

### Changed
- The search bar and the settings window are now native Windows windows, drawn with Direct2D. WebView2 and Tauri are
  gone: lisdir no longer starts a browser engine, so the five WebView2 processes and their memory go with it (about
  118 MB measured). The program is 8 MB instead of 15. On the development PC, with three network disks indexed and the
  settings window open, the UI process takes about 124 MB.
- The preview's on/off state is kept in the settings file.
- In the settings window the wheel keeps moving the page when the pointer passes over a text box or a list. A text box
  takes the wheel only after you click in it, and hands it back to the page at its top and bottom.

### Known limits
- Scroll bars stay light in the dark themes, because Windows offers no supported way to darken them.
- The text boxes of the settings window no longer show example text inside; the hints above them give the examples.
- The scroll indicator of the result list can't be dragged; the wheel and the keyboard scroll the list.
- The rows of the paired PCs have no tooltip.

## [0.17.3] - 2026-10-30

### Changed
- A search by name now lists the folders (and apps) that match before the files, each group best match
  first. Searches that only use filters (`date:`, `size:`) keep their order.
- About half the memory for the index, and a start twice as fast. Measured on the two disks of the development PC
  (1.7 million entries): 154 MB instead of 326 MB (93 bytes an entry instead of 190), the cache loads in 0.44 s
  instead of 0.9 s, and a search is a little faster. Each name is kept once, as it was given, in one block of memory
  (before: a string for each entry and a lowercase copy), file numbers are found through a compact table of 4-byte
  positions instead of a map, and an entry takes 40 bytes instead of 64. The cache is read in pieces instead of the
  whole file at once, and the index is sized exactly when it is loaded. It also grows by small steps afterwards:
  before, the first new file after a start made each of its lists double, which a helper left running for a day
  paid for with well over 100 MB. An index built by a scan or a walk gives back its spare room when it is done.
- The web view is drawn by the processor and runs without a separate graphics process: one process fewer and about
  20 MB less (measured), with the same look. The bar is a list and a text box and needs no graphics card.

## [0.17.2] - 2026-10-30

### Added
- Pairing *Other PCs* now shows a 4-character verification code on both PCs (letters and digits, no `0 O 1 I`). It is
  made from both PCs' keys and a random number only the two of them know; you confirm on the first PC only if it is the
  same on both screens. A stranger who knows a PC's code can no longer pass as the PC you are pairing. Pairing needs
  lisdir 0.17.2 or later on both PCs.
- When a PC is paired, the settings window of the PC that was asked says so.

### Fixed
- The first time lisdir started with *Other PCs* on, the settings window and the network start could each make a
  different key for this PC, so the code shown could differ from the one in use. The key is now read or made once.

### Changed
- `peer.key` is stored sealed with Windows data protection (DPAPI): a copy of the file taken from a backup, a disk
  or another user's session cannot be used. A key written by an earlier version is sealed the first time it is read;
  the PC's code and its pairings stay as they are.
- Faster search. The index keeps which letters each name holds in a small array of its own, so most names are ruled
  out by reading 4 bytes, and the lowercased names live in one block of memory instead of one string each (less
  memory per entry). Each search thread keeps only its best results instead of collecting every match.
- The other PCs are asked at the same time as this one, after a pause of 60 ms (it was after the local list was
  shown, plus 150 ms), so their results arrive sooner.
- Loading the index at start no longer makes a temporary string per name.
- The search latency test uses a limit ten times tighter.

## [0.17.1] - 2026-10-29

### Fixed
- Settings, *Other PCs*: a badge by the title now says whether searching your other PCs is active (and how many are
  connected), off, or waiting for a restart; below it, each paired PC is listed as connected or not, with when it was
  last seen. Before, nothing showed whether the option was working or which PCs it was talking to.

## [0.17.0] - 2026-10-29

### Added
- **Other PCs** (optional, off by default): pair two PCs that run lisdir and each one also lists the files found on
  the other, marked with its name. Pairing is one step: on one PC press *Allow a new PC*, on the other paste that PC's
  code and press *Pair*, then confirm on the first (it shows who is asking and the start and end of its code); both
  PCs then list each other, with no restart. There is no account and no server of ours. The link is encrypted and tied to each PC's key, direct when the networks allow it
  and through a public relay (encrypted bytes only) when they do not. Only the search text and up to 20 names, paths
  and sizes travel, never files; a result from another PC can only have its path copied. A PC that is off is skipped
  for a few seconds so typing never waits for it. While the option is off nothing is started.

### Changed
- The release build is now optimised as a whole (LTO, stripped, libraries built for size) to keep the program small.
## [0.16.4] - 2026-10-29

### Changed
- With nothing typed, the list of recently opened items now has a **Recently opened** heading and is drawn in grey
  (grey icons and names), so it reads as history and not as search results. It turns to colour as soon as you type.

## [0.16.3] - 2026-10-29

### Changed
- Icons and preview thumbnails are now sent to the window as BMP instead of PNG: the window decodes them itself, so
  the program no longer carries its own PNG encoder. They look the same. A few internal duplicates were removed.

## [0.16.2] - 2026-10-29

### Added
- Settings window: an **Add folder…** button under each of the three folder lists (More folders, Do not index,
  Hide from results) opens the Windows folder chooser and adds the path, so folders no longer have to be typed.
  Names and patterns such as `node_modules` or `*.tmp` are still typed in the box.

## [0.16.1] - 2026-10-29

### Fixed
- Settings window: the titles of the indexing section ran into their hints ("DisksUntick a disk…"); wording made
  clearer in both languages ("tray icon" is now the notification area, "walked" is "read folder by folder"), and
  the empty boxes show example rules and folders.

## [0.16.0] - 2026-10-29

### Added
- Settings window (tray menu → **Settings…**, `Ctrl+,` in the bar, or `lisdir.exe --settings`): the shortcut that
  opens the bar (any combination with Ctrl, Alt or Win, or a function key; a plain letter or `Space` is refused, and
  so is a shortcut another program already uses), language (Windows, English, Italiano), colour theme (Windows,
  Dark, Light, Midnight, Paper), hiding the tray icon, and turning the daily update check off. They are kept in
  `%LOCALAPPDATA%\lisdir\settings.txt` (plain `key=value` lines). Start with Windows and Type to search are in the
  window too, and stay in step with the tray menu (Type to search is now remembered between runs).
- Choose what is indexed, in the settings window: untick a disk to leave it out; list more folders to index (a
  network share or any folder, walked every 10 minutes); **Do not index** rules (left out of the index, with
  everything inside); **Hide from results** rules (still indexed, never shown). A rule is a name or pattern
  (`node_modules`, `*.tmp`, `~$*`) or a folder path (`C:\Users\me\Cache`); case does not matter. Changes to disks,
  folders and rules apply after a restart, and the window offers a **Restart now** button.
- Disks that are not NTFS (USB sticks, exFAT and FAT disks) are now indexed by walking their folders, and listed in
  the settings window. A stick that was seen before keeps its results while it is unplugged, and is walked again
  when it comes back. Optical drives and ReFS volumes are still left out.

### Changed
- The extra network folders of `roots.txt` still work; the same list is now also in the settings window (**More
  folders**).

## [0.15.1] - 2026-10-29

### Added
- Dates in words: `date:3d`, `2w`, `6m`, `1y` (the last N days, weeks, months, years); a weekday such as
  `date:monday` (the most recent one); `date:lastweek`, `lastmonth`, `lastyear` (the previous calendar week, month,
  year). Italian works too: `date:oggi`, `ieri`, `3g`, `2s`, `lunedì`, `settimana-scorsa`, `mese-scorso`.

## [0.15.0] - 2026-10-28

### Added
- Action menu on a result: press `→` (at the end of the text), `Ctrl+O`, or right-click. It offers open, show in
  folder, copy and cut (`Ctrl+C` / `Ctrl+X`: the file goes on the clipboard as Explorer puts it, so `Ctrl+V` in a
  folder pastes or moves it), copy path (`Ctrl+Shift+C`), open with, open terminal here (`Ctrl+T`, Windows Terminal
  or else a console) and properties (`Alt+Enter`). The shortcuts work with the menu closed too; with text selected in
  the search box, `Ctrl+C` and `Ctrl+X` still copy the text.
- Preview pane (`Alt+P`, remembered): the bar widens and shows the start of a text file (first 64 KB), or the
  picture Explorer shows in Large icons view (thumbnails of photos, videos, PDFs; a big icon otherwise). It is read
  only once the selection rests for 80 ms, so moving through the list stays as fast as before.
- Pins: `Ctrl+P` (or **Pin to top** in the action menu) pins a file, folder or app. Pinned items are listed
  first, with a 📌, before you type anything and whenever they match your search. `Ctrl+P` again unpins.

## [0.14.3] - 2026-10-28

### Added
- Folder sizes in the results: each folder shows the total of the files below it, kept current from the
  USN journal. Adding them up at load costs about 0.3 s per 1.6 million entries, in the background; searches are
  unchanged.

### Changed
- Updates for the portable exe: it now replaces itself with the new portable exe (verified by SHA-256, no
  permission prompt) and restarts, instead of running the installer into Program Files. A portable 0.14.2 still
  updates to this version through the installer, because the old update code runs; from 0.14.3 on it stays portable.

## [0.14.2] - 2026-10-28

### Added
- File sizes are shown at the right of each result (folders and files of unknown size show nothing).

### Changed
- Searches are faster again: entries are kept in one flat list that is split across the cores, instead of a hash
  map that had to be listed first. On 1.6 million entries a text search now takes about 35–60 ms (was 60–90 ms),
  `date:` and `size:` about 10–15 ms.
- The index cache is no longer rewritten every minute while files change. Changes are appended to a small log
  next to the cache and replayed at startup; the full cache is rewritten only when the log passes 16 MB, every
  six hours, or after a rescan. Less disk writing on a busy machine.

## [0.14.1] - 2026-10-28

### Changed
- Searches run on several cores: with 1.6 million files, a text search dropped from about 250 ms to 60–90 ms.
- Saving the index cache no longer pauses searches (it used to hold the index locked for a second or two, once a
  minute while files were changing).

## [0.14.0] - 2026-10-28

### Added
- `size:` filter: `size:>1gb`, `size:<10mb`, `size:10mb..1gb`, `size:empty` (units kb, mb, gb, tb; `>=` and `<=`
  also work). It matches files only and lists the biggest first when there are no words.

### Changed
- `date:` on local disks now uses the file's real modified time from its NTFS file record, not the time of its last
  USN journal record (which also moved on renames and permission changes). Edits are now tracked live too.
- The index stores each file's size. Local disks are rebuilt once after updating (the cache format changed), which
  reads one file record per file: about 11 seconds more for 1.2 million files, once per disk.

## [0.13.2] - 2026-10-28

### Added
- Updates from the tray menu: lisdir checks the GitHub releases a few seconds after start and then daily, and the
  menu shows **Update to X.Y.Z…** when a newer one exists. Clicking it downloads the installer, verifies its
  SHA-256 against `SHA256SUMS.txt`, and starts it (Windows asks for permission); lisdir restarts afterwards.
  Nothing is installed without a click. The installer accepts `/START=1` for this silent run.
- `Shift+Del` on the recent list clears all recent items at once.

### Changed
- Network folders with no cached index now show results while the first walk is still running, instead of only
  after it finishes.
- The app list is re-read from the Start menu when the bar opens (at most once a minute), so newly installed
  apps appear without restarting lisdir.

## [0.13.1] - 2026-10-28

### Fixed
- The selection no longer jumps back to the first result while you scroll during indexing; the list refreshes
  in place and keeps the selected item.

## [0.13.0] - 2026-10-28

### Added
- Search syntax, combinable and typed as plain text: `ext:pdf;docx` / `*.pdf`, `-draft` and `-ext:tmp` to exclude,
  `"exact phrase"`, `folder:` / `file:`, `date:` (`today`, `yesterday`, `week`, `month`, `year`, or `2026`,
  `2026-07`, `2026-07-31`), category shortcuts `doc:` `pic:` `video:` `music:` `zip:`, and `app:` for apps only.
  See the README for the table.
- Narrow by folder with a trailing backslash: `docs\ report` finds "report" inside a folder whose name contains
  "docs".
- Recent items: open the bar and type nothing to see what you opened lately. `Del` removes the selected one.
- Results you open often rank a little higher. The boost is small and capped, so how well the name matches always
  counts most.
- The letters matched by your search are highlighted in each result.
- With filters and no words (for example `date:week file:`), the newest files come first.

### Changed
- Several words in a query now match in any order (each must match); before, the whole text was matched as one
  sequence of letters.
- The matcher is 3 to 4 times faster: about 0.3 s instead of 1 to 1.5 s for a query over 2 million names
  (synthetic benchmark). A test now guards against regressions.
- The bar always opens empty, which shows the recent items; it used to keep the last search selected.
- The index remembers each file's last-change time. On the first start after updating, each disk is read again
  once, because older index caches do not have it.

### Fixed
- A network folder that is offline (powered-off NAS, dropped VPN, unplugged drive) no longer loses its search
  results: a walk that failed on more than 2% of the folders, or could not read the root, is discarded, the old
  index and cache are kept, and lisdir retries after a minute instead of ten.

## [0.12.0] - 2026-10-28

### Added
- App launcher: Start menu and Microsoft Store apps are found by the same fuzzy search as files and ranked together
  with them (an app outranks a file with an equally good name match). Apps show their own icon and open with
  `Enter`. The apps' Start menu shortcuts are hidden from the file results so they are not listed twice.
- File-type icons in the result list, taken from Windows itself (the same icons Explorer shows), so videos,
  photos, documents, archives, folders and programs are recognisable at a glance. Icons are looked up by file
  type without opening the file, so they are instant even on network shares; programs and shortcuts show their
  own icon.

### Changed
- The footer of the search bar no longer overlaps the last result when its text wraps to two lines.

## [0.11.0] - 2026-10-28

### Added
- Italian translation of the search bar, tray menu, installer, error messages and documentation
  (`README.it.md`). The language follows the Windows display language; set `LISDIR_LANG=it` or `en` to override.
- Release notes are bilingual (English and Italian).

## [0.10.0] - 2026-10-28

First release.

### Added
- Instant file and folder search over local NTFS disks, built by reading the MFT directly.
- Live index updates by following the NTFS USN journal, plus an on-disk index cache for fast startups.
- Network folder search: mapped drives and UNC paths (listed in `%LOCALAPPDATA%\lisdir\roots.txt`) are indexed
  by a parallel directory walk and refreshed every 10 minutes.
- Fuzzy matching with scoring that favours word starts and consecutive letters.
- Search bar on **Alt+Space**, with keyboard navigation (`Enter` opens, `Ctrl+Enter` reveals in Explorer,
  `Esc` closes).
- System-wide type-to-search: typing in an Explorer folder or on the desktop opens the bar with those letters.
- Tray icon with menu: type-to-search toggle, start with Windows, network folders, index service install, quit.
- Privilege split: the UI runs as a normal user and talks over a user-only named pipe to a windowless elevated
  helper, started at logon by a scheduled task.
- Windows installer (Inno Setup) and a portable executable, built and published by CI on version tags.
- Version number shown in the tray menu, tray tooltip, search bar and file properties.

[Unreleased]: https://github.com/enricoottavoita/lisdir/compare/v0.18.7...HEAD
[0.18.7]: https://github.com/enricoottavoita/lisdir/compare/v0.18.6...v0.18.7
[0.18.6]: https://github.com/enricoottavoita/lisdir/compare/v0.18.5...v0.18.6
[0.18.5]: https://github.com/enricoottavoita/lisdir/compare/v0.18.4...v0.18.5
[0.18.4]: https://github.com/enricoottavoita/lisdir/compare/v0.18.2...v0.18.4
[0.18.2]: https://github.com/enricoottavoita/lisdir/compare/v0.18.1...v0.18.2
[0.18.1]: https://github.com/enricoottavoita/lisdir/compare/v0.18.0...v0.18.1
[0.18.0]: https://github.com/enricoottavoita/lisdir/compare/v0.17.8...v0.18.0
[0.17.8]: https://github.com/enricoottavoita/lisdir/compare/v0.17.6...v0.17.8
[0.17.6]: https://github.com/enricoottavoita/lisdir/compare/v0.17.5...v0.17.6
[0.17.5]: https://github.com/enricoottavoita/lisdir/compare/v0.17.3...v0.17.5
[0.17.3]: https://github.com/enricoottavoita/lisdir/compare/v0.17.2...v0.17.3
[0.17.2]: https://github.com/enricoottavoita/lisdir/compare/v0.17.1...v0.17.2
[0.17.1]: https://github.com/enricoottavoita/lisdir/compare/v0.17.0...v0.17.1
[0.17.0]: https://github.com/enricoottavoita/lisdir/compare/v0.16.4...v0.17.0
[0.16.4]: https://github.com/enricoottavoita/lisdir/compare/v0.16.3...v0.16.4
[0.16.3]: https://github.com/enricoottavoita/lisdir/compare/v0.16.2...v0.16.3
[0.16.2]: https://github.com/enricoottavoita/lisdir/compare/v0.16.1...v0.16.2
[0.16.1]: https://github.com/enricoottavoita/lisdir/compare/v0.16.0...v0.16.1
[0.16.0]: https://github.com/enricoottavoita/lisdir/compare/v0.15.1...v0.16.0
[0.15.1]: https://github.com/enricoottavoita/lisdir/compare/v0.15.0...v0.15.1
[0.15.0]: https://github.com/enricoottavoita/lisdir/compare/v0.14.3...v0.15.0
[0.14.3]: https://github.com/enricoottavoita/lisdir/compare/v0.14.2...v0.14.3
[0.14.2]: https://github.com/enricoottavoita/lisdir/compare/v0.14.1...v0.14.2
[0.14.1]: https://github.com/enricoottavoita/lisdir/compare/v0.14.0...v0.14.1
[0.14.0]: https://github.com/enricoottavoita/lisdir/compare/v0.13.2...v0.14.0
[0.13.2]: https://github.com/enricoottavoita/lisdir/compare/v0.13.1...v0.13.2
[0.13.1]: https://github.com/enricoottavoita/lisdir/compare/v0.13.0...v0.13.1
[0.13.0]: https://github.com/enricoottavoita/lisdir/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/enricoottavoita/lisdir/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/enricoottavoita/lisdir/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/enricoottavoita/lisdir/releases/tag/v0.10.0
