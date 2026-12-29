# Changes

What is under a version here becomes the text of its release, and what the program shows before it updates. So it is written for
those who use Smooth: what they will notice, in plain words.

## 1.0.7

### New & Improved

- **Single merged full-bar mode:** Added a *Single merged bar* toggle under *Settings → Bar* that merges all islands into one continuous full-width glass bar with subtle vertical dividers (system metrics on the left, Start + dynamic Pill + Apps centered, and Tray + Status + AI on the right). In merged bar mode, islands stay cleanly locked in place (no accidental dragging) and panels float smoothly above the bar.
- **Contour-hugging three-dot drag handles:** Refined the hover three-dot drag tab to adapt its width and curve to each pill's actual shape and corner radius — circular and narrow pills (such as the 40×40 AI usage ring) now get a compact, flush-fitting cap that hugs the circle's rim with zero overhanging edges.
- **Reliable sleep/idle recovery & automatic startup:**
  - Hardened graphics and compositor recovery across Modern Standby, display sleep/wake, session unlock, and DWM resets (unconditional device recovery, automatic compositor rebuild if DWM resets, and active display checks on screen wake).
  - Improved the crash recovery watchdog to reliably relaunch Smoother UI after any unexpected termination while keeping intentional quits and Windows shutdown/sign-out clean.
  - Enabled *Start with Windows* by default (`start_with_windows = true`) and automatically synced the Windows Startup entry to the currently running executable whenever you launch a newer version (still fully toggleable in *Settings → General*).

## 1.0.6

### Fixed & Improved

- **Auto-hide & full-screen app backdrop fix:** Fixed a Windows work-area bug where an orphaned 58 px AppBar strip prevented maximized apps (VS Code, Chrome, etc.) from extending to the bottom edge — exposing the desktop wallpaper behind the bubbles and stopping *Hide by itself → When in the way* from triggering. Smoother UI now automatically releases stale screen-edge work-area reservations whenever auto-hide is enabled (or *Keep space for the bar* is off) and immediately detects maximized windows on each monitor, so apps fill 100% of the screen behind the glass and bubbles smoothly animate away and back over the active app.
- **Screenshot popup Copy button:** Added a **Copy** icon button as the first (leftmost) action in the screenshot preview popup (`Copy | Draw on it | Show in folder | Keep | Delete`), complete with tooltips.
- **Cleaner, user-friendly Appearance settings:** Added 4 one-click **Quick looks** presets (*Liquid Glass*, *Crystal*, *Frosted*, *Matte*), consolidated glass fine-tuning (*Opacity*, *Vibrancy*, *Edge glow*, *Roundness*, *Shadow*) into one compact card, and unified the **Custom RGB** mixer with live colour preview, inline hex box, and one-click screen **Pick** eyedropper.
- **Default weather units set to Fahrenheit (`°F`).**

## 1.0.5

### New & Improved

- **Windows 11 Start button integrated into the dynamic Pill:** Permanently moved the Windows 11 Start button from the Apps island onto the left side of the main dynamic Pill (with a subtle glass divider), right beside the greeting, media player, timer, and notifications. Clicking the Windows logo toggles the Start menu (right-click opens Power), while the Apps bubble is now dedicated cleanly to your app icons.

## 1.0.4

### Fixed & Improved

- **Dedicated per-island merged drag tabs (zero wrong-bubble sticking):** Each island now owns its own permanently attached drag tab inside its own glass visual instead of reparenting a shared visual across bubbles. Moving between islands cleanly retracts the previous bubble's tab and grows the new bubble's tab in sync.
- **Continuous rimless top outline:** Refined the concave liquid-glass drag tab (`42px` compact width so it fits even narrow bubbles like AI rings) with tangential rim fillets and an inward-dissolving glass skirt that hides the horizontal top border across the neck so the tab and bubble read as one continuous surface.

## 1.0.3

### Fixed & Improved

- **Live Antigravity (Gemini) account quota sync:** Syncs directly with your signed-in Antigravity account via the official `agy usage --json` CLI (cached every 3 minutes) to show your exact live **Gemini 5-hour session** and **weekly** remaining quotas and reset times, plus Claude & GPT model group limits in the expanded AI limits panel.
- **Seamless merged three-dot drag tab with zero drag lag:** Replaced the separate floating pill with a concave-shouldered liquid-glass tab painted directly onto the bubble's rim and bound to the island's compositor properties via a GPU `ExpressionAnimation`. It now rises cleanly out of the bubble on hover, moves locked 1:1 with the bubble while dragging (zero delay), and retracts smoothly back into the bubble when the pointer leaves.
- **Reduced Windows Defender ML false-positive triggers (`Bearfoos.A!ml`):** Removed `TerminateProcess` from the single-instance startup handover (now 100% cooperative Win32 message IPC) and switched the release profile from single-unit LTO packing to standard multi-unit `opt-level = 2` codegen.
- **Always stay open on unexpected crash:** Enabled automatic crash relaunch (`auto_restart = true`) by default in the taskbar recovery watchdog (with a 15s crash-loop guard; intentional quits and `--quit` never restart).

