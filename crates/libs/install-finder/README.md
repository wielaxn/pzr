# pz-install-finder

Finds the player's own Steam copy of Project Zomboid by reading Steam's files, checks it against one known build, and makes the check cheap on every later start. It is read only and it never touches the network. It is written to be useful on its own, outside this project.

The behaviour is specified in `spec/mods/pzr-layout.md`, section 6 (rules PM6.1 to PM6.10), section 6.1 for Wine and Proton (PM6.11 to PM6.26) and section 10 for the verdict words. Ledger rows: `mods.pzr.install.001`, and for Wine `mods.pzr.install.wine.001`, `.wine.002` and `mods.pzr.install.paths.001`. This file describes the crate as it is today.

## What it does

Given a machine, the finder answers four questions.

1. **Where does Steam live?** It lists the places Steam keeps its files on the current operating system, keeps the ones that exist, and counts a link and its target once.
2. **Where are the game libraries?** It reads `steamapps/libraryfolders.vdf` of each Steam folder, in both file layouts Steam has used, and tries the library that lists the game first.
3. **Which folder is the game in?** It reads the game's app record (`steamapps/appmanifest_108600.acf`) for the install folder name, build id, beta branch and update state, and checks that the folder named there holds the game's jar and its `media` folder.
4. **Is it the build we know?** It compares the copy against the pinned build and a table of known builds, and gives one verdict with the facts behind it.

Under Wine or Proton the same four questions are answered about the host's Linux Steam (next section). The crate also turns a folder text the player typed into both spellings of the path.

It also handles a folder the player points at by hand (for a store Steam does not know, or a moved folder), and it re-checks a remembered install at every start without hashing anything unless something changed.

## What it promises

These are rules of the crate, not intentions. The last one is enforced by a test.

- **Read only.** It never writes, renames, copies or deletes a file, and never creates a folder.
- **It starts nothing.** It never launches Steam or any program, never uses a `steam://` address, and never runs a start script of the game.
- **Nothing leaves the machine.** It makes no network call and downloads nothing. It uses no Steam web address and sends no account, machine or path information anywhere.
- **No ownership check.** The result is a compatibility check of a Steam-installed copy of a known build. It is not proof of purchase, and it says so (PM6.10). Other stores are not detected; the player points at the folder by hand.
- **A mismatch warns and does not block.** An unknown or unsupported build is a verdict with notes in plain words. The finder never blocks anything (PM6.8); whether to go on is the caller's decision.
- **It reads little.** The app record is a few kilobytes, and the jar is hashed only when no earlier answer can be trusted.
- **Enforced:** the test `the_source_never_launches_steam_starts_a_program_or_writes_a_file` reads every source file of the crate and fails if one contains `steam://`, `applaunch`, a process start, or a call that writes, renames, copies or removes a file.

- **Under Wine the reads are listed** (PM6.11): the two host files `/proc/self/status` and `/etc/passwd` through the drive `Z:`, Steam's own folders, the environment variables, and three lookups of Wine's own exports (below). A test checks that these two are the only host files named in the source. No program is started, nothing is written.

