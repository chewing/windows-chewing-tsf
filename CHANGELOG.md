# Changelog

All notable changes to this project will be documented in this file.

## 26.12.792 - 2026-12-22

### 🐛 Bug Fixes

- tip: more robust handling of failed user dir migration
- tip: only use end of sentence scoring when the input buffer contains
  a single word
- tip: fix a potential crash at text insertion


## 26.12.787 - 2026-12-20

### 🚀 Features

- tip: add new option for switching mode with only left or right shift
- prefs: add an advanced option to enable/disable auto commit alphanumeric
  symbols when preedit buffer is empty

### 🐛 Bug Fixes

- tip: set correct letter case when lock_chinese_on_caps_lock is disabled
- tip: align the candidate list labels
- tip: fix crashes when used with Delphi host applications.

### 🚜 Refactor

- tip: migrate data dir to %USERPROFILE%/Chewing to avoid virtualized
  %APPDATA% in MSIX applications.
- tip: make user pref and correction scale with words length
- tip: better correction handling when preedit buffer has only one word


## 26.12.764 - 2026-12-04

### 🚀 Features

- tip: initial support for rule based re-ranking
- tip: context aware candidate list sorting
- tip: new "keep invalid zhuyin" option
- tip: new "beep on error" option
- editor: re-added support for importing chweing v3 format (chewing.dat)
  and v2 PIME format (chewing.sqlite3) user dictionary
- editor: support read-only view for v4 static dictionary
- editor: show the location for user history (history_dict.bin) file.
- prefs: moved "auto learn new words" to advanced option.

### 🐛 Bug Fixes

- installer: more changes to lower AV false-positives
- installer: improve resilience by ignoring errors from custom actions
- tip: respect CapsLock in English mode
- tip: skip writing to registry when running in MSIX app container to avoid
  stale settings caused by shadow hive.

### 🚜 Refactor

- tip: update libchewing core to use new user correction history module
- tip: use taffy-rs for 2D layout
- tip: add base boosting for words in user dictionary
- tip: better learning support for corrections by Tab
- tip: removed session history module
- data: update to libchewing-data v2026.12.2


## 26.11.724 - 2026-11-08

### 🚀 Features

- tip: added initial support for Windows on Arm platform.
- tip: support using space key to quickly select first 5 most frequently used words
- tip: simple conversion mode (ㄅ/半) support auto commit on any key
- tip: initial support for word abbrev expansion (短打詞彙)
- tip: use Enter key to directly output bopomofo.
- tip: add default false option chewing.auto_wrap_cursor
- prefs: new option to reset configs to default

### 🐛 Bug Fixes