## 1.0.2

### New & Improved

- **Automatic single-instance replacement on launch:** Whenever you launch a new Smoother UI `.exe` (or `--try`), it now automatically signals and clears any already-running Smooth or Smoother UI instance, waits cleanly for its hooks and overlays to shut down, and takes over seamlessly so only the new version runs — never doubling up.
- **Clean startup migration:** Toggling *Start with Windows* also removes any legacy upstream `Smooth` startup entry so older versions do not launch alongside Smoother UI on sign-in.

## 1.0.1

### New & Improved

- **Smooth auto-hide closing animation:** When a window covers the bar or the cursor leaves, bubbles now slide away smoothly in a staggered bubbly wave with a soft ease-in fade instead of vanishing abruptly.
- **Hover three-dot drag handle on every island:** Hovering any island (including Apps, Pill, Status, AI limits, Disk, Memory, and any future islands) reveals a sleek centered three-dot grip sliver (`• • •`) at the top edge. Grab and drag the handle to reorder any bubble while keeping app icons inside the Apps island individually draggable.
- **Rebranded to Smoother UI** across the UI, binary (`smoother-ui.exe`), release artifacts (`SmootherUI-v1.0.1-x64.exe` / `SmootherUI-v1.0.1-arm64.exe`), and Windows metadata (retaining full upstream credit to `fursonek/smooth`).
- **Windows 11 Start Logo:** Replaced the four-drop Start button icon with the crisp four-pane Windows 11 logo.
- **Antigravity (Gemini) AI Usage Limits:** Added Antigravity / Gemini usage limit tracking in *Settings → AI limits* and on the AI limits island alongside T3 Code, Claude Code, and Codex (100% local read-only with configurable daily Gemini budget and explicit quota JSON support).
- **Expanded Appearance & Liquid/Crystal Glass Customization:**
  - Added **Liquid** and **Crystal** glass surface finishes alongside Frosted, Wallpaper, and Solid.
  - Added **Tint opacity** (`10%–95%`), **Vibrancy**, **Glass rim**, **Corner roundness**, and **Shadow depth** sliders.
  - Added **Glass tint colour** presets and custom `#rrggbb` tint hex input.
  - Added expanded **Accent** palette, live **RGB colour mixer** sliders (Red / Green / Blue), custom `#rrggbb` accent hex input, one-click screen **Eyedropper**, and **Reset appearance**.

## 1.0.0-custom.1

### Security & Compatibility

- Replaced the hidden `cmd.exe` self-deletion uninstall pattern with documented `MoveFileExW` cleanup.
- Simplified the taskbar recovery watchdog to a direct process with explicit clean-exit IPC and opt-in crash restart (off by default).
- Ensured all hooks (`WH_KEYBOARD_LL`, `WH_MOUSE_LL`, `SetWinEventHook`, clipboard listener) unhook cleanly on exit and panic, and only register clipboard monitoring when enabled.
- Made all background network features (update checks, weather, GitHub activity, calendars, and remote AI limit URLs) opt-in under Settings → Privacy and Settings → Weather and accounts.
- Fixed an ARM64 calling convention crash (`PowerSetActiveOverlayScheme`) so power mode switching works natively on Windows 11 ARM64 (Snapdragon) and x64.
- Updated release profile (`opt-level = 3`, `lto = "thin"`, unstripped) and embedded full Windows `VERSIONINFO` metadata.

### Releases & Auto-Updater

- Repointed the self-updater to `Richman10k/smoother-windows-UI` via a single `UPDATE_REPO` constant, with SemVer `-custom.N` version support and SHA-256 verification (`digest` and `SHA256SUMS.txt`).
- Added automated dual-architecture (Windows x64 + Windows ARM64) GitHub Releases and local `build-release.ps1` script.

## 0.5.0

### New

- Icons of programs in the background can be pinned to the bar. Choose "Pin icons" in quick settings, or go to Settings → Bar → Tray
  icons.
- With a bar on every screen, each can show only the apps that have a window there. It is "Open apps" under Settings → Bar.
- Panels can float beside the bar, so nothing on it moves when they open. Turn on "Floating panels" under Settings → Bar.
- The preview of a player has buttons for previous, pause and next, and they reach that player and no other.
- The volume of each app is one click away: the arrow next to the volume in quick settings.
- The size of the app icons on the bar can be chosen, from 16 to 32 pixels.
- A middle click can close an app instead of opening a new window. There is a switch for it under Settings → Bar.
- The disk island can show how busy the disk is instead of the free space.
- The accent can be the one of Windows. That also follows programs with moving wallpapers when they set it.
- The brightness of a screen that shows HDR can be changed.

