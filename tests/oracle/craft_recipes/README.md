# Craft recipe experiments (oracle)

Script files written for this project (invented names, nothing from the game), the probes that read back what the
stock server made of them, and a rule checker. They are the evidence behind `spec/data/craft-recipes.md`
(experiments E16 and E17). Run on the stock install through the `explore` scenario of `tools/oracle/run.py`, one
server at a time.

```
PZR_MODS=.local/scratch/recipe_mods python3 tests/oracle/item_scripts/make_mod.py T26 \
    e16a_recipes.txt=tests/oracle/craft_recipes/scripts/e16a_recipes.txt \
    e16b_recipes.txt=tests/oracle/craft_recipes/scripts/e16b_recipes.txt
(echo 'MARKS = { "Zz", "T26." }'; cat tests/oracle/craft_recipes/probes/recipes.lua) > /tmp/p16.lua
python3 tools/oracle/run.py --scenario explore --probe-lua /tmp/p16.lua --extra-mod .local/scratch/recipe_mods/T26
```

`probes/recipes.lua` writes the `recipes_dump` lines (`tools/oracle_mod/media/lua/server/PzrRecipesDump.lua`) of
every recipe and item line containing one of the `MARKS` texts (header line; `MARKS = { "" }` keeps all lines).
`probes/tag_hashes.lua` writes the hash value of every item tag stock items carry (`T <tag> <hash>`) and the perk
list (`P <id> <name>`); it needs no mod. `check_rules.py` recomputes the six item values, the recipe order and the
possible input items of every input line from the install's scripts and compares them with the newest golden
`recipes_dump` (expected output: `differences: none`).

| Experiment | Scripts (mod) | Probe | Covers | Run |
|---|---|---|---|---|
| E16 | e16a_recipes, e16b_recipes (`T26`) | recipes.lua | keys and their errors, input and output words, flags case, mappers, amounts, chance, module prefix, repeated names, merging of two definitions, entity recipe, products by category, researchable lists, linked items, order with a second module | `20261103T125056Z-1aa3d2` |
| E17 X1 | e17_bad_output (`T27_bad_output`) | recipes.lua, all lines | an output item that does not exist | `20261103T125252Z-db8c0b` (world did not load) |
| E17 X2 | e17_empty_tag (`T27_empty_tag`) | same | an input tag no item carries | `20261103T125852Z-f567e7` (world did not load) |
| E17 X3 | e17_tag_case (`T27_tag_case`) | same | a tag written in mixed case; entity recipes' source id | `20261103T130452Z-bd7499` |
| E17 X4 | e17_bad_action (`T27_bad_action`) | same | a timed action that does not exist | `20261103T130529Z-8b5da5` (world did not load) |
| tags | none | tag_hashes.lua | tag hash values (twice), perk list | `20261103T131147Z-5c2924`, `20261103T131235Z-6c8ad5` |

A run whose world does not load waits for the runner's timeout (300 s here) and is filed under
`.local/golden/explore/discarded/`; for X1, X2 and X4 that is the measured result (the server log names the error).
