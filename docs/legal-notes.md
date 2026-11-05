# Legal notes

Working notes on how this project reads The Indie Stone's terms. **Not legal advice.** Neither the owner nor the assistant is a
lawyer. The owner asks The Indie Stone for permission before anything is made public ([docs/clean-room.md](clean-room.md),
"Before anything goes public"); these notes are for that conversation and for deciding what to say publicly, and they do not replace
it.

Sources: the [Terms and Conditions](https://projectzomboid.com/blog/support/terms-conditions/) and the
[Modding Policy](https://projectzomboid.com/blog/modding-policy/) (the owner pasted the Terms on 2026-11-04; the Modding Policy has
not been read into this repository yet: read it before release and add its relevant rules here). The Terms can change; record the
date you read them.

## What the project does and does not do

- It distributes **only its own code, written from specs and oracle measurements**. It contains no Project Zomboid code, art, sound,
  maps, scripts or Lua, and releases never will ([clean-room](clean-room.md), `cargo xtask check-tree`).
- Users bring **their own legitimate copy** of the game. The port reads its files in place and builds local caches; nothing is
  copied elsewhere or downloaded.
- It is not a copy of the game: the game's own Lua runs on the port, which is an engine replacement, and the project is closer to
  an engine mod than to a redistribution.

## The clauses that matter, and our reading

| Clause | Text, in short | Our reading | Risk |
|---|---|---|---|
| 2.1 | You may change or distribute the base files or contents however you like, provided the changes do not result in you making Project Zomboid available to play or download (this includes making it available open source), or are for cheating, unauthorised hacking, exploits, griefing, or are malicious or illegal | We distribute no base files and no game content, only a separate program that needs the user's own copy; it plays no game without it. The open-source part is original code. | **Real grey area**: a complete reimplementation that can play the game could be read as "making Project Zomboid available to play", even without its files. This is the main reason to ask permission first |
| 3.1 | No modifying base files or hacking the Services to include malicious code | We modify nothing: the port is a separate executable and never edits the user's files | Low |
| 3.2 | No distributing Project Zomboid yourself or hosting its download | We never host or ship the game; the README says to get it from Steam or GOG | Low |
| 3.3 | No hacks or cheats (unless the Modding Policy permits) | Anti-cheat behaviour of the original (server-side checks) must be kept, not weakened; fixes that remove cheats are fine; features that add cheats would not be | Medium: keep server authority behaviours unless a fix is on a documented switch |
| 2.2 | Using the game's art, music or other assets for creative purposes is allowed if non-commercial, related to promoting the game, and credits TIS with set wording | The port uses no assets itself; users' own files stay on their machine. If screenshots or the README ever show game assets, add the wording from 2.2 near them | Low, but screenshots in the README are game art: needs the 2.2 wording |
| 2.3 | Third-party content used with the game needs its own licences | Dependencies keep their licences in `THIRD_PARTY_NOTICES.md` | Low |
| 2.6 | Mods are permitted if they follow the Modding Policy | The port may be treated as an engine replacement or as a mod; **read the Modding Policy** to see whether it fits, and what it says about selling, distribution and hosting | Unknown until read |
| 1.4 | Purchases apply to PC, Mac and Linux desktop versions of the current game only, not ports | Using the user's desktop copy on those platforms is within a purchase; running on consoles or phones (the far-future platform idea) is outside what a purchase covers and needs permission | Medium for the platforms plan |
| golden rule | Do what you want if it promotes the game or TIS, and is **non-commercial** (not for your own profit unless approved) or malicious | The project is free. MIT lets third parties sell copies of the port's code; that is in tension with "non-commercial". Consider asking TIS about commercial reuse of the port, or a licence note | Medium |
| 4.2 | Server owners may not charge for items, mods or gameplay exclusive to their server | Applies to people running servers on the port as for the original; mention in the hosting docs | Low |

## Other law, briefly

- **Copyright:** copyright does not protect functionality; a clean-room reimplementation written from specs is the usual way to
  reproduce behaviour without copying code. The specs here were written by people who read the decompiled source (class E), in their
  own words, without copied code, comments, class or method names. The audit of measured tables and constants before release exists
  for this reason ([clean-room](clean-room.md)).
- **Reverse engineering:** the licence's rule on decompiling is a contract matter, separate from copyright, and applies to both
  tracks ([clean-room](clean-room.md)). The Terms text above does not mention decompiling; the end user licence of the game might.
  Read it before release and record the answer here.
- **Trademark and naming:** do not use the Project Zomboid logo or name in a way that suggests the port is official. The working
  title is `pzr`. Pick the final name with this in mind and keep the README's disclaimer.

## Before going public: to do

1. Read the Modding Policy and the game's end user licence; add the relevant rules to the table above.
2. Ask The Indie Stone ([info@theindiestone.com](mailto:info@theindiestone.com), as the Terms say) whether a clean-room reimplementation
   under MIT is acceptable, and about clause 2.1, the non-commercial golden rule, and any use of screenshots. Keep the reply in the
   private notes.
3. Run the release checklist in [clean-room](clean-room.md), including the audit of specs and tables for derived text.
4. Decide the licence statement for commercial reuse of the port, in light of their reply.