### Better

- Search finds files on all disks when Windows is set to index them.
- New programs show up in Start within seconds, and uninstalled ones leave it.
- A click on a notification opens what it is about when the program says where that is.
- The bar steps aside for more games, not only those from Steam.
- Another tab or another page of the settings changes only what is new, and the rest no longer blinks. Changing a colour or a size no
  longer takes you back to the top of the page.
- Icons in the notification area are sharp.
- A picture of the wallpaper stands in for the glass on Windows 10, and the icons there are no longer empty boxes. Smooth is still made
  for Windows 11.

### Fixed

- SourceTree and other programs that show their progress on the taskbar no longer crash at their start.
- Menus of icons in the background stay open, and the bar no longer covers their last entries.
- Pinned profiles of Chrome and Brave have their own icon, open, and keep their windows to themselves.
- The bar comes back over maximized windows that draw their own title bar.
- Programs that dim the screen or draw on it no longer make the bar go away.
- Alt+Tab goes to the previous window even when the pointer lies over another one.
- Turning off the bar on other screens no longer crashes Smooth when the settings are open on one of them.
- A laptop beside a bigger screen has its brightness back, and a screen that cannot be dimmed no longer dims another one.
- Events made in other time zones show at the right time. Events on weekdays stay away from the weekend, and those that give their length
  have one.
- "timer 1.5h" runs for an hour and a half, not for fifteen hours.
- A screenshot flies into the pill once, not twice.
- The preview of a colour stays in sight while you pick it.

Most of this was made by people who joined in since the last version. Thank you @yanexx01, @W4L0KI, @marotherwise, @ardakrt, @till-tus,
@AetherLapse, @usopp-sama, @VitorAf0nso, @desmonub, @juminai, @MihCWats, @samu-el, @Kukzze, @yrCodem, @uqruu8, @arex6240,
@Jnyananjan, @dlndaii, @n3vzery, @electr0x0 and everyone who wrote down what went wrong!

## 0.4.1

### Fixed

- Maximized windows end where the bar begins. The space for the bar was not kept before, so it covered their edge.
- Pinned programs like Steam and Proton VPN have their icon back, and open with a click.
- Icons of programs in the background stay in the list. Some of them, Proton VPN for one, were gone after a moment.
- Windows of programs that run as administrator come back when you click them on the bar.
- Pins keep the order they have on the Windows taskbar, also when some of the programs are open already.
- Smooth no longer closes right after its start on some versions of Windows when there are a few notifications.
- The bar no longer waits for the Windows taskbar to answer. That could make it hang, most of all on older versions of Windows 11.
- Events that repeat every month show all their dates, and "the second Tuesday" or "the last working day" are understood.

### Better

- Win+B goes to the icons of programs in the background. The arrow keys move between them, and Shift+F10 or the menu key opens their
  menu.

Most of this comes from people who found the cause or sent the fix. Thank you @sakazux, @sh-ayu, @pyrosensei, @pabloescobar-reborn,
@sivasaiboggu and @MortezaFp!

## 0.4.0

### New

- Win+V opens what you copied: texts, links, colours, files, and pictures large enough to see. Type to search, and Enter puts it
  right where you were typing. What you need often can be kept for good.
- A screenshot flies into the pill and waits there for a few seconds. Drag it into a chat or a folder, or point at it for a closer
  look and draw on it. It goes away by itself and stays in the list. If you would rather not see it, there is a switch under
  *Settings → Notifications*.
- Everything in the list can be dragged out into any program.

### Better

- The bar no longer comes out over a game or a video in full screen when the pointer gets to the edge of the screen.

## 0.3.1

### Better

- A program started from Start, from search or from the bar has the keyboard at once. Before, you often had to click into it first,
  most of all with browsers.

## 0.3.0

### New

- The menu of an app in Start and in search opens the location of its file, and uninstalls it after a question. Apps from the Store
  also have a way to their settings there.
- The menu of an app on the bar opens the location of its file too.

### Better

- Menus over a panel are frosted, so that the text under them no longer shines through.

## 0.2.0

The first version to download, and the first that can replace itself with the next one.

### New

- Smooth looks for new versions. The pill says when there is one, a click shows what is new, and one more click brings it. If the
  new version does not start, the old one takes its place again.
- Windows can be moved by dragging their preview out of the bar, also to another screen.
- The agents of T3 Code can speak up in the pill when they need an answer. It is off until you switch it on under Notifications.
- Apps found by searching can be pinned to Start.

### Better

- Alt+Tab lays windows out wider than tall, so two or three of them are next to each other.
- A bar that hides comes back faster, and spreads out from where the pointer is.
- AI limits take less room: small rings on the bar, everything else after a click.