The crate holds no game material. The only game facts in it are public identifiers of one build (the Steam app id, the build id, the jar's size and SHA-256), which are written into the binary at build time from `research-lock.json`.

## How a check decides

The checks run in order of cost and stop at the first that decides (PM6.5).

1. The folder holds the game's jar and a `media` folder, else the verdict is `missing` with what is absent.
2. Steam's build id is the pinned one and the jar has the pinned size: `pinned`, with no hash taken.
3. Otherwise one SHA-256 of the jar, or a stored one when the jar's size and modification time are unchanged.
4. With a Steam record, the build id is the authority and is looked up in the table. A jar equal to the pinned one under another build id is not `pinned`; it gets a note that other files changed.
5. With no record (a folder chosen by hand), the jar's hash is looked up instead.

Verdicts: `pinned`, `supported`, `partly`, `unsupported`, `unknown`, `missing`, and `deferred`. `deferred` means Steam is updating or repairing the game right now (`StateFlags` other than 4). It is a state of the moment, not a failure, and it is never written down.

Notes explain a verdict: no jar, no `media`, jar unreadable, jar is the pinned one under another build id, found by hand.

## Where it looks

| System | Steam folder candidates, in order |
|---|---|
| Windows | `HKCU\Software\Valve\Steam` `SteamPath`, then `HKLM\SOFTWARE\WOW6432Node\Valve\Steam` `InstallPath` (both read only), then `C:\Program Files (x86)\Steam` |
| Linux | `~/.local/share/Steam`, `~/.steam/steam`, `~/.steam/root`, the Flatpak folder `~/.var/app/com.valvesoftware.Steam/.local/share/Steam`, the Snap folder `~/snap/steam/common/.local/share/Steam` |
| macOS | `~/Library/Application Support/Steam` |
| Windows build under Wine | the host's Linux row through `Z:`, with the home read from the host (never guessed): `~/.local/share/Steam`, `~/.steam/steam`, `~/.steam/root`, the Flatpak and Snap folders, written `Z:\home\alice\...`. No registry, no `C:\Program Files (x86)\Steam`, no Windows profile |
| Windows build under Proton | the same, with `STEAM_COMPAT_CLIENT_INSTALL_PATH` (Steam's own statement of its root) first |

On Linux the game's own folder is nested one level down (`steamapps/common/<installdir>/projectzomboid`); the finder checks both the named folder and that nested one.

The Flatpak and Snap places are not yet confirmed on a real machine (open question `pzr.mods.paths.001`; as Wine sees them, `pzr.mods.winehost.004`). Libraries are found through `libraryfolders.vdf`, so a game on another drive is found; under Wine a Linux library path of that file is read through `Z:`.

## Under Wine and Proton

The Windows build can run in a Wine prefix, alone or inside Proton. The Steam that matters is then the host's Linux Steam, which the program sees as the drive `Z:`.

- **Detection.** The program is under Wine when the loaded `ntdll.dll` exports `wine_get_version` (only looked up, never called); under Proton when `STEAM_COMPAT_DATA_PATH` is also set and not empty. The Linux and macOS builds are never under Wine, whatever the variables say. The result is `Environment::wine` (`WineCase::None`, `Wine`, `Proton`), with the prefix (`WINEPREFIX`), the Proton variables and the host user.
- **The host user is read, never guessed.** The user id is the first number of the `Uid:` line of `Z:\proc\self\status`; the name and home are the first line of `Z:\etc\passwd` with that id. A failure is named and gives no home and no Steam root: `status unreadable`, `no uid line`, `passwd unreadable`, `uid not in passwd`, `home missing`, or `z: is not the host root` (the drive `Z:` names a folder other than `/`). The Windows user name (`steamuser` under Proton), `HOME` and `USERPROFILE` are never a source. `report::describe_machine` prints the user or the failed read.
- **Text to path.** `convert_text` turns a typed, pasted or picked text into the Windows spelling, the host spelling, or one named refusal (the 38 rows of PM6.25 are tests). A Linux path becomes `Z:\...`, a drive path is only tidied, `~` is the read host home, a Linux path on native Windows is refused. It reads nothing but, for a drive other than `Z:`, one question to Wine.
- **Three lookups of Wine's exports** (the second `unsafe` module, `wine_host.rs`, Windows only): `wine_get_version` of `ntdll.dll`; `wine_get_unix_file_name` of `kernel32.dll`, which gives the host folder of a drive (so `C:\...` can be shown as a host path) and the host path with links resolved (the Windows file calls do not follow the host's links under Wine, so a link and its target would count twice). Both are read only.
- **Measured under Wine 11.18** (a scratch prefix, no display): the export is there, `Z:` shows the host's `/proc/self/status` and `/etc/passwd`, `WINEPREFIX` is set and is a Linux path, and the finder found the same install folder as the Linux build on the same machine. Not measured: Proton's container, the Flatpak and Snap folders as Wine sees them, any Wine other than 11.18.

## How it is built

- **Pure functions over two values.** Every question about the disk goes through the `FileView` trait (is this a folder, read this small file, stat, real path, SHA-256). The machine itself is an `Environment` value (the operating system, the home folder, the two registry texts, and the Wine case with the host user). Nothing reads the real machine unless the caller hands it `DiskFiles` and `Environment::current()`.
- **A fixture disk in memory.** `MemoryFiles` implements `FileView` with files, folders, links and modification times, so a test describes a whole machine in a few lines, with made-up files. The Windows registry is a value too, so the Windows rules run in tests on any host.
- **Valve's text format, our own reader.** `vdf.rs` reads the key-value format of `libraryfolders.vdf` and the app records: nested tables, repeated keys, escaped Windows paths, keys compared without regard to case. A broken file becomes a named problem and the search goes on.
- **Problems are data.** `InstallSearch` holds the install found (or none), the roots and libraries checked, and a list of problems (no Steam folder, library list missing or unreadable, an unusable record, a folder that is not an install). `report::describe` turns it into plain lines.
- **Two `unsafe` modules.** The workspace forbids `unsafe`; this crate denies it everywhere except `registry.rs` (the two read-only registry calls) and `wine_host.rs` (the lookups of Wine's exports), both Windows only. Each block of both says why it is sound.
- **The pinned build is generated, not typed.** `build.rs` writes the `PINNED` table from `research-lock.json` at the repository root, and a test checks that the table equals that file.

Dependencies: the workspace's SHA-256 helper (`pz-core`), `windows-sys` on Windows only (features for the registry, the export lookups and the free of one block), and `serde_json` at build time.

## Using it

Run it on a real machine and see what it finds (read only). It prints the Wine case and the host user first, then the roots, the install in both spellings and the verdict:

```
cargo run -p pz-install-finder --example install_check
```

The Windows build runs under Wine the same way (a new scratch prefix, no display, never Steam or Proton):

```
cargo build --release --target x86_64-pc-windows-gnu -p pz-install-finder --example install_check
WINEPREFIX=<a new scratch folder> WINEDEBUG=-all wine target/x86_64-pc-windows-gnu/release/examples/install_check.exe
```

In code:

```rust
let view = DiskFiles;
let environment = Environment::current();
let search = find_steam_install(&view, &environment, PINNED.app_id);
let table = SupportTable::pinned_only(&PINNED);
let context = VerifyContext { view: &view, pin: PINNED, table: &table };
if let Some(install) = &search.install {
    let verdict = verify_steam_folder(&context, &install.folder, &install.record, None);
    println!("{}", verdict.verdict.as_word());
}
```

On later starts, `restart_check` compares the record's build id and the jar's size and modification time with the stored answer. When nothing differs it returns the stored verdict after one small read and one stat. When something differs it names the change (`BuildId`, `JarSize`, `JarModified`, `JarMissing`, `UpdateInProgress`, `RecordUnreadable`) and returns a fresh verdict with one hash. It writes nothing; the caller stores the new answer after the player agrees.

`working_folder_install` covers the case of a program started inside the game's own folder, as the original's programs are.

## Tests

There are 91 tests in three files, all on fixture machines (`tests/install_finder.rs` 42, `tests/wine_machines.rs` 36, `tests/path_text.rs` 13), and 2 unit tests. `install_finder.rs` covers:

- every Steam folder place per system, each found when it is the only one, and a link and its target counted once;
- both layouts of `libraryfolders.vdf`, a missing or broken list, a second library, and two libraries with one record each;
- the record's keys, a record with missing keys, a record of another game, an updating game, a pending update, and a record whose folder is gone;
- every verdict path, including the unknown build, the pinned jar under another build id, a stored hash reused while the size and time match, a manual folder, and a folder with no jar or `media`;
- the restart check: unchanged with no hash, a new build id, a changed jar, a vanished record, a manual pointer;
- a real disk with a symlink and the jar hashed, the working-folder rule, the pin table against `research-lock.json`, and the no-launch, no-write scan above.

`wine_machines.rs` covers the nine fixture machines of the Wine task (a plain prefix, a Proton prefix, Flatpak, Snap, an unreadable passwd, an unreadable status file, a second library on another drive found and unreadable, the failures and tolerances of the host user reader, a `Z:` that is not the root), the detection cases, a recording disk that shows the finder reads only the two host files, Steam folders and one drive question, and the scan that the source names no other host file. `path_text.rs` has the 38-row conversion table as exact strings, a round trip of 1,000 generated paths and the refusals the table does not reach.

Fixture records are copies of the shape of a real file with made-up values; no real file is committed.

## Limits today

- The table of known builds holds the pinned build only (`SupportTable::pinned_only`). More rows come from a separate task, so any other build is `unknown` for now.
- Wine and Proton are built to the spec's section 6.1 with these differences, each recorded in `spec/QUESTIONS.md` ("FINDER-WINE"): a drive's host folder comes from Wine's host-name conversion and not from the prefix's `dosdevices` folder (measured: the Windows file calls cannot resolve a `dosdevices` entry); the problem "library unreadable" is raised under Wine only (the native search has none). Proton's container, the Flatpak and Snap folders under Wine and a Wine other than 11.18 were not run. The installer that calls `convert_text` does not exist yet.
- Standing alone outside this repository needs one change: `build.rs` reads `research-lock.json` from the repository root. The logic itself takes any `Pin`, so a copy of the crate only has to supply its own pin.
- Only Steam is detected. Other stores are the manual-folder case.
- The finder does not install, copy or change anything. The installer that uses it is a later piece (`spec/mods/pzr-layout.md`, section 9).
