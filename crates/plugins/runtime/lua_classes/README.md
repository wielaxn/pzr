# pz-lua-classes: the Lua-visible classes

The shipped Lua and the mods call about 1,044 classes of the engine (`spec/lua-api/surface.md`). This crate holds them. It sits below the
host: `pz-lua-api` boots the Lua, fires the events and depends on this crate; this crate depends on the domain plugins it needs
(`pz-actors`, `pz-items`, `pz-climate`, `pz-time`, `pz-audio`) and on the VM binding `pz-lua`, never on the host.

## What is committed and what is not

- **Committed: only what is implemented.** One hand-written file per class under the base folder `src/versions/b42_22_0_e013dbb529/` (the pinned build and its commit; `src/versions.rs` names it). The Lua-visible class names are allowed
  in file and code names, as in the specs.
- **Not committed: the list of every other name.** The complete class and method lists are game interface data and come from the user's
  install: `.local/lua-api/surface.txt`, written by `tools/gen_lua_api/gen_lua_api.py` (gitignored with the rest of `.local/`).
- **Not committed: the credits lists.** The groups, roles and names of the credits screen are in the game's own code, not in a data file. The client reads
  `.local/credits/credits.tsv`, which `tools/gen_credits/gen_credits.py` writes from a recorded stock run (`support/client/credits_book.rs`, deviation D216);
  without it the lists are empty.
- **Generated at boot: a placeholder for every other name.** `logic::surface` reads the list, `logic::install` registers every class,
  class table, global function and event of it with the VM, and `logic::stubs` makes each method a placeholder that logs "not
  implemented yet" and returns nothing (typed by the list's signatures where it has them). The hand-written classes are laid over the
  placeholders by name. Without the list (a fresh clone) the crate builds and works with the hand-written classes alone.

The generator is a run-time step, not a `build.rs`: the VM takes class descriptions at run time (`Lua::register_class`), the host already
reads the list at boot, and a build step would bake the install's names into the binary and tie every build to one machine's install.

## Layout

```
src/
  b42_22_0_e013dbb529/  the base class set: the hand-written classes of the pinned build, one file per class (mounted as `crate::classes`)
    zombie/       folders after the package of the class: zombie.characters.IsoPlayer is zombie/characters/IsoPlayer.rs
    java/         java.util.ArrayList is java/util/ArrayList.rs
    fmod/         fmod.fmod.FMODSoundBank is fmod/fmod/FMODSoundBank.rs
    globals/      the holders of global functions (Globals, SoundGlobals); not classes
  registry.rs     the list of the class files, in registration order, and `compose` (the base set, or the base with a profile over it)
  profile/        version profiles: another patch's API as data over the base (extension D359, off by default)
  versions.rs     the base build named in one place (folder, version number, list file names)
  sim_api.rs      SimApi: the registry's classes over one world, ready to install
  logic/          the generator: surface list reader, install, placeholders (stubs), package tables, metatable oddities
  support/        what the class files share: the host (world, object table), the class builder, targets, option and enum books, sound state
tests/            one test file per concern, the sim harness tests, and class_files.rs (the layout rule)
```

A nested class `Outer$Inner` is `Outer_Inner.rs`. The module of every folder and file is declared with `#[path]` in the folder's
`mod.rs`, so the file keeps the exact Lua-visible name and the module is snake case.

## Adding a class

1. Make the file `src/versions/b42_22_0_e013dbb529/<package folders>/<ClassName>.rs`. It has exactly one `pub const LONG_NAME: &str` (the long name of the
   class) and one `pub fn build(host: &Rc<Host>) -> ClassDef` that makes the description with `ClassBuilder`. Take a small neighbour
   such as `zombie/combat/CombatConfig.rs` as the model. Helpers used by one class stay in its file; helpers two classes share go
   to `support/`.
2. Declare the module in the `mod.rs` of its folder (a `#[path = "ClassName.rs"] pub mod class_name;` pair; make the folder's `mod.rs`
   and its parent's entry if the folder is new).
3. List it in `src/registry.rs` with `class_file!(crate::classes::...)`. Registration order is kept, so add it where it belongs.
4. Run `cargo test -p pz-lua-classes@0.1.0 --test class_files`: the folder and the registry must list the same files, a file declares
   one class, and the long name a file declares is the one its description carries.
5. A class the list already knows keeps a placeholder for every name your class does not implement, so a partial class is fine. A class
   the list does not know is installed as it is.

Behaviour comes from the specs (`spec/`) and the oracle, not from the shipped Lua or the decompiled source (Track C).

## Version profiles (extension D359, off by default)

The classes above are the single source and the base: the pinned build's API. A mod written for another patch can load under a
`profile::Profile`: a version number and a list of `Change`s (rename a method or a global function, hide a method, a global function or a
class, move a class to another package, replace a method, shim a class). `registry::compose(host, Some(&profile))` applies them to a copy
of the base classes, and `SimApi::under_profile` also applies them to the surface list at install, so the placeholders follow. With no
profile (`SimApi::new`, the faithful API and the pinned build) nothing is consulted and nothing is copied. A profile may have its own list,
`.local/lua-api/surface-<major.minor>.txt` (`versions::surface_file_of`); without one the base list with the profile's changes is used.
`profile::pick_profile` chooses the profile from a mod's version window. Design: docs/design/lua.md, "Version profiles".

## Tests

`cargo test -p pz-lua-classes@0.1.0` runs the class tests (the stale-handle rule, the version profiles and their pick, the sim API through Lua, the sound classes, the
harness case runners `sim_body_lua`, `sim_combat_lua`, `sim_items_lua`, `sim_move_lua`, `sim_time_lua`) and the case runners read the sim case files
and the install through `.local/config.toml`; the rest needs no game files.
