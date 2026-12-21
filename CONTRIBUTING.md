# Contributing to Bevel95

Thank you for wanting to help. Bevel95 aims to be a *working*, stable taskbar first and complete
second, and to be exact to the pixel. These notes say how the project is put together and what a
change needs before it can go in. Open an issue to talk about a larger change before you start.

## The layers, and what may go where

The Cargo workspace's crates are its layers:

- `core/` (`bevel-core`): the looks, layout, painting into a picture at 1x, state machines, text
  from glyph atlases, the games' and the Calculator's rules. `#![forbid(unsafe_code)]`, **no
  Windows types**, and no dependency except `art/`. Everything here is tested without a window.
- `art/` (`bevel-art`): **the only place for pictures, sounds, logos and screen fonts taken from
  Windows**, as data and nothing else (they are Microsoft's, not covered by Bevel95's licence:
  [README.md](README.md#license)). A test (`art/tests/one_place.rs`) fails when such material
  appears anywhere else.
- `platform/winkit/` (`bevel-winkit`): the Windows side every program shares (fonts, the window
  host for forms, menus, the log).
- `platform/win/` (`bevel95`, the taskbar's program) and `programs/<name>/` (one program each):
  the Windows glue. **All `unsafe` code lives in `platform/` and `programs/`**, each block with a
  `// SAFETY:` comment.

The only runtime dependency is `windows-sys`, pinned with `=`. **Do not add a dependency without
discussing it in an issue first**; dev-dependencies for tests are easier to agree on. Never guess
a `windows-sys` item: check that it exists in that version's source.

Things Bevel95 never does: inject code into other programs, hook or patch Explorer, replace the
shell, call `SetSysColors`, or write to the registry beyond its Run entry and its line in the list
of installed apps. There is no code signing.

## Each look stays pure

Bevel95 has five looks: Windows 95, 98 and 2000, and the Windows XP and Windows 7 styles of the
taskbar and Start menu (XP also has its desktop and folder windows). Each keeps its own pictures
and behaviour. Never mix one Windows'
pictures or behaviour into another's look. Where a Windows had nothing for a thing, use what that
Windows did have (its own controls, its own icons), not something borrowed from another.

### Keep the artwork Windows chose for that view

First identify the picture the reference system used in that exact place, view, state and
size setting at 100%. Keep that design when the person changes Bevel95's scale. Windows
often drew a different silhouette, angle, crop or object for each size of the same icon.
A 16 px list row at 200% and a 32 px taskbar button at 100% can need different drawings
even though both appear 32 pixels wide.

- In a large-icon view, use the large design that Windows actually showed. Keep an original
  with enough detail for the target size. Check that a higher-resolution resource depicts
  the same design before using it.
- If the source is too small, reconstruct its shapes and lighting or carefully restore it.
  Keep the 100% original for Original Pixels. Check the result at display size, at the largest
  scale and reduced beside the reference. Record the capture, the variant and any guesses.
- Apply this to every theme and every picture, including controls, cursors and status symbols.
  Pictures supplied by the person's files or programs are separate from the stock artwork.

## What pixel-exact means here, and how it is checked

Original Pixels draws at 1x and uses nearest neighbour at whole sizes. Looks that offer
Upscaled can lay their masters and letters at the final size. Classic text comes from letters stored as pixels
(`art/assets/fonts/*.glyphs`): what GDI draws at 96 DPI without antialiasing (MS Sans Serif 8pt
for 95 and 98, Tahoma 8pt for 2000). No program asks Windows for a font to draw its windows.

- **Golden pictures** (`core/tests/golden/*.png`) are fixed states drawn at 1x and compared pixel
  for pixel by `cargo test`. When one differs, the test writes `<name>.actual.png` and
  `<name>.diff.png` beside it. Regenerate them (`cargo regen-golden`) only for an intended change
  of the look, and say why in the pull request.
- **Font fixtures** (`core/tests/fixtures/*.font`) hold the Windows fonts as text, so the core's
  tests need no Windows; Windows-only tests check them against the fonts GDI draws on the
  maintainers' PC (ignored elsewhere: another PC's fonts may differ).
- **The comparison against real Windows** (`cargo compare-refs`) draws the same states as
  captures of real Windows 95, 98 and 2000 and compares them pixel for pixel. Most of those
  captures come from the maintainers' own virtual PCs and are **not public**, so a contributor
  cannot run it in full. Without them, `cargo test --workspace` checks everything else. Point
  `BEVEL95_PRIVATE` at a folder laid out like the maintainers' (captures in its
  `reference/refs`) if you have your own captures.
- **A measured value needs its source named**: which Windows, which capture or which program
  file it was read from, in the code's comment and in `docs/theme-spec.md`. A guessed value is
  marked as provisional.

## Rules for the code

- Rust stable with MSVC, a statically linked C runtime (`.cargo/config.toml`), and
  `windows_subsystem = "windows"` for every program.
- A size between whole numbers (quarter steps) is the person's own choice, drawn the way they chose
  (`scaling`), and is not pixel-exact. Every program is per-monitor-v2 DPI aware.
- Do not add a call that asks Windows for a font to draw a window: a start must not be able to fail
  there. `cargo regen-letters` makes the stored letters again, only for an intended change.
- Log the Win32 calls that can fail silently (`%LOCALAPPDATA%\Bevel95\bevel95.log`), but never text
  from outside Bevel95 (window titles, file names, tooltips): a test guards it.
- Windows' taskbar must always come back: do not weaken the watcher (`restore-taskbar.exe`), the
  panic hook or `--restore`.
- Tracked files use LF line endings, except README.md (CRLF).
- Live tests must not take the person's mouse or keyboard for repetitions, and must not close or
  change the person's own windows and files: use test windows and scratch folders.

## Trying a change

```
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Both must be clean. To use your build every day, `powershell -NoProfile -ExecutionPolicy Bypass
-File tools\install.ps1` builds the release programs and installs them into
`%LOCALAPPDATA%\Bevel95` with the two desktop shortcuts, restarting a running Bevel95.
`cargo selftest` starts the real taskbar and checks that Windows' taskbar always comes back (it
hides Windows' taskbar for a few seconds).

Please keep the style of the code around your change. `cargo fmt` would reflow many existing
files: run rustfmt only on new files. A change that the person using Bevel95 can see also updates
the docs (`docs/theme-spec.md` for measured values) and says why in the code's comments.

## Your contribution's licence

By sending a contribution you agree that it is given under the project's licence, the GNU General
Public License version 3 or later ([LICENSE](LICENSE)). Do not send pictures, sounds or text
taken from Windows or other people's work outside `art/`, and only with their source named.