- tip: fixed a crash when calculating oversized candidate window.
- tip: CapsLock now also affects the letter case when in Chinese mode.
- tip: fix sometimes candidate window still shows after selection.
- tip: symbol selector now outputs multi-characters strings in symbols.dat if it is the only choice. (windows-chewing-tsf#812)

### 🚜 Refactor

- installer: change core DLL installation path to System64Folder or SystemFolder
  as recommended in Microsoft integration guide. This is required for arm64x
  forwarding DLL to work correctly in sandboxed applications.
- installer: simplified the installer experience.
- tip: default to check updates from development channel if installed the beta version.
- tip: upgrade to libchewing 0.14.0 with bigram model support
  for better conversion accuracy.
- tip: revert the change to use separate process (chewing_tip_host.exe)
  for UI rendering due to various UI layering priviledge issues.
- ci: use nix to build all artifacts directly from Linux VM.


## 26.7.2.0 - 2026-07-20

### 🐛 Bug Fixes

- ci: rebuild with rust 1.97.1 to avoid miscompilation issue.
- tip: update libchewing to fix unstable Tab candidates cycling.

## 26.7.1.0 - 2026-07-11

### 🐛 Bug Fixes

- prefs: make font loading async
- tip: add back scancode mapped keyboard layout support (dvorak, etc.)
- tip: fixed candidate cycling via Tab
- tip_host: always reset pending update info on restart to avoid stale info.
- tip_host: move update checks to background threads to avoid blocking UI.

## 26.5.2.0 - 2026-05-18

### 🐛 Bug Fixes

- tip: refresh update flag after starting up

## 26.5.1.0 - 2026-05-17

### 🐛 Bug Fixes

- tip: improved error recovery from initialization errors.

### 🚜 Refactor

- tip: use separate process (chewing_tip_host.exe) for UI rendering and
  update checks.

## 26.4.2.0 - 2026-05-07

### 🐛 Bug Fixes

- tip: fix commit buffer racing in LINE or other Imm32 only applications.
- tip: process the Shift key without consuming it, fix compatibility with
  remote desktop and UltraEdit.
- tip: introduce a quirk mode for MyAB.
- tip: crash in Eclipse due to incorrect DisplayAttribute refcount.
- tip: clear pending bopomofo when toggle Chi/Eng mode.
- tip: correctly handle mid-segment inserted bopomofo.
- tip: preserve runtime config changes like Simp/Trad Chinese mode after
  window focus change.
- tip: fix low quality phrase selection caused by incompatible user phrase
  frequency interpretation. (introduced in 26.4.1.0)
- tip: restore Excel workaround to avoid premature commits caused superflos
  focus changes. (introduced in 26.4.1.0)

## 26.4.1.0 - 2026-04-11

### 🚀 Features

- Breaking! Invert CapsLock language mode mapping. CapsLock on enables
  Chinese mode and CapsLock off enables English mode. This ensures better
  compatibility with short-cut keys and password fields.
- tip: re-enable support for completely disable input processing via Ctrl+Space.
- tip: disable lang mode and keyboard_openclose state sync by default.
- tip: initial support for using Ctrl+Delete to unlearn phrases.
- tip: support using custom "text" keybinding to insert any text.
- tip: enable chewing.auto_snapshot_selections by default.
- tip: support zh-CN language profile.
- tip: draw preedit text segments with different underline style.
- prefs: preferences now only show fonts that can render Chinese characters.
- prefs: new advanced option to lock Chinese or English mode on CapsLock.
- prefs: new advanced option to customize candidate list border color.
- prefs: new advanced option to customize notification color.
- prefs: support dark mode.
- prefs: new tab for setting custom keybindings.
- editor: make editor window resizable.
- editor: enable column sorting.
- editor: display a toast on save.
- editor: support direct bopomofo input.

### 🐛 Bug Fixes

- tip: only handle keyboard_openclose change when in focus.
- tip: fix duplicated string when sharing composition with async edit session.
- tip: ensure composition string is committed when changing input method in IMM32 mode.
- tip: fix sub-optimal phrase frequency calculation.
- tip: ensure candidate cursor moves by single step in UILess (in-game) mode.
- tip: improve compatibility with Minecraft.

### 🚜 Refactor

- tip: fully model language state machine in the text input processor.
- tip: miscellaneous refactor to keep the code clean.
- prefs: use a more sophisticated method to find font names.

### ⚙️ Miscellaneous Tasks

- Official release binary are cross-compiled from Ubuntu.
- Migrated issue tracker from GitHub to Codeberg.

## [26.1.3.0] - 2026-01-25

### 🐛 Bug Fixes

- tip: better handling when composition is terminated by Super+Space
- tip: fix incorrect ProgramFiles(x86) fallback path

## [26.1.2.0] - 2026-01-12

### 🐛 Bug Fixes

- editor: fixes `unexpected argument '-k' found` error when import files
- tip: only consider Shift key for upper/lower case conversion

## [26.1.1.0] - 2026-01-10

### 🚀 Features

- Install shortcuts to startup menu.
- Support exporting preferences to a TOML file.
- Support import / export user dictionary as CSV file.
- Support automatically checking for new updates. Update channel can
  be configured from preferences.
- Ctrl + Numpad numbers can be used as Ctrl + Num key to save user phrases.
- Install alt.dat (alternative sound) dictionary.
- Support Shift key long-press sensitivity setting.
- Show current page number next to the candidate window.
- Enable left/right arrow key for page navigation when using single column layout.
- Support sorting candidates by frequency.
- Support import PIME personal dictionary from chewing editor.
- Limited support for customize keybindings.
- Support keybinding for toggling between the Hsu and Standard keyboard layout.
- Single word phrases are no longer normalized to zero, improving conversion accuracy.
- Phrase auto learning will now also learn phrases containing stop words.

### 🐛 Bug Fixes

- Add missing bopomofo mapping to the GinYieh layout
- Correct IBM layout mapping
- Space key is available as a shortcut key when not in composing mode
- Shift-triggered mode switch threshold is lowered to 200 miliseconds
- Auto shift cursor after candidate selection now moves the cursor to the
  next phrase instead of the next word.
- Correctly detect application focus change and resync Caps Lock state
- Caps Lock key now triggers mode change even when other keys were held at
  the same time. (#440)
- Correctly scale candidate window when main display is HiDPI
- Input modes are remembered across focus change.
- Fixed Numpad numbers sometimes can't be used to select candidates.
- Fixed a bug when switching from Chinese to English mode, the input state
  could be stuck in entering bopomofo.
- Workaround some applications that use WPF and send 0 scan_code (e.g. Fork).
- Fixed the frequency estimation function used by phrase learning to really
  take last used time into consideration. Also assign higher frequency to
  newly learned phrases.
- Auto reload when configurations are changed.

### 🚜 Refactor

- (tsf) Only use async edit sessions.
- (gfx) Use WARP renderer and cache the D3DDevice to speed up candidate window
  creation ([#420](https://github.com/chewing/windows-chewing-tsf/issues/420))
- (dict) Dictionary are built directly from the libchewing-data repository
- (prefs) Rewrite Preferences using tauri framework.
- (editor) Rewrite Editor using tauri framework.

### ⚙️ Miscellaneous Tasks

- build: enable bundled sqlite library

## [25.8.1.0] - 2025-07-31

### 🚀 Features

- (prefs) Add slint UI skeleton
- (prefs) Move dialog UI into the same window
- (prefs) Add bopomofo keyboard widget
- (prefs) Implement basic dict editor
- (prefs) Better error handling
- (prefs) Add about page for editor
- (prefs) Implement new config app
- (prefs) Add about page for config window
- (prefs) Use assets and version string from globals
- (prefs) Replace ChewingPreferences with chewing-preferences-rs
- Make tsfreg uninstall more robust against failures
- Add help url to menu
- Use zhconv crate for Simplified Chinese conversion
- Enable user-mode minidump in test build
- Enable ChewingTIP by default
- Log to files
- Use chewing::path module to get user data path
- Make autolearn configurable
- Make phrase-choice-rearward configurable
- Add Ctrl+F12 shortcut key for toggle Simplified Chinese conversion
- Make font configurable
- Make font color configurable
- Implement UILess mode
- Allow configuring background color
- Make notification configurable
- Show file path in editor window
- Display localized font names in preferences
- Show Simplified Chinese mode icon
- Enable using Shift for easy symbol input
- Support sorting and filtering in dictionary editor ([#367](https://github.com/chewing/windows-chewing-tsf/issues/367))
- Support sorting and filtering in dictionary editor
- Only toggle lang mode when short press Shift
- Allow enable/disable fullwidth toggle key
- Add menu item to toggle fullwidth mode
- Add apply button to preferences
- Support easy symbol input with Shift+Ctrl combo
- Support semi-transparent candidate window by setting color in RRGGBBAA format

### 🐛 Bug Fixes

- Allow NSIS uninstall custom action to fail
- Find configs using runtime env
- Check chewing_new error
- Only use key state for modifier keys
- Load correct mode icon after reactivation
- Always use 64-bit program files path
- Ensure sub-pixel sampling works well with fractional scale
- Always initialize windbg logger
- Detect user dir even with MIC
- Bring back keyboard openclose monitor
- Skip focus event during key down
- Set composition string and cursor in the same edit session
- Use GetDpiForMonitor to detect monitor DPI
- Ensure to resize empty candidate window correctly
- (editor) Reload dict when start editing
- Load config after activation
- Better handling of capslock state
- Allow invalid HWND for UILess console
- Use near black icon to avoid it becomes transparent
- Use GDI to enumerate localized font names correctly
- Open registry with read-only option
- Fallback to default config if load from registry failed
- Get DWrite font names from GDI font names
- Refresh systray icon if config changes
- Set DEFAULT_CHARSET when querying GDI fonts
- Normalize key code to lowercase by default ([#362](https://github.com/chewing/windows-chewing-tsf/issues/362))
- Add missing 大千 26 鍵 in preference
- Always load inputmode lang bar button ([#370](https://github.com/chewing/windows-chewing-tsf/issues/370))
- Correctly handle shift space toggle fullshape mode
- Correctly handle all Simplified Chinese conversion condition
- Ignore keys with ctrl or alt modifiers
- Always show user phrase notification
- Preserve precision when converting window coordinates
- Scale font size with DPI
- Retrieve DPI after window is moved to right position
- Grant app container access to registry
- Raise font_size limit to 256
- Menubar is no longer semi-transparent
- Fix open popup menu from the start menu
- Make config launcher compatiable with sandboxed applications
- Use correct method to calculate scaling factor for notification window
- Sort localized font names first correctly
- Compatible with pre-2023 Delphi created application
- Correctly parse 000000FF to RRGGBBAA

### 🚜 Refactor

- Remove almost empty source files
- Move Utils.cpp to ChewingTextService
- Remove unused virtual methods
- Remove unused TSF interfaces
- Move body of empty virtual methods to header
- Xtask use jiff without default features to cut deps
- Compile chewing_tip.dll directly using cargo
- Simplify unused compartment code
- Delete unused ChewingTextService.def
- Delete unused chewing_tip/CMakeLists.txt
- Move lang bar button to rust
- Set default log level to info
- Remove unused methods
- Remove more unused code
- Avoid cyclical reference between buttons and text service
- Simplify lang bar buttons handling
- Remove unused or unnecessary compartment code
- Oxidize TextService
- Reduce COM interfaes and unsafe methods
- Handle context owner interrupted composition
- Simplify KeyEvent interface
- Fix menu memory leak
- Reduce unwraps to avoid panic
- Fix conversion to Simplified Chinese
- Fix menu reuse
- End composition when losing focus
- Use windows-registry crate to read registry
- (prefs) Use windows-registry crate to read registry
- Always apply configs after activation
- Better HiDPI handling
- Better error logging
- Clippy warnings
- Add menubar to preferences and reuse about dialog
- Move editor about tab to about window
- Rewrite candidate window drawing routine
- Adjust candidate window client area size
- Move UIElement handling into CandidateList
- Reimplement notification window
- Clarify notification config string
- Try to improve dark mode detection
- Bound candidate window to screen boundry
- Fix clippy warnings
- Update label for frequency in editor
- Set default-font-family for all slint window

### 📚 Documentation

- Remove unused build scripts and references
- Add comment to explain why never inline color_uf

### 🎨 Styling

- (prefs) Remove default font setting

### ⚙️ Miscellaneous Tasks

- Use sqlite from vcpkg
- Rebuild if cpp files change
- Use rust-lld by default
- (deps) Bump actions/checkout in the github-actions group
- Install stable rust toolchain
- Attach debug script to nightly release
- Update nightly release wording
- Clean-up unused files
- Move rc files to a subdirectory
- Fix version.rc include path
- Update WixToolset to v6
- (deps) Bump crossbeam-channel from 0.5.14 to 0.5.15
- Cross-compile in linux container
- Mark workspace as safe directory
- Use libchewing from git
- Use xtask to drive build and package
- Fix nightly code signing
- Allow nightly workflow to update releases
- Run cargo fmt
- (deps) Bump signpath/github-action-submit-signing-request
- Build nightly with release profile
- Attach ChewingPreferences.exe to nightly build
- Download Installer Artifact in nightly workflow
- Extract chewing-editor as separate executable
- Add cache
- Adjust how we draft nightly release
- Fix cross-build cache
- Adjust nightly release name
- Sign nightly releases with release signing key
- Remove env_logger to reduce binary size
- Switch back to released chewing-rs
- Do not build libchewing-data with released chewing-cli
- Do not build libchewing-data with released chewing-cli

### Icon

- Redesign systray icons

## [24.10.1] - 2024-12-22

### 🚀 Features

- Show chi/eng mode toast after toggle capslock
- Add version number to dialog title
- Listen to registry change event

### 🐛 Bug Fixes

- Remove init code from DllMain and static link libchewing
- Setting CHEWING_USER_PATH
- Correctly provide display attribute
- End composition and hide windows on blur
- Attempt to fix incorrect light theme detection

### 🚜 Refactor

- Remove debug log
- Remove debug log from display attribute provider

### 🎨 Styling

- Update icon

### ⚙️ Miscellaneous Tasks

- Update nightly build description in nightly.yml
- Automatically generate version info
- Trigger version info generation in PR context
- Fix cargo xtask command argument
- Log generated version info
- Only generate build revision in nightly mode
- Simplify version number scheme
- Use github_run_number
- Use different version for PR and nightly
- Fix version mentioned in nightly title

## [24.10] - 2024-12-15

### 🚀 Features

- Change icon based on system theme

### 🚜 Refactor

- Convert .rc file to UTF-8 encoding

### 🎨 Styling

- Update application icon

### ⚙️ Miscellaneous Tasks

- Do not link with libcmtd
- Call vcdevcmd.bat before build

## [24.10-rc.1] - 2024-11-09

### 'fix

- Copy static data files to installer'

### 🚀 Features

- Build MSI installer with WiX
- Register COM Server and TSF from MSI
- Uninstall NSIS installation from MSI
- Register dll as icon (not working)
- (msi) Correctly quote icon path
- (msi) Use ITfInputProcessorProfileMgr to register our TS
- (msi) Allow upgrade and downgrades
- (msi) [**breaking**] Remove nsis installer
- (prefs) Enable new keyboard layouts
- Use chewing_ack
- Support config conv engine
- Use 9-patch bitmap to draw candidate window
- Show chi/eng mode toast after manual toggle

### 🐛 Bug Fixes

- Macro expansion
- Rednering on hidpi device
- Reset composition buffer after toggle chi/eng mode
- Shift key handling
- Only use GetSysColor color index

### 🚜 Refactor

- (msi) Use high compression level
- (libime) Decouple Window and Dialog
- (pref) Decouple with libIME
- Delete unused chewingwrapper
- Draw candidate window with Direct2D
- Draw message window with Direct2D
- Validate client region after drawing
- Remove special immersive mode CandidateWindow
- Use winrt::com_ptr and VersionHelper
- Reimplement MessageWindow in rust
- Hide unused CandidateWindow public methods
- Implement CandidateWindow in rust
- Draw message window background using bitmap
- Cleanup font handling
- Add missing asset
- Simplify candidate window size calculation
- Remove unused DLL registration code (moved to tsfreg)

### 📚 Documentation

- Refresh and add code signing policy info
- Introduce CHANGELOG.md

### ⚙️ Miscellaneous Tasks

- Update dependencies
- Add github actions ci.yaml
- Fix build with Ninja
- Add nightly build workflow
- Introduce dependabot version updates
- Specify LANGUAGES in build script
- Use CMake variable to set MSVC runtime library
- Use CMake variable for enabling LTCG
- Drop redundant macro define
- Drop compiler flag override files
- Reorder override flag
- Remove redundant compile defines
- Specify source code encoding as UTF-8
- Set LANGUAGES property properly
- Add msbuild to path
- Remove libIME as submodule
- Merge libIME back as subdirectory
- Bump libchewing to 0.9.0-rc.3
- Remove cmake minimum version for libIME
- (libime) Remove UNICODE defines
- (libime) Move files only used by preferences
- Bump libchewing to 0.9.0
- Update signpath action to 1.0
- Simplify cmake files
- Use c++17
- Merge rustlib and libime2
- Fix release workflow
- Bump version to 24.10.258.0
- Bump libchewing to v0.9.0
- Use vcpkg for dependencies
- Update dependencies
- Fix tsfreg artifact location
- Update gitignore
- Remove unused ImeEngine files
- Add git-cliff config file

### README

- Initialize all submodules after cloning

### Refactor

- Add PIME::LangBarButton and move language button handling out of PIME::Client.

### Nsis

- Revise license page instructions
- Compress data in one block
- Declare the installer is DPI-aware
- Remove unused strings
- Use default branding text
- Bundle `chewing-cli.exe`
