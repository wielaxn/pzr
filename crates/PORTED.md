# Old tests and files, and where they went

A frozen record of the cutover of 2026-11-07 (`docs/design/ecs.md` 12.6, section 43): it is not generated or checked any more. Do not edit by hand.

A result is `new:` (the place in `crates/`), `shared (moves to libs)` (a library of group A, now in `crates/libs/`), `dropped: reason`, or MISSING (none was left). A test counts as ported when a test of the same name exists in the new directories of that crate or the table names where it went. A shared library shows one row per file.

## Summary by crate

| old crate | tests ported | tests shared | tests dropped | tests MISSING | files placed | files shared | files dropped | files MISSING |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| actors | 110 | 0 | 0 | 0 | 56 | 0 | 0 | 0 |
| animals | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 |
| assets | 7 | 0 | 0 | 0 | 7 | 0 | 0 | 0 |
| audio | 61 | 0 | 0 | 0 | 23 | 0 | 0 | 0 |
| client | 44 | 0 | 1 | 0 | 20 | 0 | 0 | 0 |
| climate | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 |
| content | 0 | 56 | 0 | 0 | 0 | 33 | 0 | 0 |
| core | 0 | 32 | 0 | 0 | 0 | 12 | 0 | 0 |
| data | 0 | 84 | 0 | 0 | 0 | 33 | 0 | 0 |
| data-appearance | 0 | 59 | 0 | 0 | 0 | 23 | 0 | 0 |
| data-characters | 0 | 58 | 0 | 0 | 0 | 20 | 0 | 0 |
| data-entity-scripts | 0 | 56 | 0 | 0 | 0 | 25 | 0 | 0 |
| data-items | 0 | 102 | 0 | 0 | 0 | 50 | 0 | 0 |
| data-maps | 0 | 78 | 0 | 0 | 0 | 33 | 0 | 0 |
| data-options | 0 | 47 | 0 | 0 | 0 | 20 | 0 | 0 |
| data-presentation | 0 | 44 | 0 | 0 | 0 | 19 | 0 | 0 |
| data-text | 0 | 23 | 0 | 0 | 0 | 18 | 0 | 0 |
| data-tiles | 0 | 39 | 0 | 0 | 0 | 22 | 0 | 0 |
| data-vehicles | 0 | 62 | 0 | 0 | 0 | 15 | 0 | 0 |
| entities | 4 | 0 | 36 | 0 | 1 | 0 | 24 | 0 |
| erosion | 0 | 138 | 0 | 0 | 0 | 28 | 0 | 0 |
| harness | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 |
| items | 62 | 0 | 0 | 0 | 56 | 0 | 0 | 0 |
| light | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 |
| lua | 0 | 97 | 0 | 0 | 0 | 84 | 0 | 0 |
| lua-api | 114 | 0 | 0 | 0 | 73 | 0 | 0 | 0 |
| lua-ports | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 |
| nav | 61 | 0 | 0 | 0 | 25 | 0 | 0 | 0 |
| net | 129 | 0 | 0 | 0 | 52 | 0 | 0 | 0 |
| platform | 22 | 0 | 0 | 0 | 8 | 0 | 0 | 0 |
| probe-kit | 0 | 4 | 0 | 0 | 0 | 11 | 0 | 0 |
| protocol | 0 | 88 | 0 | 0 | 0 | 63 | 0 | 0 |
| render-enhanced | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 |
| render-shared | 131 | 0 | 0 | 0 | 83 | 0 | 0 | 0 |
| render-vanilla | 20 | 0 | 0 | 0 | 18 | 0 | 0 | 0 |
| save | 0 | 133 | 0 | 0 | 0 | 52 | 0 | 0 |
| server | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 |
| settings | 50 | 0 | 0 | 0 | 21 | 0 | 0 | 0 |
| sim | 135 | 0 | 1 | 0 | 64 | 0 | 4 | 0 |
| vehicles | 1 | 0 | 0 | 0 | 5 | 0 | 0 | 0 |
| vision | 73 | 0 | 0 | 0 | 20 | 0 | 0 | 0 |
| world | 173 | 0 | 0 | 0 | 85 | 0 | 0 | 0 |
| zombies | 58 | 0 | 0 | 0 | 33 | 0 | 0 | 0 |
| xtask | 46 | 0 | 0 | 0 | 8 | 0 | 0 | 0 |
| **all** | **1301** | **1200** | **38** | **0** | **668** | **561** | **33** | **0** |

## Where each crate went

| old crate | class | new directories (under crates/) |
|---|---|---|
| actors | rewritten or taken over into the plugins below | plugins/simulation/actors, plugins/simulation/items, apps/sim-determinism |
| animals | rewritten or taken over into the plugins below | plugins/simulation/animals |
| assets | rewritten or taken over into the plugins below | plugins/runtime/assets |
| audio | rewritten or taken over into the plugins below | plugins/runtime/audio |
| client | rewritten or taken over into the plugins below | apps/client, plugins/runtime/renderer/window, plugins/runtime/camera, plugins/core/input, plugins/core/window, plugins/runtime/renderer/shared, plugins/runtime/renderer/vanilla, plugins/core/settings, plugins/runtime/audio |
| climate | rewritten or taken over into the plugins below | plugins/simulation/climate |
| content | shared library of group A, moved to crates/libs at the cutover | - |
| core | shared library of group A, moved to crates/libs at the cutover | - |
| data | shared library of group A, moved to crates/libs at the cutover | - |
| data-appearance | shared library of group A, moved to crates/libs at the cutover | - |
| data-characters | shared library of group A, moved to crates/libs at the cutover | - |
| data-entity-scripts | shared library of group A, moved to crates/libs at the cutover | - |
| data-items | shared library of group A, moved to crates/libs at the cutover | - |
| data-maps | shared library of group A, moved to crates/libs at the cutover | - |
| data-options | shared library of group A, moved to crates/libs at the cutover | - |
| data-presentation | shared library of group A, moved to crates/libs at the cutover | - |
| data-text | shared library of group A, moved to crates/libs at the cutover | - |
| data-tiles | shared library of group A, moved to crates/libs at the cutover | - |
| data-vehicles | shared library of group A, moved to crates/libs at the cutover | - |
| entities | rewritten or taken over into the plugins below | core |
| erosion | shared library of group A, moved to crates/libs at the cutover | - |
| harness | an empty shell, dropped | - |
| items | rewritten or taken over into the plugins below | plugins/simulation/items |
| light | rewritten or taken over into the plugins below | plugins/runtime/light |
| lua | shared library of group A, moved to crates/libs at the cutover | - |
| lua-api | rewritten or taken over into the plugins below | plugins/runtime/lua |
| lua-ports | rewritten or taken over into the plugins below | plugins/runtime/lua_ports |
| nav | rewritten or taken over into the plugins below | plugins/simulation/nav |
| net | rewritten or taken over into the plugins below | plugins/runtime/net |
| platform | rewritten or taken over into the plugins below | plugins/core/window, plugins/core/input, plugins/core/time |
| probe-kit | shared library of group A, moved to crates/libs at the cutover | - |
| protocol | shared library of group A, moved to crates/libs at the cutover | - |
| render-enhanced | rewritten or taken over into the plugins below | plugins/runtime/renderer/enhanced |
| render-shared | rewritten or taken over into the plugins below | plugins/runtime/renderer/shared |
| render-vanilla | rewritten or taken over into the plugins below | plugins/runtime/renderer/vanilla |
| save | shared library of group A, moved to crates/libs at the cutover | - |
| server | an empty shell, dropped | - |
| settings | rewritten or taken over into the plugins below | plugins/core/settings |
| sim | rewritten or taken over into the plugins below | plugins/core, plugins/simulation, plugins/runtime/lua, apps/sim-determinism, core |
| vehicles | rewritten or taken over into the plugins below | plugins/simulation/vehicles |
| vision | rewritten or taken over into the plugins below | plugins/simulation/vision |
| world | rewritten or taken over into the plugins below | plugins/simulation/world |
| zombies | rewritten or taken over into the plugins below | plugins/simulation/zombies |
| xtask | stays: the one tool serves both trees | - |

## Tests

| old crate | old file::test | new location |
|---|---|---|
| actors | src/body_parts.rs::lua_names_find_their_parts | new: crates/plugins/simulation/actors/src/logic/body_parts.rs::lua_names_find_their_parts |
| actors | src/body_parts.rs::short_deep_wounds_are_raised_to_three_and_long_ones_stay | new: crates/plugins/simulation/actors/src/logic/body_parts.rs::short_deep_wounds_are_raised_to_three_and_long_ones_stay |
| actors | src/body_parts.rs::three_updates_at_4_5_take_0_0675_off_added_pain | new: crates/plugins/simulation/actors/src/logic/body_parts.rs::three_updates_at_4_5_take_0_0675_off_added_pain |
| actors | src/body_parts.rs::a_deep_wound_time_alone_does_not_make_a_part_count_as_injured | new: crates/plugins/simulation/actors/src/logic/body_parts.rs::a_deep_wound_time_alone_does_not_make_a_part_count_as_injured |
| actors | src/combat/config.rs::every_key_has_the_default_and_limits_the_oracle_measured | new: crates/plugins/simulation/actors/src/logic/combat/config.rs::every_key_has_the_default_and_limits_the_oracle_measured |
| actors | src/combat/config.rs::a_value_outside_the_range_is_stored_as_the_nearest_end | new: crates/plugins/simulation/actors/src/logic/combat/config.rs::a_value_outside_the_range_is_stored_as_the_nearest_end |
| actors | src/combat/config.rs::a_new_value_is_what_the_next_read_sees | new: crates/plugins/simulation/actors/src/logic/combat/config.rs::a_new_value_is_what_the_next_read_sees |
| actors | src/combat/critical.rs::a_bat_swung_with_one_hand_reads_21_at_skill_0_and_51_at_skill_10 | new: crates/plugins/simulation/actors/src/logic/combat/critical.rs::a_bat_swung_with_one_hand_reads_21_at_skill_0_and_51_at_skill_10 |
| actors | src/combat/critical.rs::the_chance_is_never_below_10_percent | new: crates/plugins/simulation/actors/src/logic/combat/critical.rs::the_chance_is_never_below_10_percent |
| actors | src/combat/critical.rs::holding_a_two_handed_weapon_in_both_hands_raises_the_chance | new: crates/plugins/simulation/actors/src/logic/combat/critical.rs::holding_a_two_handed_weapon_in_both_hands_raises_the_chance |
| actors | src/combat/critical.rs::an_always_knockdown_weapon_reads_100 | new: crates/plugins/simulation/actors/src/logic/combat/critical.rs::an_always_knockdown_weapon_reads_100 |
| actors | src/combat/critical.rs::weak_zombies_raise_the_chance_and_tough_ones_lower_it | new: crates/plugins/simulation/actors/src/logic/combat/critical.rs::weak_zombies_raise_the_chance_and_tough_ones_lower_it |
| actors | src/combat/critical.rs::endurance_load_and_panic_levels_lower_the_chance | new: crates/plugins/simulation/actors/src/logic/combat/critical.rs::endurance_load_and_panic_levels_lower_the_chance |
| actors | src/combat/critical.rs::a_pistol_on_its_target_adds_the_point_blank_bonus_and_follows_the_live_setting | new: crates/plugins/simulation/actors/src/logic/combat/critical.rs::a_pistol_on_its_target_adds_the_point_blank_bonus_and_follows_the_live_setting |
| actors | src/combat/jam.rs::a_pistol_jams_one_percent_at_full_condition_and_12_25_percent_nearly_broken | new: crates/plugins/simulation/actors/src/logic/combat/jam.rs::a_pistol_jams_one_percent_at_full_condition_and_12_25_percent_nearly_broken |
| actors | src/combat/jam.rs::a_weapon_with_no_jam_chance_never_jams | new: crates/plugins/simulation/actors/src/logic/combat/jam.rs::a_weapon_with_no_jam_chance_never_jams |
| actors | src/combat/jam.rs::the_sandbox_multiplier_scales_the_base_chance | new: crates/plugins/simulation/actors/src/logic/combat/jam.rs::the_sandbox_multiplier_scales_the_base_chance |
| actors | src/combat/jam.rs::a_clumsy_shooter_adds_half_a_percent_unless_racking | new: crates/plugins/simulation/actors/src/logic/combat/jam.rs::a_clumsy_shooter_adds_half_a_percent_unless_racking |
| actors | src/combat/melee_damage.rs::the_chain_for_a_bat_at_skill_zero_gives_the_specs_predicted_mean | new: crates/plugins/simulation/actors/src/logic/combat/melee_damage.rs::the_chain_for_a_bat_at_skill_zero_gives_the_specs_predicted_mean |
| actors | src/combat/melee_damage.rs::endurance_levels_scale_the_damage_by_the_measured_ratios | new: crates/plugins/simulation/actors/src/logic/combat/melee_damage.rs::endurance_levels_scale_the_damage_by_the_measured_ratios |
| actors | src/combat/melee_damage.rs::a_retuned_configuration_changes_the_next_hit | new: crates/plugins/simulation/actors/src/logic/combat/melee_damage.rs::a_retuned_configuration_changes_the_next_hit |
| actors | src/combat/melee_damage.rs::a_head_hit_triples_and_a_two_handed_weapon_in_one_hand_halves | new: crates/plugins/simulation/actors/src/logic/combat/melee_damage.rs::a_head_hit_triples_and_a_two_handed_weapon_in_one_hand_halves |
| actors | src/combat/melee_damage.rs::a_zombie_loses_015_of_its_health_for_each_point_of_damage | new: crates/plugins/simulation/actors/src/logic/combat/melee_damage.rs::a_zombie_loses_015_of_its_health_for_each_point_of_damage |
| actors | src/combat/weapon_skills.rs::a_weapon_reads_one_level_below_the_skill_and_an_axe_reads_the_skill | new: crates/plugins/simulation/actors/src/logic/combat/weapon_skills.rs::a_weapon_reads_one_level_below_the_skill_and_an_axe_reads_the_skill |
| actors | src/looks/dressing/choose.rs::a_reference_with_alternatives_picks_each_candidate_equally | new: crates/plugins/simulation/actors/src/logic/looks/dressing/choose.rs::a_reference_with_alternatives_picks_each_candidate_equally |
| actors | src/looks/dressing/choose.rs::a_nested_alternative_picks_among_its_own_first | new: crates/plugins/simulation/actors/src/logic/looks/dressing/choose.rs::a_nested_alternative_picks_among_its_own_first |
| actors | src/looks/dressing/choose.rs::chances_of_one_or_more_always_hold_and_zero_or_not_a_number_never | new: crates/plugins/simulation/actors/src/logic/looks/dressing/choose.rs::chances_of_one_or_more_always_hold_and_zero_or_not_a_number_never |
| actors | src/looks/dressing/colour.rs::hues_are_two_hundred_hundredths_from_minus_one | new: crates/plugins/simulation/actors/src/logic/looks/dressing/colour.rs::hues_are_two_hundred_hundredths_from_minus_one |
| actors | src/looks/dressing/colour.rs::random_tints_stay_in_the_brightness_and_saturation_ranges | new: crates/plugins/simulation/actors/src/logic/looks/dressing/colour.rs::random_tints_stay_in_the_brightness_and_saturation_ranges |
| actors | src/looks/dressing/colour.rs::the_primary_colours_come_out_as_expected | new: crates/plugins/simulation/actors/src/logic/looks/dressing/colour.rs::the_primary_colours_come_out_as_expected |
| actors | src/looks/dressing/defaults.rs::an_empty_or_missing_list_picks_nothing_and_a_list_is_picked_uniformly | new: crates/plugins/simulation/actors/src/logic/looks/dressing/defaults.rs::an_empty_or_missing_list_picks_nothing_and_a_list_is_picked_uniformly |
| actors | src/looks/dressing/scripts.rs::names_compare_exactly_and_the_later_script_wins | new: crates/plugins/simulation/actors/src/logic/looks/dressing/scripts.rs::names_compare_exactly_and_the_later_script_wins |
| actors | src/looks/dressing/scripts.rs::a_script_without_a_location_gives_no_item | new: crates/plugins/simulation/actors/src/logic/looks/dressing/scripts.rs::a_script_without_a_location_gives_no_item |
| actors | src/looks/dressing/worn.rs::garments_are_ordered_by_slot_wherever_they_were_added | new: crates/plugins/simulation/actors/src/logic/looks/dressing/worn.rs::garments_are_ordered_by_slot_wherever_they_were_added |
| actors | src/looks/dressing/worn.rs::a_second_garment_in_a_slot_replaces_the_first_unless_the_slot_holds_several | new: crates/plugins/simulation/actors/src/logic/looks/dressing/worn.rs::a_second_garment_in_a_slot_replaces_the_first_unless_the_slot_holds_several |
| actors | src/looks/dressing/worn.rs::exclusive_slots_remove_each_other_in_both_directions | new: crates/plugins/simulation/actors/src/logic/looks/dressing/worn.rs::exclusive_slots_remove_each_other_in_both_directions |
| actors | src/looks/hair_choice/chances.rs::a_list_is_read_entry_by_entry_and_blank_text_is_no_entry | new: crates/plugins/simulation/actors/src/logic/looks/hair_choice/chances.rs::a_list_is_read_entry_by_entry_and_blank_text_is_no_entry |
| actors | src/looks/hair_choice/chances.rs::a_missing_colon_or_a_bad_number_is_an_error | new: crates/plugins/simulation/actors/src/logic/looks/hair_choice/chances.rs::a_missing_colon_or_a_bad_number_is_an_error |
| actors | src/looks/hair_choice/chances.rs::the_rest_of_the_hundred_percent_is_random | new: crates/plugins/simulation/actors/src/logic/looks/hair_choice/chances.rs::the_rest_of_the_hundred_percent_is_random |
| actors | src/looks/hair_choice/chances.rs::totals_above_a_hundred_cut_later_entries_short | new: crates/plugins/simulation/actors/src/logic/looks/hair_choice/chances.rs::totals_above_a_hundred_cut_later_entries_short |
| actors | src/looks/hair_choice/chooser.rs::valid_styles_leave_out_no_choose_and_restricted_styles | new: crates/plugins/simulation/actors/src/logic/looks/hair_choice/chooser.rs::valid_styles_leave_out_no_choose_and_restricted_styles |
| actors | src/looks/hair_choice/chooser.rs::a_definition_sets_shares_and_the_rest_is_random_among_the_valid_styles | new: crates/plugins/simulation/actors/src/logic/looks/hair_choice/chooser.rs::a_definition_sets_shares_and_the_rest_is_random_among_the_valid_styles |
| actors | src/looks/hair_choice/chooser.rs::the_sex_specific_list_beats_the_shared_one_and_the_first_row_with_a_list_wins | new: crates/plugins/simulation/actors/src/logic/looks/hair_choice/chooser.rs::the_sex_specific_list_beats_the_shared_one_and_the_first_row_with_a_list_wins |
| actors | src/looks/hair_choice/chooser.rs::beards_come_from_the_whole_list_including_the_empty_style | new: crates/plugins/simulation/actors/src/logic/looks/hair_choice/chooser.rs::beards_come_from_the_whole_list_including_the_empty_style |
| actors | src/looks/hair_choice/chooser.rs::a_hair_colour_definition_overrides_the_common_colours | new: crates/plugins/simulation/actors/src/logic/looks/hair_choice/chooser.rs::a_hair_colour_definition_overrides_the_common_colours |
| actors | src/looks/hair_choice/chooser.rs::colours_need_three_numbers_and_a_woman_has_no_beard | new: crates/plugins/simulation/actors/src/logic/looks/hair_choice/chooser.rs::colours_need_three_numbers_and_a_woman_has_no_beard |
| actors | src/looks/hair_choice/chooser.rs::no_valid_style_gives_the_empty_name | new: crates/plugins/simulation/actors/src/logic/looks/hair_choice/chooser.rs::no_valid_style_gives_the_empty_name |
| actors | src/looks/hair_choice/definitions.rs::only_for_is_split_at_commas | new: crates/plugins/simulation/actors/src/logic/looks/hair_choice/definitions.rs::only_for_is_split_at_commas |
| actors | src/looks/hair_choice/definitions.rs::one_bad_list_leaves_the_outfit_table_empty | new: crates/plugins/simulation/actors/src/logic/looks/hair_choice/definitions.rs::one_bad_list_leaves_the_outfit_table_empty |
| actors | src/looks/tests.rs::a_mod_outfit_replaces_the_game_outfit_of_the_same_name_in_place | new: crates/plugins/simulation/actors/src/logic/looks/tests.rs::a_mod_outfit_replaces_the_game_outfit_of_the_same_name_in_place |
| actors | src/looks/tests.rs::spawn_with_guids_always_get_the_game_prefix_even_for_a_mods_outfit | new: crates/plugins/simulation/actors/src/logic/looks/tests.rs::spawn_with_guids_always_get_the_game_prefix_even_for_a_mods_outfit |
| actors | src/looks/tests.rs::items_are_worn_in_the_order_of_their_slots | new: crates/plugins/simulation/actors/src/logic/looks/tests.rs::items_are_worn_in_the_order_of_their_slots |
| actors | src/looks/tests.rs::a_reference_with_a_chance_is_worn_that_often | new: crates/plugins/simulation/actors/src/logic/looks/tests.rs::a_reference_with_a_chance_is_worn_that_often |
| actors | src/looks/tests.rs::default_clothing_is_added_when_an_outfit_asks_for_it | new: crates/plugins/simulation/actors/src/logic/looks/tests.rs::default_clothing_is_added_when_an_outfit_asks_for_it |
| actors | src/looks/tests.rs::dressing_from_broken_files_never_panics | new: crates/plugins/simulation/actors/src/logic/looks/tests.rs::dressing_from_broken_files_never_panics |
| actors | src/movement/base_speed.rs::a_healthy_character_has_base_speed_0_8_with_shoes_and_0_74_without | new: crates/plugins/simulation/actors/src/logic/movement/base_speed.rs::a_healthy_character_has_base_speed_0_8_with_shoes_and_0_74_without |
| actors | src/movement/base_speed.rs::each_endurance_and_heavy_load_level_costs_0_15 | new: crates/plugins/simulation/actors/src/logic/movement/base_speed.rs::each_endurance_and_heavy_load_level_costs_0_15 |
| actors | src/movement/base_speed.rs::an_adrenaline_junkie_gains_speed_from_panic_level_three | new: crates/plugins/simulation/actors/src/logic/movement/base_speed.rs::an_adrenaline_junkie_gains_speed_from_panic_level_three |
| actors | src/movement/base_speed.rs::only_the_left_upper_legs_added_pain_slows_and_only_above_20 | new: crates/plugins/simulation/actors/src/logic/movement/base_speed.rs::only_the_left_upper_legs_added_pain_slows_and_only_above_20 |
| actors | src/movement/base_speed.rs::torso_injuries_slow_and_bandages_help_whether_or_not_injured | new: crates/plugins/simulation/actors/src/logic/movement/base_speed.rs::torso_injuries_slow_and_bandages_help_whether_or_not_injured |
| actors | src/movement/leg_injury.rs::a_body_with_no_injuries_does_not_slow_the_walk | new: crates/plugins/simulation/actors/src/logic/movement/leg_injury.rs::a_body_with_no_injuries_does_not_slow_the_walk |
| actors | src/movement/leg_injury.rs::a_bullet_in_the_groin_reads_minus_one_and_one_in_the_right_foot_reads_the_same_with_the_other_sign | new: crates/plugins/simulation/actors/src/logic/movement/leg_injury.rs::a_bullet_in_the_groin_reads_minus_one_and_one_in_the_right_foot_reads_the_same_with_the_other_sign |
| actors | src/movement/leg_injury.rs::with_the_sign_quirk_off_the_variable_is_the_plain_sum | new: crates/plugins/simulation/actors/src/logic/movement/leg_injury.rs::with_the_sign_quirk_off_the_variable_is_the_plain_sum |
| actors | src/movement/leg_injury.rs::a_cut_adds_its_time_over_the_part_divisor_and_a_bandage_halves_it | new: crates/plugins/simulation/actors/src/logic/movement/leg_injury.rs::a_cut_adds_its_time_over_the_part_divisor_and_a_bandage_halves_it |
| actors | src/movement/leg_injury.rs::a_short_scratch_and_a_short_cut_do_not_slow_the_walk | new: crates/plugins/simulation/actors/src/logic/movement/leg_injury.rs::a_short_scratch_and_a_short_cut_do_not_slow_the_walk |
| actors | src/movement/leg_injury.rs::a_fracture_replaces_the_value_and_a_splint_lowers_it | new: crates/plugins/simulation/actors/src/logic/movement/leg_injury.rs::a_fracture_replaces_the_value_and_a_splint_lowers_it |
| actors | src/movement/leg_injury.rs::a_hurt_foot_starts_from_one_and_a_stitched_bandaged_one_from_0_49 | new: crates/plugins/simulation/actors/src/logic/movement/leg_injury.rs::a_hurt_foot_starts_from_one_and_a_stitched_bandaged_one_from_0_49 |
| actors | src/movement/levels.rs::the_endurance_level_counts_the_limits_the_statistic_is_at_or_below | new: crates/plugins/simulation/actors/src/logic/movement/levels.rs::the_endurance_level_counts_the_limits_the_statistic_is_at_or_below |
| actors | src/movement/levels.rs::the_heavy_load_level_steps_at_the_limit_and_each_quarter_above_it | new: crates/plugins/simulation/actors/src/logic/movement/levels.rs::the_heavy_load_level_steps_at_the_limit_and_each_quarter_above_it |
| actors | src/movement/variables.rs::the_specs_healthy_examples_with_and_without_shoes | new: crates/plugins/simulation/actors/src/logic/movement/variables.rs::the_specs_healthy_examples_with_and_without_shoes |
| actors | src/movement/variables.rs::sprinting_level_ten_lifts_the_run_variable_by_half | new: crates/plugins/simulation/actors/src/logic/movement/variables.rs::sprinting_level_ten_lifts_the_run_variable_by_half |
| actors | src/movement/variables.rs::the_idle_variable_follows_the_endurance_level | new: crates/plugins/simulation/actors/src/logic/movement/variables.rs::the_idle_variable_follows_the_endurance_level |
| actors | src/movement/variables.rs::a_barefoot_wounded_character_walks_faster_unless_the_quirk_is_off | new: crates/plugins/simulation/actors/src/logic/movement/variables.rs::a_barefoot_wounded_character_walks_faster_unless_the_quirk_is_off |
| actors | src/movement/variables.rs::the_variables_can_be_negative_unless_the_quirk_is_off | new: crates/plugins/simulation/actors/src/logic/movement/variables.rs::the_variables_can_be_negative_unless_the_quirk_is_off |
| actors | src/placement.rs::the_square_of_a_position_is_its_floor_also_below_zero | new: crates/plugins/simulation/actors/src/logic/placement.rs::the_square_of_a_position_is_its_floor_also_below_zero |
| actors | src/placement.rs::the_angle_between_facings_wraps_the_short_way_round | new: crates/plugins/simulation/actors/src/logic/placement.rs::the_angle_between_facings_wraps_the_short_way_round |
| actors | src/trait_exclusions.rs::a_granted_trait_brings_its_exclusions_to_the_trait_that_grants_it | new: crates/plugins/simulation/actors/src/logic/trait_exclusions.rs::a_granted_trait_brings_its_exclusions_to_the_trait_that_grants_it |
| actors | src/trait_exclusions.rs::the_exclusions_close_only_over_definitions_created_before_the_granting_trait | new: crates/plugins/simulation/actors/src/logic/trait_exclusions.rs::the_exclusions_close_only_over_definitions_created_before_the_granting_trait |
| actors | src/trait_exclusions.rs::closing_twice_does_not_repeat_a_type | new: crates/plugins/simulation/actors/src/logic/trait_exclusions.rs::closing_twice_does_not_repeat_a_type |
| actors | tests/sim_cases/main.rs::body_rates | new: crates/plugins/simulation/actors/tests/sim_cases/main.rs::body_rates |
| actors | tests/sim_cases/main.rs::body_moodles | new: crates/plugins/simulation/actors/tests/sim_cases/main.rs::body_moodles |
| actors | tests/sim_cases/main.rs::skills_experience | new: crates/plugins/simulation/actors/tests/sim_cases/main.rs::skills_experience |
| actors | tests/sim_cases/main.rs::skills_strength | new: crates/plugins/simulation/actors/tests/sim_cases/main.rs::skills_strength |
| actors | tests/spec_rules.rs::hunger_grows_by_the_specified_example_amount | new: crates/plugins/simulation/actors/tests/spec_rules.rs::hunger_grows_by_the_specified_example_amount |
| actors | tests/spec_rules.rs::appetite_traits_scale_hunger_gain | new: crates/plugins/simulation/actors/tests/spec_rules.rs::appetite_traits_scale_hunger_gain |
| actors | tests/spec_rules.rs::hunger_stays_within_one | new: crates/plugins/simulation/actors/tests/spec_rules.rs::hunger_stays_within_one |
| actors | tests/spec_rules.rs::thirst_traits_scale_thirst_gain | new: crates/plugins/simulation/actors/tests/spec_rules.rs::thirst_traits_scale_thirst_gain |
| actors | tests/spec_rules.rs::thirst_rate_per_update_follows_day_length | new: crates/plugins/simulation/actors/tests/spec_rules.rs::thirst_rate_per_update_follows_day_length |
| actors | tests/spec_rules.rs::boredom_outside_a_room_ignores_day_length | new: crates/plugins/simulation/actors/tests/spec_rules.rs::boredom_outside_a_room_ignores_day_length |
| actors | tests/spec_rules.rs::fatigue_is_reset_where_sleep_is_not_needed | new: crates/plugins/simulation/actors/tests/spec_rules.rs::fatigue_is_reset_where_sleep_is_not_needed |
| actors | tests/spec_rules.rs::fatigue_gain_follows_endurance_with_a_floor | new: crates/plugins/simulation/actors/tests/spec_rules.rs::fatigue_gain_follows_endurance_with_a_floor |
| actors | tests/spec_rules.rs::stress_falls_to_zero_and_no_further | new: crates/plugins/simulation/actors/tests/spec_rules.rs::stress_falls_to_zero_and_no_further |
| actors | tests/spec_rules.rs::boredom_grows_with_the_previous_updates_idleness | new: crates/plugins/simulation/actors/tests/spec_rules.rs::boredom_grows_with_the_previous_updates_idleness |
| actors | tests/spec_rules.rs::stats_decrease_option_values | new: crates/plugins/simulation/actors/tests/spec_rules.rs::stats_decrease_option_values |
| actors | tests/spec_rules.rs::moodle_level_counts_thresholds_strictly_exceeded | new: crates/plugins/simulation/actors/tests/spec_rules.rs::moodle_level_counts_thresholds_strictly_exceeded |
| actors | tests/spec_rules.rs::moodles_show_the_level_before_the_updates_changes | new: crates/plugins/simulation/actors/tests/spec_rules.rs::moodles_show_the_level_before_the_updates_changes |
| actors | tests/spec_rules.rs::level_totals_of_the_two_tables | new: crates/plugins/simulation/actors/tests/spec_rules.rs::level_totals_of_the_two_tables |
| actors | tests/spec_rules.rs::the_perk_list_has_42_perks_in_order | new: crates/plugins/simulation/actors/tests/spec_rules.rs::the_perk_list_has_42_perks_in_order |
| actors | tests/spec_rules.rs::plain_experience_is_limited_and_moves_levels | new: crates/plugins/simulation/actors/tests/spec_rules.rs::plain_experience_is_limited_and_moves_levels |
| actors | tests/spec_rules.rs::profession_boost_levels | new: crates/plugins/simulation/actors/tests/spec_rules.rs::profession_boost_levels |
| actors | tests/spec_rules.rs::physical_perks_ignore_some_boosts | new: crates/plugins/simulation/actors/tests/spec_rules.rs::physical_perks_ignore_some_boosts |
| actors | tests/spec_rules.rs::trait_factors_on_experience | new: crates/plugins/simulation/actors/tests/spec_rules.rs::trait_factors_on_experience |
| actors | tests/spec_rules.rs::sandbox_multipliers_on_experience | new: crates/plugins/simulation/actors/tests/spec_rules.rs::sandbox_multipliers_on_experience |
| actors | tests/spec_rules.rs::carrying_capacity_examples | new: crates/plugins/simulation/actors/tests/spec_rules.rs::carrying_capacity_examples |
| actors | tests/spec_rules.rs::boosts_come_from_a_profession_definition | new: crates/plugins/simulation/actors/tests/spec_rules.rs::boosts_come_from_a_profession_definition |
| actors | tests/tunables.rs::defaults_are_the_vanilla_rates | new: crates/plugins/simulation/actors/tests/tunables.rs::defaults_are_the_vanilla_rates |
| actors | tests/tunables.rs::the_vanilla_table_gives_the_default_and_the_same_updates | new: crates/plugins/simulation/actors/tests/tunables.rs::the_vanilla_table_gives_the_default_and_the_same_updates |
| actors | tests/tunables.rs::doubling_each_key_doubles_its_rate | new: crates/plugins/simulation/actors/tests/tunables.rs::doubling_each_key_doubles_its_rate |
| actors | tests/tunables.rs::a_doubled_hunger_rate_changes_hunger_and_not_thirst | new: crates/plugins/simulation/actors/tests/tunables.rs::a_doubled_hunger_rate_changes_hunger_and_not_thirst |
| actors | tests/tunables.rs::a_missing_key_is_a_start_up_error_naming_it | new: crates/plugins/simulation/actors/tests/tunables.rs::a_missing_key_is_a_start_up_error_naming_it |
| assets | src/depth_map.rs::a_palette_picture_gives_the_grey_of_each_entry | new: crates/plugins/runtime/assets/src/logic/depth_map.rs::a_palette_picture_gives_the_grey_of_each_entry |
| assets | src/depth_map.rs::a_grey_alpha_picture_gives_the_grey_channel | new: crates/plugins/runtime/assets/src/logic/depth_map.rs::a_grey_alpha_picture_gives_the_grey_channel |
| assets | src/depth_map.rs::cells_are_laid_out_row_by_row_across_the_picture | new: crates/plugins/runtime/assets/src/logic/depth_map.rs::cells_are_laid_out_row_by_row_across_the_picture |
| assets | src/image.rs::grey_alpha_and_palette_pages_become_straight_rgba | new: crates/plugins/runtime/assets/src/logic/image.rs::grey_alpha_and_palette_pages_become_straight_rgba |
| assets | src/image.rs::sub_textures_are_cut_row_by_row_and_must_fit | new: crates/plugins/runtime/assets/src/logic/image.rs::sub_textures_are_cut_row_by_row_and_must_fit |
| assets | src/texture_pack.rs::reads_pages_and_sub_textures | new: crates/plugins/runtime/assets/src/logic/texture_pack.rs::reads_pages_and_sub_textures |
| assets | src/texture_pack.rs::malformed_packs_are_errors_not_panics | new: crates/plugins/runtime/assets/src/logic/texture_pack.rs::malformed_packs_are_errors_not_panics |
| audio | src/backend.rs::a_report_with_nothing_loaded_names_every_file_and_loads_none | new: crates/plugins/runtime/audio/src/logic/sound_backend.rs::a_report_with_nothing_loaded_names_every_file_and_loads_none |
| audio | src/backend.rs::master_volume_is_kept_between_silent_and_full | new: crates/plugins/runtime/audio/src/logic/sound_backend.rs::master_volume_is_kept_between_silent_and_full |
| audio | src/banks.rs::the_strings_bank_loads_first_and_every_path_is_inside_the_install | new: crates/plugins/runtime/audio/src/logic/banks.rs::the_strings_bank_loads_first_and_every_path_is_inside_the_install |
| audio | src/catalogue.rs::script_events_are_found_by_adding_the_event_prefix | new: crates/plugins/runtime/audio/src/logic/catalogue.rs::script_events_are_found_by_adding_the_event_prefix |
| audio | src/catalogue.rs::an_event_without_a_path_is_counted_but_cannot_be_looked_up | new: crates/plugins/runtime/audio/src/logic/catalogue.rs::an_event_without_a_path_is_counted_but_cannot_be_looked_up |
| audio | src/catalogue.rs::parameter_kinds_and_flags_follow_the_public_numbers | new: crates/plugins/runtime/audio/src/logic/catalogue.rs::parameter_kinds_and_flags_follow_the_public_numbers |
| audio | src/emitter.rs::the_clip_the_picker_chooses_is_the_event_that_starts | new: crates/plugins/runtime/audio/src/logic/emitter.rs::the_clip_the_picker_chooses_is_the_event_that_starts |
| audio | src/emitter.rs::a_name_the_table_does_not_hold_plays_nothing | new: crates/plugins/runtime/audio/src/logic/emitter.rs::a_name_the_table_does_not_hold_plays_nothing |
| audio | src/emitter.rs::a_file_clip_streams_the_file_on_the_group_of_its_master_and_loops_as_the_script_does | new: crates/plugins/runtime/audio/src/logic/emitter.rs::a_file_clip_streams_the_file_on_the_group_of_its_master_and_loops_as_the_script_does |
| audio | src/emitter.rs::an_emitter_with_a_position_plays_in_the_world_and_moves_its_sounds | new: crates/plugins/runtime/audio/src/logic/emitter.rs::an_emitter_with_a_position_plays_in_the_world_and_moves_its_sounds |
| audio | src/emitter.rs::an_interface_emitter_stays_on_the_screen_even_with_a_position | new: crates/plugins/runtime/audio/src/logic/emitter.rs::an_interface_emitter_stays_on_the_screen_even_with_a_position |
| audio | src/emitter.rs::stopping_by_id_by_name_and_all | new: crates/plugins/runtime/audio/src/logic/emitter.rs::stopping_by_id_by_name_and_all |
| audio | src/emitter.rs::an_emitter_does_not_claim_a_sound_another_emitter_started | new: crates/plugins/runtime/audio/src/logic/emitter.rs::an_emitter_does_not_claim_a_sound_another_emitter_started |
| audio | src/fmod/sys/mod.rs::versions_of_the_pinned_line_at_the_pinned_patch_or_later_are_supported | new: crates/plugins/runtime/audio/src/backend/fmod/sys/mod.rs::versions_of_the_pinned_line_at_the_pinned_patch_or_later_are_supported |
| audio | src/fmod/sys/mod.rs::text_stops_at_the_first_zero_byte | new: crates/plugins/runtime/audio/src/backend/fmod/sys/mod.rs::text_stops_at_the_first_zero_byte |
| audio | src/fmod/sys/table.rs::the_table_declares_exactly_the_159_functions_of_the_spec | new: crates/plugins/runtime/audio/src/backend/fmod/sys/table.rs::the_table_declares_exactly_the_159_functions_of_the_spec |
| audio | src/fmod/sys/table.rs::the_stand_in_table_answers_every_call_with_the_test_result | new: crates/plugins/runtime/audio/src/backend/fmod/sys/table.rs::the_stand_in_table_answers_every_call_with_the_test_result |
| audio | src/fmod/sys/types.rs::struct_sizes_match_the_documented_layouts | new: crates/plugins/runtime/audio/src/backend/fmod/sys/types.rs::struct_sizes_match_the_documented_layouts |
| audio | src/fmod/sys/types.rs::a_null_address_is_no_handle | new: crates/plugins/runtime/audio/src/backend/fmod/sys/types.rs::a_null_address_is_no_handle |
| audio | src/fmod/tests.rs::the_output_is_set_before_the_studio_system_starts | new: crates/plugins/runtime/audio/src/backend/fmod/tests.rs::the_output_is_set_before_the_studio_system_starts |
| audio | src/fmod/tests.rs::the_output_types_are_the_no_sound_ones_unless_a_device_is_asked_for | new: crates/plugins/runtime/audio/src/backend/fmod/tests.rs::the_output_types_are_the_no_sound_ones_unless_a_device_is_asked_for |
| audio | src/fmod/tests.rs::a_library_of_another_line_or_an_older_patch_is_refused_before_anything_is_created | new: crates/plugins/runtime/audio/src/backend/fmod/tests.rs::a_library_of_another_line_or_an_older_patch_is_refused_before_anything_is_created |
| audio | src/fmod/tests.rs::a_no_sound_request_that_the_library_does_not_honour_is_refused | new: crates/plugins/runtime/audio/src/backend/fmod/tests.rs::a_no_sound_request_that_the_library_does_not_honour_is_refused |
| audio | src/fmod/tests.rs::a_later_patch_of_the_pinned_line_is_accepted | new: crates/plugins/runtime/audio/src/backend/fmod/tests.rs::a_later_patch_of_the_pinned_line_is_accepted |
| audio | src/fmod/tests.rs::loading_banks_reads_the_events_buses_volume_handles_and_shared_parameters | new: crates/plugins/runtime/audio/src/backend/fmod/tests.rs::loading_banks_reads_the_events_buses_volume_handles_and_shared_parameters |
| audio | src/fmod/tests.rs::a_bank_that_fails_to_load_is_named_in_the_report | new: crates/plugins/runtime/audio/src/backend/fmod/tests.rs::a_bank_that_fails_to_load_is_named_in_the_report |
| audio | src/fmod/tests.rs::playing_an_event_places_it_and_sets_its_parameters_before_it_starts_and_releases_it_after | new: crates/plugins/runtime/audio/src/backend/fmod/tests.rs::playing_an_event_places_it_and_sets_its_parameters_before_it_starts_and_releases_it_after |
| audio | src/fmod/tests.rs::an_event_no_bank_holds_is_counted_as_unknown_not_as_an_error | new: crates/plugins/runtime/audio/src/backend/fmod/tests.rs::an_event_no_bank_holds_is_counted_as_unknown_not_as_an_error |
| audio | src/fmod/tests.rs::a_sound_that_ended_is_dropped_from_the_playing_set_on_the_next_update | new: crates/plugins/runtime/audio/src/backend/fmod/tests.rs::a_sound_that_ended_is_dropped_from_the_playing_set_on_the_next_update |
| audio | src/fmod/tests.rs::stopping_passes_the_mode_to_the_library | new: crates/plugins/runtime/audio/src/backend/fmod/tests.rs::stopping_passes_the_mode_to_the_library |
| audio | src/fmod/tests.rs::mix_and_shared_parameter_requests_reach_the_library_by_name | new: crates/plugins/runtime/audio/src/backend/fmod/tests.rs::mix_and_shared_parameter_requests_reach_the_library_by_name |
| audio | src/fmod/tests.rs::a_vca_or_bus_the_banks_lack_is_a_counted_error_and_nothing_more | new: crates/plugins/runtime/audio/src/backend/fmod/tests.rs::a_vca_or_bus_the_banks_lack_is_a_counted_error_and_nothing_more |
| audio | src/fmod/tests.rs::a_loose_file_streams_on_a_named_group_and_is_released_when_it_ends | new: crates/plugins/runtime/audio/src/backend/fmod/tests.rs::a_loose_file_streams_on_a_named_group_and_is_released_when_it_ends |
| audio | src/fmod/tests.rs::the_backend_runs_on_its_own_thread_from_start_to_shutdown | new: crates/plugins/runtime/audio/src/backend/fmod/tests.rs::the_backend_runs_on_its_own_thread_from_start_to_shutdown |
| audio | src/fmod/tests.rs::a_backend_whose_library_is_refused_does_not_start | new: crates/plugins/runtime/audio/src/backend/fmod/tests.rs::a_backend_whose_library_is_refused_does_not_start |
| audio | src/fmod/tests.rs::after_shutdown_every_call_is_ignored | new: crates/plugins/runtime/audio/src/backend/fmod/tests.rs::after_shutdown_every_call_is_ignored |
| audio | src/fmod/tests.rs::pose_updates_are_dropped_and_counted_when_the_audio_thread_falls_behind | new: crates/plugins/runtime/audio/src/backend/fmod/tests.rs::pose_updates_are_dropped_and_counted_when_the_audio_thread_falls_behind |
| audio | src/ids.rs::ids_count_up_from_one_and_zero_names_no_sound | new: crates/plugins/runtime/audio/src/logic/ids.rs::ids_count_up_from_one_and_zero_names_no_sound |
| audio | src/mode.rs::mode_texts_parse_in_any_letter_case | new: crates/plugins/runtime/audio/src/backend/mode.rs::mode_texts_parse_in_any_letter_case |
| audio | src/mode.rs::with_nothing_set_the_mode_is_off | new: crates/plugins/runtime/audio/src/backend/mode.rs::with_nothing_set_the_mode_is_off |
| audio | src/mode.rs::the_environment_variable_wins_over_the_setting | new: crates/plugins/runtime/audio/src/backend/mode.rs::the_environment_variable_wins_over_the_setting |
| audio | src/mode.rs::a_text_that_names_no_mode_runs_silent_and_says_so | new: crates/plugins/runtime/audio/src/backend/mode.rs::a_text_that_names_no_mode_runs_silent_and_says_so |
| audio | src/mode.rs::off_opens_the_silent_backend | new: crates/plugins/runtime/audio/src/backend/mode.rs::off_opens_the_silent_backend |
| audio | src/mode.rs::a_mode_that_needs_fmod_but_finds_none_runs_silent_and_says_why | new: crates/plugins/runtime/audio/src/backend/mode.rs::a_mode_that_needs_fmod_but_finds_none_runs_silent_and_says_why |
| audio | src/pose.rs::a_pose_at_a_position_stands_still_and_faces_the_neutral_way | new: crates/plugins/runtime/audio/src/logic/pose.rs::a_pose_at_a_position_stands_still_and_faces_the_neutral_way |
| audio | src/recording.rs::the_log_keeps_every_call_in_order_with_the_ids_handed_out | new: crates/plugins/runtime/audio/src/backend/recording.rs::the_log_keeps_every_call_in_order_with_the_ids_handed_out |
| audio | src/recording.rs::the_recording_backend_behaves_like_the_silent_one | new: crates/plugins/runtime/audio/src/backend/recording.rs::the_recording_backend_behaves_like_the_silent_one |
| audio | src/silent.rs::the_silent_backend_remembers_volume_and_one_listener_per_player | new: crates/plugins/runtime/audio/src/backend/silent.rs::the_silent_backend_remembers_volume_and_one_listener_per_player |
| audio | src/silent.rs::a_one_shot_ends_after_its_length_and_a_loop_runs_until_stopped | new: crates/plugins/runtime/audio/src/backend/silent.rs::a_one_shot_ends_after_its_length_and_a_loop_runs_until_stopped |
| audio | src/silent.rs::an_event_the_banks_do_not_hold_still_gets_an_id_and_ends_after_the_default_time | new: crates/plugins/runtime/audio/src/backend/silent.rs::an_event_the_banks_do_not_hold_still_gets_an_id_and_ends_after_the_default_time |
| audio | src/silent.rs::an_ended_sound_is_not_confused_with_a_later_one | new: crates/plugins/runtime/audio/src/backend/silent.rs::an_ended_sound_is_not_confused_with_a_later_one |
| audio | src/silent.rs::what_a_sound_is_told_is_kept_while_it_plays | new: crates/plugins/runtime/audio/src/backend/silent.rs::what_a_sound_is_told_is_kept_while_it_plays |
| audio | src/silent.rs::pausing_holds_time_still | new: crates/plugins/runtime/audio/src/backend/silent.rs::pausing_holds_time_still |
| audio | src/silent.rs::a_loose_file_loops_when_asked_to_and_ends_otherwise | new: crates/plugins/runtime/audio/src/backend/silent.rs::a_loose_file_loops_when_asked_to_and_ends_otherwise |
| audio | src/silent.rs::nothing_works_after_shutdown | new: crates/plugins/runtime/audio/src/backend/silent.rs::nothing_works_after_shutdown |
| audio | src/silent.rs::listener_count_trims_and_pads_the_listeners | new: crates/plugins/runtime/audio/src/backend/silent.rs::listener_count_trims_and_pads_the_listeners |
| audio | src/silent.rs::mix_and_global_settings_are_remembered | new: crates/plugins/runtime/audio/src/backend/silent.rs::mix_and_global_settings_are_remembered |
| audio | src/sound_table.rs::a_sound_with_no_clip_is_not_in_the_table | new: crates/plugins/runtime/audio/src/logic/sound_table.rs::a_sound_with_no_clip_is_not_in_the_table |
| audio | src/sound_table.rs::a_sound_inserted_again_replaces_the_earlier_one_in_its_place | new: crates/plugins/runtime/audio/src/logic/sound_table.rs::a_sound_inserted_again_replaces_the_earlier_one_in_its_place |
| audio | src/sound_table.rs::categories_are_sorted_and_lists_follow_table_order | new: crates/plugins/runtime/audio/src/logic/sound_table.rs::categories_are_sorted_and_lists_follow_table_order |
| audio | src/sound_table.rs::masters_are_written_with_exact_case | new: crates/plugins/runtime/audio/src/logic/sound_table.rs::masters_are_written_with_exact_case |
| client | src/audio.rs::with_nothing_written_down_and_no_variable_the_client_is_silent | new: crates/plugins/runtime/audio/src/backend/choice.rs::with_nothing_written_down_and_no_variable_the_choice_is_silent |
| client | src/audio.rs::the_variable_wins_over_the_file_and_the_command_line | new: crates/plugins/runtime/audio/src/backend/choice.rs::the_variable_wins_over_the_file_and_the_command_line |
| client | src/audio.rs::the_fmod_folder_defaults_to_the_install_and_the_settings_can_move_it | new: crates/plugins/runtime/audio/src/backend/choice.rs::the_fmod_folder_defaults_to_the_install_and_the_settings_can_move_it |
| client | src/audio.rs::a_variable_that_names_no_mode_runs_silent_and_says_so | new: crates/plugins/runtime/audio/src/backend/choice.rs::a_variable_that_names_no_mode_runs_silent_and_says_so |
| client | src/audio.rs::a_bad_setting_is_an_error_not_sound | new: crates/plugins/runtime/audio/src/backend/choice.rs::a_bad_setting_is_an_error_not_sound |
| client | src/audio.rs::a_mode_that_needs_fmod_but_finds_none_runs_silent_and_says_why | new: crates/plugins/runtime/audio/src/backend/mode.rs::a_mode_that_needs_fmod_but_finds_none_runs_silent_and_says_why |
| client | src/audio.rs::losing_focus_pauses_once_and_gaining_it_resumes | new: crates/plugins/runtime/audio/src/ecs/resources/audio_device.rs::losing_focus_pauses_once_and_gaining_it_resumes |
| client | src/audio.rs::a_shutdown_that_stops_in_time_is_clean_and_one_that_hangs_is_left_behind | new: crates/plugins/runtime/audio/src/ecs/resources/audio_device.rs::a_shutdown_that_stops_in_time_is_clean_and_one_that_hangs_is_left_behind |
| client | src/audio.rs::shutting_down_twice_is_harmless | new: crates/plugins/runtime/audio/src/ecs/resources/audio_device.rs::shutting_down_twice_is_harmless |
| client | src/credits.rs::the_credits_name_fmod_and_its_maker | new: crates/plugins/runtime/audio/src/logic/credits.rs::the_credits_name_fmod_and_its_maker |
| client | src/display.rs::vsync_waits_for_the_refresh | new: crates/plugins/runtime/renderer/window/src/display.rs::vsync_waits_for_the_refresh |
| client | src/display.rs::without_vsync_the_display_is_not_waited_for_when_it_allows_it | new: crates/plugins/runtime/renderer/window/src/display.rs::without_vsync_the_display_is_not_waited_for_when_it_allows_it |
| client | src/options.rs::flags_are_read_with_their_values | new: crates/apps/client/src/args.rs::the_old_flags_are_read_with_their_values |
| client | src/options.rs::the_renderer_defaults_to_vanilla_and_can_be_named | new: crates/apps/client/src/args.rs::the_renderer_defaults_to_vanilla_and_can_be_named |
| client | src/options.rs::a_bare_scene_name_is_a_file_of_the_scene_folder | new: crates/apps/client/src/args.rs::a_bare_scene_name_is_a_file_of_the_scene_folder |
| client | src/options.rs::the_adapter_can_be_named | new: crates/apps/client/src/args.rs::the_adapter_can_be_named |
| client | src/options.rs::mistakes_are_reported | new: crates/apps/client/src/args.rs::bad_values_and_unknown_flags_are_errors |
| client | src/options.rs::settings_flags_are_collected_in_order | new: crates/apps/client/src/args.rs::settings_and_the_profile_become_pairs_in_order |
| client | src/options.rs::help_is_not_an_error | dropped: the help is clap's (--help prints it and exits 0), not our code |
| client | src/scene.rs::the_canvas_has_half_a_window_of_margin_on_every_side | new: crates/plugins/runtime/renderer/shared/src/logic/frame/canvas_area.rs::the_canvas_has_half_a_window_of_margin_on_every_side |
| client | src/scene.rs::a_small_changed_region_is_a_part_of_the_canvas_in_its_own_pixels | new: crates/plugins/runtime/renderer/shared/src/logic/frame/canvas_area.rs::a_small_changed_region_is_a_part_of_the_canvas_in_its_own_pixels |
| client | src/scene.rs::a_region_that_is_most_of_the_canvas_is_not_worth_redrawing_and_one_outside_it_is_nothing | new: crates/plugins/runtime/renderer/shared/src/logic/frame/canvas_area.rs::a_region_that_is_most_of_the_canvas_is_not_worth_redrawing_and_one_outside_it_is_nothing |
| client | src/scene.rs::a_large_window_gets_less_margin_and_the_canvas_stays_within_the_gpu_limit | new: crates/plugins/runtime/renderer/shared/src/logic/frame/canvas_area.rs::a_large_window_gets_less_margin_and_the_canvas_stays_within_the_gpu_limit |
| client | src/scene.rs::a_reduced_budget_gives_a_quarter_window_of_margin_within_the_smaller_side | new: crates/plugins/runtime/renderer/shared/src/logic/frame/canvas_area.rs::a_reduced_budget_gives_a_quarter_window_of_margin_within_the_smaller_side |
| client | src/scene.rs::the_budget_of_a_fake_small_gpu_limit_is_the_reduced_one_and_the_canvas_fits_it | new: crates/plugins/runtime/renderer/shared/src/logic/frame/canvas_area.rs::the_budget_of_a_fake_small_gpu_limit_is_the_reduced_one_and_the_canvas_fits_it |
| client | src/timing.rs::the_summary_separates_the_first_picture_from_the_later_ones | new: crates/plugins/runtime/renderer/window/src/logic/timing.rs::the_summary_separates_the_first_picture_from_the_later_ones |
| client | src/timing.rs::an_empty_set_has_no_statistics | new: crates/plugins/runtime/renderer/window/src/logic/timing.rs::an_empty_set_has_no_statistics |
| client | src/view.rs::a_world_step_made_from_a_screen_step_lands_on_it | new: crates/plugins/runtime/camera/src/logic/camera.rs::dragging_moves_the_world_with_the_mouse |
| client | src/view.rs::w_pans_the_picture_up_and_d_pans_it_right | new: crates/plugins/runtime/camera/src/logic/camera.rs::up_pans_the_picture_up_and_right_pans_it_right |
| client | src/view.rs::two_keys_together_move_diagonally_at_the_same_speed | new: crates/plugins/runtime/camera/src/logic/camera.rs::two_directions_together_move_diagonally_at_the_same_speed |
| client | src/view.rs::opposite_keys_cancel_and_releasing_stops_the_pan | new: crates/plugins/runtime/camera/src/logic/camera.rs |
| client | src/view.rs::a_held_key_does_not_pan_without_an_update | new: crates/plugins/runtime/camera/tests/controls.rs::a_held_key_does_not_pan_in_a_frame_with_no_update |
| client | src/view.rs::the_wheel_zooms_in_away_from_the_user_and_out_toward_the_user | new: crates/plugins/runtime/camera/tests/controls.rs::the_wheel_zooms_in_away_from_the_user_and_out_toward_the_user_one_step_per_event |
| client | src/view.rs::the_zoom_changes_the_picture_only_when_the_level_changes | new: crates/plugins/runtime/camera/src/logic/camera.rs |
| client | src/view.rs::dragging_moves_the_world_with_the_mouse | new: crates/plugins/runtime/camera/src/logic/camera.rs |
| client | src/view.rs::moving_the_mouse_without_a_drag_or_after_release_does_nothing | new: crates/plugins/runtime/camera/src/logic/camera.rs |
| client | src/view.rs::a_drag_moves_further_in_the_world_when_zoomed_out | new: crates/plugins/runtime/camera/src/logic/camera.rs |
| client | src/view.rs::losing_focus_lets_go_of_the_keys | new: crates/plugins/core/window/tests/flush.rs::losing_focus_lets_go_of_held_keys_and_buttons |
| client | src/view.rs::reset_returns_to_the_start_position_and_zoom | new: crates/plugins/runtime/camera/src/logic/camera.rs |
| client | src/view.rs::plus_and_minus_step_the_zoom_and_key_repeats_are_ignored | new: crates/plugins/runtime/camera/tests/controls.rs::plus_and_minus_step_the_zoom |
| client | src/views.rs::the_renderer_option_names_the_views | new: crates/plugins/runtime/renderer/window/src/renderer_choice.rs |
| client | src/zoom.rs::normal_is_a_factor_of_one | new: crates/plugins/runtime/camera/src/logic/zoom.rs::normal_is_a_factor_of_one |
| client | src/zoom.rs::stepping_in_goes_to_smaller_factors_and_stops_at_the_closest | new: crates/plugins/runtime/camera/src/logic/zoom.rs::stepping_in_goes_to_smaller_factors_and_stops_at_the_closest |
| client | src/zoom.rs::stepping_out_visits_every_factor_up_to_two_and_a_half | new: crates/plugins/runtime/camera/src/logic/zoom.rs::stepping_out_visits_every_factor_up_to_two_and_a_half |
| client | src/zoom.rs::the_nearest_level_of_an_odd_factor | new: crates/plugins/runtime/camera/src/logic/zoom.rs::the_nearest_level_of_an_odd_factor |
| entities | examples/shard_bench.rs::both_designs_give_the_same_world_for_any_worker_count | dropped: benchmarks of the old store and of sharding; the new core has its own benches (crates/core/benches) and the storage spike is archived in spikes/el-store-port |
| entities | tests/dirty_and_events.rs::marking_twice_lists_the_entity_once | dropped: dirty marks are a bit and a revision per chunk (collect_dirty_chunks, tests in the save plugin) and events are mailboxes and handoffs (tests in core/tests/scheduler.rs and in each plugin); no dirty set or event queue exists in the core |
| entities | tests/dirty_and_events.rs::draining_empties_the_set_and_allows_marking_again | dropped: dirty marks are a bit and a revision per chunk (collect_dirty_chunks, tests in the save plugin) and events are mailboxes and handoffs (tests in core/tests/scheduler.rs and in each plugin); no dirty set or event queue exists in the core |
| entities | tests/dirty_and_events.rs::entities_despawned_before_the_drain_are_dropped | dropped: dirty marks are a bit and a revision per chunk (collect_dirty_chunks, tests in the save plugin) and events are mailboxes and handoffs (tests in core/tests/scheduler.rs and in each plugin); no dirty set or event queue exists in the core |
| entities | tests/dirty_and_events.rs::a_new_entity_in_a_reused_slot_is_not_confused_with_the_old_one | dropped: dirty marks are a bit and a revision per chunk (collect_dirty_chunks, tests in the save plugin) and events are mailboxes and handoffs (tests in core/tests/scheduler.rs and in each plugin); no dirty set or event queue exists in the core |
| entities | tests/dirty_and_events.rs::per_kind_sets_keep_kinds_apart | dropped: dirty marks are a bit and a revision per chunk (collect_dirty_chunks, tests in the save plugin) and events are mailboxes and handoffs (tests in core/tests/scheduler.rs and in each plugin); no dirty set or event queue exists in the core |
| entities | tests/dirty_and_events.rs::parallel_marks_merge_into_one_deduplicated_result_in_worker_order | dropped: dirty marks are a bit and a revision per chunk (collect_dirty_chunks, tests in the save plugin) and events are mailboxes and handoffs (tests in core/tests/scheduler.rs and in each plugin); no dirty set or event queue exists in the core |
| entities | tests/dirty_and_events.rs::events_sent_in_one_phase_are_readable_only_after_the_boundary | dropped: dirty marks are a bit and a revision per chunk (collect_dirty_chunks, tests in the save plugin) and events are mailboxes and handoffs (tests in core/tests/scheduler.rs and in each plugin); no dirty set or event queue exists in the core |
| entities | tests/handle_migration.rs::handle_is_valid_after_the_entity_moves_to_another_shard | dropped: shards and migration between them are gone (one hecs world, 7.7); a stale id is hecs's own generation check |
| entities | tests/handle_migration.rs::every_component_and_tag_comes_along | dropped: shards and migration between them are gone (one hecs world, 7.7); a stale id is hecs's own generation check |
| entities | tests/handle_migration.rs::the_old_shard_no_longer_holds_the_entity | dropped: shards and migration between them are gone (one hecs world, 7.7); a stale id is hecs's own generation check |
| entities | tests/handle_migration.rs::moving_back_and_forth_many_times_keeps_the_handle_and_its_data | dropped: shards and migration between them are gone (one hecs world, 7.7); a stale id is hecs's own generation check |
| entities | tests/handle_migration.rs::moving_to_the_shard_it_is_in_changes_nothing | dropped: shards and migration between them are gone (one hecs world, 7.7); a stale id is hecs's own generation check |
| entities | tests/handle_migration.rs::migration_to_a_shard_that_does_not_exist_is_refused_and_the_entity_stays | dropped: shards and migration between them are gone (one hecs world, 7.7); a stale id is hecs's own generation check |
| entities | tests/handle_migration.rs::handle_is_stale_after_despawn_whether_or_not_the_entity_moved | dropped: shards and migration between them are gone (one hecs world, 7.7); a stale id is hecs's own generation check |
| entities | tests/handle_migration.rs::a_reused_slot_never_gives_a_stale_handle_the_new_entity | dropped: shards and migration between them are gone (one hecs world, 7.7); a stale id is hecs's own generation check |
| entities | tests/handle_migration.rs::a_handle_of_the_wrong_kind_is_refused_before_and_after_a_migration | dropped: shards and migration between them are gone (one hecs world, 7.7); a stale id is hecs's own generation check |
| entities | tests/handle_migration.rs::a_handle_that_was_never_issued_is_stale | dropped: shards and migration between them are gone (one hecs world, 7.7); a stale id is hecs's own generation check |
| entities | tests/handle_migration.rs::a_dirty_mark_made_before_a_migration_is_found_after_it | dropped: shards and migration between them are gone (one hecs world, 7.7); a stale id is hecs's own generation check |
| entities | tests/handle_migration.rs::entities_spawned_by_commands_get_handles_that_follow_them | dropped: shards and migration between them are gone (one hecs world, 7.7); a stale id is hecs's own generation check |
| entities | tests/handle_migration.rs::deferred_despawn_makes_the_handle_stale_and_frees_its_slot_for_a_new_generation | dropped: shards and migration between them are gone (one hecs world, 7.7); a stale id is hecs's own generation check |
| entities | tests/handle_migration.rs::a_reserved_handle_becomes_valid_when_its_spawn_is_applied | dropped: shards and migration between them are gone (one hecs world, 7.7); a stale id is hecs's own generation check |
| entities | tests/handle_migration.rs::handles_are_small | dropped: shards and migration between them are gone (one hecs world, 7.7); a stale id is hecs's own generation check |
| entities | tests/handle_migration.rs::random_churn_never_confuses_two_entities | dropped: shards and migration between them are gone (one hecs world, 7.7); a stale id is hecs's own generation check |
| entities | tests/handles_and_commands.rs::spawned_entity_can_be_read_and_changed_through_its_id | new: crates/core/tests/scheduler.rs::a_spawned_entity_can_be_used_before_the_boundary |
| entities | tests/handles_and_commands.rs::handle_reports_the_kind_it_was_spawned_with | dropped: Handle, kind, reservation and raw-form types are not in the new core (ecs.md 24); hecs::Entity carries a generation, so a stale id never reads the entity that took its slot (also tested through the Lua handles: plugins/runtime/lua/tests/handles.rs) |
| entities | tests/handles_and_commands.rs::handle_to_despawned_entity_is_stale_not_a_different_entity | dropped: Handle, kind, reservation and raw-form types are not in the new core (ecs.md 24); hecs::Entity carries a generation, so a stale id never reads the entity that took its slot (also tested through the Lua handles: plugins/runtime/lua/tests/handles.rs) |
| entities | tests/handles_and_commands.rs::handle_stays_stale_after_its_slot_is_reused | dropped: Handle, kind, reservation and raw-form types are not in the new core (ecs.md 24); hecs::Entity carries a generation, so a stale id never reads the entity that took its slot (also tested through the Lua handles: plugins/runtime/lua/tests/handles.rs) |
| entities | tests/handles_and_commands.rs::handle_with_the_wrong_kind_is_refused | dropped: Handle, kind, reservation and raw-form types are not in the new core (ecs.md 24); hecs::Entity carries a generation, so a stale id never reads the entity that took its slot (also tested through the Lua handles: plugins/runtime/lua/tests/handles.rs) |
| entities | tests/handles_and_commands.rs::raw_forms_round_trip_and_reject_impossible_values | dropped: Handle, kind, reservation and raw-form types are not in the new core (ecs.md 24); hecs::Entity carries a generation, so a stale id never reads the entity that took its slot (also tested through the Lua handles: plugins/runtime/lua/tests/handles.rs) |
| entities | tests/handles_and_commands.rs::missing_component_is_reported_for_a_live_entity | dropped: Handle, kind, reservation and raw-form types are not in the new core (ecs.md 24); hecs::Entity carries a generation, so a stale id never reads the entity that took its slot (also tested through the Lua handles: plugins/runtime/lua/tests/handles.rs) |
| entities | tests/handles_and_commands.rs::deferred_spawn_is_invisible_until_the_boundary | new: crates/core/tests/scheduler.rs::commands_apply_at_the_boundary_after_the_stage |
| entities | tests/handles_and_commands.rs::deferred_changes_wait_for_the_boundary_while_a_query_runs | new: crates/core/tests/scheduler.rs::commands_apply_at_the_boundary_after_the_stage |
| entities | tests/handles_and_commands.rs::reserved_entity_has_an_id_before_it_exists_for_queries | dropped: Handle, kind, reservation and raw-form types are not in the new core (ecs.md 24); hecs::Entity carries a generation, so a stale id never reads the entity that took its slot (also tested through the Lua handles: plugins/runtime/lua/tests/handles.rs) |
| entities | tests/handles_and_commands.rs::spawning_into_a_reservation_of_another_kind_is_refused | dropped: Handle, kind, reservation and raw-form types are not in the new core (ecs.md 24); hecs::Entity carries a generation, so a stale id never reads the entity that took its slot (also tested through the Lua handles: plugins/runtime/lua/tests/handles.rs) |
| entities | tests/handles_and_commands.rs::commands_for_a_despawned_entity_do_not_touch_its_slot_successor | dropped: Handle, kind, reservation and raw-form types are not in the new core (ecs.md 24); hecs::Entity carries a generation, so a stale id never reads the entity that took its slot (also tested through the Lua handles: plugins/runtime/lua/tests/handles.rs) |
| entities | tests/handles_and_commands.rs::deferred_despawn_and_tags_apply_in_recorded_order | new: crates/core/tests/scheduler.rs::commands_apply_at_the_boundary_after_the_stage |
| entities | tests/handles_and_commands.rs::immediate_tag_changes_report_what_happened | dropped: Handle, kind, reservation and raw-form types are not in the new core (ecs.md 24); hecs::Entity carries a generation, so a stale id never reads the entity that took its slot (also tested through the Lua handles: plugins/runtime/lua/tests/handles.rs) |
| entities | tests/handles_and_commands.rs::query_mut_changes_every_matching_entity_and_kind_filters_work | dropped: Handle, kind, reservation and raw-form types are not in the new core (ecs.md 24); hecs::Entity carries a generation, so a stale id never reads the entity that took its slot (also tested through the Lua handles: plugins/runtime/lua/tests/handles.rs) |
| entities | tests/handles_and_commands.rs::bundles_of_different_sizes_spawn | dropped: Handle, kind, reservation and raw-form types are not in the new core (ecs.md 24); hecs::Entity carries a generation, so a stale id never reads the entity that took its slot (also tested through the Lua handles: plugins/runtime/lua/tests/handles.rs) |
| items | src/capacity.rs::free_containers_read_at_most_100_and_negative_values_as_set | new: crates/plugins/simulation/items/src/logic/capacity.rs::free_containers_read_at_most_100_and_negative_values_as_set |
| items | src/capacity.rs::a_heavy_bag_reads_a_negative_capacity | new: crates/plugins/simulation/items/src/logic/capacity.rs::a_heavy_bag_reads_a_negative_capacity |
| items | src/capacity.rs::trait_examples_from_the_spec | new: crates/plugins/simulation/items/src/logic/capacity.rs::trait_examples_from_the_spec |
| items | src/capacity.rs::weight_reduction_is_limited_to_0_to_100 | new: crates/plugins/simulation/items/src/logic/capacity.rs::weight_reduction_is_limited_to_0_to_100 |
| items | src/condition.rs::a_new_item_has_its_maximum_condition_and_the_scripts_chance | new: crates/plugins/simulation/items/src/logic/condition.rs::a_new_item_has_its_maximum_condition_and_the_scripts_chance |
| items | src/condition.rs::setting_the_condition_limits_it_to_zero_and_the_maximum | new: crates/plugins/simulation/items/src/logic/condition.rs::setting_the_condition_limits_it_to_zero_and_the_maximum |
| items | src/condition.rs::a_maximum_of_zero_holds_every_condition_at_zero | new: crates/plugins/simulation/items/src/logic/condition.rs::a_maximum_of_zero_holds_every_condition_at_zero |
| items | src/drainable.rs::a_use_delta_of_a_tenth_gives_ten_uses | new: crates/plugins/simulation/items/src/logic/drainable.rs::a_use_delta_of_a_tenth_gives_ten_uses |
| items | src/drainable.rs::using_up_a_plain_drainable_leaves_the_container | new: crates/plugins/simulation/items/src/logic/drainable.rs::using_up_a_plain_drainable_leaves_the_container |
| items | src/drainable.rs::a_depleted_keep_on_deplete_item_counts_below_zero_unless_the_quirk_is_off | new: crates/plugins/simulation/items/src/logic/drainable.rs::a_depleted_keep_on_deplete_item_counts_below_zero_unless_the_quirk_is_off |
| items | src/drainable.rs::weight_runs_between_the_empty_weight_and_the_script_weight | new: crates/plugins/simulation/items/src/logic/drainable.rs::weight_runs_between_the_empty_weight_and_the_script_weight |
| items | src/fluid_spawn.rs::initial_amount_bounds_follow_the_keys | new: crates/plugins/simulation/items/src/logic/fluid_spawn.rs::initial_amount_bounds_follow_the_keys |
| items | src/fluid_spawn.rs::draws_are_uniform_between_the_bounds | new: crates/plugins/simulation/items/src/logic/fluid_spawn.rs::draws_are_uniform_between_the_bounds |
| items | src/fluids/tests.rs::adding_is_limited_to_the_room_left_and_ignores_zero_and_negative_amounts | new: crates/plugins/simulation/items/src/logic/fluids/tests.rs::adding_is_limited_to_the_room_left_and_ignores_zero_and_negative_amounts |
| items | src/fluids/tests.rs::removing_takes_every_fluid_in_proportion_to_its_share | new: crates/plugins/simulation/items/src/logic/fluids/tests.rs::removing_takes_every_fluid_in_proportion_to_its_share |
| items | src/fluids/tests.rs::blood_blends_with_water_but_not_beer_or_petrol_and_petrol_only_with_itself | new: crates/plugins/simulation/items/src/logic/fluids/tests.rs::blood_blends_with_water_but_not_beer_or_petrol_and_petrol_only_with_itself |
| items | src/fluids/tests.rs::with_quirk_q085_off_an_empty_whitelist_allows_nothing_but_the_fluid_itself | new: crates/plugins/simulation/items/src/logic/fluids/tests.rs::with_quirk_q085_off_an_empty_whitelist_allows_nothing_but_the_fluid_itself |
| items | src/fluids/tests.rs::shrinking_q083_cuts_only_after_a_read_and_by_the_old_capacity | new: crates/plugins/simulation/items/src/logic/fluids/tests.rs::shrinking_q083_cuts_only_after_a_read_and_by_the_old_capacity |
| items | src/fluids/tests.rs::shrinking_with_quirk_q083_off_always_fits_the_contents_to_the_new_capacity | new: crates/plugins/simulation/items/src/logic/fluids/tests.rs::shrinking_with_quirk_q083_off_always_fits_the_contents_to_the_new_capacity |
| items | src/fluids/tests.rs::a_total_just_below_capacity_reads_as_full_unless_quirk_q086_is_off | new: crates/plugins/simulation/items/src/logic/fluids/tests.rs::a_total_just_below_capacity_reads_as_full_unless_quirk_q086_is_off |
| items | src/fluids/tests.rs::transfer_moves_the_smallest_of_the_amount_asked_the_source_and_the_room | new: crates/plugins/simulation/items/src/logic/fluids/tests.rs::transfer_moves_the_smallest_of_the_amount_asked_the_source_and_the_room |
| items | src/food/aging.rs::the_world_clock_counts_from_seven_in_the_morning | new: crates/plugins/simulation/items/src/logic/food/aging.rs::the_world_clock_counts_from_seven_in_the_morning |
| items | src/food/aging.rs::the_clock_reading_goes_back_from_the_world_age | new: crates/plugins/simulation/items/src/logic/food/aging.rs::the_clock_reading_goes_back_from_the_world_age |
| items | src/food/aging.rs::a_day_at_the_default_speed_adds_a_day_of_age | new: crates/plugins/simulation/items/src/logic/food/aging.rs::a_day_at_the_default_speed_adds_a_day_of_age |
| items | src/food/aging.rs::the_clock_going_back_adds_nothing_and_resets_the_mark | new: crates/plugins/simulation/items/src/logic/food/aging.rs::the_clock_going_back_adds_nothing_and_resets_the_mark |
| items | src/food/aging.rs::an_unpowered_fridge_counts_a_fifth_of_the_time_until_the_power_shuts_off | new: crates/plugins/simulation/items/src/logic/food/aging.rs::an_unpowered_fridge_counts_a_fifth_of_the_time_until_the_power_shuts_off |
| items | src/food/aging.rs::option_tables_run_from_the_slowest_to_fastest_setting | new: crates/plugins/simulation/items/src/logic/food/aging.rs::option_tables_run_from_the_slowest_to_fastest_setting |
| items | src/food/state.rs::states_change_at_the_two_thresholds | new: crates/plugins/simulation/items/src/logic/food/state.rs::states_change_at_the_two_thresholds |
| items | src/food/values.rs::fresh_cooked_and_burnt_apples_follow_the_spec_example | new: crates/plugins/simulation/items/src/logic/food/values.rs::fresh_cooked_and_burnt_apples_follow_the_spec_example |
| items | src/food/values.rs::rotten_cooked_food_keeps_the_cooked_value_unless_quirk_q087_is_off | new: crates/plugins/simulation/items/src/logic/food/values.rs::rotten_cooked_food_keeps_the_cooked_value_unless_quirk_q087_is_off |
| items | src/food/values.rs::spoiled_hunger_never_shrinks_below_a_hundredth | new: crates/plugins/simulation/items/src/logic/food/values.rs::spoiled_hunger_never_shrinks_below_a_hundredth |
| items | src/food/values.rs::boredom_additions_stack_for_burnt_and_rotten_food | new: crates/plugins/simulation/items/src/logic/food/values.rs::boredom_additions_stack_for_burnt_and_rotten_food |
| items | src/inventory/tests.rs::a_worn_bag_counts_its_load_reduced_and_its_own_weight_by_0_3 | new: crates/plugins/simulation/items/src/logic/inventory/tests.rs::a_worn_bag_counts_its_load_reduced_and_its_own_weight_by_0_3 |
| items | src/inventory/tests.rs::a_store_with_a_doubled_multiplier_counts_a_worn_bag_at_twice_the_own_weight_share | new: crates/plugins/simulation/items/src/logic/inventory/tests.rs::a_store_with_a_doubled_multiplier_counts_a_worn_bag_at_twice_the_own_weight_share |
| items | src/inventory/tests.rs::a_held_bag_also_needs_room_in_the_carriers_inventory_but_a_worn_bag_does_not | new: crates/plugins/simulation/items/src/logic/inventory/tests.rs::a_held_bag_also_needs_room_in_the_carriers_inventory_but_a_worn_bag_does_not |
| items | src/inventory/tests.rs::a_size_limited_bag_takes_a_weight_of_two_and_refuses_2_01 | new: crates/plugins/simulation/items/src/logic/inventory/tests.rs::a_size_limited_bag_takes_a_weight_of_two_and_refuses_2_01 |
| items | src/inventory/tests.rs::adding_does_not_check_room | new: crates/plugins/simulation/items/src/logic/inventory/tests.rs::adding_does_not_check_room |
| items | src/inventory/tests.rs::an_item_moved_to_another_container_leaves_the_first | new: crates/plugins/simulation/items/src/logic/inventory/tests.rs::an_item_moved_to_another_container_leaves_the_first |
| items | src/inventory/tests.rs::a_bag_item_reads_its_capacity_limited_by_its_own_weight | new: crates/plugins/simulation/items/src/logic/inventory/tests.rs::a_bag_item_reads_its_capacity_limited_by_its_own_weight |
| items | src/inventory/tests.rs::organized_characters_get_more_room_from_a_crate_but_not_from_their_own_inventory | new: crates/plugins/simulation/items/src/logic/inventory/tests.rs::organized_characters_get_more_room_from_a_crate_but_not_from_their_own_inventory |
| items | src/loot.rs::loot_type_takes_the_first_rule_that_applies | new: crates/plugins/simulation/items/src/logic/loot.rs::loot_type_takes_the_first_rule_that_applies |
| items | src/moveable_weight.rs::moveable_weight_follows_the_sprite_rules | new: crates/plugins/simulation/items/src/logic/moveable_weight.rs::moveable_weight_follows_the_sprite_rules |
| items | src/room.rs::rounding_is_half_up_to_hundredths | new: crates/plugins/simulation/items/src/logic/room.rs::rounding_is_half_up_to_hundredths |
| items | src/room.rs::a_container_holding_9_995_refuses_0_005_in_capacity_10 | new: crates/plugins/simulation/items/src/logic/room.rs::a_container_holding_9_995_refuses_0_005_in_capacity_10 |
| items | src/room.rs::ten_items_of_a_tenth_fill_capacity_one | new: crates/plugins/simulation/items/src/logic/room.rs::ten_items_of_a_tenth_fill_capacity_one |
| items | src/room.rs::max_item_size_two_accepts_2_and_refuses_2_01 | new: crates/plugins/simulation/items/src/logic/room.rs::max_item_size_two_accepts_2_and_refuses_2_01 |
| items | src/tunables.rs::the_vanilla_table_gives_the_default | new: crates/plugins/simulation/items/src/logic/tunables.rs::the_vanilla_table_gives_the_default |
| items | src/tunables.rs::a_changed_value_is_copied | new: crates/plugins/simulation/items/src/logic/tunables.rs::a_changed_value_is_copied |
| items | src/tunables.rs::a_missing_key_is_a_start_up_error_naming_the_key | new: crates/plugins/simulation/items/src/logic/tunables.rs::a_missing_key_is_a_start_up_error_naming_the_key |
| items | src/use_rules.rs::keep_on_deplete_and_disappear_on_use_are_one_setting_last_entry_wins | new: crates/plugins/simulation/items/src/logic/use_rules.rs::keep_on_deplete_and_disappear_on_use_are_one_setting_last_entry_wins |
| items | src/use_rules.rs::every_food_item_is_a_spice_and_drainables_only_when_set | new: crates/plugins/simulation/items/src/logic/use_rules.rs::every_food_item_is_a_spice_and_drainables_only_when_set |
| items | src/use_rules.rs::skill_levels_and_discomfort | new: crates/plugins/simulation/items/src/logic/use_rules.rs::skill_levels_and_discomfort |
| items | src/weapon.rs::a_weapon_script_gives_its_numbers_and_its_category_skill | new: crates/plugins/simulation/items/src/logic/weapon.rs::a_weapon_script_gives_its_numbers_and_its_category_skill |
| items | src/weapon.rs::the_first_category_that_names_a_skill_decides_it | new: crates/plugins/simulation/items/src/logic/weapon.rs::the_first_category_that_names_a_skill_decides_it |
| items | src/weapon.rs::a_weapon_without_a_critical_chance_reads_20 | new: crates/plugins/simulation/items/src/logic/weapon.rs::a_weapon_without_a_critical_chance_reads_20 |
| items | src/weapon.rs::a_weapon_without_a_known_category_uses_the_blunt_skill | new: crates/plugins/simulation/items/src/logic/weapon.rs::a_weapon_without_a_known_category_uses_the_blunt_skill |
| items | src/weapon.rs::an_item_that_is_not_a_weapon_has_no_weapon_numbers | new: crates/plugins/simulation/items/src/logic/weapon.rs::an_item_that_is_not_a_weapon_has_no_weapon_numbers |
| items | src/weights.rs::schoolbag_with_three_items_of_two_and_a_half_weighs_2_55_held | new: crates/plugins/simulation/items/src/logic/weights.rs::schoolbag_with_three_items_of_two_and_a_half_weighs_2_55_held |
| items | src/weights.rs::a_bag_without_reduction_keeps_its_contents_whole | new: crates/plugins/simulation/items/src/logic/weights.rs::a_bag_without_reduction_keeps_its_contents_whole |
| items | src/weights.rs::a_changed_multiplier_scales_held_weights | new: crates/plugins/simulation/items/src/logic/weights.rs::a_changed_multiplier_scales_held_weights |
| items | src/weights.rs::negative_weights_become_zero | new: crates/plugins/simulation/items/src/logic/weights.rs::negative_weights_become_zero |
| items | tests/sim_cases/main.rs::every_item_case_agrees_with_the_recorded_oracle_results | new: crates/plugins/simulation/items/tests/sim_cases/main.rs::every_item_case_agrees_with_the_recorded_oracle_results |
| lua-api | src/boot/files.rs::a_file_comes_before_the_folder_of_the_same_name | new: crates/plugins/runtime/lua/src/logic/boot/files.rs::a_file_comes_before_the_folder_of_the_same_name |
| lua-api | src/boot/files.rs::letter_case_is_ignored_and_the_whole_path_is_compared | new: crates/plugins/runtime/lua/src/logic/boot/files.rs::letter_case_is_ignored_and_the_whole_path_is_compared |
| lua-api | src/boot/report.rs::reads_the_name_a_call_tripped_over | new: crates/plugins/runtime/lua/src/logic/boot/report.rs::reads_the_name_a_call_tripped_over |
| lua-api | src/boot/report.rs::reads_the_field_an_index_tripped_over | new: crates/plugins/runtime/lua/src/logic/boot/report.rs::reads_the_field_an_index_tripped_over |
| lua-api | src/boot/report.rs::other_errors_have_no_name | new: crates/plugins/runtime/lua/src/logic/boot/report.rs::other_errors_have_no_name |
| lua-api | src/boot/report.rs::short_message_drops_the_position | new: crates/plugins/runtime/lua/src/logic/boot/report.rs::short_message_drops_the_position |
| lua-api | tests/boot.rs::shared_files_run_before_server_files_and_each_folder_in_sorted_order | new: crates/plugins/runtime/lua/tests/boot.rs::shared_files_run_before_server_files_and_each_folder_in_sorted_order |
| lua-api | tests/boot.rs::a_file_that_fails_is_logged_and_the_pass_goes_on | new: crates/plugins/runtime/lua/tests/boot.rs::a_file_that_fails_is_logged_and_the_pass_goes_on |
| lua-api | tests/boot.rs::require_runs_a_file_once_ignores_letter_case_and_continues_after_a_missing_module | new: crates/plugins/runtime/lua/tests/boot.rs::require_runs_a_file_once_ignores_letter_case_and_continues_after_a_missing_module |
| lua-api | tests/boot.rs::global_functions_written_in_lua_are_listed_and_engine_ones_are_not | new: crates/plugins/runtime/lua/tests/boot.rs::global_functions_written_in_lua_are_listed_and_engine_ones_are_not |
| lua-api | tests/boot.rs::the_library_surface_is_the_games_not_the_vms | new: crates/plugins/runtime/lua/tests/boot.rs::the_library_surface_is_the_games_not_the_vms |
| lua-api | tests/boot.rs::a_missing_install_is_an_error_not_a_panic | new: crates/plugins/runtime/lua/tests/boot.rs::a_missing_install_is_an_error_not_a_panic |
| lua-api | tests/boot.rs::numbers_have_a_metatable_whose_index_finds_nothing | new: crates/plugins/runtime/lua/tests/boot.rs::numbers_have_a_metatable_whose_index_finds_nothing |
| lua-api | tests/boot.rs::the_game_side_library_members_do_what_their_names_say | new: crates/plugins/runtime/lua/tests/boot.rs::the_game_side_library_members_do_what_their_names_say |
| lua-api | tests/boot.rs::pcall_keeps_its_four_values_after_the_shim_removed_xpcall_and_debug | new: crates/plugins/runtime/lua/tests/boot.rs::pcall_keeps_its_four_values_after_the_shim_removed_xpcall_and_debug |
| lua-api | tests/handles.rs::a_live_zombie_handle_is_live_and_its_method_runs | new: crates/plugins/runtime/lua/tests/handles.rs::a_live_handle_is_live_and_its_method_runs |
| lua-api | tests/handles.rs::a_despawned_entity_gives_a_lua_error_and_a_log_entry | new: crates/plugins/runtime/lua/tests/handles.rs::a_despawned_entity_gives_a_lua_error_and_a_log_entry |
| lua-api | tests/handles.rs::an_old_handle_never_reads_the_entity_that_takes_its_slot | new: crates/plugins/runtime/lua/tests/handles.rs::an_old_handle_never_reads_the_entity_that_takes_its_slot |
| lua-api | tests/handles.rs::a_handle_claiming_the_wrong_kind_is_refused | new: crates/plugins/runtime/lua/tests/handles.rs::a_handle_claiming_the_wrong_kind_is_refused |
| lua-api | tests/handles.rs::bits_that_cannot_name_an_entity_are_stale | new: crates/plugins/runtime/lua/tests/handles.rs::bits_that_cannot_name_an_entity_are_stale |
| lua-api | tests/handles.rs::a_store_that_is_being_changed_vouches_for_nothing | new: crates/plugins/runtime/lua/tests/handles.rs::a_store_that_is_being_changed_vouches_for_nothing |
| lua-api | tests/host_api.rs::java_value_constants_print_the_text_the_list_gives_and_have_their_class | new: crates/plugins/runtime/lua/tests/host_api.rs::java_value_constants_print_the_text_the_list_gives_and_have_their_class |
| lua-api | tests/host_api.rs::interfaces_have_no_get_class_and_special_entries_have_the_keys_the_list_gives | new: crates/plugins/runtime/lua/tests/host_api.rs::interfaces_have_no_get_class_and_special_entries_have_the_keys_the_list_gives |
| lua-api | tests/host_api.rs::package_tables_hold_class_tables_and_function_holders | new: crates/plugins/runtime/lua/tests/host_api.rs::package_tables_hold_class_tables_and_function_holders |
| lua-api | tests/host_api.rs::the_process_role_and_the_holders | new: crates/plugins/runtime/lua/tests/host_api.rs::the_process_role_and_the_holders |
| lua-api | tests/host_api.rs::copy_table_copies_deeply_and_replaces_the_destination | new: crates/plugins/runtime/lua/tests/host_api.rs::copy_table_copies_deeply_and_replaces_the_destination |
| lua-api | tests/host_api.rs::handlers_run_in_the_order_added_and_a_failing_one_does_not_stop_the_rest | new: crates/plugins/runtime/lua/tests/host_api.rs::handlers_run_in_the_order_added_and_a_failing_one_does_not_stop_the_rest |
| lua-api | tests/host_api.rs::the_spawn_region_file_text_defines_a_function_with_one_region_per_map | new: crates/plugins/runtime/lua/tests/host_api.rs::the_spawn_region_file_text_defines_a_function_with_one_region_per_map |
| lua-api | tests/host_api.rs::the_start_events_are_in_the_list_in_order | new: crates/plugins/runtime/lua/tests/host_api.rs::the_start_events_are_in_the_list_in_order |
| lua-api | tests/math_digits.rs::functions_that_agree_with_the_game_on_every_recorded_input | new: crates/plugins/runtime/lua/tests/math_digits.rs::functions_that_agree_with_the_game_on_every_recorded_input |
| lua-api | tests/math_digits.rs::the_documented_last_digit_differences_stay_where_they_are | new: crates/plugins/runtime/lua/tests/math_digits.rs::the_documented_last_digit_differences_stay_where_they_are |
| lua-api | tests/os_time_date.rs::the_probe_lines_equal_the_oracles_utc_run | new: crates/plugins/runtime/lua/tests/os_time_date.rs::the_probe_lines_equal_the_oracles_utc_run |
| lua-api | tests/os_time_date.rs::probe_lines_child | new: crates/plugins/runtime/lua/tests/os_time_date.rs::probe_lines_child |
| lua-api | tests/os_time_date.rs::os_has_exactly_date_difftime_and_time | new: crates/plugins/runtime/lua/tests/os_time_date.rs::os_has_exactly_date_difftime_and_time |
| lua-api | tests/os_time_date.rs::the_current_time_is_a_number_near_the_clock | new: crates/plugins/runtime/lua/tests/os_time_date.rs::the_current_time_is_a_number_near_the_clock |
| lua-api | tests/os_time_date.rs::fields_are_cut_like_a_java_cast_and_the_table_is_left_alone | new: crates/plugins/runtime/lua/tests/os_time_date.rs::fields_are_cut_like_a_java_cast_and_the_table_is_left_alone |
| lua-api | tests/os_time_date.rs::the_day_after_the_last_old_calendar_day_is_the_first_day_of_the_new_one | new: crates/plugins/runtime/lua/tests/os_time_date.rs::the_day_after_the_last_old_calendar_day_is_the_first_day_of_the_new_one |
| lua-api | tests/os_time_date.rs::percent_c_follows_the_new_york_zone_and_the_rest_stays_utc | new: crates/plugins/runtime/lua/tests/os_time_date.rs::percent_c_follows_the_new_york_zone_and_the_rest_stays_utc |
| lua-api | tests/os_time_date.rs::percent_c_follows_the_adelaide_zone_and_the_rest_stays_utc | new: crates/plugins/runtime/lua/tests/os_time_date.rs::percent_c_follows_the_adelaide_zone_and_the_rest_stays_utc |
| lua-api | tests/os_time_date.rs::machine_zone_child | new: crates/plugins/runtime/lua/tests/os_time_date.rs::machine_zone_child |
| lua-api | tests/sim_api_smoke.rs::a_player_has_stats_that_move_with_its_update | new: crates/plugins/runtime/lua/tests/sim_api_smoke.rs::a_player_has_stats_that_move_with_its_update |
| lua-api | tests/sim_api_smoke.rs::the_same_object_is_equal_to_itself | new: crates/plugins/runtime/lua/tests/sim_api_smoke.rs::the_same_object_is_equal_to_itself |
| lua-api | tests/sim_api_smoke.rs::a_clock_and_multiplier_written_by_a_script_are_read_back | new: crates/plugins/runtime/lua/tests/sim_api_smoke.rs::a_clock_and_multiplier_written_by_a_script_are_read_back |
| lua-api | tests/sim_api_smoke.rs::an_option_written_through_its_object_is_read_back_and_an_unknown_one_is_nil | new: crates/plugins/runtime/lua/tests/sim_api_smoke.rs::an_option_written_through_its_object_is_read_back_and_an_unknown_one_is_nil |
| lua-api | tests/sim_api_smoke.rs::an_enum_member_prints_as_its_name | new: crates/plugins/runtime/lua/tests/sim_api_smoke.rs::an_enum_member_prints_as_its_name |
| lua-api | tests/sim_api_smoke.rs::a_character_that_left_the_world_is_a_stale_handle_error_and_is_logged | new: crates/plugins/runtime/lua/tests/sim_api_smoke.rs::a_character_that_left_the_world_is_a_stale_handle_error_and_is_logged |
| lua-api | tests/sim_body_lua.rs::body_rates | new: crates/plugins/runtime/lua/tests/sim_body_lua.rs::body_rates |
| lua-api | tests/sim_body_lua.rs::body_moodles | new: crates/plugins/runtime/lua/tests/sim_body_lua.rs::body_moodles |
| lua-api | tests/sim_body_lua.rs::skills_experience | new: crates/plugins/runtime/lua/tests/sim_body_lua.rs::skills_experience |
| lua-api | tests/sim_body_lua.rs::skills_strength | new: crates/plugins/runtime/lua/tests/sim_body_lua.rs::skills_strength |
| lua-api | tests/sim_body_lua.rs::body_rates_without_the_surface_list | new: crates/plugins/runtime/lua/tests/sim_body_lua.rs::body_rates_without_the_surface_list |
| lua-api | tests/sim_combat_lua.rs::combat_config | new: crates/plugins/runtime/lua/tests/sim_combat_lua.rs::combat_config |
| lua-api | tests/sim_combat_lua.rs::combat_crit | new: crates/plugins/runtime/lua/tests/sim_combat_lua.rs::combat_crit |
| lua-api | tests/sim_items_lua.rs::items_capacity | new: crates/plugins/runtime/lua/tests/sim_items_lua.rs::items_capacity |
| lua-api | tests/sim_items_lua.rs::items_weights | new: crates/plugins/runtime/lua/tests/sim_items_lua.rs::items_weights |
| lua-api | tests/sim_items_lua.rs::items_room | new: crates/plugins/runtime/lua/tests/sim_items_lua.rs::items_room |
| lua-api | tests/sim_items_lua.rs::items_transfer | new: crates/plugins/runtime/lua/tests/sim_items_lua.rs::items_transfer |
| lua-api | tests/sim_items_lua.rs::items_food_state | new: crates/plugins/runtime/lua/tests/sim_items_lua.rs::items_food_state |
| lua-api | tests/sim_items_lua.rs::items_food_weight | new: crates/plugins/runtime/lua/tests/sim_items_lua.rs::items_food_weight |
| lua-api | tests/sim_items_lua.rs::items_food_aging | new: crates/plugins/runtime/lua/tests/sim_items_lua.rs::items_food_aging |
| lua-api | tests/sim_items_lua.rs::items_food_fridge | new: crates/plugins/runtime/lua/tests/sim_items_lua.rs::items_food_fridge |
| lua-api | tests/sim_items_lua.rs::items_fluids | new: crates/plugins/runtime/lua/tests/sim_items_lua.rs::items_fluids |
| lua-api | tests/sim_items_lua.rs::items_drainable | new: crates/plugins/runtime/lua/tests/sim_items_lua.rs::items_drainable |
| lua-api | tests/sim_items_lua.rs::items_condition | new: crates/plugins/runtime/lua/tests/sim_items_lua.rs::items_condition |
| lua-api | tests/sim_move_lua.rs::move_endurance | new: crates/plugins/runtime/lua/tests/sim_move_lua.rs::move_endurance |
| lua-api | tests/sim_move_lua.rs::move_load | new: crates/plugins/runtime/lua/tests/sim_move_lua.rs::move_load |
| lua-api | tests/sim_move_lua.rs::move_sprint | new: crates/plugins/runtime/lua/tests/sim_move_lua.rs::move_sprint |
| lua-api | tests/sim_move_lua.rs::move_shoes | new: crates/plugins/runtime/lua/tests/sim_move_lua.rs::move_shoes |
| lua-api | tests/sim_move_lua.rs::move_bags | new: crates/plugins/runtime/lua/tests/sim_move_lua.rs::move_bags |
| lua-api | tests/sim_move_lua.rs::move_torso | new: crates/plugins/runtime/lua/tests/sim_move_lua.rs::move_torso |
| lua-api | tests/sim_move_lua.rs::move_legs | new: crates/plugins/runtime/lua/tests/sim_move_lua.rs::move_legs |
| lua-api | tests/sim_move_lua.rs::move_pain | new: crates/plugins/runtime/lua/tests/sim_move_lua.rs::move_pain |
| lua-api | tests/sim_move_lua.rs::move_adrenaline | new: crates/plugins/runtime/lua/tests/sim_move_lua.rs::move_adrenaline |
| lua-api | tests/sim_move_lua.rs::move_combined | new: crates/plugins/runtime/lua/tests/sim_move_lua.rs::move_combined |
| lua-api | tests/sim_time_lua.rs::time_start_options | new: crates/plugins/runtime/lua/tests/sim_time_lua.rs::time_start_options |
| lua-api | tests/sim_time_lua.rs::time_step | new: crates/plugins/runtime/lua/tests/sim_time_lua.rs::time_step |
| lua-api | tests/sim_time_lua.rs::time_midnight | new: crates/plugins/runtime/lua/tests/sim_time_lua.rs::time_midnight |
| lua-api | tests/sim_time_lua.rs::time_nights | new: crates/plugins/runtime/lua/tests/sim_time_lua.rs::time_nights |
| lua-api | tests/sim_time_lua.rs::time_age | new: crates/plugins/runtime/lua/tests/sim_time_lua.rs::time_age |
| lua-api | tests/sim_time_lua.rs::time_calendar_object | new: crates/plugins/runtime/lua/tests/sim_time_lua.rs::time_calendar_object |
| lua-api | tests/sim_time_lua.rs::time_long_runs | new: crates/plugins/runtime/lua/tests/sim_time_lua.rs::time_long_runs |
| lua-api | tests/sound_api.rs::a_ui_sound_starts_an_event_on_the_screen_and_returns_its_id | new: crates/plugins/runtime/lua/tests/sound_api.rs::a_ui_sound_starts_an_event_on_the_screen_and_returns_its_id |
| lua-api | tests/sound_api.rs::stopping_a_ui_sound_stops_it_and_it_is_no_longer_playing | new: crates/plugins/runtime/lua/tests/sound_api.rs::stopping_a_ui_sound_stops_it_and_it_is_no_longer_playing |
| lua-api | tests/sound_api.rs::an_unknown_ui_sound_or_a_muted_interface_plays_nothing_and_returns_zero | new: crates/plugins/runtime/lua/tests/sound_api.rs::an_unknown_ui_sound_or_a_muted_interface_plays_nothing_and_returns_zero |
| lua-api | tests/sound_api.rs::the_ui_emitter_plays_the_same_sounds_as_the_manager | new: crates/plugins/runtime/lua/tests/sound_api.rs::the_ui_emitter_plays_the_same_sounds_as_the_manager |
| lua-api | tests/sound_api.rs::a_character_emitter_plays_where_the_character_stands | new: crates/plugins/runtime/lua/tests/sound_api.rs::a_character_emitter_plays_where_the_character_stands |
| lua-api | tests/sound_api.rs::the_same_character_always_has_the_same_emitter_and_it_follows_the_character | new: crates/plugins/runtime/lua/tests/sound_api.rs::the_same_character_always_has_the_same_emitter_and_it_follows_the_character |
| lua-api | tests/sound_api.rs::a_sound_played_at_a_given_place_is_there_and_the_emitter_stays_put | new: crates/plugins/runtime/lua/tests/sound_api.rs::a_sound_played_at_a_given_place_is_there_and_the_emitter_stays_put |
| lua-api | tests/sound_api.rs::volume_pitch_and_parameters_reach_the_backend_only_for_the_emitters_own_sounds | new: crates/plugins/runtime/lua/tests/sound_api.rs::volume_pitch_and_parameters_reach_the_backend_only_for_the_emitters_own_sounds |
| lua-api | tests/sound_api.rs::stopping_by_id_by_name_and_all_reports_how_many_stopped | new: crates/plugins/runtime/lua/tests/sound_api.rs::stopping_by_id_by_name_and_all_reports_how_many_stopped |
| lua-api | tests/sound_api.rs::a_sound_with_two_clips_plays_both_over_many_plays | new: crates/plugins/runtime/lua/tests/sound_api.rs::a_sound_with_two_clips_plays_both_over_many_plays |
| lua-api | tests/sound_api.rs::a_sound_at_a_square_plays_in_the_world_and_its_handle_stops_it | new: crates/plugins/runtime/lua/tests/sound_api.rs::a_sound_at_a_square_plays_in_the_world_and_its_handle_stops_it |
| lua-api | tests/sound_api.rs::pausing_and_the_volumes_are_kept_and_reach_the_backend | new: crates/plugins/runtime/lua/tests/sound_api.rs::pausing_and_the_volumes_are_kept_and_reach_the_backend |
| lua-api | tests/sound_api.rs::music_calls_keep_the_name_and_state_and_make_no_sound | new: crates/plugins/runtime/lua/tests/sound_api.rs::music_calls_keep_the_name_and_state_and_make_no_sound |
| lua-api | tests/sound_api.rs::the_bank_keeps_voices_and_footsteps_and_the_dummy_bank_keeps_nothing | new: crates/plugins/runtime/lua/tests/sound_api.rs::the_bank_keeps_voices_and_footsteps_and_the_dummy_bank_keeps_nothing |
| lua-api | tests/sound_api.rs::the_bank_loader_is_the_lua_function_the_shipped_lua_defines_and_gets_the_bank | new: crates/plugins/runtime/lua/tests/sound_api.rs::the_bank_loader_is_the_lua_function_the_shipped_lua_defines_and_gets_the_bank |
| lua-api | tests/sound_api.rs::sound_scripts_are_asked_by_name_category_and_loop | new: crates/plugins/runtime/lua/tests/sound_api.rs::sound_scripts_are_asked_by_name_category_and_loop |
| lua-api | tests/sound_api.rs::the_event_path_list_comes_from_the_loaded_banks | new: crates/plugins/runtime/lua/tests/sound_api.rs::the_event_path_list_comes_from_the_loaded_banks |
| lua-api | tests/sound_api.rs::calls_with_unmeasured_shapes_are_accepted_and_do_nothing | new: crates/plugins/runtime/lua/tests/sound_api.rs::calls_with_unmeasured_shapes_are_accepted_and_do_nothing |
| lua-api | tests/sound_api.rs::over_the_api_list_the_sound_classes_work_and_the_rest_stay_placeholders | new: crates/plugins/runtime/lua/tests/sound_api.rs::over_the_api_list_the_sound_classes_work_and_the_rest_stay_placeholders |
| lua-api | tests/surface_list.rs::the_text_file_reads_back_to_the_same_list | new: crates/plugins/runtime/lua/tests/surface_list.rs::the_text_file_reads_back_to_the_same_list |
| lua-api | tests/surface_list.rs::a_bad_file_names_its_line | new: crates/plugins/runtime/lua/tests/surface_list.rs::a_bad_file_names_its_line |
| lua-api | tests/surface_list.rs::a_missing_file_is_the_empty_list_and_installs_nothing | new: crates/plugins/runtime/lua/tests/surface_list.rs::a_missing_file_is_the_empty_list_and_installs_nothing |
| lua-api | tests/surface_list.rs::classes_get_their_global_tables_and_hookable_method_tables | new: crates/plugins/runtime/lua/tests/surface_list.rs::classes_get_their_global_tables_and_hookable_method_tables |
| lua-api | tests/surface_list.rs::a_nested_class_table_sits_in_its_outer_table_and_aliases_share_a_table | new: crates/plugins/runtime/lua/tests/surface_list.rs::a_nested_class_table_sits_in_its_outer_table_and_aliases_share_a_table |
| lua-api | tests/surface_list.rs::a_class_with_no_global_name_has_no_global | new: crates/plugins/runtime/lua/tests/surface_list.rs::a_class_with_no_global_name_has_no_global |
| lua-api | tests/surface_list.rs::global_functions_that_belong_to_the_engine_exist_and_lua_defined_ones_do_not | new: crates/plugins/runtime/lua/tests/surface_list.rs::global_functions_that_belong_to_the_engine_exist_and_lua_defined_ones_do_not |
| lua-api | tests/surface_list.rs::a_placeholder_logs_that_it_is_not_implemented_and_returns_nothing | new: crates/plugins/runtime/lua/tests/surface_list.rs::a_placeholder_logs_that_it_is_not_implemented_and_returns_nothing |
| lua-api | tests/surface_list.rs::a_method_with_a_listed_signature_checks_its_arguments_like_the_original | new: crates/plugins/runtime/lua/tests/surface_list.rs::a_method_with_a_listed_signature_checks_its_arguments_like_the_original |
| lua-api | tests/surface_list.rs::a_constructor_with_no_implementation_is_a_lua_error | new: crates/plugins/runtime/lua/tests/surface_list.rs::a_constructor_with_no_implementation_is_a_lua_error |
| lua-api | tests/surface_list.rs::the_probe_reads_back_what_the_vm_holds | new: crates/plugins/runtime/lua/tests/surface_list.rs::the_probe_reads_back_what_the_vm_holds |
| lua-api | tests/surface_list.rs::every_event_has_placeholder_add_and_remove_functions | new: crates/plugins/runtime/lua/tests/surface_list.rs::every_event_has_placeholder_add_and_remove_functions |
| lua-api | tests/surface_list.rs::a_library_name_the_vm_lacks_gets_a_placeholder_and_one_it_has_is_left_alone | new: crates/plugins/runtime/lua/tests/surface_list.rs::a_library_name_the_vm_lacks_gets_a_placeholder_and_one_it_has_is_left_alone |
| lua-api | tests/surface_list.rs::lua_function_and_table_parameters_accept_lua_values | new: crates/plugins/runtime/lua/tests/surface_list.rs::lua_function_and_table_parameters_accept_lua_values |
| nav | src/queue.rs::a_lone_request_is_answered_three_updates_later | new: crates/plugins/simulation/nav/src/logic/queue.rs::a_lone_request_is_answered_three_updates_later |
| nav | src/queue.rs::bursts_follow_the_measured_delays | new: crates/plugins/simulation/nav/src/logic/queue.rs::bursts_follow_the_measured_delays |
| nav | src/queue.rs::a_failed_request_is_answered_sooner_for_a_zombie | new: crates/plugins/simulation/nav/src/logic/queue.rs::a_failed_request_is_answered_sooner_for_a_zombie |
| nav | src/queue.rs::answers_are_taken_once_in_submission_order | new: crates/plugins/simulation/nav/src/logic/queue.rs::answers_are_taken_once_in_submission_order |
| nav | tests/oracle_routes.rs::the_rules_reproduce_the_oracles_routes_exactly_in_the_exact_files | new: crates/plugins/simulation/nav/tests/oracle_routes.rs::the_rules_reproduce_the_oracles_routes_exactly_in_the_exact_files |
| nav | tests/oracle_routes.rs::the_zombies_routes_are_exact_and_the_players_differ_only_in_a_few_ties | new: crates/plugins/simulation/nav/tests/oracle_routes.rs::the_zombies_routes_are_exact_and_the_players_differ_only_in_a_few_ties |
| nav | tests/real_map.rs::n13_a_route_climbs_the_stairs_of_a_real_building | new: crates/plugins/simulation/nav/tests/real_map.rs::n13_a_route_climbs_the_stairs_of_a_real_building |
| nav | tests/real_map.rs::n13_a_solid_object_on_the_square_before_the_foot_of_the_stairs_fails_the_request_until_it_is_taken_away | new: crates/plugins/simulation/nav/tests/real_map.rs::n13_a_solid_object_on_the_square_before_the_foot_of_the_stairs_fails_the_request_until_it_is_taken_away |
| nav | tests/real_map.rs::n12_the_players_way_from_a_bench_to_the_inside_goes_by_the_door_and_the_zombie_climbs_the_window | new: crates/plugins/simulation/nav/tests/real_map.rs::n12_the_players_way_from_a_bench_to_the_inside_goes_by_the_door_and_the_zombie_climbs_the_window |
| nav | tests/rules.rs::n1_open_ground_is_the_straight_line_for_both_kinds | new: crates/plugins/simulation/nav/tests/rules.rs::n1_open_ground_is_the_straight_line_for_both_kinds |
| nav | tests/rules.rs::n1_start_and_goal_in_one_square_is_arrived | new: crates/plugins/simulation/nav/tests/rules.rs::n1_start_and_goal_in_one_square_is_arrived |
| nav | tests/rules.rs::n3_a_zombie_goes_round_a_wall_by_single_steps | new: crates/plugins/simulation/nav/tests/rules.rs::n3_a_zombie_goes_round_a_wall_by_single_steps |
| nav | tests/rules.rs::n3_a_wall_on_north_edges_and_an_l_shaped_wall | new: crates/plugins/simulation/nav/tests/rules.rs::n3_a_wall_on_north_edges_and_an_l_shaped_wall |
| nav | tests/rules.rs::n4_the_players_route_round_a_wall_is_shorter_than_the_zombies | new: crates/plugins/simulation/nav/tests/rules.rs::n4_the_players_route_round_a_wall_is_shorter_than_the_zombies |
| nav | tests/rules.rs::n5_blocked_squares_are_gone_round_or_through_a_gap | new: crates/plugins/simulation/nav/tests/rules.rs::n5_blocked_squares_are_gone_round_or_through_a_gap |
| nav | tests/rules.rs::n5_n9_a_row_of_player_built_blocks_lets_the_zombie_cut_corners_one_way | new: crates/plugins/simulation/nav/tests/rules.rs::n5_n9_a_row_of_player_built_blocks_lets_the_zombie_cut_corners_one_way |
| nav | tests/rules.rs::n6_a_sealed_room_is_entered_through_the_wall_by_a_zombie_only | new: crates/plugins/simulation/nav/tests/rules.rs::n6_a_sealed_room_is_entered_through_the_wall_by_a_zombie_only |
| nav | tests/rules.rs::n6_doors_never_lengthen_a_route_and_a_bare_sash_is_not_crossed | new: crates/plugins/simulation/nav/tests/rules.rs::n6_doors_never_lengthen_a_route_and_a_bare_sash_is_not_crossed |
| nav | tests/rules.rs::n7_a_route_has_points_only_at_turns_and_flags_the_square_after_a_crossing | new: crates/plugins/simulation/nav/tests/rules.rs::n7_a_route_has_points_only_at_turns_and_flags_the_square_after_a_crossing |
| nav | tests/rules.rs::n9_a_diagonal_step_needs_free_sides_and_clear_corner_edges | new: crates/plugins/simulation/nav/tests/rules.rs::n9_a_diagonal_step_needs_free_sides_and_clear_corner_edges |
| nav | tests/rules.rs::n9_a_full_square_piece_beside_a_step_stops_the_player_and_stops_the_zombie_in_two_directions_only | new: crates/plugins/simulation/nav/tests/rules.rs::n9_a_full_square_piece_beside_a_step_stops_the_player_and_stops_the_zombie_in_two_directions_only |
| nav | tests/rules.rs::n11_the_players_route_is_the_zombies_with_its_corners_smoothed | new: crates/plugins/simulation/nav/tests/rules.rs::n11_the_players_route_is_the_zombies_with_its_corners_smoothed |
| nav | tests/rules.rs::n12_a_zombie_crosses_a_player_built_wall_only_when_the_way_round_is_long | new: crates/plugins/simulation/nav/tests/rules.rs::n12_a_zombie_crosses_a_player_built_wall_only_when_the_way_round_is_long |
| nav | tests/rules.rs::n12_the_player_avoids_a_bush_for_a_short_detour_and_a_zombie_ignores_it | new: crates/plugins/simulation/nav/tests/rules.rs::n12_the_player_avoids_a_bush_for_a_short_detour_and_a_zombie_ignores_it |
| nav | tests/rules.rs::n12_a_zombie_crosses_a_bush_on_a_straight_line_but_goes_round_it_on_a_grid_route | new: crates/plugins/simulation/nav/tests/rules.rs::n12_a_zombie_crosses_a_bush_on_a_straight_line_but_goes_round_it_on_a_grid_route |
| nav | tests/rules.rs::n12_windows_cost_the_player_and_free_pieces_cost_nobody | new: crates/plugins/simulation/nav/tests/rules.rs::n12_windows_cost_the_player_and_free_pieces_cost_nobody |
| nav | tests/rules.rs::n12_a_tall_fence_and_a_map_wall_are_never_crossed | new: crates/plugins/simulation/nav/tests/rules.rs::n12_a_tall_fence_and_a_map_wall_are_never_crossed |
| nav | tests/rules.rs::n13_a_route_climbs_a_stairs_and_counts_only_the_flat_distance | new: crates/plugins/simulation/nav/tests/rules.rs::n13_a_route_climbs_a_stairs_and_counts_only_the_flat_distance |
| nav | tests/rules.rs::n13_no_stairs_means_no_route_between_levels_and_a_solid_before_the_foot_blocks_it | new: crates/plugins/simulation/nav/tests/rules.rs::n13_no_stairs_means_no_route_between_levels_and_a_solid_before_the_foot_blocks_it |
| nav | tests/rules.rs::n15_a_route_may_be_any_length | new: crates/plugins/simulation/nav/tests/rules.rs::n15_a_route_may_be_any_length |
| nav | tests/rules.rs::n15_the_start_or_goal_on_a_solid_fails_and_soft_squares_may_end_a_route | new: crates/plugins/simulation/nav/tests/rules.rs::n15_the_start_or_goal_on_a_solid_fails_and_soft_squares_may_end_a_route |
| nav | tests/rules.rs::n15_a_goal_inside_a_ring_of_map_wall_fails_for_both | new: crates/plugins/simulation/nav/tests/rules.rs::n15_a_goal_inside_a_ring_of_map_wall_fails_for_both |
| nav | tests/rules.rs::the_same_request_gives_the_same_route_every_time_and_on_a_fresh_finder | new: crates/plugins/simulation/nav/tests/rules.rs::the_same_request_gives_the_same_route_every_time_and_on_a_fresh_finder |
| nav | tests/rules.rs::n27_a_straight_run_clear_of_the_vehicle_is_taken_and_one_that_is_not_goes_along_its_outline | new: crates/plugins/simulation/nav/tests/rules.rs::n27_a_straight_run_clear_of_the_vehicle_is_taken_and_one_that_is_not_goes_along_its_outline |
| nav | tests/rules.rs::n27_the_corner_points_round_a_vehicle_leave_the_square_centres | new: crates/plugins/simulation/nav/tests/rules.rs::n27_the_corner_points_round_a_vehicle_leave_the_square_centres |
| nav | tests/timing.rs::a_hundred_square_route_in_a_town_takes_microseconds_and_allocates_nothing | new: crates/plugins/simulation/nav/tests/timing.rs::a_hundred_square_route_in_a_town_takes_microseconds_and_allocates_nothing |
| nav | tests/timing.rs::straight_runs_cost_time_in_proportion_to_their_length_and_allocate_nothing | new: crates/plugins/simulation/nav/tests/timing.rs::straight_runs_cost_time_in_proportion_to_their_length_and_allocate_nothing |
| nav | tests/world_view.rs::bare_ground_has_no_obstacle_and_no_pieces | new: crates/plugins/simulation/nav/tests/world_view.rs::bare_ground_has_no_obstacle_and_no_pieces |
| nav | tests/world_view.rs::a_solid_object_fills_the_square | new: crates/plugins/simulation/nav/tests/world_view.rs::a_solid_object_fills_the_square |
| nav | tests/world_view.rs::indoor_furniture_fills_the_square_and_a_park_bench_does_not | new: crates/plugins/simulation/nav/tests/world_view.rs::indoor_furniture_fills_the_square_and_a_park_bench_does_not |
| nav | tests/world_view.rs::a_hedge_is_vegetation_and_grass_is_nothing | new: crates/plugins/simulation/nav/tests/world_view.rs::a_hedge_is_vegetation_and_grass_is_nothing |
| nav | tests/world_view.rs::a_tree_without_a_solid_tile_is_a_small_tree | new: crates/plugins/simulation/nav/tests/world_view.rs::a_tree_without_a_solid_tile_is_a_small_tree |
| nav | tests/world_view.rs::a_solid_object_decides_before_furniture_and_furniture_before_a_hedge | new: crates/plugins/simulation/nav/tests/world_view.rs::a_solid_object_decides_before_furniture_and_furniture_before_a_hedge |
| nav | tests/world_view.rs::a_wall_piece_sits_on_its_own_edge_only | new: crates/plugins/simulation/nav/tests/world_view.rs::a_wall_piece_sits_on_its_own_edge_only |
| nav | tests/world_view.rs::fences_are_low_or_tall_and_an_office_partition_is_nothing | new: crates/plugins/simulation/nav/tests/world_view.rs::fences_are_low_or_tall_and_an_office_partition_is_nothing |
| nav | tests/world_view.rs::a_door_leaf_and_a_gap_for_a_door_are_both_doors | new: crates/plugins/simulation/nav/tests/world_view.rs::a_door_leaf_and_a_gap_for_a_door_are_both_doors |
| nav | tests/world_view.rs::a_door_leaf_beats_the_wall_it_stands_in | new: crates/plugins/simulation/nav/tests/world_view.rs::a_door_leaf_beats_the_wall_it_stands_in |
| nav | tests/world_view.rs::a_window_in_its_hole_is_a_window_and_the_hole_alone_is_a_hole | new: crates/plugins/simulation/nav/tests/world_view.rs::a_window_in_its_hole_is_a_window_and_the_hole_alone_is_a_hole |
| nav | tests/world_view.rs::a_window_tile_that_closes_the_edge_itself_is_a_window | new: crates/plugins/simulation/nav/tests/world_view.rs::a_window_tile_that_closes_the_edge_itself_is_a_window |
| nav | tests/world_view.rs::a_window_object_alone_on_a_bare_edge_is_a_sash_nobody_crosses | new: crates/plugins/simulation/nav/tests/world_view.rs::a_window_object_alone_on_a_bare_edge_is_a_sash_nobody_crosses |
| nav | tests/world_view.rs::only_the_top_of_a_stairs_leads_up_and_the_landing_above_it_leads_down | new: crates/plugins/simulation/nav/tests/world_view.rs::only_the_top_of_a_stairs_leads_up_and_the_landing_above_it_leads_down |
| nav | tests/world_view.rs::a_route_climbs_a_stairs_and_the_level_changes_after_its_top | new: crates/plugins/simulation/nav/tests/world_view.rs::a_route_climbs_a_stairs_and_the_level_changes_after_its_top |
| nav | tests/world_view.rs::an_edit_of_a_chunk_is_seen_by_the_next_question_through_the_same_cache | new: crates/plugins/simulation/nav/tests/world_view.rs::an_edit_of_a_chunk_is_seen_by_the_next_question_through_the_same_cache |
| nav | tests/world_view.rs::a_square_in_a_chunk_that_is_not_loaded_is_not_there_and_is_not_remembered | new: crates/plugins/simulation/nav/tests/world_view.rs::a_square_in_a_chunk_that_is_not_loaded_is_not_there_and_is_not_remembered |
| nav | tests/world_view.rs::a_goal_on_ground_that_is_not_loaded_is_reached_by_a_straight_run | new: crates/plugins/simulation/nav/tests/world_view.rs::a_goal_on_ground_that_is_not_loaded_is_reached_by_a_straight_run |
| nav | tests/world_view.rs::a_goal_beyond_a_wall_on_ground_that_is_not_loaded_is_reached_round_the_wall_then_in_a_straight_line | new: crates/plugins/simulation/nav/tests/world_view.rs::a_goal_beyond_a_wall_on_ground_that_is_not_loaded_is_reached_round_the_wall_then_in_a_straight_line |
| nav | tests/world_view.rs::a_start_that_is_not_loaded_has_no_route | new: crates/plugins/simulation/nav/tests/world_view.rs::a_start_that_is_not_loaded_has_no_route |
| nav | tests/world_view.rs::a_door_is_a_door_in_every_state_but_an_open_garage_door_is_no_piece | new: crates/plugins/simulation/nav/tests/world_view.rs::a_door_is_a_door_in_every_state_but_an_open_garage_door_is_no_piece |
| nav | tests/world_view.rs::only_an_open_window_without_a_barricade_is_an_open_window | new: crates/plugins/simulation/nav/tests/world_view.rs::only_an_open_window_without_a_barricade_is_an_open_window |
| nav | tests/world_view.rs::a_door_opened_by_the_editor_is_seen_through_the_cache_at_once | new: crates/plugins/simulation/nav/tests/world_view.rs::a_door_opened_by_the_editor_is_seen_through_the_cache_at_once |
| nav | tests/world_view.rs::the_door_on_an_edge_is_asked_from_either_side_and_only_on_its_own_edge | new: crates/plugins/simulation/nav/tests/world_view.rs::the_door_on_an_edge_is_asked_from_either_side_and_only_on_its_own_edge |
| net | src/replay_content/loader.rs::a_manifest_line_selects_a_slice_of_the_blob | new: crates/plugins/runtime/net/src/backend/replay_content/loader.rs::a_manifest_line_selects_a_slice_of_the_blob |
| net | src/replay_content/loader.rs::a_line_that_points_outside_the_blob_is_rejected | new: crates/plugins/runtime/net/src/backend/replay_content/loader.rs::a_line_that_points_outside_the_blob_is_rejected |
| net | src/replay_content/loader.rs::a_missing_directory_is_a_readable_error | new: crates/plugins/runtime/net/src/backend/replay_content/loader.rs::a_missing_directory_is_a_readable_error |
| net | src/replay_content/mod.rs::the_create_player_answer_takes_the_slot_of_the_request | new: crates/plugins/runtime/net/src/backend/replay_content/mod.rs::the_create_player_answer_takes_the_slot_of_the_request |
| net | src/replay_content/mod.rs::the_stand_in_is_the_smallest_chunk | new: crates/plugins/runtime/net/src/backend/replay_content/mod.rs::the_stand_in_is_the_smallest_chunk |
| net | src/replay_content/mod.rs::chunks_without_recorded_state_have_an_empty_list | new: crates/plugins/runtime/net/src/backend/replay_content/mod.rs::chunks_without_recorded_state_have_an_empty_list |
| net | src/server/accounts.rs::a_new_name_makes_an_account_and_the_same_password_field_gets_in_again | new: crates/plugins/runtime/net/src/types/account_book.rs::a_new_name_makes_an_account_and_the_same_password_field_gets_in_again |
| net | src/server/accounts.rs::another_password_field_for_an_existing_account_is_refused | new: crates/plugins/runtime/net/src/types/account_book.rs::another_password_field_for_an_existing_account_is_refused |
| net | src/server/accounts.rs::an_empty_password_field_is_refused_before_the_account_is_looked_up | new: crates/plugins/runtime/net/src/types/account_book.rs::an_empty_password_field_is_refused_before_the_account_is_looked_up |
| net | src/server/accounts.rs::a_user_who_is_connected_cannot_log_in_twice | new: crates/plugins/runtime/net/src/types/account_book.rs::a_user_who_is_connected_cannot_log_in_twice |
| net | src/server/accounts.rs::a_version_mismatch_is_checked_first_and_names_both_versions | new: crates/plugins/runtime/net/src/types/account_book.rs::a_version_mismatch_is_checked_first_and_names_both_versions |
| net | src/server/accounts.rs::a_closed_server_refuses_a_name_it_does_not_know | new: crates/plugins/runtime/net/src/types/account_book.rs::a_closed_server_refuses_a_name_it_does_not_know |
| net | src/server/accounts.rs::the_player_limit_refuses_the_next_player | new: crates/plugins/runtime/net/src/types/account_book.rs::the_player_limit_refuses_the_next_player |
| net | src/server/accounts.rs::a_name_that_differs_only_in_letter_case_is_invalid | new: crates/plugins/runtime/net/src/types/account_book.rs::a_name_that_differs_only_in_letter_case_is_invalid |
| net | src/server/session/login.rs::a_set_of_133350_bytes_goes_out_in_131_parts_like_the_stock_server | new: crates/plugins/runtime/net/src/logic/content_packets.rs::a_set_of_133350_bytes_goes_out_in_131_parts_like_the_stock_server |
| net | src/server/session/login.rs::a_set_under_1024_bytes_goes_out_whole | new: crates/plugins/runtime/net/src/logic/content_packets.rs::a_set_under_1024_bytes_goes_out_whole |
| net | src/server/session/schedule.rs::only_the_clock_runs_before_the_player_is_in_the_world | new: crates/plugins/runtime/net/src/logic/schedule.rs::only_the_clock_runs_before_the_player_is_in_the_world |
| net | src/server/session/schedule.rs::world_packets_start_one_period_after_entry | new: crates/plugins/runtime/net/src/logic/schedule.rs::world_packets_start_one_period_after_entry |
| net | src/server/session/schedule.rs::a_long_stall_sends_each_packet_once | new: crates/plugins/runtime/net/src/logic/schedule.rs::a_long_stall_sends_each_packet_once |
| net | src/server/session/world.rs::the_clock_reads_9_2685_at_the_time_of_the_stock_servers_first_sync | new: crates/plugins/runtime/net/src/logic/content_packets.rs::the_clock_reads_9_2685_at_the_time_of_the_stock_servers_first_sync |
| net | src/server/session/world.rs::the_clock_wraps_at_midnight | new: crates/plugins/runtime/net/src/logic/content_packets.rs::the_clock_wraps_at_midnight |
| net | src/session/character.rs::a_built_request_reads_back_to_the_same_bytes | new: crates/plugins/runtime/net/src/logic/client_session/character.rs::a_built_request_reads_back_to_the_same_bytes |
| net | src/session/character.rs::the_request_starts_with_the_slot_and_the_region_name | new: crates/plugins/runtime/net/src/logic/client_session/character.rs::the_request_starts_with_the_slot_and_the_region_name |
| net | src/session/character.rs::the_answer_position_is_read_after_the_ten_byte_gap | new: crates/plugins/runtime/net/src/logic/client_session/character.rs::the_answer_position_is_read_after_the_ten_byte_gap |
| net | src/session/chunks.rs::the_grid_is_asked_for_nearest_first_in_lists_of_forty | new: crates/plugins/runtime/net/src/logic/client_session/chunks.rs::the_grid_is_asked_for_nearest_first_in_lists_of_forty |
| net | src/session/chunks.rs::a_chunk_is_loaded_when_all_its_pieces_arrived | new: crates/plugins/runtime/net/src/logic/client_session/chunks.rs::a_chunk_is_loaded_when_all_its_pieces_arrived |
| net | src/session/chunks.rs::not_required_answers_count_as_arrived | new: crates/plugins/runtime/net/src/logic/client_session/chunks.rs::not_required_answers_count_as_arrived |
| net | src/session/chunks.rs::a_silent_chunk_is_asked_for_again_after_five_seconds | new: crates/plugins/runtime/net/src/logic/client_session/chunks.rs::a_silent_chunk_is_asked_for_again_after_five_seconds |
| net | src/session/chunks.rs::negative_tile_positions_floor_into_the_right_chunk | new: crates/plugins/runtime/net/src/logic/client_session/chunks.rs::negative_tile_positions_floor_into_the_right_chunk |
| net | src/session/downloads.rs::a_set_in_parts_completes_with_its_last_part | new: crates/plugins/runtime/net/src/logic/client_session/downloads.rs::a_set_in_parts_completes_with_its_last_part |
| net | src/session/downloads.rs::a_small_set_arrives_whole | new: crates/plugins/runtime/net/src/logic/client_session/downloads.rs::a_small_set_arrives_whole |
| net | src/session/downloads.rs::a_big_set_asks_for_a_part_acknowledgement_every_204800_bytes | new: crates/plugins/runtime/net/src/logic/client_session/downloads.rs::a_big_set_asks_for_a_part_acknowledgement_every_204800_bytes |
| net | src/session/downloads.rs::the_connection_details_bytes_are_joined_in_order | new: crates/plugins/runtime/net/src/logic/client_session/downloads.rs::the_connection_details_bytes_are_joined_in_order |
| net | src/session/movement.rs::walking_covers_the_speed_times_the_time_and_stops_at_the_target | new: crates/plugins/runtime/net/src/logic/client_session/movement.rs::walking_covers_the_speed_times_the_time_and_stops_at_the_target |
| net | src/session/movement.rs::facing_snaps_to_eight_directions | new: crates/plugins/runtime/net/src/logic/client_session/movement.rs::facing_snaps_to_eight_directions |
| net | src/session/movement.rs::standing_cancels_the_walk | new: crates/plugins/runtime/net/src/logic/client_session/movement.rs::standing_cancels_the_walk |
| net | src/session/password.rs::the_field_for_the_capture_password_matches_the_capture | new: crates/plugins/runtime/net/src/logic/client_session/password.rs::the_field_for_the_capture_password_matches_the_capture |
| net | src/session/password.rs::an_empty_password_is_sent_empty | new: crates/plugins/runtime/net/src/logic/client_session/password.rs::an_empty_password_is_sent_empty |
| net | src/session/password.rs::the_md5_step_matches_the_spec_digest | new: crates/plugins/runtime/net/src/logic/client_session/password.rs::the_md5_step_matches_the_spec_digest |
| net | src/transport/delivery.rs::table_rows_map_to_the_three_deliveries | new: crates/plugins/runtime/net/src/logic/transport/delivery.rs::table_rows_map_to_the_three_deliveries |
| net | src/transport/incoming.rs::datagrams_in_the_delay_window_share_one_acknowledgement | new: crates/plugins/runtime/net/src/logic/transport/incoming.rs::datagrams_in_the_delay_window_share_one_acknowledgement |
| net | src/transport/incoming.rs::a_repeated_reliable_frame_is_delivered_once | new: crates/plugins/runtime/net/src/logic/transport/incoming.rs::a_repeated_reliable_frame_is_delivered_once |
| net | src/transport/incoming.rs::split_pieces_arriving_out_of_order_join_into_one_message | new: crates/plugins/runtime/net/src/logic/transport/incoming.rs::split_pieces_arriving_out_of_order_join_into_one_message |
| net | src/transport/incoming.rs::ordered_messages_wait_for_the_earlier_one | new: crates/plugins/runtime/net/src/logic/transport/incoming.rs::ordered_messages_wait_for_the_earlier_one |
| net | src/transport/ordering.rs::a_repeated_reliable_index_is_refused | new: crates/plugins/runtime/net/src/logic/transport/ordering.rs::a_repeated_reliable_index_is_refused |
| net | src/transport/ordering.rs::reliable_indices_keep_working_across_the_24_bit_wrap | new: crates/plugins/runtime/net/src/logic/transport/ordering.rs::reliable_indices_keep_working_across_the_24_bit_wrap |
| net | src/transport/ordering.rs::ordered_messages_come_out_in_index_order | new: crates/plugins/runtime/net/src/logic/transport/ordering.rs::ordered_messages_come_out_in_index_order |
| net | src/transport/ordering.rs::a_full_hold_buffer_drops_far_ahead_messages | new: crates/plugins/runtime/net/src/logic/transport/ordering.rs::a_full_hold_buffer_drops_far_ahead_messages |
| net | src/transport/ordering.rs::sequenced_messages_drop_the_older_ones | new: crates/plugins/runtime/net/src/logic/transport/ordering.rs::sequenced_messages_drop_the_older_ones |
| net | tests/handshake.rs::the_happy_path_goes_through_both_offline_requests_and_the_connected_handshake | new: crates/plugins/runtime/net/tests/handshake.rs::the_happy_path_goes_through_both_offline_requests_and_the_connected_handshake |
| net | tests/handshake.rs::a_lost_request_is_sent_again_after_a_second_and_given_up_after_five_sends | new: crates/plugins/runtime/net/tests/handshake.rs::a_lost_request_is_sent_again_after_a_second_and_given_up_after_five_sends |
| net | tests/handshake.rs::an_incompatible_protocol_reply_fails_the_connect_with_the_servers_version | new: crates/plugins/runtime/net/tests/handshake.rs::an_incompatible_protocol_reply_fails_the_connect_with_the_servers_version |
| net | tests/handshake.rs::game_packets_before_the_handshake_is_done_are_not_sent | new: crates/plugins/runtime/net/tests/handshake.rs::game_packets_before_the_handshake_is_done_are_not_sent |
| net | tests/lossy_link.rs::reliable_messages_arrive_once_and_in_order_over_a_lossy_link | new: crates/plugins/runtime/net/tests/lossy_link.rs::reliable_messages_arrive_once_and_in_order_over_a_lossy_link |
| net | tests/lossy_link.rs::ordering_channels_are_independent | new: crates/plugins/runtime/net/tests/lossy_link.rs::ordering_channels_are_independent |
| net | tests/lossy_link.rs::an_unacknowledged_datagram_is_sent_again_after_the_wait_with_a_new_number_and_the_same_index | new: crates/plugins/runtime/net/tests/lossy_link.rs::an_unacknowledged_datagram_is_sent_again_after_the_wait_with_a_new_number_and_the_same_index |
| net | tests/lossy_link.rs::a_datagram_is_given_up_after_the_last_allowed_send | new: crates/plugins/runtime/net/tests/lossy_link.rs::a_datagram_is_given_up_after_the_last_allowed_send |
| net | tests/lossy_link.rs::a_negative_acknowledgement_makes_the_sender_repeat_at_once | new: crates/plugins/runtime/net/tests/lossy_link.rs::a_negative_acknowledgement_makes_the_sender_repeat_at_once |
| net | tests/lossy_link.rs::an_acknowledgement_stops_the_resends | new: crates/plugins/runtime/net/tests/lossy_link.rs::an_acknowledgement_stops_the_resends |
| net | tests/lossy_link.rs::an_unreliable_message_too_big_for_one_datagram_travels_as_reliable_pieces | new: crates/plugins/runtime/net/tests/lossy_link.rs::an_unreliable_message_too_big_for_one_datagram_travels_as_reliable_pieces |
| net | tests/lossy_link.rs::small_messages_queued_together_share_a_datagram | new: crates/plugins/runtime/net/tests/lossy_link.rs::small_messages_queued_together_share_a_datagram |
| net | tests/lossy_link.rs::every_datagram_stays_inside_the_mtu | new: crates/plugins/runtime/net/tests/lossy_link.rs::every_datagram_stays_inside_the_mtu |
| net | tests/lossy_link.rs::a_silent_peer_times_the_connection_out_and_any_datagram_resets_the_clock | new: crates/plugins/runtime/net/tests/lossy_link.rs::a_silent_peer_times_the_connection_out_and_any_datagram_resets_the_clock |
| net | tests/lossy_link.rs::the_peers_disconnect_notification_closes_the_connection | new: crates/plugins/runtime/net/tests/lossy_link.rs::the_peers_disconnect_notification_closes_the_connection |
| net | tests/lossy_link.rs::a_ping_is_answered_with_a_pong_that_echoes_its_time | new: crates/plugins/runtime/net/tests/lossy_link.rs::a_ping_is_answered_with_a_pong_that_echoes_its_time |
| net | tests/replay_session.rs::the_session_reproduces_the_python_bots_login_script_byte_for_byte | new: crates/plugins/runtime/net/tests/replay_session.rs::the_session_reproduces_the_python_bots_login_script_byte_for_byte |
| net | tests/replay_session.rs::the_session_asks_for_the_same_chunks_in_the_same_lists_as_the_bot | new: crates/plugins/runtime/net/tests/replay_session.rs::the_session_asks_for_the_same_chunks_in_the_same_lists_as_the_bot |
| net | tests/replay_session.rs::the_session_walks_the_phases_in_order_and_ends_in_the_world | new: crates/plugins/runtime/net/tests/replay_session.rs::the_session_walks_the_phases_in_order_and_ends_in_the_world |
| net | tests/replay_session.rs::the_events_carry_what_the_recording_holds | new: crates/plugins/runtime/net/tests/replay_session.rs::the_events_carry_what_the_recording_holds |
| net | tests/replay_session.rs::every_chunk_asked_for_arrives_and_every_packet_is_counted | new: crates/plugins/runtime/net/tests/replay_session.rs::every_chunk_asked_for_arrives_and_every_packet_is_counted |
| net | tests/replay_session.rs::the_session_acknowledges_every_datagram_of_the_server_within_the_ack_window | new: crates/plugins/runtime/net/tests/replay_session.rs::the_session_acknowledges_every_datagram_of_the_server_within_the_ack_window |
| net | tests/replay_session.rs::the_session_reproduces_the_stock_clients_login_script | new: crates/plugins/runtime/net/tests/replay_session.rs::the_session_reproduces_the_stock_clients_login_script |
| net | tests/replay_session.rs::the_create_request_of_every_recording_reads_and_builds_back_to_the_same_bytes | new: crates/plugins/runtime/net/tests/replay_session.rs::the_create_request_of_every_recording_reads_and_builds_back_to_the_same_bytes |
| net | tests/replay_session.rs::a_refused_login_ends_with_the_reason_and_the_disconnect | new: crates/plugins/runtime/net/tests/replay_session.rs::a_refused_login_ends_with_the_reason_and_the_disconnect |
| net | tests/replay_session.rs::walking_sends_the_state_changes_and_faster_updates_the_bot_sends | new: crates/plugins/runtime/net/tests/replay_session.rs::walking_sends_the_state_changes_and_faster_updates_the_bot_sends |
| net | tests/replay_session.rs::leaving_sends_the_disconnect_notification_last | new: crates/plugins/runtime/net/tests/replay_session.rs::leaving_sends_the_disconnect_notification_last |
| net | tests/replay_transport.rs::the_offline_requests_equal_the_recorded_ones_byte_for_byte | new: crates/plugins/runtime/net/tests/replay_transport.rs::the_offline_requests_equal_the_recorded_ones_byte_for_byte |
| net | tests/replay_transport.rs::the_connected_handshake_matches_the_recording_apart_from_clock_readings_and_local_addresses | new: crates/plugins/runtime/net/tests/replay_transport.rs::the_connected_handshake_matches_the_recording_apart_from_clock_readings_and_local_addresses |
| net | tests/replay_transport.rs::every_server_datagram_is_acknowledged_inside_the_ten_millisecond_window | new: crates/plugins/runtime/net/tests/replay_transport.rs::every_server_datagram_is_acknowledged_inside_the_ten_millisecond_window |
| net | tests/replay_transport.rs::the_pings_follow_the_spec_and_every_server_ping_gets_a_pong | new: crates/plugins/runtime/net/tests/replay_transport.rs::the_pings_follow_the_spec_and_every_server_ping_gets_a_pong |
| net | tests/replay_transport.rs::every_packet_the_server_sent_is_delivered_once_as_often_as_the_python_reference_counts_them | new: crates/plugins/runtime/net/tests/replay_transport.rs::every_packet_the_server_sent_is_delivered_once_as_often_as_the_python_reference_counts_them |
| net | tests/replay_transport.rs::the_server_datagram_numbers_have_no_gaps_so_nothing_is_asked_for_again | new: crates/plugins/runtime/net/tests/replay_transport.rs::the_server_datagram_numbers_have_no_gaps_so_nothing_is_asked_for_again |
| net | tests/server_link.rs::the_client_session_reaches_the_world_through_a_clean_link | new: crates/plugins/runtime/net/tests/server_link.rs::the_client_session_reaches_the_world_through_a_clean_link |
| net | tests/server_link.rs::every_chunk_the_client_asks_for_arrives_through_a_lossy_link | new: crates/plugins/runtime/net/tests/server_link.rs::every_chunk_the_client_asks_for_arrives_through_a_lossy_link |
| net | tests/server_link.rs::the_session_stays_connected_for_thirty_seconds_in_the_world | new: crates/plugins/runtime/net/tests/server_link.rs::the_session_stays_connected_for_thirty_seconds_in_the_world |
| net | tests/server_link.rs::a_client_with_the_wrong_version_is_refused_and_removed | new: crates/plugins/runtime/net/tests/server_link.rs::a_client_with_the_wrong_version_is_refused_and_removed |
| net | tests/server_link.rs::a_client_that_leaves_frees_its_user_name | new: crates/plugins/runtime/net/tests/server_link.rs::a_client_that_leaves_frees_its_user_name |
| net | tests/server_link.rs::recorded_content_logs_the_client_in_and_the_details_decode | new: crates/plugins/runtime/net/tests/server_link.rs::recorded_content_logs_the_client_in_and_the_details_decode |
| net | tests/server_session.rs::an_accepted_login_is_answered_with_the_spawn_regions_and_the_details_in_parts | new: crates/plugins/runtime/net/tests/server_session.rs::an_accepted_login_is_answered_with_the_spawn_regions_and_the_details_in_parts |
| net | tests/server_session.rs::a_version_mismatch_is_refused_with_both_versions_and_the_client_is_removed | new: crates/plugins/runtime/net/tests/server_session.rs::a_version_mismatch_is_refused_with_both_versions_and_the_client_is_removed |
| net | tests/server_session.rs::a_wrong_password_field_is_refused_for_an_existing_account | new: crates/plugins/runtime/net/tests/server_session.rs::a_wrong_password_field_is_refused_for_an_existing_account |
| net | tests/server_session.rs::a_login_that_does_not_fit_its_layout_is_a_decode_error_and_changes_nothing | new: crates/plugins/runtime/net/tests/server_session.rs::a_login_that_does_not_fit_its_layout_is_a_decode_error_and_changes_nothing |
| net | tests/server_session.rs::anything_before_the_login_is_unexpected | new: crates/plugins/runtime/net/tests/server_session.rs::anything_before_the_login_is_unexpected |
| net | tests/server_session.rs::a_saved_character_question_is_answered_none_with_the_slot_echoed | new: crates/plugins/runtime/net/tests/server_session.rs::a_saved_character_question_is_answered_none_with_the_slot_echoed |
| net | tests/server_session.rs::the_queue_lets_the_client_in_at_once | new: crates/plugins/runtime/net/tests/server_session.rs::the_queue_lets_the_client_in_at_once |
| net | tests/server_session.rs::requests_before_the_queue_request_are_unexpected_and_get_no_answer | new: crates/plugins/runtime/net/tests/server_session.rs::requests_before_the_queue_request_are_unexpected_and_get_no_answer |
| net | tests/server_session.rs::any_checksum_report_is_accepted_with_three_true_flags | new: crates/plugins/runtime/net/tests/server_session.rs::any_checksum_report_is_accepted_with_three_true_flags |
| net | tests/server_session.rs::the_three_script_requests_and_the_data_sets_are_answered_from_the_content | new: crates/plugins/runtime/net/tests/server_session.rs::the_three_script_requests_and_the_data_sets_are_answered_from_the_content |
| net | tests/server_session.rs::the_echo_of_set_0_and_part_acknowledgements_are_taken_without_a_reply | new: crates/plugins/runtime/net/tests/server_session.rs::the_echo_of_set_0_and_part_acknowledgements_are_taken_without_a_reply |
| net | tests/server_session.rs::a_recorded_chunk_goes_out_in_pieces_of_1000_bytes_with_the_request_number | new: crates/plugins/runtime/net/tests/server_session.rs::a_recorded_chunk_goes_out_in_pieces_of_1000_bytes_with_the_request_number |
| net | tests/server_session.rs::a_chunk_that_was_not_recorded_is_answered_with_the_stand_in | new: crates/plugins/runtime/net/tests/server_session.rs::a_chunk_that_was_not_recorded_is_answered_with_the_stand_in |
| net | tests/server_session.rs::the_not_required_policy_answers_missing_chunks_with_one_list_of_request_numbers | new: crates/plugins/runtime/net/tests/server_session.rs::the_not_required_policy_answers_missing_chunks_with_one_list_of_request_numbers |
| net | tests/server_session.rs::the_created_player_has_the_slot_of_the_request_and_the_phase_moves_on | new: crates/plugins/runtime/net/tests/server_session.rs::the_created_player_has_the_slot_of_the_request_and_the_phase_moves_on |
| net | tests/server_session.rs::the_player_connect_sends_the_entry_packets_in_order_and_enters_the_world | new: crates/plugins/runtime/net/tests/server_session.rs::the_player_connect_sends_the_entry_packets_in_order_and_enters_the_world |
| net | tests/server_session.rs::a_player_connect_before_the_player_exists_is_unexpected | new: crates/plugins/runtime/net/tests/server_session.rs::a_player_connect_before_the_player_exists_is_unexpected |
| net | tests/server_session.rs::the_time_sync_comes_back_with_the_server_clock_filled_in | new: crates/plugins/runtime/net/tests/server_session.rs::the_time_sync_comes_back_with_the_server_clock_filled_in |
| net | tests/server_session.rs::the_scoreboard_lists_the_users_connected | new: crates/plugins/runtime/net/tests/server_session.rs::the_scoreboard_lists_the_users_connected |
| net | tests/server_session.rs::chunks_with_recorded_state_get_it_and_the_others_get_nothing | new: crates/plugins/runtime/net/tests/server_session.rs::chunks_with_recorded_state_get_it_and_the_others_get_nothing |
| net | tests/server_session.rs::reports_the_server_only_stores_get_no_reply_and_are_not_flagged | new: crates/plugins/runtime/net/tests/server_session.rs::reports_the_server_only_stores_get_no_reply_and_are_not_flagged |
| net | tests/server_session.rs::requests_that_need_a_world_are_listed_as_unanswered | new: crates/plugins/runtime/net/tests/server_session.rs::requests_that_need_a_world_are_listed_as_unanswered |
| net | tests/server_session.rs::a_type_the_server_does_not_handle_is_unexpected | new: crates/plugins/runtime/net/tests/server_session.rs::a_type_the_server_does_not_handle_is_unexpected |
| net | tests/server_session.rs::the_clock_sync_runs_from_the_connection_and_the_player_stats_from_entry | new: crates/plugins/runtime/net/tests/server_session.rs::the_clock_sync_runs_from_the_connection_and_the_player_stats_from_entry |
| net | tests/server_session.rs::a_player_update_moves_the_servers_copy_of_the_position_and_is_not_answered | new: crates/plugins/runtime/net/tests/server_session.rs::a_player_update_moves_the_servers_copy_of_the_position_and_is_not_answered |
| net | tests/server_session.rs::the_time_sync_and_scoreboard_the_stock_client_sends_just_before_the_player_connect_are_answered | new: crates/plugins/runtime/net/tests/server_session.rs::the_time_sync_and_scoreboard_the_stock_client_sends_just_before_the_player_connect_are_answered |
| net | tests/server_session.rs::a_time_sync_before_the_player_exists_is_unexpected | new: crates/plugins/runtime/net/tests/server_session.rs::a_time_sync_before_the_player_exists_is_unexpected |
| net | tests/server_session.rs::the_first_reports_of_the_stock_client_may_come_before_the_player_connect | new: crates/plugins/runtime/net/tests/server_session.rs::the_first_reports_of_the_stock_client_may_come_before_the_player_connect |
| net | tests/server_transport.rs::request_1_is_answered_with_the_same_mtu_and_the_server_guid | new: crates/plugins/runtime/net/tests/server_transport.rs::request_1_is_answered_with_the_same_mtu_and_the_server_guid |
| net | tests/server_transport.rs::a_request_1_from_another_protocol_version_is_told_which_one_is_accepted | new: crates/plugins/runtime/net/tests/server_transport.rs::a_request_1_from_another_protocol_version_is_told_which_one_is_accepted |
| net | tests/server_transport.rs::request_2_is_answered_with_the_clients_address_as_the_server_sees_it | new: crates/plugins/runtime/net/tests/server_transport.rs::request_2_is_answered_with_the_clients_address_as_the_server_sees_it |
| net | tests/server_transport.rs::an_unconnected_ping_gets_a_pong_with_the_same_time | new: crates/plugins/runtime/net/tests/server_transport.rs::an_unconnected_ping_gets_a_pong_with_the_same_time |
| net | tests/server_transport.rs::garbage_and_data_from_a_stranger_get_no_reply | new: crates/plugins/runtime/net/tests/server_transport.rs::garbage_and_data_from_a_stranger_get_no_reply |
| net | tests/server_transport.rs::the_client_transport_connects_to_the_server_transport | new: crates/plugins/runtime/net/tests/server_transport.rs::the_client_transport_connects_to_the_server_transport |
| net | tests/server_transport.rs::game_packets_travel_both_ways_after_the_handshake | new: crates/plugins/runtime/net/tests/server_transport.rs::game_packets_travel_both_ways_after_the_handshake |
| net | tests/server_transport.rs::nothing_is_sent_to_a_client_that_has_not_finished_the_handshake | new: crates/plugins/runtime/net/tests/server_transport.rs::nothing_is_sent_to_a_client_that_has_not_finished_the_handshake |
| net | tests/server_transport.rs::the_server_pings_the_client_so_a_quiet_session_stays_alive | new: crates/plugins/runtime/net/tests/server_transport.rs::the_server_pings_the_client_so_a_quiet_session_stays_alive |
| net | tests/server_transport.rs::a_disconnect_by_the_server_reaches_the_client_and_the_peer_is_forgotten | new: crates/plugins/runtime/net/tests/server_transport.rs::a_disconnect_by_the_server_reaches_the_client_and_the_peer_is_forgotten |
| net | tests/server_transport.rs::a_disconnect_by_the_client_is_reported_once | new: crates/plugins/runtime/net/tests/server_transport.rs::a_disconnect_by_the_client_is_reported_once |
| net | tests/server_transport.rs::a_client_that_goes_silent_is_dropped_after_ten_seconds | new: crates/plugins/runtime/net/tests/server_transport.rs::a_client_that_goes_silent_is_dropped_after_ten_seconds |
| net | tests/server_transport.rs::a_second_request_2_from_the_same_address_does_not_make_a_second_peer | new: crates/plugins/runtime/net/tests/server_transport.rs::a_second_request_2_from_the_same_address_does_not_make_a_second_peer |
| platform | src/convert.rs::wasd_and_the_arrows_are_physical_keys | new: crates/plugins/core/window/src/logic/convert.rs::wasd_and_the_arrows_are_physical_keys |
| platform | src/convert.rs::a_key_without_a_name_keeps_its_scancode | new: crates/plugins/core/window/src/logic/convert.rs::a_key_without_a_name_keeps_its_scancode |
| platform | src/convert.rs::a_key_press_carries_the_scancode_the_repeat_flag_and_the_modifiers | new: crates/plugins/core/window/src/logic/convert.rs::a_key_press_carries_the_scancode_the_repeat_flag_and_the_modifiers |
| platform | src/convert.rs::a_key_release_is_not_pressed | new: crates/plugins/core/window/src/logic/convert.rs::a_key_release_is_not_pressed |
| platform | src/convert.rs::a_key_event_without_a_scancode_is_dropped | new: crates/plugins/core/window/src/logic/convert.rs::a_key_event_without_a_scancode_is_dropped |
| platform | src/convert.rs::typed_text_passes_through | new: crates/plugins/core/window/src/logic/convert.rs::typed_text_passes_through |
| platform | src/convert.rs::mouse_motion_gives_position_and_movement | new: crates/plugins/core/window/src/logic/convert.rs::mouse_motion_gives_position_and_movement |
| platform | src/convert.rs::mouse_buttons_down_and_up_with_click_count | new: crates/plugins/core/window/src/logic/convert.rs::mouse_buttons_down_and_up_with_click_count |
| platform | src/convert.rs::the_wheel_up_is_positive_and_a_flipped_wheel_is_turned_back | new: crates/plugins/core/window/src/logic/convert.rs::the_wheel_up_is_positive_and_a_flipped_wheel_is_turned_back |
| platform | src/convert.rs::window_resize_close_and_focus | new: crates/plugins/core/window/src/logic/convert.rs::window_resize_close_and_focus |
| platform | src/convert.rs::a_negative_size_and_unused_window_events_are_dropped | new: crates/plugins/core/window/src/logic/convert.rs::a_negative_size_and_unused_window_events_are_dropped |
| platform | src/convert.rs::gamepad_events_carry_a_stable_controller_id | new: crates/plugins/core/window/src/logic/convert.rs::gamepad_events_carry_a_stable_controller_id |
| platform | src/convert.rs::sticks_scale_to_minus_one_to_one_and_triggers_to_zero_to_one | new: crates/plugins/core/window/src/logic/convert.rs::sticks_scale_to_minus_one_to_one_and_triggers_to_zero_to_one |
| platform | src/convert.rs::events_the_client_does_not_use_are_dropped | new: crates/plugins/core/window/src/logic/convert.rs::events_the_client_does_not_use_are_dropped |
| platform | src/keys.rs::only_a_letter_key_has_a_letter | new: crates/plugins/core/window/src/types/keys.rs::only_a_letter_key_has_a_letter |
| platform | src/player.rs::the_first_local_player_is_player_zero_and_is_the_default | new: crates/plugins/core/window/src/types/player.rs::the_first_local_player_is_player_zero_and_is_the_default |
| platform | src/tick.rs::the_client_driver_runs_at_sixty_updates_per_second | new: crates/plugins/core/window/src/logic/tick.rs::the_client_driver_runs_at_sixty_updates_per_second |
| platform | src/tick.rs::a_frame_of_one_sixtieth_of_a_second_runs_one_update | new: crates/plugins/core/window/src/logic/tick.rs::a_frame_of_one_sixtieth_of_a_second_runs_one_update |
| platform | src/tick.rs::a_fast_display_runs_sixty_updates_in_a_second_and_blends_between_them | new: crates/plugins/core/window/src/logic/tick.rs::a_fast_display_runs_sixty_updates_in_a_second_and_blends_between_them |
| platform | src/tick.rs::a_slow_display_runs_several_updates_per_frame | new: crates/plugins/core/window/src/logic/tick.rs::a_slow_display_runs_several_updates_per_frame |
| platform | src/tick.rs::a_stall_loses_its_time_instead_of_running_a_burst | new: crates/plugins/core/window/src/logic/tick.rs::a_stall_loses_its_time_instead_of_running_a_burst |
| platform | src/tick.rs::no_time_passing_runs_no_update_and_keeps_the_blend | new: crates/plugins/core/window/src/logic/tick.rs::no_time_passing_runs_no_update_and_keeps_the_blend |
| render-shared | src/fast_hash.rs::a_fast_map_keeps_and_finds_square_positions_and_names | new: crates/plugins/runtime/renderer/shared/src/logic/fast_hash.rs::a_fast_map_keeps_and_finds_square_positions_and_names |
| render-shared | src/frame/atlas.rs::sprites_do_not_overlap_and_keep_their_pixels | new: crates/plugins/runtime/renderer/shared/src/logic/frame/atlas.rs::sprites_do_not_overlap_and_keep_their_pixels |
| render-shared | src/frame/atlas.rs::the_border_repeats_the_edge_colour_without_alpha | new: crates/plugins/runtime/renderer/shared/src/logic/frame/atlas.rs::the_border_repeats_the_edge_colour_without_alpha |
| render-shared | src/frame/atlas.rs::too_many_big_sprites_are_an_error_not_a_panic | new: crates/plugins/runtime/renderer/shared/src/logic/frame/atlas.rs::too_many_big_sprites_are_an_error_not_a_panic |
| render-shared | src/frame/atlas.rs::persistent_places_do_not_overlap_and_are_remembered | new: crates/plugins/runtime/renderer/shared/src/logic/frame/atlas.rs::persistent_places_do_not_overlap_and_are_remembered |
| render-shared | src/frame/atlas.rs::a_full_persistent_atlas_says_so_and_starting_over_empties_it | new: crates/plugins/runtime/renderer/shared/src/logic/frame/atlas.rs::a_full_persistent_atlas_says_so_and_starting_over_empties_it |
| render-shared | src/frame/atlas.rs::an_upload_has_the_sprite_in_the_middle_and_a_transparent_border_with_no_depth | new: crates/plugins/runtime/renderer/shared/src/logic/frame/atlas.rs::an_upload_has_the_sprite_in_the_middle_and_a_transparent_border_with_no_depth |
| render-shared | src/frame/build.rs::the_depth_key_adds_both_coordinates_and_two_per_level | new: crates/plugins/runtime/renderer/shared/src/logic/frame/build.rs::the_depth_key_adds_both_coordinates_and_two_per_level |
| render-shared | src/frame/build.rs::tiles_near_each_other_get_different_ids_and_no_id_is_zero | new: crates/plugins/runtime/renderer/shared/src/logic/frame/build.rs::tiles_near_each_other_get_different_ids_and_no_id_is_zero |
| render-shared | src/frame/build.rs::exact_ties_go_to_the_upper_level_and_to_the_roof_edge_sheet_and_among_roof_edges_to_the_northern_tile | new: crates/plugins/runtime/renderer/shared/src/logic/frame/build.rs::exact_ties_go_to_the_upper_level_and_to_the_roof_edge_sheet_and_among_roof_edges_to_the_northern_tile |
| render-shared | src/frame/build.rs::back_tiles_are_drawn_before_front_tiles_and_levels_bottom_up | new: crates/plugins/runtime/renderer/shared/src/logic/frame/build.rs::back_tiles_are_drawn_before_front_tiles_and_levels_bottom_up |
| render-shared | src/frame/canvas_budget.rs::a_large_limit_and_free_memory_give_the_full_budget | new: crates/plugins/runtime/renderer/shared/src/logic/frame/canvas_budget.rs::a_large_limit_and_free_memory_give_the_full_budget |
| render-shared | src/frame/canvas_budget.rs::memory_that_cannot_be_told_is_taken_to_be_enough | new: crates/plugins/runtime/renderer/shared/src/logic/frame/canvas_budget.rs::memory_that_cannot_be_told_is_taken_to_be_enough |
| render-shared | src/frame/canvas_budget.rs::little_free_memory_gives_the_reduced_budget | new: crates/plugins/runtime/renderer/shared/src/logic/frame/canvas_budget.rs::little_free_memory_gives_the_reduced_budget |
| render-shared | src/frame/canvas_budget.rs::a_small_texture_limit_gives_the_reduced_budget_or_less | new: crates/plugins/runtime/renderer/shared/src/logic/frame/canvas_budget.rs::a_small_texture_limit_gives_the_reduced_budget_or_less |
| render-shared | src/frame/furniture_order.rs::lone_furniture_goes_to_the_square_order | new: crates/plugins/runtime/renderer/shared/src/logic/frame/furniture_order.rs::lone_furniture_goes_to_the_square_order |
| render-shared | src/frame/furniture_order.rs::furniture_meeting_other_furniture_or_a_late_sprite_stays_late | new: crates/plugins/runtime/renderer/shared/src/logic/frame/furniture_order.rs::furniture_meeting_other_furniture_or_a_late_sprite_stays_late |
| render-shared | src/frame/furniture_order.rs::sprites_of_one_square_or_of_other_levels_do_not_decide_for_each_other | new: crates/plugins/runtime/renderer/shared/src/logic/frame/furniture_order.rs::sprites_of_one_square_or_of_other_levels_do_not_decide_for_each_other |
| render-shared | src/frame/gather_tests.rs::a_square_no_rule_touches_draws_the_plain_list | new: crates/plugins/runtime/renderer/shared/src/logic/frame/gather_tests.rs::a_square_no_rule_touches_draws_the_plain_list |
| render-shared | src/frame/gather_tests.rs::a_cut_flag_changes_the_look_of_the_squares_the_readers_table_names_and_of_no_other | new: crates/plugins/runtime/renderer/shared/src/logic/frame/gather_tests.rs::a_cut_flag_changes_the_look_of_the_squares_the_readers_table_names_and_of_no_other |
| render-shared | src/frame/gather_tests.rs::a_roof_edge_is_faded_inside_the_reach_of_a_collapsed_building_and_only_there | new: crates/plugins/runtime/renderer/shared/src/logic/frame/gather_tests.rs::a_roof_edge_is_faded_inside_the_reach_of_a_collapsed_building_and_only_there |
| render-shared | src/frame/gather_tests.rs::the_squares_of_a_world_that_keeps_its_lists_are_the_squares_of_one_that_keeps_nothing | new: crates/plugins/runtime/renderer/shared/src/logic/frame/gather_tests.rs::the_squares_of_a_world_that_keeps_its_lists_are_the_squares_of_one_that_keeps_nothing |
| render-shared | src/frame/placement.rs::the_same_sprite_in_the_same_place_of_the_world_matches_whatever_the_picture_origin | new: crates/plugins/runtime/renderer/shared/src/logic/frame/placement.rs::the_same_sprite_in_the_same_place_of_the_world_matches_whatever_the_picture_origin |
| render-shared | src/frame/placement.rs::a_sprite_outside_the_window_does_not_matter | new: crates/plugins/runtime/renderer/shared/src/logic/frame/placement.rs::a_sprite_outside_the_window_does_not_matter |
| render-shared | src/frame/placement.rs::another_light_a_missing_sprite_or_another_order_is_a_difference | new: crates/plugins/runtime/renderer/shared/src/logic/frame/placement.rs::another_light_a_missing_sprite_or_another_order_is_a_difference |
| render-shared | src/frame/placement.rs::identical_pictures_have_no_changed_region | new: crates/plugins/runtime/renderer/shared/src/logic/frame/placement.rs::identical_pictures_have_no_changed_region |
| render-shared | src/frame/placement.rs::a_sprite_that_changes_adds_its_old_and_its_new_place_and_nothing_else_does | new: crates/plugins/runtime/renderer/shared/src/logic/frame/placement.rs::a_sprite_that_changes_adds_its_old_and_its_new_place_and_nothing_else_does |
| render-shared | src/frame/placement.rs::a_sprite_that_appears_or_goes_is_a_change_where_it_is_and_the_sprites_round_it_are_not | new: crates/plugins/runtime/renderer/shared/src/logic/frame/placement.rs::a_sprite_that_appears_or_goes_is_a_change_where_it_is_and_the_sprites_round_it_are_not |
| render-shared | src/frame/placement.rs::two_sprites_of_one_name_on_a_tile_are_told_apart_by_their_order | new: crates/plugins/runtime/renderer/shared/src/logic/frame/placement.rs::two_sprites_of_one_name_on_a_tile_are_told_apart_by_their_order |
| render-shared | src/frame/region.rs::the_players_own_tile_is_in_the_window | new: crates/plugins/runtime/renderer/shared/src/logic/frame/region.rs::the_players_own_tile_is_in_the_window |
| render-shared | src/frame/region.rs::a_far_tile_is_not | new: crates/plugins/runtime/renderer/shared/src/logic/frame/region.rs::a_far_tile_is_not |
| render-shared | src/frame/region.rs::zooming_out_brings_more_tiles_in | new: crates/plugins/runtime/renderer/shared/src/logic/frame/region.rs::zooming_out_brings_more_tiles_in |
| render-shared | src/frame/region.rs::the_tiles_above_the_player_on_the_next_level_shift_toward_the_south_east | new: crates/plugins/runtime/renderer/shared/src/logic/frame/region.rs::the_tiles_above_the_player_on_the_next_level_shift_toward_the_south_east |
| render-shared | src/frame/sampling.rs::a_whole_pixel_placement_does_not_move | new: crates/plugins/runtime/renderer/shared/src/logic/frame/sampling.rs::a_whole_pixel_placement_does_not_move |
| render-shared | src/frame/sampling.rs::a_corner_between_pixels_goes_to_the_nearest_whole_pixel_and_the_size_stays | new: crates/plugins/runtime/renderer/shared/src/logic/frame/sampling.rs::a_corner_between_pixels_goes_to_the_nearest_whole_pixel_and_the_size_stays |
| render-shared | src/frame/tree_depth.rs::ordinary_tree_pictures_are_trees_and_jumbo_pictures_and_other_plants_are_not | new: crates/plugins/runtime/renderer/shared/src/logic/frame/tree_depth.rs::ordinary_tree_pictures_are_trees_and_jumbo_pictures_and_other_plants_are_not |
| render-shared | src/gpu/block_on.rs::a_ready_future_gives_its_value | new: crates/plugins/runtime/renderer/shared/src/gpu/block_on.rs::a_ready_future_gives_its_value |
| render-shared | src/gpu/block_on.rs::a_future_that_waits_once_still_finishes | new: crates/plugins/runtime/renderer/shared/src/gpu/block_on.rs::a_future_that_waits_once_still_finishes |
| render-shared | src/gpu/video_memory.rs::the_free_memory_of_the_adapter_with_the_device_id_is_read_from_the_listing | new: crates/plugins/runtime/renderer/shared/src/gpu/video_memory.rs::the_free_memory_of_the_adapter_with_the_device_id_is_read_from_the_listing |
| render-shared | src/output.rs::a_flat_picture_has_no_spread_and_a_two_tone_picture_has | new: crates/plugins/runtime/renderer/shared/src/output.rs::a_flat_picture_has_no_spread_and_a_two_tone_picture_has |
| render-shared | src/output.rs::the_png_decodes_back_to_the_same_pixels | new: crates/plugins/runtime/renderer/shared/src/output.rs::the_png_decodes_back_to_the_same_pixels |
| render-shared | src/projection.rs::camera_offsets_match_a_stock_shot | new: crates/plugins/runtime/renderer/shared/src/logic/projection.rs::camera_offsets_match_a_stock_shot |
| render-shared | src/projection.rs::the_world_picture_is_the_zoom_one_window_the_zoomed_window_covers_with_the_same_offsets | new: crates/plugins/runtime/renderer/shared/src/logic/projection.rs::the_world_picture_is_the_zoom_one_window_the_zoomed_window_covers_with_the_same_offsets |
| render-shared | src/projection.rs::camera_offsets_on_level_one_match_a_stock_shot | new: crates/plugins/runtime/renderer/shared/src/logic/projection.rs::camera_offsets_on_level_one_match_a_stock_shot |
| render-shared | src/projection.rs::a_north_corner_lands_where_the_stock_client_put_it | new: crates/plugins/runtime/renderer/shared/src/logic/projection.rs::a_north_corner_lands_where_the_stock_client_put_it |
| render-shared | src/projection.rs::one_level_lifts_a_point_by_192_units | new: crates/plugins/runtime/renderer/shared/src/logic/projection.rs::one_level_lifts_a_point_by_192_units |
| render-shared | src/projection.rs::zoom_divides_exact_numbers_into_pixels | new: crates/plugins/runtime/renderer/shared/src/logic/projection.rs::zoom_divides_exact_numbers_into_pixels |
| render-shared | src/projection.rs::a_trimmed_sprite_sits_at_the_corner_minus_the_frame_anchor_plus_its_offsets | new: crates/plugins/runtime/renderer/shared/src/logic/projection.rs::a_trimmed_sprite_sits_at_the_corner_minus_the_frame_anchor_plus_its_offsets |
| render-shared | src/projection.rs::the_player_stands_at_the_window_middle_and_56_units_lower | new: crates/plugins/runtime/renderer/shared/src/logic/projection.rs::the_player_stands_at_the_window_middle_and_56_units_lower |
| render-shared | src/scene/facing.rs::north_looks_toward_smaller_y_and_east_toward_larger_x | new: crates/plugins/runtime/renderer/shared/src/logic/scene/facing.rs::north_looks_toward_smaller_y_and_east_toward_larger_x |
| render-shared | src/scene/facing.rs::every_set_of_letters_reads_back | new: crates/plugins/runtime/renderer/shared/src/logic/scene/facing.rs::every_set_of_letters_reads_back |
| render-shared | src/scene/file.rs::a_minimal_scene_gets_the_documented_defaults | new: crates/plugins/runtime/renderer/shared/src/logic/scene/file.rs::a_minimal_scene_gets_the_documented_defaults |
| render-shared | src/scene/file.rs::objects_read_their_place_inside_the_square | new: crates/plugins/runtime/renderer/shared/src/logic/scene/file.rs::objects_read_their_place_inside_the_square |
| render-shared | src/scene/file.rs::phases_keep_only_the_fields_they_replace | new: crates/plugins/runtime/renderer/shared/src/logic/scene/file.rs::phases_keep_only_the_fields_they_replace |
| render-shared | src/scene/file.rs::the_vis_levels_default_to_the_scene_level | new: crates/plugins/runtime/renderer/shared/src/logic/scene/file.rs::the_vis_levels_default_to_the_scene_level |
| render-shared | src/scene/file.rs::a_wrong_kind_of_value_is_an_error_naming_the_key | new: crates/plugins/runtime/renderer/shared/src/logic/scene/file.rs::a_wrong_kind_of_value_is_an_error_naming_the_key |
| render-shared | src/scene/shot.rs::a_scene_without_phases_is_one_shot_named_after_the_scene | new: crates/plugins/runtime/renderer/shared/src/logic/scene/shot.rs::a_scene_without_phases_is_one_shot_named_after_the_scene |
| render-shared | src/scene/shot.rs::a_scene_with_one_phase_is_named_like_a_scene_without | new: crates/plugins/runtime/renderer/shared/src/logic/scene/shot.rs::a_scene_with_one_phase_is_named_like_a_scene_without |
| render-shared | src/scene/shot.rs::each_phase_is_a_shot_named_scene_double_underscore_phase | new: crates/plugins/runtime/renderer/shared/src/logic/scene/shot.rs::each_phase_is_a_shot_named_scene_double_underscore_phase |
| render-shared | src/scene/shot.rs::a_phase_replaces_only_the_fields_it_names | new: crates/plugins/runtime/renderer/shared/src/logic/scene/shot.rs::a_phase_replaces_only_the_fields_it_names |
| render-shared | src/scene/shot.rs::the_resolved_scene_carries_the_phase_values_and_the_resolution | new: crates/plugins/runtime/renderer/shared/src/logic/scene/shot.rs::the_resolved_scene_carries_the_phase_values_and_the_resolution |
| render-shared | src/scene/support.rs::a_plain_noon_scene_needs_nothing_unsupported | new: crates/plugins/runtime/renderer/shared/src/logic/scene/support.rs::a_plain_noon_scene_needs_nothing_unsupported |
| render-shared | src/scene/support.rs::characters_items_and_a_visible_player_are_named | new: crates/plugins/runtime/renderer/shared/src/logic/scene/support.rs::characters_items_and_a_visible_player_are_named |
| render-shared | src/scene/support.rs::night_and_unknown_debug_options_are_named | new: crates/plugins/runtime/renderer/shared/src/logic/scene/support.rs::night_and_unknown_debug_options_are_named |
| render-shared | src/sidecar/checks.rs::a_plain_scene_passes_every_check | new: crates/plugins/runtime/renderer/shared/src/logic/sidecar/checks.rs::a_plain_scene_passes_every_check |
| render-shared | src/sidecar/checks.rs::objects_that_are_not_drawn_fail_the_object_checks | new: crates/plugins/runtime/renderer/shared/src/logic/sidecar/checks.rs::objects_that_are_not_drawn_fail_the_object_checks |
| render-shared | src/sidecar/checks.rs::the_hidden_player_check_appears_only_for_a_hidden_player | new: crates/plugins/runtime/renderer/shared/src/logic/sidecar/checks.rs::the_hidden_player_check_appears_only_for_a_hidden_player |
| render-shared | src/sidecar/checks.rs::a_blank_picture_or_a_wrong_size_fails | new: crates/plugins/runtime/renderer/shared/src/logic/sidecar/checks.rs::a_blank_picture_or_a_wrong_size_fails |
| render-shared | src/sidecar/climate.rs::overrides_replace_the_noon_numbers | new: crates/plugins/runtime/renderer/shared/src/logic/sidecar/climate.rs::overrides_replace_the_noon_numbers |
| render-shared | src/sidecar/projection_block.rs::the_grid_comes_first_then_objects_then_probes | new: crates/plugins/runtime/renderer/shared/src/logic/sidecar/projection_block.rs::the_grid_comes_first_then_objects_then_probes |
| render-shared | src/sidecar/projection_block.rs::the_player_square_corner_is_half_a_tile_up_and_left_of_the_feet | new: crates/plugins/runtime/renderer/shared/src/logic/sidecar/projection_block.rs::the_player_square_corner_is_half_a_tile_up_and_left_of_the_feet |
| render-shared | src/sidecar/projection_block.rs::squares_on_one_level_fit_with_no_residual | new: crates/plugins/runtime/renderer/shared/src/logic/sidecar/projection_block.rs::squares_on_one_level_fit_with_no_residual |
| render-shared | src/sidecar/projection_block.rs::squares_on_two_levels_do_not_fit_one_line | new: crates/plugins/runtime/renderer/shared/src/logic/sidecar/projection_block.rs::squares_on_two_levels_do_not_fit_one_line |
| render-shared | src/sidecar/projection_block.rs::pixels_are_the_exact_position_over_the_zoom_rounded_to_two_decimals | new: crates/plugins/runtime/renderer/shared/src/logic/sidecar/projection_block.rs::pixels_are_the_exact_position_over_the_zoom_rounded_to_two_decimals |
| render-shared | src/sprites/depth_source.rs::assignment_lines_name_the_sprite_whose_cell_is_used | new: crates/plugins/runtime/renderer/shared/src/logic/sprites/depth_source.rs::assignment_lines_name_the_sprite_whose_cell_is_used |
| render-shared | src/sprites/depth_source.rs::a_tile_name_splits_at_the_last_underscore | new: crates/plugins/runtime/renderer/shared/src/logic/sprites/depth_source.rs::a_tile_name_splits_at_the_last_underscore |
| render-shared | src/sprites/library.rs::a_mirror_turns_the_picture_and_its_depth_about_the_middle_of_the_frame | new: crates/plugins/runtime/renderer/shared/src/logic/sprites/library.rs::a_mirror_turns_the_picture_and_its_depth_about_the_middle_of_the_frame |
| render-shared | src/sprites/library.rs::a_repainted_sprite_keeps_its_shape_and_takes_colours_where_the_mirror_has_some | new: crates/plugins/runtime/renderer/shared/src/logic/sprites/library.rs::a_repainted_sprite_keeps_its_shape_and_takes_colours_where_the_mirror_has_some |
| render-shared | src/sprites/strays.rs::a_solid_pixel_without_depth_inside_drawn_depth_is_given_its_neighbours_depth | new: crates/plugins/runtime/renderer/shared/src/logic/sprites/strays.rs::a_solid_pixel_without_depth_inside_drawn_depth_is_given_its_neighbours_depth |
| render-shared | src/sprites/strays.rs::the_middle_of_the_neighbours_is_taken_on_a_slope | new: crates/plugins/runtime/renderer/shared/src/logic/sprites/strays.rs::the_middle_of_the_neighbours_is_taken_on_a_slope |
| render-shared | src/sprites/strays.rs::a_transparent_pixel_an_edge_pixel_or_a_wider_gap_is_left_alone | new: crates/plugins/runtime/renderer/shared/src/logic/sprites/strays.rs::a_transparent_pixel_an_edge_pixel_or_a_wider_gap_is_left_alone |
| render-shared | src/stopwatch.rs::laps_come_back_in_the_order_they_ended | new: crates/plugins/runtime/renderer/shared/src/logic/stopwatch.rs::laps_come_back_in_the_order_they_ended |
| render-shared | src/switches.rs::the_faithful_profile_is_the_stock_picture | new: crates/plugins/runtime/renderer/shared/src/logic/switches.rs::the_faithful_profile_is_the_stock_picture |
| render-shared | src/switches.rs::the_player_default_keeps_the_stock_content_and_takes_the_cleaner_look | new: crates/plugins/runtime/renderer/shared/src/logic/switches.rs::the_player_default_keeps_the_stock_content_and_takes_the_cleaner_look |
| render-shared | src/switches.rs::furniture_keeps_the_stock_order_only_in_the_faithful_profile | new: crates/plugins/runtime/renderer/shared/src/logic/switches.rs::furniture_keeps_the_stock_order_only_in_the_faithful_profile |
| render-shared | src/switches.rs::the_clean_profile_has_every_quirk_off_and_every_fix_on | new: crates/plugins/runtime/renderer/shared/src/logic/switches.rs::the_clean_profile_has_every_quirk_off_and_every_fix_on |
| render-shared | src/switches.rs::one_switch_can_be_overridden_on_top_of_a_profile | new: crates/plugins/runtime/renderer/shared/src/logic/switches.rs::one_switch_can_be_overridden_on_top_of_a_profile |
| render-shared | src/switches.rs::the_stocks_late_pass_softness_is_an_extra_that_a_user_can_turn_on_in_any_profile | new: crates/plugins/runtime/renderer/shared/src/logic/switches.rs::the_stocks_late_pass_softness_is_an_extra_that_a_user_can_turn_on_in_any_profile |
| render-shared | src/switches.rs::the_plain_tie_rule_alone_also_closes_the_roof_edge_holes | new: crates/plugins/runtime/renderer/shared/src/logic/switches.rs::the_plain_tie_rule_alone_also_closes_the_roof_edge_holes |
| render-shared | src/view/description.rs::the_areas_of_the_pictures_own_rectangle_are_the_areas_the_view_needs | new: crates/plugins/runtime/renderer/shared/src/view/description.rs::the_areas_of_the_pictures_own_rectangle_are_the_areas_the_view_needs |
| render-shared | src/world/contents.rs::an_object_with_an_empty_picture_stays_in_the_list_but_draws_nothing | new: crates/plugins/runtime/renderer/shared/src/logic/world/contents.rs::an_object_with_an_empty_picture_stays_in_the_list_but_draws_nothing |
| render-shared | src/world/cutaway/chunk_facts.rs::a_square_is_found_where_it_was_put_and_nowhere_else | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway/chunk_facts.rs::a_square_is_found_where_it_was_put_and_nowhere_else |
| render-shared | src/world/cutaway/chunk_facts.rs::places_outside_the_chunk_or_the_levels_hold_nothing | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway/chunk_facts.rs::places_outside_the_chunk_or_the_levels_hold_nothing |
| render-shared | src/world/cutaway/mod.rs::a_player_in_a_room_has_the_wall_in_front_of_the_room_cut | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway/mod.rs::a_player_in_a_room_has_the_wall_in_front_of_the_room_cut |
| render-shared | src/world/cutaway/mod.rs::a_wall_behind_the_room_stays_whole | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway/mod.rs::a_wall_behind_the_room_stays_whole |
| render-shared | src/world/cutaway/runs.rs::a_run_stops_at_a_gap_and_at_the_chunk_edge | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway/runs.rs::a_run_stops_at_a_gap_and_at_the_chunk_edge |
| render-shared | src/world/cutaway/runs.rs::a_west_run_is_a_column | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway/runs.rs::a_west_run_is_a_column |
| render-shared | src/world/cutaway/squares.rs::a_square_outside_the_rectangle_does_not_exist_even_when_its_chunk_holds_it | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway/squares.rs::a_square_outside_the_rectangle_does_not_exist_even_when_its_chunk_holds_it |
| render-shared | src/world/cutaway/squares.rs::the_places_of_a_level_are_the_squares_inside_the_rectangle_on_that_level | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway/squares.rs::the_places_of_a_level_are_the_squares_inside_the_rectangle_on_that_level |
| render-shared | src/world/cutaway/squares.rs::a_map_made_by_hand_grows_to_hold_squares_in_any_chunk | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway/squares.rs::a_map_made_by_hand_grows_to_hold_squares_in_any_chunk |
| render-shared | src/world/cutaway/squares.rs::a_square_that_does_not_exist_is_never_seen | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway/squares.rs::a_square_that_does_not_exist_is_never_seen |
| render-shared | src/world/door_skins.rs::only_closed_west_doors_get_the_next_sprite_of_their_group_as_skin | new: crates/plugins/runtime/renderer/shared/src/logic/world/door_skins.rs::only_closed_west_doors_get_the_next_sprite_of_their_group_as_skin |
| render-shared | src/world/door_states.rs::only_the_doors_listed_open_are_open | new: crates/plugins/runtime/renderer/shared/src/logic/world/door_states.rs::only_the_doors_listed_open_are_open |
| render-shared | src/world/door_states.rs::the_open_picture_is_two_places_after_the_closed_one | new: crates/plugins/runtime/renderer/shared/src/logic/world/door_states.rs::the_open_picture_is_two_places_after_the_closed_one |
| render-shared | src/world/lamps.rs::the_on_sprite_has_on_before_the_tile_number | new: crates/plugins/runtime/renderer/shared/src/logic/world/lamps.rs::the_on_sprite_has_on_before_the_tile_number |
| render-shared | src/world/overlays.rs::a_row_gives_its_entries_with_none_as_no_tile | new: crates/plugins/runtime/renderer/shared/src/logic/world/overlays.rs::a_row_gives_its_entries_with_none_as_no_tile |
| render-shared | src/world/overlays.rs::usage_words_limit_the_levels | new: crates/plugins/runtime/renderer/shared/src/logic/world/overlays.rs::usage_words_limit_the_levels |
| render-shared | src/world/overlays.rs::the_generator_gives_values_below_the_bound_and_is_repeatable | new: crates/plugins/runtime/renderer/shared/src/logic/world/overlays.rs::the_generator_gives_values_below_the_bound_and_is_repeatable |
| render-shared | src/world/passes.rs::furniture_windows_doors_and_curtains_are_late_and_walls_are_not | new: crates/plugins/runtime/renderer/shared/src/logic/world/passes.rs::furniture_windows_doors_and_curtains_are_late_and_walls_are_not |
| render-shared | src/world/passes.rs::furniture_in_square_order_leaves_only_windows_doors_and_curtains_late | new: crates/plugins/runtime/renderer/shared/src/logic/world/passes.rs::furniture_in_square_order_leaves_only_windows_doors_and_curtains_late |
| render-shared | src/world/square_cache.rs::the_facts_of_a_loaded_chunk_are_read_once_and_a_chunk_that_is_not_loaded_is_never_kept | new: crates/plugins/runtime/renderer/shared/src/logic/world/square_cache.rs::the_facts_of_a_loaded_chunk_are_read_once_and_a_chunk_that_is_not_loaded_is_never_kept |
| render-shared | src/world/stacking.rs::a_phone_of_34_on_a_nightstand_of_35_is_lifted_by_one | new: crates/plugins/runtime/renderer/shared/src/logic/world/stacking.rs::a_phone_of_34_on_a_nightstand_of_35_is_lifted_by_one |
| render-shared | src/world/stacking.rs::a_television_of_15_on_a_low_table_of_18_is_lifted_by_three | new: crates/plugins/runtime/renderer/shared/src/logic/world/stacking.rs::a_television_of_15_on_a_low_table_of_18_is_lifted_by_three |
| render-shared | src/world/stacking.rs::a_plant_of_34_on_a_round_table_of_27_sinks_by_seven | new: crates/plugins/runtime/renderer/shared/src/logic/world/stacking.rs::a_plant_of_34_on_a_round_table_of_27_sinks_by_seven |
| render-shared | src/world/stacking.rs::an_object_with_a_surface_offset_and_no_table_sinks_by_its_surface | new: crates/plugins/runtime/renderer/shared/src/logic/world/stacking.rs::an_object_with_a_surface_offset_and_no_table_sinks_by_its_surface |
| render-shared | src/world/stacking.rs::a_counter_top_is_a_table_for_what_comes_after_but_is_not_lifted | new: crates/plugins/runtime/renderer/shared/src/logic/world/stacking.rs::a_counter_top_is_a_table_for_what_comes_after_but_is_not_lifted |
| render-shared | src/world/stacking.rs::two_tables_in_one_square_chain_their_surfaces | new: crates/plugins/runtime/renderer/shared/src/logic/world/stacking.rs::two_tables_in_one_square_chain_their_surfaces |
| render-shared | src/world/stacking.rs::objects_that_cannot_stand_on_things_stay_at_zero | new: crates/plugins/runtime/renderer/shared/src/logic/world/stacking.rs::objects_that_cannot_stand_on_things_stay_at_zero |
| render-shared | src/world/tile_facts.rs::the_geometry_file_gives_surface_and_the_late_pass_flag_by_sprite_name | new: crates/plugins/runtime/renderer/shared/src/logic/world/tile_facts.rs::the_geometry_file_gives_surface_and_the_late_pass_flag_by_sprite_name |
| render-shared | src/world/vision.rs::squares_close_to_the_player_are_seen_in_every_direction | new: crates/plugins/runtime/renderer/shared/src/logic/world/vision.rs::squares_close_to_the_player_are_seen_in_every_direction |
| render-shared | src/world/vision.rs::far_squares_are_seen_inside_the_cone_and_not_behind | new: crates/plugins/runtime/renderer/shared/src/logic/world/vision.rs::far_squares_are_seen_inside_the_cone_and_not_behind |
| render-shared | src/world/vision.rs::a_square_on_another_level_is_not_in_view | new: crates/plugins/runtime/renderer/shared/src/logic/world/vision.rs::a_square_on_another_level_is_not_in_view |
| render-shared | src/world/vision.rs::the_cone_turns_with_the_facing | new: crates/plugins/runtime/renderer/shared/src/logic/world/vision.rs::the_cone_turns_with_the_facing |
| render-shared | tests/object_states.rs::a_door_the_game_opens_shows_its_open_picture_and_shut_again_its_closed_one | new: crates/plugins/runtime/renderer/shared/tests/object_states.rs::a_door_the_game_opens_shows_its_open_picture_and_shut_again_its_closed_one |
| render-shared | tests/object_states.rs::a_light_switch_draws_its_lit_picture_when_the_world_says_it_is_on | new: crates/plugins/runtime/renderer/shared/tests/object_states.rs::a_light_switch_draws_its_lit_picture_when_the_world_says_it_is_on |
| render-shared | tests/player_sight.rs::a_solid_block_hides_the_squares_behind_it_and_the_players_own_square_is_always_seen | new: crates/plugins/runtime/renderer/shared/tests/player_sight.rs::a_solid_block_hides_the_squares_behind_it_and_the_players_own_square_is_always_seen |
| render-shared | tests/player_sight.rs::a_square_ahead_in_the_open_is_seen_and_one_behind_him_is_seen_but_not_in_view | new: crates/plugins/runtime/renderer/shared/tests/player_sight.rs::a_square_ahead_in_the_open_is_seen_and_one_behind_him_is_seen_but_not_in_view |
| render-shared | tests/player_sight.rs::the_sight_a_kept_world_works_out_when_asked_is_the_sight_of_the_whole_area_worked_out_at_once | new: crates/plugins/runtime/renderer/shared/tests/player_sight.rs::the_sight_a_kept_world_works_out_when_asked_is_the_sight_of_the_whole_area_worked_out_at_once |
| render-shared | tests/unloaded_area.rs::a_picture_of_an_unloaded_area_has_no_squares_and_no_sprites | new: crates/plugins/runtime/renderer/shared/tests/unloaded_area.rs::a_picture_of_an_unloaded_area_has_no_squares_and_no_sprites |
| render-shared | tests/unloaded_area.rs::the_picture_asks_for_the_chunks_it_reads_in_one_fixed_order | new: crates/plugins/runtime/renderer/shared/tests/unloaded_area.rs::the_picture_asks_for_the_chunks_it_reads_in_one_fixed_order |
| render-shared | tests/unloaded_area.rs::a_loaded_square_is_read_with_its_sprites | new: crates/plugins/runtime/renderer/shared/tests/unloaded_area.rs::a_loaded_square_is_read_with_its_sprites |
| render-vanilla | src/vertices.rs::a_quad_is_six_vertices_of_fourteen_floats | new: crates/plugins/runtime/renderer/vanilla/src/vertices.rs::a_quad_is_six_vertices_of_fourteen_floats |
| render-vanilla | src/vertices.rs::a_shifted_sprite_gets_one_more_row_and_texels_that_run_earlier | new: crates/plugins/runtime/renderer/vanilla/src/vertices.rs::a_shifted_sprite_gets_one_more_row_and_texels_that_run_earlier |
| render-vanilla | src/vertices.rs::the_far_corner_carries_the_far_position_texel_and_frame_row | new: crates/plugins/runtime/renderer/vanilla/src/vertices.rs::the_far_corner_carries_the_far_position_texel_and_frame_row |
| render-vanilla | tests/draw_order.rs::the_nearer_tile_wins_whatever_is_drawn_last | new: crates/plugins/runtime/renderer/vanilla/tests/draw_order.rs::the_nearer_tile_wins_whatever_is_drawn_last |
| render-vanilla | tests/draw_order.rs::within_a_tile_the_depth_picture_orders_pixels | new: crates/plugins/runtime/renderer/vanilla/tests/draw_order.rs::within_a_tile_the_depth_picture_orders_pixels |
| render-vanilla | tests/draw_order.rs::a_later_sprite_of_the_same_tile_is_painted_over_an_earlier_one_whatever_the_depth_says | new: crates/plugins/runtime/renderer/vanilla/tests/draw_order.rs::a_later_sprite_of_the_same_tile_is_painted_over_an_earlier_one_whatever_the_depth_says |
| render-vanilla | tests/draw_order.rs::two_sprites_of_the_late_pass_cover_each_other_by_order_not_by_depth | new: crates/plugins/runtime/renderer/vanilla/tests/draw_order.rs::two_sprites_of_the_late_pass_cover_each_other_by_order_not_by_depth |
| render-vanilla | tests/draw_order.rs::a_late_pass_sprite_is_hidden_by_a_nearer_ordinary_sprite_and_never_hides_one_drawn_after_it | new: crates/plugins/runtime/renderer/vanilla/tests/draw_order.rs::a_late_pass_sprite_is_hidden_by_a_nearer_ordinary_sprite_and_never_hides_one_drawn_after_it |
| render-vanilla | tests/draw_order.rs::a_late_pass_sprite_does_not_write_depth | new: crates/plugins/runtime/renderer/vanilla/tests/draw_order.rs::a_late_pass_sprite_does_not_write_depth |
| render-vanilla | tests/draw_order.rs::a_late_pass_sprite_covers_the_pixels_its_own_tile_drew_whatever_the_depth | new: crates/plugins/runtime/renderer/vanilla/tests/draw_order.rs::a_late_pass_sprite_covers_the_pixels_its_own_tile_drew_whatever_the_depth |
| render-vanilla | tests/draw_order.rs::pixels_with_no_depth_level_are_not_drawn | new: crates/plugins/runtime/renderer/vanilla/tests/draw_order.rs::pixels_with_no_depth_level_are_not_drawn |
| render-vanilla | tests/draw_order.rs::the_light_of_the_square_multiplies_the_colour | new: crates/plugins/runtime/renderer/vanilla/tests/draw_order.rs::the_light_of_the_square_multiplies_the_colour |
| render-vanilla | tests/draw_order.rs::a_lamp_glow_is_painted_over_its_own_tile_and_hidden_by_a_nearer_tile_drawn_later | new: crates/plugins/runtime/renderer/vanilla/tests/draw_order.rs::a_lamp_glow_is_painted_over_its_own_tile_and_hidden_by_a_nearer_tile_drawn_later |
| render-vanilla | tests/draw_order.rs::a_faint_edge_pixel_of_the_earlier_tile_does_not_cut_a_hole_in_the_next_tile_on_the_same_plane | new: crates/plugins/runtime/renderer/vanilla/tests/draw_order.rs::a_faint_edge_pixel_of_the_earlier_tile_does_not_cut_a_hole_in_the_next_tile_on_the_same_plane |
| render-vanilla | tests/draw_order.rs::a_world_picture_twice_the_window_scales_down_keeping_a_flat_colour | new: crates/plugins/runtime/renderer/vanilla/tests/draw_order.rs::a_world_picture_twice_the_window_scales_down_keeping_a_flat_colour |
| render-vanilla | tests/draw_order.rs::the_final_pass_puts_the_inside_of_a_sprite_through_the_colour_curve | new: crates/plugins/runtime/renderer/vanilla/tests/draw_order.rs::the_final_pass_puts_the_inside_of_a_sprite_through_the_colour_curve |
| render-vanilla | tests/draw_order.rs::the_final_pass_lets_the_right_and_upper_neighbours_leak_in | new: crates/plugins/runtime/renderer/vanilla/tests/draw_order.rs::the_final_pass_lets_the_right_and_upper_neighbours_leak_in |
| render-vanilla | tests/draw_order.rs::at_whole_pixel_positions_every_screen_pixel_is_exactly_one_texture_pixel | new: crates/plugins/runtime/renderer/vanilla/tests/draw_order.rs::at_whole_pixel_positions_every_screen_pixel_is_exactly_one_texture_pixel |
| render-vanilla | tests/draw_order.rs::a_tree_has_one_depth_for_its_whole_picture_three_keys_above_its_square | new: crates/plugins/runtime/renderer/vanilla/tests/draw_order.rs::a_tree_has_one_depth_for_its_whole_picture_three_keys_above_its_square |
| render-vanilla | tests/draw_order.rs::a_faint_pixel_with_its_own_tie_bias_does_not_block_the_exact_tie_of_the_next_tile | new: crates/plugins/runtime/renderer/vanilla/tests/draw_order.rs::a_faint_pixel_with_its_own_tie_bias_does_not_block_the_exact_tie_of_the_next_tile |
| settings | src/audio.rs::with_nothing_written_down_the_mode_is_off_and_the_volume_full | new: crates/plugins/core/settings/src/logic/audio.rs::with_nothing_written_down_the_mode_is_off_and_the_volume_full |
| settings | src/audio.rs::the_file_is_read_and_the_command_line_wins_key_by_key | new: crates/plugins/core/settings/src/logic/audio.rs::the_file_is_read_and_the_command_line_wins_key_by_key |
| settings | src/audio.rs::a_mode_that_is_not_one_of_the_five_and_a_volume_outside_zero_to_one_are_refused | new: crates/plugins/core/settings/src/logic/audio.rs::a_mode_that_is_not_one_of_the_five_and_a_volume_outside_zero_to_one_are_refused |
| settings | src/audio.rs::the_switch_layer_leaves_audio_pairs_alone | new: crates/plugins/core/settings/src/logic/audio.rs::the_switch_layer_leaves_audio_pairs_alone |
| settings | src/file.rs::a_full_file_is_read | new: crates/plugins/core/settings/src/logic/file.rs::a_full_file_is_read |
| settings | src/file.rs::an_empty_file_says_nothing | new: crates/plugins/core/settings/src/logic/file.rs::an_empty_file_says_nothing |
| settings | src/file.rs::mistakes_are_errors_with_a_message | new: crates/plugins/core/settings/src/logic/file.rs::mistakes_are_errors_with_a_message |
| settings | src/layer.rs::pairs_set_profile_lists_and_switches | new: crates/plugins/core/settings/src/logic/layer.rs::pairs_set_profile_lists_and_switches |
| settings | src/layer.rs::bad_pairs_are_errors_not_panics | new: crates/plugins/core/settings/src/logic/layer.rs::bad_pairs_are_errors_not_panics |
| settings | src/namespace.rs::a_namespace_covers_itself_and_what_is_below_it | new: crates/plugins/core/settings/src/logic/namespace.rs::a_namespace_covers_itself_and_what_is_below_it |
| settings | src/namespace.rs::a_namespace_does_not_cover_a_longer_word_or_a_sibling | new: crates/plugins/core/settings/src/logic/namespace.rs::a_namespace_does_not_cover_a_longer_word_or_a_sibling |
| settings | src/namespace.rs::depth_counts_words | new: crates/plugins/core/settings/src/logic/namespace.rs::depth_counts_words |
| settings | src/namespace.rs::parents_come_shortest_first | new: crates/plugins/core/settings/src/logic/namespace.rs::parents_come_shortest_first |
| settings | src/namespace.rs::malformed_spellings_are_refused | new: crates/plugins/core/settings/src/logic/namespace.rs::malformed_spellings_are_refused |
| settings | tests/built_in_profiles.rs::faithful_forces_every_switch_to_the_original | new: crates/plugins/core/settings/tests/built_in_profiles.rs::faithful_forces_every_switch_to_the_original |
| settings | tests/built_in_profiles.rs::clean_has_quirks_off_and_fixes_on | new: crates/plugins/core/settings/tests/built_in_profiles.rs::clean_has_quirks_off_and_fixes_on |
| settings | tests/built_in_profiles.rs::faithful_cosmetic_differs_from_faithful_in_the_cosmetic_and_sampling_namespaces | new: crates/plugins/core/settings/tests/built_in_profiles.rs::faithful_cosmetic_differs_from_faithful_in_the_cosmetic_and_sampling_namespaces |
| settings | tests/built_in_profiles.rs::the_player_default_is_faithful_cosmetic | new: crates/plugins/core/settings/tests/built_in_profiles.rs::the_player_default_is_faithful_cosmetic |
| settings | tests/built_in_profiles.rs::explain_names_the_rule_that_decided | new: crates/plugins/core/settings/tests/built_in_profiles.rs::explain_names_the_rule_that_decided |
| settings | tests/built_in_profiles.rs::list_has_one_line_per_switch_with_restart_note | new: crates/plugins/core/settings/tests/built_in_profiles.rs::list_has_one_line_per_switch_with_restart_note |
| settings | tests/built_in_profiles.rs::an_extra_is_off_in_every_profile_until_someone_turns_it_on | new: crates/plugins/core/settings/tests/built_in_profiles.rs::an_extra_is_off_in_every_profile_until_someone_turns_it_on |
| settings | tests/known_switches.rs::faithful_has_both_quirks_on | new: crates/plugins/core/settings/tests/known_switches.rs::faithful_has_both_quirks_on |
| settings | tests/known_switches.rs::faithful_cosmetic_is_faithful_until_a_cosmetic_switch_exists | new: crates/plugins/core/settings/tests/known_switches.rs::faithful_cosmetic_is_faithful_until_a_cosmetic_switch_exists |
| settings | tests/known_switches.rs::clean_has_both_quirks_off | new: crates/plugins/core/settings/tests/known_switches.rs::clean_has_both_quirks_off |
| settings | tests/namespace_tree.rs::an_include_covers_everything_below_it | new: crates/plugins/core/settings/tests/namespace_tree.rs::an_include_covers_everything_below_it |
| settings | tests/namespace_tree.rs::the_deeper_namespace_wins_whatever_the_order | new: crates/plugins/core/settings/tests/namespace_tree.rs::the_deeper_namespace_wins_whatever_the_order |
| settings | tests/namespace_tree.rs::include_below_an_exclude_wins_again | new: crates/plugins/core/settings/tests/namespace_tree.rs::include_below_an_exclude_wins_again |
| settings | tests/namespace_tree.rs::an_equally_deep_rule_from_a_later_layer_wins | new: crates/plugins/core/settings/tests/namespace_tree.rs::an_equally_deep_rule_from_a_later_layer_wins |
| settings | tests/namespace_tree.rs::one_list_that_includes_and_excludes_a_namespace_is_refused | new: crates/plugins/core/settings/tests/namespace_tree.rs::one_list_that_includes_and_excludes_a_namespace_is_refused |
| settings | tests/namespace_tree.rs::a_switch_override_beats_every_rule_and_says_so | new: crates/plugins/core/settings/tests/namespace_tree.rs::a_switch_override_beats_every_rule_and_says_so |
| settings | tests/namespace_tree.rs::the_command_line_beats_the_file_beats_the_default | new: crates/plugins/core/settings/tests/namespace_tree.rs::the_command_line_beats_the_file_beats_the_default |
| settings | tests/namespace_tree.rs::choosing_a_profile_drops_the_lower_layers_lists_and_overrides | new: crates/plugins/core/settings/tests/namespace_tree.rs::choosing_a_profile_drops_the_lower_layers_lists_and_overrides |
| settings | tests/namespace_tree.rs::a_profile_defined_in_the_file_is_chosen_by_name | new: crates/plugins/core/settings/tests/namespace_tree.rs::a_profile_defined_in_the_file_is_chosen_by_name |
| settings | tests/namespace_tree.rs::profiles_are_data_so_a_profile_value_works_without_the_file | new: crates/plugins/core/settings/tests/namespace_tree.rs::profiles_are_data_so_a_profile_value_works_without_the_file |
| settings | tests/server_split.rs::server_values_hold_exactly_the_server_wide_switches | new: crates/plugins/core/settings/tests/server_split.rs::server_values_hold_exactly_the_server_wide_switches |
| settings | tests/server_split.rs::the_values_survive_serialisation | new: crates/plugins/core/settings/tests/server_split.rs::the_values_survive_serialisation |
| settings | tests/server_split.rs::a_client_takes_the_servers_values_and_ignores_its_own_overrides | new: crates/plugins/core/settings/tests/server_split.rs::a_client_takes_the_servers_values_and_ignores_its_own_overrides |
| settings | tests/server_split.rs::a_stock_server_gets_the_original_rules_for_server_wide_switches | new: crates/plugins/core/settings/tests/server_split.rs::a_stock_server_gets_the_original_rules_for_server_wide_switches |
| settings | tests/server_split.rs::values_from_a_different_build_are_refused | new: crates/plugins/core/settings/tests/server_split.rs::values_from_a_different_build_are_refused |
| settings | tests/validation.rs::an_unknown_namespace_is_named_with_its_origin | new: crates/plugins/core/settings/tests/validation.rs::an_unknown_namespace_is_named_with_its_origin |
| settings | tests/validation.rs::an_unknown_switch_is_refused_and_ids_are_not_aliases | new: crates/plugins/core/settings/tests/validation.rs::an_unknown_switch_is_refused_and_ids_are_not_aliases |
| settings | tests/validation.rs::an_unknown_profile_is_refused | new: crates/plugins/core/settings/tests/validation.rs::an_unknown_profile_is_refused |
| settings | tests/validation.rs::a_file_cannot_reuse_a_built_in_profile_name | new: crates/plugins/core/settings/tests/validation.rs::a_file_cannot_reuse_a_built_in_profile_name |
| settings | tests/validation.rs::a_custom_profile_with_a_bad_namespace_is_refused_even_when_unused | new: crates/plugins/core/settings/tests/validation.rs::a_custom_profile_with_a_bad_namespace_is_refused_even_when_unused |
| settings | tests/validation.rs::parse_errors_do_not_panic | new: crates/plugins/core/settings/tests/validation.rs::parse_errors_do_not_panic |
| settings | tests/validation.rs::duplicate_ids_and_slugs_are_rejected_across_owners | new: crates/plugins/core/settings/tests/validation.rs::duplicate_ids_and_slugs_are_rejected_across_owners |
| settings | tests/validation.rs::a_part_of_a_row_may_carry_a_letter_after_the_number | new: crates/plugins/core/settings/tests/validation.rs::a_part_of_a_row_may_carry_a_letter_after_the_number |
| settings | tests/validation.rs::malformed_declarations_are_rejected | new: crates/plugins/core/settings/tests/validation.rs::malformed_declarations_are_rejected |
| settings | tests/validation.rs::an_empty_registry_still_resolves_the_built_in_profiles | new: crates/plugins/core/settings/tests/validation.rs::an_empty_registry_still_resolves_the_built_in_profiles |
| settings | tests/validation.rs::a_namespace_that_only_an_owner_declares_is_valid | new: crates/plugins/core/settings/tests/validation.rs::a_namespace_that_only_an_owner_declares_is_valid |
| sim | src/clock.rs::the_clock_reads_back_the_night_and_hour_it_was_set_to | new: crates/plugins/simulation/climate/src/logic/clock.rs::the_clock_reads_back_the_night_and_hour_it_was_set_to |
| sim | src/clock.rs::one_update_moves_the_clock_by_the_spec_formula | new: crates/plugins/simulation/climate/src/logic/clock.rs::one_update_moves_the_clock_by_the_spec_formula |
| sim | src/clock.rs::game_minutes_per_update_is_m_over_twice_the_day_length | new: crates/plugins/simulation/climate/src/logic/clock.rs::game_minutes_per_update_is_m_over_twice_the_day_length |
| sim | src/clock.rs::a_longer_real_day_moves_the_clock_less_per_update | new: crates/plugins/simulation/climate/src/logic/clock.rs::a_longer_real_day_moves_the_clock_less_per_update |
| sim | src/clock.rs::the_night_count_goes_up_at_seven_in_the_morning_and_not_at_midnight | new: crates/plugins/simulation/climate/src/logic/clock.rs::the_night_count_goes_up_at_seven_in_the_morning_and_not_at_midnight |
| sim | src/clock.rs::midnight_moves_the_date_and_not_the_night_count | new: crates/plugins/simulation/climate/src/logic/clock.rs::midnight_moves_the_date_and_not_the_night_count |
| sim | src/clock.rs::a_clock_set_to_exactly_seven_counts_a_night_at_the_next_update | new: crates/plugins/simulation/climate/src/logic/clock.rs::a_clock_set_to_exactly_seven_counts_a_night_at_the_next_update |
| sim | src/clock.rs::the_start_fields_apply_at_restart_only | new: crates/plugins/simulation/climate/src/logic/clock.rs::the_start_fields_apply_at_restart_only |
| sim | src/clock.rs::the_whole_hour_cuts_the_time_of_day | new: crates/plugins/simulation/climate/src/logic/clock.rs::the_whole_hour_cuts_the_time_of_day |
| sim | src/clock.rs::a_day_length_must_be_positive | new: crates/plugins/simulation/climate/src/logic/clock.rs::a_day_length_must_be_positive |
| sim | src/collision.rs::a_wall_piece_stops_walking_across_its_edge_in_both_directions | new: crates/plugins/simulation/nav/src/logic/collision.rs::a_wall_piece_stops_walking_across_its_edge_in_both_directions |
| sim | src/collision.rs::a_west_wall_piece_stops_the_step_to_the_west_and_back | new: crates/plugins/simulation/nav/src/logic/collision.rs::a_west_wall_piece_stops_the_step_to_the_west_and_back |
| sim | src/collision.rs::a_window_and_a_closed_door_stop_walking | new: crates/plugins/simulation/nav/src/logic/collision.rs::a_window_and_a_closed_door_stop_walking |
| sim | src/collision.rs::windows_are_hoppable_doors_alone_are_not_and_walls_only_when_low | new: crates/plugins/simulation/nav/src/logic/collision.rs::windows_are_hoppable_doors_alone_are_not_and_walls_only_when_low |
| sim | src/collision.rs::a_solid_object_is_refused_by_the_free_square_test_not_by_the_edge_test | new: crates/plugins/simulation/nav/src/logic/collision.rs::a_solid_object_is_refused_by_the_free_square_test_not_by_the_edge_test |
| sim | src/collision.rs::squares_that_are_not_neighbours_or_do_not_exist_are_not_steps | new: crates/plugins/simulation/nav/src/logic/collision.rs::squares_that_are_not_neighbours_or_do_not_exist_are_not_steps |
| sim | src/multiplier.rs::a_steady_server_has_the_multiplier_3_and_a_steady_client_0_5 | new: crates/plugins/core/time/src/logic/multiplier.rs::a_steady_server_has_the_multiplier_3_and_a_steady_client_0_5 |
| sim | src/multiplier.rs::the_raw_multiplier_is_1_6_times_the_thirty_per_second_one | new: crates/plugins/core/time/src/logic/multiplier.rs::the_raw_multiplier_is_1_6_times_the_thirty_per_second_one |
| sim | src/multiplier.rs::a_lasting_slowdown_gives_30_times_the_update_time | new: crates/plugins/core/time/src/logic/multiplier.rs::a_lasting_slowdown_gives_30_times_the_update_time |
| sim | src/multiplier.rs::one_long_stall_moves_the_server_multiplier_only_a_little_and_then_it_recovers | new: crates/plugins/core/time/src/logic/multiplier.rs::one_long_stall_moves_the_server_multiplier_only_a_little_and_then_it_recovers |
| sim | src/multiplier.rs::the_client_multiplier_follows_the_frame_time_without_smoothing | new: crates/plugins/core/time/src/logic/multiplier.rs::the_client_multiplier_follows_the_frame_time_without_smoothing |
| sim | src/multiplier.rs::a_fixed_raw_multiplier_wins_until_it_is_cleared | new: crates/plugins/core/time/src/logic/multiplier.rs::a_fixed_raw_multiplier_wins_until_it_is_cleared |
| sim | src/noise.rs::sounds_come_out_in_the_order_posted_and_only_once | new: crates/plugins/simulation/zombies/src/ecs/resources/noise_queue.rs::sounds_come_out_in_the_order_posted_and_only_once |
| sim | src/noise.rs::a_sound_with_no_radius_or_no_volume_is_not_posted | new: crates/plugins/simulation/zombies/src/ecs/resources/noise_queue.rs::a_sound_with_no_radius_or_no_volume_is_not_posted |
| sim | src/options.rs::a_source_with_nothing_gives_the_stock_server | new: crates/plugins/simulation/actors/src/ecs/resources/options.rs::a_source_with_nothing_gives_the_stock_server |
| sim | src/options.rs::the_listed_options_reach_the_rules | new: crates/plugins/simulation/actors/src/ecs/resources/options.rs::the_listed_options_reach_the_rules |
| sim | src/options.rs::a_stats_decrease_outside_one_to_five_keeps_the_default | new: crates/plugins/simulation/actors/src/ecs/resources/options.rs::a_stats_decrease_outside_one_to_five_keeps_the_default |
| sim | src/shutoff.rs::shutoff_draws_stay_inside_the_mode_range | new: crates/plugins/simulation/world/src/logic/shutoff.rs::shutoff_draws_stay_inside_the_mode_range |
| sim | src/tunables.rs::the_vanilla_table_gives_the_vanilla_defaults | new: crates/plugins/simulation/actors/src/ecs/resources/tunables.rs::the_vanilla_table_gives_the_vanilla_defaults |
| sim | src/tunables.rs::a_changed_key_reaches_its_domain | new: crates/plugins/simulation/actors/src/ecs/resources/tunables.rs::a_changed_key_reaches_its_domain |
| sim | src/tunables.rs::a_missing_key_stops_start_up_with_its_name | new: crates/plugins/simulation/actors/src/ecs/resources/tunables.rs::a_missing_key_stops_start_up_with_its_name |
| sim | tests/characters.rs::one_update_of_an_idle_character_raises_hunger_by_the_specs_example_step | new: crates/plugins/simulation/actors/tests/characters_tick.rs |
| sim | tests/characters.rs::updating_one_character_leaves_the_clock_and_the_other_characters_alone | new: crates/plugins/runtime/lua/tests/one_character_update.rs::updating_one_character_leaves_the_others_alone |
| sim | tests/characters.rs::a_tick_moves_the_clock_first_and_then_the_characters | new: crates/plugins/simulation/actors/tests/characters_tick.rs::a_tick_moves_the_clock_and_then_the_characters |
| sim | tests/characters.rs::the_moodle_shows_the_level_of_the_statistics_at_the_start_of_the_update | new: crates/plugins/simulation/actors/tests/characters_tick.rs |
| sim | tests/characters.rs::carrying_capacity_uses_strength_and_the_moodles_of_the_previous_update | new: crates/plugins/simulation/actors/tests/characters_tick.rs |
| sim | tests/characters.rs::a_new_characters_maximum_weight_is_the_new_character_value_until_its_first_update | new: crates/plugins/simulation/actors/tests/characters_tick.rs |
| sim | tests/characters.rs::a_character_that_changed_is_marked_once_and_the_marks_are_taken | dropped: dirty marks per kind are not in the new core (ecs.md 24); nothing reads a mark of changed characters, the net plugin reads changed chunks |
| sim | tests/characters.rs::a_removed_character_is_stale_and_no_longer_updated | new: crates/plugins/simulation/actors/tests/characters_tick.rs::a_removed_character_is_gone_and_no_longer_updated |
| sim | tests/characters.rs::a_hook_can_spawn_and_remove_characters_and_they_take_effect_at_the_boundary | new: crates/core/tests/scheduler.rs::commands_apply_at_the_boundary_after_the_stage |
| sim | tests/characters.rs::a_second_of_play_changes_the_body_the_same_in_every_mode | new: crates/plugins/simulation/actors/tests/characters_tick.rs |
| sim | tests/characters.rs::a_shorter_game_day_moves_the_clock_faster_and_the_body_in_step_with_it | new: crates/plugins/simulation/actors/tests/characters_tick.rs |
| sim | tests/characters.rs::sleep_rules_decide_whether_fatigue_builds_up | new: crates/plugins/simulation/actors/tests/characters_tick.rs |
| sim | tests/characters.rs::the_stats_decrease_option_scales_the_hunger_step | new: crates/plugins/simulation/actors/tests/characters_tick.rs |
| sim | tests/characters.rs::a_changed_tunable_copied_at_start_changes_the_rate_and_a_later_change_of_a_copy_does_not | new: crates/plugins/simulation/actors/tests/characters_tick.rs::a_changed_tunable_copied_at_start_changes_the_rate |
| sim | tests/characters.rs::the_same_world_gives_the_same_characters_after_the_same_ticks | new: crates/plugins/simulation/actors/tests/characters_tick.rs::the_same_host_gives_the_same_characters_after_the_same_ticks |
| sim | tests/collision_real_world.rs::windows_climb_doors_alone_do_not_and_walls_climb_at_the_oracles_share | new: crates/plugins/simulation/nav/tests/collision_real_world.rs::windows_climb_doors_alone_do_not_and_walls_climb_at_the_oracles_share |
| sim | tests/door_states.rs::a_door_stops_walking_exactly_while_it_is_shut | new: crates/plugins/simulation/zombies/tests/door_states.rs::a_door_stops_walking_exactly_while_it_is_shut |
| sim | tests/door_states.rs::a_barricade_stops_walking_through_an_open_door | new: crates/plugins/simulation/zombies/tests/door_states.rs::a_barricade_stops_walking_through_an_open_door |
| sim | tests/door_states.rs::a_window_lets_a_character_through_only_with_an_opening_and_no_barricade | new: crates/plugins/simulation/zombies/tests/door_states.rs::a_window_lets_a_character_through_only_with_an_opening_and_no_barricade |
| sim | tests/door_states.rs::a_zombie_walks_through_a_door_the_game_opened_and_stops_at_one_it_did_not | new: crates/plugins/simulation/zombies/tests/door_states.rs::a_zombie_walks_through_a_door_the_game_opened_and_stops_at_one_it_did_not |
| sim | tests/door_states.rs::two_worlds_given_the_same_changes_agree_on_every_state | new: crates/plugins/simulation/zombies/tests/door_states.rs::two_worlds_given_the_same_changes_agree_on_every_state |
| sim | tests/movement_combat.rs::the_movement_phase_sets_the_speed_variables_of_every_character_each_tick | new: crates/plugins/simulation/actors/tests/characters_tick.rs::the_movement_stage_sets_the_speed_variables_of_every_character_each_tick |
| sim | tests/movement_combat.rs::added_pain_falls_by_a_little_every_tick | new: crates/plugins/simulation/actors/tests/characters_tick.rs |
| sim | tests/movement_combat.rs::the_barefoot_wounded_quirk_is_kept_by_default_and_can_be_turned_off | new: crates/plugins/simulation/actors/tests/characters_tick.rs |
| sim | tests/movement_combat.rs::the_combat_configuration_is_one_live_object_of_the_world | new: crates/plugins/simulation/actors/tests/characters_tick.rs::the_combat_configuration_is_one_live_resource |
| sim | tests/movement_combat.rs::the_movement_phase_runs_right_after_the_characters_phase | new: crates/plugins/simulation/actors/tests/characters_stage.rs::the_movement_update_raises_wounds_then_sets_the_speeds_then_lets_the_pain_fall |
| sim | tests/paths.rs::a_lone_request_is_answered_in_the_nav_phase_of_the_third_update_after_it | new: crates/plugins/simulation/nav/tests/path_requests.rs::a_lone_request_is_answered_in_the_nav_stage_of_the_third_update_after_it |
| sim | tests/paths.rs::the_wait_counts_from_the_update_the_request_was_made_in | new: crates/plugins/simulation/nav/tests/path_requests.rs |
| sim | tests/paths.rs::a_failed_request_is_answered_one_update_sooner_for_a_zombie_than_for_a_player | new: crates/plugins/simulation/nav/tests/path_requests.rs |
| sim | tests/paths.rs::a_burst_is_answered_eight_at_the_third_update_and_four_more_at_each_update_after | new: crates/plugins/simulation/nav/tests/path_requests.rs |
| sim | tests/paths.rs::answers_are_handed_back_in_the_order_they_were_asked | new: crates/plugins/simulation/nav/tests/path_requests.rs |
| sim | tests/paths.rs::an_answer_is_kept_until_it_is_taken | new: crates/plugins/simulation/nav/tests/path_requests.rs |
| sim | tests/paths.rs::a_goal_126000_squares_away_is_answered_like_any_other | new: crates/plugins/simulation/nav/tests/path_requests.rs |
| sim | tests/paths.rs::a_request_reads_the_world_as_it_is_when_it_is_asked_and_an_edit_after_it_changes_nothing | new: crates/plugins/simulation/nav/tests/path_requests.rs |
| sim | tests/paths.rs::the_answer_of_a_character_that_is_gone_is_dropped | new: crates/plugins/simulation/nav/tests/path_requests.rs |
| sim | tests/paths.rs::only_zombies_and_players_are_routed_and_the_asker_must_be_alive | new: crates/plugins/simulation/nav/tests/path_requests.rs::the_answers_of_a_character_that_is_gone_are_dropped_and_the_others_kept |
| sim | tests/paths.rs::the_same_requests_in_the_same_world_give_the_same_answers | new: crates/plugins/simulation/nav/tests/path_requests.rs |
| sim | tests/population.rs::a_player_loads_an_area_and_it_is_populated | new: crates/plugins/simulation/zombies/tests/population_in_a_world.rs |
| sim | tests/population.rs::a_watched_area_stays_as_it_is_over_hours | new: crates/plugins/simulation/zombies/tests/population_in_a_world.rs |
| sim | tests/population.rs::leaving_and_returning_gives_the_zombies_back_on_their_squares | new: crates/plugins/simulation/zombies/tests/population_in_a_world.rs |
| sim | tests/population.rs::a_second_player_on_the_same_square_adds_no_zombie | new: crates/plugins/simulation/zombies/tests/population_in_a_world.rs |
| sim | tests/population.rs::the_same_seed_gives_the_same_zombies | new: crates/plugins/simulation/zombies/tests/population_in_a_world.rs |
| sim | tests/sim_body_cases.rs::body_rates | new: crates/plugins/simulation/actors/tests/sim_body_cases.rs::body_rates |
| sim | tests/sim_body_cases.rs::body_moodles | new: crates/plugins/simulation/actors/tests/sim_body_cases.rs::body_moodles |
| sim | tests/sim_body_cases.rs::skills_experience | new: crates/plugins/simulation/actors/tests/sim_body_cases.rs::skills_experience |
| sim | tests/sim_body_cases.rs::skills_strength | new: crates/plugins/simulation/actors/tests/sim_body_cases.rs::skills_strength |
| sim | tests/sim_combat_cases.rs::combat_config | new: crates/plugins/simulation/actors/tests/sim_combat_cases.rs::combat_config |
| sim | tests/sim_combat_cases.rs::combat_crit | new: crates/plugins/simulation/actors/tests/sim_combat_cases.rs::combat_crit |
| sim | tests/sim_combat_cases.rs::combat_jam | new: crates/plugins/simulation/actors/tests/sim_combat_cases.rs::combat_jam |
| sim | tests/sim_items_cases.rs::items_capacity | new: crates/plugins/simulation/actors/tests/sim_items_cases.rs::items_capacity |
| sim | tests/sim_items_cases.rs::items_weights | new: crates/plugins/simulation/actors/tests/sim_items_cases.rs::items_weights |
| sim | tests/sim_items_cases.rs::items_room | new: crates/plugins/simulation/actors/tests/sim_items_cases.rs::items_room |
| sim | tests/sim_items_cases.rs::items_transfer | new: crates/plugins/simulation/actors/tests/sim_items_cases.rs::items_transfer |
| sim | tests/sim_items_cases.rs::items_food_state | new: crates/plugins/simulation/actors/tests/sim_items_cases.rs::items_food_state |
| sim | tests/sim_items_cases.rs::items_food_weight | new: crates/plugins/simulation/actors/tests/sim_items_cases.rs::items_food_weight |
| sim | tests/sim_items_cases.rs::items_food_aging | new: crates/plugins/simulation/actors/tests/sim_items_cases.rs::items_food_aging |
| sim | tests/sim_items_cases.rs::items_food_fridge | new: crates/plugins/simulation/actors/tests/sim_items_cases.rs::items_food_fridge |
| sim | tests/sim_items_cases.rs::items_fluids | new: crates/plugins/simulation/actors/tests/sim_items_cases.rs::items_fluids |
| sim | tests/sim_items_cases.rs::items_drainable | new: crates/plugins/simulation/actors/tests/sim_items_cases.rs::items_drainable |
| sim | tests/sim_items_cases.rs::items_condition | new: crates/plugins/simulation/actors/tests/sim_items_cases.rs::items_condition |
| sim | tests/sim_move_cases.rs::move_endurance | new: crates/plugins/simulation/actors/tests/sim_move_cases.rs::move_endurance |
| sim | tests/sim_move_cases.rs::move_load | new: crates/plugins/simulation/actors/tests/sim_move_cases.rs::move_load |
| sim | tests/sim_move_cases.rs::move_sprint | new: crates/plugins/simulation/actors/tests/sim_move_cases.rs::move_sprint |
| sim | tests/sim_move_cases.rs::move_shoes | new: crates/plugins/simulation/actors/tests/sim_move_cases.rs::move_shoes |
| sim | tests/sim_move_cases.rs::move_bags | new: crates/plugins/simulation/actors/tests/sim_move_cases.rs::move_bags |
| sim | tests/sim_move_cases.rs::move_torso | new: crates/plugins/simulation/actors/tests/sim_move_cases.rs::move_torso |
| sim | tests/sim_move_cases.rs::move_legs | new: crates/plugins/simulation/actors/tests/sim_move_cases.rs::move_legs |
| sim | tests/sim_move_cases.rs::move_pain | new: crates/plugins/simulation/actors/tests/sim_move_cases.rs::move_pain |
| sim | tests/sim_move_cases.rs::move_adrenaline | new: crates/plugins/simulation/actors/tests/sim_move_cases.rs::move_adrenaline |
| sim | tests/sim_move_cases.rs::move_combined | new: crates/plugins/simulation/actors/tests/sim_move_cases.rs::move_combined |
| sim | tests/ticks.rs::a_new_world_starts_at_tick_zero_with_its_seed_and_clock | new: crates/plugins/simulation/climate/tests/modes.rs::a_new_app_starts_at_tick_zero_with_the_clock_it_was_given |
| sim | tests/ticks.rs::a_tick_runs_every_phase_once_in_the_declared_order_between_the_tick_hooks | new: crates/libs/stages/tests/tick_order.rs::a_tick_runs_every_stage_once_in_the_declared_order |
| sim | tests/ticks.rs::stepping_counts_ticks_and_hooks_see_the_tick_they_run_in | new: crates/libs/stages/tests/tick_order.rs::stepping_counts_ticks |
| sim | tests/ticks.rs::hooks_at_one_point_run_in_registration_order | new: crates/plugins/runtime/lua/tests/hooks.rs::posted_events_reach_their_handlers_in_the_order_posted |
| sim | tests/ticks.rs::a_spawn_recorded_by_a_hook_appears_at_the_boundary_not_before | new: crates/core/tests/scheduler.rs::commands_apply_at_the_boundary_after_the_stage |
| sim | tests/ticks.rs::worker_streams_differ_by_tick_and_by_hook_point_and_repeat_for_the_same_seed | new: crates/libs/stages/src/lib.rs::phase_seeds_differ_by_tick_and_stage |
| sim | tests/ticks.rs::the_same_seed_gives_the_same_world_after_the_same_number_of_ticks | new: crates/plugins/simulation/zombies/tests/zombies.rs::the_same_seed_gives_the_same_crowd |
| sim | tests/ticks.rs::stopping_and_continuing_gives_the_same_world_as_one_long_run | new: crates/plugins/simulation/zombies/tests/zombies.rs::the_same_seed_gives_the_same_crowd |
| sim | tests/ticks.rs::a_different_seed_gives_a_different_world | new: crates/plugins/simulation/zombies/tests/zombies.rs::the_same_seed_gives_the_same_crowd |
| sim | tests/ticks.rs::each_mode_has_its_tick_rate | new: crates/libs/stages/tests/tick_order.rs |
| sim | tests/ticks.rs::one_simulated_second_is_one_rate_of_ticks_and_the_same_game_time_in_every_mode | new: crates/libs/stages/tests/tick_order.rs |
| sim | tests/ticks.rs::hooks_see_the_rate_of_their_world | new: crates/plugins/simulation/climate/tests/modes.rs::each_mode_has_its_tick_rate |
| sim | tests/ticks.rs::a_negative_run_length_is_rejected | new: crates/core/src/time.rs::negative_or_infinite_durations_are_rejected |
| sim | tests/ticks.rs::worker_streams_still_differ_by_tick_in_every_mode | new: crates/libs/stages/src/lib.rs::phase_seeds_differ_by_tick_and_stage |
| sim | tests/ticks.rs::every_mode_is_deterministic_and_resumable | new: crates/apps/sim-determinism/tests/determinism.rs |
| sim | tests/world_edits.rs::one_four_and_eight_workers_leave_the_same_squares_entities_and_log | new: crates/plugins/simulation/world/tests/parallel_edits.rs |
| sim | tests/world_edits.rs::the_same_run_twice_gives_the_same_world | new: crates/plugins/simulation/world/tests/parallel_edits.rs |
| sim | tests/world_edits.rs::a_world_with_no_terrain_given_has_an_empty_one_and_an_edit_of_it_is_refused_not_lost | new: crates/plugins/simulation/world/tests/parallel_edits.rs::an_edit_of_a_square_in_ground_that_is_not_loaded_is_refused_not_lost |
| sim | tests/zombies.rs::a_zombie_that_hears_a_sound_leaves_idle_turns_and_walks_to_it | new: crates/plugins/simulation/zombies/tests/zombies.rs |
| sim | tests/zombies.rs::only_a_zombie_in_reach_responds | new: crates/plugins/simulation/zombies/tests/zombies.rs |
| sim | tests/zombies.rs::the_reaction_timing_stays_in_the_measured_ranges | new: crates/plugins/simulation/zombies/tests/zombies.rs |
| sim | tests/zombies.rs::a_zombie_with_a_target_ignores_sounds | new: crates/plugins/simulation/zombies/tests/zombies.rs |
| sim | tests/zombies.rs::a_zombie_notices_a_player_in_its_cone_at_once_and_not_behind_it | new: crates/plugins/simulation/zombies/tests/zombies.rs |
| sim | tests/zombies.rs::a_quarter_of_the_zombies_notice_at_fifteen_squares | new: crates/plugins/simulation/zombies/tests/zombies.rs |
| sim | tests/zombies.rs::a_zombie_walks_straight_at_its_own_walking_speed | new: crates/plugins/simulation/zombies/tests/zombies.rs |
| sim | tests/zombies.rs::a_route_with_turns_is_walked_at_the_same_speed | new: crates/plugins/simulation/zombies/tests/zombies.rs |
| sim | tests/zombies.rs::the_zombie_keeps_walking_to_the_corner_when_the_target_moves | new: crates/plugins/simulation/zombies/tests/zombies.rs |
| sim | tests/zombies.rs::with_no_route_the_zombie_stands_and_asks_again_every_1_45_seconds | new: crates/plugins/simulation/zombies/tests/zombies.rs |
| sim | tests/zombies.rs::a_target_out_of_reach_is_dropped_at_about_seventeen_squares | new: crates/plugins/simulation/zombies/tests/zombies.rs |
| sim | tests/zombies.rs::a_zombie_climbs_through_a_window_without_a_sash_in_four_seconds | new: crates/plugins/simulation/zombies/tests/zombies.rs |
| sim | tests/zombies.rs::a_zombie_breaks_a_closed_window_by_hitting_it_and_then_climbs | new: crates/plugins/simulation/zombies/tests/zombies.rs |
| sim | tests/zombies.rs::a_zombie_hops_a_low_fence_in_four_and_a_third_seconds | new: crates/plugins/simulation/zombies/tests/zombies.rs |
| sim | tests/zombies.rs::a_lone_zombie_stands_at_a_closed_door_and_does_nothing_to_it | new: crates/plugins/simulation/zombies/tests/zombies.rs |
| sim | tests/zombies.rs::the_same_seed_gives_the_same_crowd | new: crates/plugins/simulation/zombies/tests/zombies.rs |
| sim | tests/zombies.rs::phase_is_idle_for_a_new_zombie | new: crates/plugins/simulation/zombies/tests/zombies.rs |
| vehicles | src/crawl.rs::crawl_offsets_match_the_oracle_for_an_invented_vehicle | new: crates/plugins/simulation/vehicles/src/logic/crawl.rs::crawl_offsets_match_the_oracle_for_an_invented_vehicle |
| vision | src/block.rs::a_block_returns_the_squares_put_in_and_nothing_outside_its_area_or_levels | new: crates/plugins/simulation/vision/src/logic/block.rs::a_block_returns_the_squares_put_in_and_nothing_outside_its_area_or_levels |
| vision | src/client.rs::v17_the_first_frame_has_the_narrowest_cone_and_a_settled_cone_sees_ahead | new: crates/plugins/simulation/vision/tests/vision_stage.rs::v17_the_first_frame_has_the_narrowest_cone_and_a_settled_cone_sees_ahead |
| vision | src/client.rs::v20_what_a_player_saw_stays_seen_after_the_player_turns_away | new: crates/plugins/simulation/vision/tests/vision_stage.rs::v20_what_a_player_saw_stays_seen_after_the_player_turns_away |
| vision | src/client.rs::two_local_players_keep_their_own_cone_and_their_own_seen_squares | new: crates/plugins/simulation/vision/tests/vision_stage.rs::two_local_players_keep_their_own_cone_and_their_own_seen_squares |
| vision | src/client.rs::v20_a_player_who_sees_everything_has_every_square_in_the_area_seen | new: crates/plugins/simulation/vision/tests/vision_stage.rs::v20_a_player_who_sees_everything_has_every_square_in_the_area_seen |
| vision | src/cone.rs::v15_the_default_viewer_has_a_cone_of_144_degrees | new: crates/plugins/simulation/vision/src/logic/cone.rs::v15_the_default_viewer_has_a_cone_of_144_degrees |
| vision | src/cone.rs::v26_tiredness_narrows_by_72_per_unit_and_36_more_at_the_top | new: crates/plugins/simulation/vision/src/logic/cone.rs::v26_tiredness_narrows_by_72_per_unit_and_36_more_at_the_top |
| vision | src/cone.rs::v26_intoxication_narrows_by_0_36_per_unit_once_the_drunk_moodle_is_at_level_2 | new: crates/plugins/simulation/vision/src/logic/cone.rs::v26_intoxication_narrows_by_0_36_per_unit_once_the_drunk_moodle_is_at_level_2 |
| vision | src/cone.rs::v26_panic_narrows_by_36_at_the_highest_level_only | new: crates/plugins/simulation/vision/src/logic/cone.rs::v26_panic_narrows_by_36_at_the_highest_level_only |
| vision | src/cone.rs::v26_eagle_eyed_adds_36_times_the_daylight_and_night_vision_36_times_the_night | new: crates/plugins/simulation/vision/src/logic/cone.rs::v26_eagle_eyed_adds_36_times_the_daylight_and_night_vision_36_times_the_night |
| vision | src/cone.rs::v16_the_value_is_held_between_18_and_360_and_scaled_by_the_worn_gear | new: crates/plugins/simulation/vision/src/logic/cone.rs::v16_the_value_is_held_between_18_and_360_and_scaled_by_the_worn_gear |
| vision | src/cone.rs::v16_darkness_narrows_the_cone_by_126_times_the_term | new: crates/plugins/simulation/vision/src/logic/cone.rs::v16_darkness_narrows_the_cone_by_126_times_the_term |
| vision | src/cone.rs::v16_the_darkness_target_is_the_unlit_share_in_a_room_and_held_by_the_night_outside | new: crates/plugins/simulation/vision/src/logic/cone.rs::v16_the_darkness_target_is_the_unlit_share_in_a_room_and_held_by_the_night_outside |
| vision | src/cone.rs::v16_a_vehicle_cone_starts_wide_and_loses_540_per_unit_of_night | new: crates/plugins/simulation/vision/src/logic/cone.rs::v16_a_vehicle_cone_starts_wide_and_loses_540_per_unit_of_night |
| vision | src/cone.rs::v17_the_cone_starts_at_zero_and_opens_by_3_3_percent_of_the_distance_per_update | new: crates/plugins/simulation/vision/src/logic/cone.rs::v17_the_cone_starts_at_zero_and_opens_by_3_3_percent_of_the_distance_per_update |
| vision | src/cone.rs::v17_the_darkness_term_moves_10_percent_and_stops_within_a_tenth | new: crates/plugins/simulation/vision/src/logic/cone.rs::v17_the_darkness_term_moves_10_percent_and_stops_within_a_tenth |
| vision | src/cone.rs::a_settled_state_does_not_move_any_more | new: crates/plugins/simulation/vision/src/logic/cone.rs::a_settled_state_does_not_move_any_more |
| vision | src/cone.rs::v27_the_cosine_law_gives_the_measured_half_angles | new: crates/plugins/simulation/vision/src/logic/cone.rs::v27_the_cosine_law_gives_the_measured_half_angles |
| vision | src/cone.rs::v18_the_near_circle_is_3_5_squares_and_shrinks_with_tiredness_and_hard_hearing | new: crates/plugins/simulation/vision/src/logic/cone.rs::v18_the_near_circle_is_3_5_squares_and_shrinks_with_tiredness_and_hard_hearing |
| vision | src/cone.rs::v15_squares_inside_the_circle_are_in_view_whatever_the_cone_says | new: crates/plugins/simulation/vision/src/logic/cone.rs::v15_squares_inside_the_circle_are_in_view_whatever_the_cone_says |
| vision | src/cone.rs::v15_the_cone_of_144_reaches_74_degrees_either_side_of_the_look_direction | new: crates/plugins/simulation/vision/src/logic/cone.rs::v15_the_cone_of_144_reaches_74_degrees_either_side_of_the_look_direction |
| vision | src/field.rs::v5_an_open_field_is_all_could_see_and_a_solid_square_hides_the_squares_behind_it | new: crates/plugins/simulation/vision/src/logic/field.rs::v5_an_open_field_is_all_could_see_and_a_solid_square_hides_the_squares_behind_it |
| vision | src/field.rs::v5_squares_that_do_not_exist_are_not_could_see_and_outside_the_area_nothing_is | new: crates/plugins/simulation/vision/src/logic/field.rs::v5_squares_that_do_not_exist_are_not_could_see_and_outside_the_area_nothing_is |
| vision | src/field.rs::v6_can_see_is_could_see_inside_the_cone_or_the_circle_and_the_own_square_always | new: crates/plugins/simulation/vision/src/logic/field.rs::v6_can_see_is_could_see_inside_the_cone_or_the_circle_and_the_own_square_always |
| vision | src/field.rs::v20_a_viewer_who_sees_everything_has_every_square_flagged | new: crates/plugins/simulation/vision/src/logic/field.rs::v20_a_viewer_who_sees_everything_has_every_square_flagged |
| vision | src/line.rs::v12_a_straight_line_visits_one_square_per_step_and_ends_on_the_other_end | new: crates/plugins/simulation/vision/src/logic/line.rs::v12_a_straight_line_visits_one_square_per_step_and_ends_on_the_other_end |
| vision | src/line.rs::v12_a_line_through_a_corner_takes_the_lower_square | new: crates/plugins/simulation/vision/src/logic/line.rs::v12_a_line_through_a_corner_takes_the_lower_square |
| vision | src/line.rs::v12_with_equal_distances_the_y_axis_is_the_long_one_and_the_x_axis_follows | new: crates/plugins/simulation/vision/src/logic/line.rs::v12_with_equal_distances_the_y_axis_is_the_long_one_and_the_x_axis_follows |
| vision | src/line.rs::a_solid_square_in_the_way_blocks_and_one_beside_the_line_does_not | new: crates/plugins/simulation/vision/src/logic/line.rs::a_solid_square_in_the_way_blocks_and_one_beside_the_line_does_not |
| vision | src/line.rs::v12_the_target_square_itself_must_not_block | new: crates/plugins/simulation/vision/src/logic/line.rs::v12_the_target_square_itself_must_not_block |
| vision | src/line.rs::the_viewers_own_square_is_always_clear | new: crates/plugins/simulation/vision/src/logic/line.rs::the_viewers_own_square_is_always_clear |
| vision | src/line.rs::a_gap_in_the_middle_of_a_line_blocks_it | new: crates/plugins/simulation/vision/src/logic/line.rs::a_gap_in_the_middle_of_a_line_blocks_it |
| vision | src/memory.rs::v20_a_square_stays_seen_and_each_player_and_level_has_a_memory_of_its_own | new: crates/plugins/simulation/vision/src/logic/memory.rs::v20_a_square_stays_seen_and_each_player_and_level_has_a_memory_of_its_own |
| vision | src/memory.rs::v20_recording_a_field_marks_its_can_see_squares_only | new: crates/plugins/simulation/vision/src/logic/memory.rs::v20_recording_a_field_marks_its_can_see_squares_only |
| vision | src/memory.rs::v20_changed_chunks_are_listed_once_for_saving_and_a_restored_chunk_is_not_a_change | new: crates/plugins/simulation/vision/src/logic/memory.rs::v20_changed_chunks_are_listed_once_for_saving_and_a_restored_chunk_is_not_a_change |
| vision | src/memory.rs::v20_a_chunk_that_unloads_is_forgotten_and_its_unsaved_bits_come_back | new: crates/plugins/simulation/vision/src/logic/memory.rs::v20_a_chunk_that_unloads_is_forgotten_and_its_unsaved_bits_come_back |
| vision | src/objects.rs::v11_a_closed_door_blocks_the_edge_it_stands_on_and_not_the_others | new: crates/plugins/simulation/vision/src/logic/objects.rs::v11_a_closed_door_blocks_the_edge_it_stands_on_and_not_the_others |
| vision | src/objects.rs::v23_open_wooden_doors_and_glass_doors_let_sight_through_closed_wooden_doors_do_not | new: crates/plugins/simulation/vision/src/logic/objects.rs::v23_open_wooden_doors_and_glass_doors_let_sight_through_closed_wooden_doors_do_not |
| vision | src/objects.rs::v10_a_window_lets_sight_through_on_its_edge_in_every_state | new: crates/plugins/simulation/vision/src/logic/objects.rs::v10_a_window_lets_sight_through_on_its_edge_in_every_state |
| vision | src/objects.rs::v23_a_closed_curtain_blocks_the_edge_of_its_wall_on_the_side_it_hangs | new: crates/plugins/simulation/vision/src/logic/objects.rs::v23_a_closed_curtain_blocks_the_edge_of_its_wall_on_the_side_it_hangs |
| vision | src/objects.rs::v2_barricades_and_player_built_windows_block_and_player_built_doors_block_unless_open | new: crates/plugins/simulation/vision/src/logic/objects.rs::v2_barricades_and_player_built_windows_block_and_player_built_doors_block_unless_open |
| vision | src/objects.rs::objects_have_no_effect_on_a_step_between_levels | new: crates/plugins/simulation/vision/src/logic/objects.rs::objects_have_no_effect_on_a_step_between_levels |
| vision | src/server.rs::s2_the_block_is_calculated_once_and_again_only_when_the_players_square_changes | new: crates/plugins/simulation/vision/src/logic/server.rs::s2_the_block_is_calculated_once_and_again_only_when_the_players_square_changes |
| vision | src/server.rs::s2_nothing_is_calculated_while_the_map_loads | new: crates/plugins/simulation/vision/src/logic/server.rs::s2_nothing_is_calculated_while_the_map_loads |
| vision | src/server.rs::s2_a_square_outside_the_block_or_behind_a_wall_is_not_seen_and_the_block_is_centred_on_the_player | new: crates/plugins/simulation/vision/src/logic/server.rs::s2_a_square_outside_the_block_or_behind_a_wall_is_not_seen_and_the_block_is_centred_on_the_player |
| vision | src/step.rs::v1_a_north_wall_blocks_the_steps_across_it_in_both_directions_and_nothing_else | new: crates/plugins/simulation/vision/src/logic/step.rs::v1_a_north_wall_blocks_the_steps_across_it_in_both_directions_and_nothing_else |
| vision | src/step.rs::v1_a_west_wall_blocks_east_west_steps | new: crates/plugins/simulation/vision/src/logic/step.rs::v1_a_west_wall_blocks_east_west_steps |
| vision | src/step.rs::v1_a_solid_or_sight_blocking_square_blocks_the_step_into_it_unless_trans | new: crates/plugins/simulation/vision/src/logic/step.rs::v1_a_solid_or_sight_blocking_square_blocks_the_step_into_it_unless_trans |
| vision | src/step.rs::v1_a_diagonal_step_is_blocked_by_any_edge_round_the_corner | new: crates/plugins/simulation/vision/src/logic/step.rs::v1_a_diagonal_step_is_blocked_by_any_edge_round_the_corner |
| vision | src/step.rs::s3a_the_server_tests_a_diagonal_step_from_one_side_and_so_lets_through_what_only_the_other_side_catches | new: crates/plugins/simulation/vision/src/logic/step.rs::s3a_the_server_tests_a_diagonal_step_from_one_side_and_so_lets_through_what_only_the_other_side_catches |
| vision | src/step.rs::v2_windows_report_clear_through_window_and_doors_report_how | new: crates/plugins/simulation/vision/src/logic/step.rs::v2_windows_report_clear_through_window_and_doors_report_how |
| vision | src/step.rs::a_step_of_two_squares_is_blocked_and_the_results_of_a_line_combine_by_strength | new: crates/plugins/simulation/vision/src/logic/step.rs::a_step_of_two_squares_is_blocked_and_the_results_of_a_line_combine_by_strength |
| vision | src/step.rs::v1_a_level_step_is_blocked_by_a_solid_floor_above_or_no_start_below | new: crates/plugins/simulation/vision/src/logic/step.rs::v1_a_level_step_is_blocked_by_a_solid_floor_above_or_no_start_below |
| vision | src/viewer.rs::the_square_of_a_position_rounds_down_also_for_negative_coordinates | new: crates/plugins/simulation/vision/src/logic/viewer.rs::the_square_of_a_position_rounds_down_also_for_negative_coordinates |
| vision | src/viewer.rs::v19_a_driver_who_reverses_looks_backwards_unless_aiming_or_looking | new: crates/plugins/simulation/vision/src/logic/viewer.rs::v19_a_driver_who_reverses_looks_backwards_unless_aiming_or_looking |
| vision | src/viewer.rs::compass_degrees_point_the_way_the_map_is_drawn | new: crates/plugins/simulation/vision/src/logic/viewer.rs::compass_degrees_point_the_way_the_map_is_drawn |
| vision | src/viewer.rs::v20_ghost_players_set_no_explored_marks | new: crates/plugins/simulation/vision/src/logic/viewer.rs::v20_ghost_players_set_no_explored_marks |
| vision | tests/door_states.rs::opening_and_shutting_a_door_changes_sight | new: crates/plugins/simulation/vision/tests/door_states.rs::opening_and_shutting_a_door_changes_sight |
| vision | tests/door_states.rs::three_planks_stop_sight_through_a_door_whatever_its_state | new: crates/plugins/simulation/vision/tests/door_states.rs::three_planks_stop_sight_through_a_door_whatever_its_state |
| vision | tests/door_states.rs::a_metal_sheet_stops_sight_and_bars_do_not | new: crates/plugins/simulation/vision/tests/door_states.rs::a_metal_sheet_stops_sight_and_bars_do_not |
| vision | tests/door_states.rs::a_window_stops_sight_only_behind_three_planks | new: crates/plugins/simulation/vision/tests/door_states.rs::a_window_stops_sight_only_behind_three_planks |
| vision | tests/door_states.rs::a_curtain_drawn_by_the_game_stops_sight_through_its_window | new: crates/plugins/simulation/vision/tests/door_states.rs::a_curtain_drawn_by_the_game_stops_sight_through_its_window |
| vision | tests/lazy_sight.rs::every_square_asked_has_the_flags_of_the_eager_field_on_random_viewers_in_random_worlds | new: crates/plugins/simulation/vision/tests/lazy_sight.rs::every_square_asked_has_the_flags_of_the_eager_field_on_random_viewers_in_random_worlds |
| vision | tests/lazy_sight.rs::a_viewer_without_a_field_of_view_has_could_see_flags_and_no_can_see_flags | new: crates/plugins/simulation/vision/tests/lazy_sight.rs::a_viewer_without_a_field_of_view_has_could_see_flags_and_no_can_see_flags |
| vision | tests/lazy_sight.rs::the_squares_a_lazy_block_reads_are_the_squares_a_block_read_up_front_holds | new: crates/plugins/simulation/vision/tests/lazy_sight.rs::the_squares_a_lazy_block_reads_are_the_squares_a_block_read_up_front_holds |
| vision | tests/line_through_openings.rs::a_wall_without_an_opening_blocks | new: crates/plugins/simulation/vision/tests/line_through_openings.rs::a_wall_without_an_opening_blocks |
| vision | tests/line_through_openings.rs::v23_a_closed_wooden_door_blocks_and_an_open_one_lets_sight_through | new: crates/plugins/simulation/vision/tests/line_through_openings.rs::v23_a_closed_wooden_door_blocks_and_an_open_one_lets_sight_through |
| vision | tests/line_through_openings.rs::v23_a_glass_door_lets_sight_through_closed | new: crates/plugins/simulation/vision/tests/line_through_openings.rs::v23_a_glass_door_lets_sight_through_closed |
| vision | tests/line_through_openings.rs::the_lua_call_can_ignore_doors | new: crates/plugins/simulation/vision/tests/line_through_openings.rs::the_lua_call_can_ignore_doors |
| vision | tests/line_through_openings.rs::v10_a_window_lets_sight_through | new: crates/plugins/simulation/vision/tests/line_through_openings.rs::v10_a_window_lets_sight_through |
| vision | tests/line_through_openings.rs::v23_a_closed_curtain_blocks_a_window_and_an_open_one_does_not | new: crates/plugins/simulation/vision/tests/line_through_openings.rs::v23_a_closed_curtain_blocks_a_window_and_an_open_one_does_not |
| vision | tests/line_through_openings.rs::v23_a_closed_curtain_over_a_glass_door_blocks | new: crates/plugins/simulation/vision/tests/line_through_openings.rs::v23_a_closed_curtain_over_a_glass_door_blocks |
| vision | tests/line_through_openings.rs::a_line_through_an_opening_is_clear_in_both_directions | new: crates/plugins/simulation/vision/tests/line_through_openings.rs::a_line_through_an_opening_is_clear_in_both_directions |
| world | src/basements/buildings/tests.rs::a_basement_is_the_next_building_and_its_rooms_the_next_rooms_of_its_corner_cell | new: crates/plugins/simulation/world/src/logic/basements/buildings/tests.rs::a_basement_is_the_next_building_and_its_rooms_the_next_rooms_of_its_corner_cell |
| world | src/basements/buildings/tests.rs::an_access_stamp_touching_one_building_joins_it_and_keeps_its_place | new: crates/plugins/simulation/world/src/logic/basements/buildings/tests.rs::an_access_stamp_touching_one_building_joins_it_and_keeps_its_place |
| world | src/basements/buildings/tests.rs::an_access_stamp_touching_two_buildings_or_none_is_added_like_a_basement | new: crates/plugins/simulation/world/src/logic/basements/buildings/tests.rs::an_access_stamp_touching_two_buildings_or_none_is_added_like_a_basement |
| world | src/basements/buildings/tests.rs::a_building_in_the_next_cell_moves_to_the_lower_cell_and_both_cells_are_renumbered | new: crates/plugins/simulation/world/src/logic/basements/buildings/tests.rs::a_building_in_the_next_cell_moves_to_the_lower_cell_and_both_cells_are_renumbered |
| world | src/basements/buildings/tests.rs::placements_that_cannot_make_a_building_are_skipped_without_a_panic | new: crates/plugins/simulation/world/src/logic/basements/buildings/tests.rs::placements_that_cannot_make_a_building_are_skipped_without_a_panic |
| world | src/basements/merge.rs::rooms_are_moved_to_the_corner_and_raised_to_the_lowest_level | new: crates/plugins/simulation/world/src/logic/basements/merge.rs::rooms_are_moved_to_the_corner_and_raised_to_the_lowest_level |
| world | src/basements/merge.rs::positions_and_levels_outside_the_saved_fields_are_cut | new: crates/plugins/simulation/world/src/logic/basements/merge.rs::positions_and_levels_outside_the_saved_fields_are_cut |
| world | src/basements/placement/tests.rs::choices_have_the_locations_stair_direction_and_fit_inside_the_zone | new: crates/plugins/simulation/world/src/logic/basements/placement/tests.rs::choices_have_the_locations_stair_direction_and_fit_inside_the_zone |
| world | src/basements/placement/tests.rs::a_basement_overlapping_an_earlier_one_on_a_shared_level_is_not_offered | new: crates/plugins/simulation/world/src/logic/basements/placement/tests.rs::a_basement_overlapping_an_earlier_one_on_a_shared_level_is_not_offered |
| world | src/basements/placement/tests.rs::the_level_ranges_include_both_ends_and_only_basements_count | new: crates/plugins/simulation/world/src/logic/basements/placement/tests.rs::the_level_ranges_include_both_ends_and_only_basements_count |
| world | src/basements/placement/tests.rs::named_choices_keep_their_order_and_repeats_and_skip_unknown_names | new: crates/plugins/simulation/world/src/logic/basements/placement/tests.rs::named_choices_keep_their_order_and_repeats_and_skip_unknown_names |
| world | src/basements/placement/tests.rs::a_zone_one_square_wide_ignores_the_stair_offset_for_its_origin_but_not_for_the_checks | new: crates/plugins/simulation/world/src/logic/basements/placement/tests.rs::a_zone_one_square_wide_ignores_the_stair_offset_for_its_origin_but_not_for_the_checks |
| world | src/basements/placement/tests.rs::cells_outside_the_map_offer_nothing | new: crates/plugins/simulation/world/src/logic/basements/placement/tests.rs::cells_outside_the_map_offer_nothing |
| world | src/basements/placement/tests.rs::the_access_stamp_meets_the_placed_basements_stair_at_the_locations_level | new: crates/plugins/simulation/world/src/logic/basements/placement/tests.rs::the_access_stamp_meets_the_placed_basements_stair_at_the_locations_level |
| world | src/basements/placement/tests.rs::a_seed_text_gives_the_same_world_every_time_and_every_choice_is_drawn | new: crates/plugins/simulation/world/src/logic/basements/placement/tests.rs::a_seed_text_gives_the_same_world_every_time_and_every_choice_is_drawn |
| world | src/basements/placement/tests.rs::a_location_without_choices_draws_nothing | new: crates/plugins/simulation/world/src/logic/basements/placement/tests.rs::a_location_without_choices_draws_nothing |
| world | src/basements/placement/tests.rs::huge_numbers_do_not_panic | new: crates/plugins/simulation/world/src/logic/basements/placement/tests.rs::huge_numbers_do_not_panic |
| world | src/basements/stamping.rs::the_keep_mask_decides_which_old_objects_stay_before_the_stamp_tiles_are_placed | new: crates/plugins/simulation/world/src/logic/basements/stamping.rs::the_keep_mask_decides_which_old_objects_stay_before_the_stamp_tiles_are_placed |
| world | src/basements/stamping.rs::a_square_without_tiles_is_not_touched_and_a_missing_square_is_created | new: crates/plugins/simulation/world/src/logic/basements/stamping.rs::a_square_without_tiles_is_not_touched_and_a_missing_square_is_created |
| world | src/basements/stamping.rs::the_floor_above_the_stamps_top_level_goes_when_stairs_or_a_slope_are_below | new: crates/plugins/simulation/world/src/logic/basements/stamping.rs::the_floor_above_the_stamps_top_level_goes_when_stairs_or_a_slope_are_below |
| world | src/basements/stamping.rs::a_placement_reaches_a_chunk_one_square_beyond_its_stored_size_east_and_south | new: crates/plugins/simulation/world/src/logic/basements/stamping.rs::a_placement_reaches_a_chunk_one_square_beyond_its_stored_size_east_and_south |
| world | src/basements/stamping.rs::a_stamp_the_result_owns_writes_the_same_squares_as_a_borrowed_one | new: crates/plugins/simulation/world/src/logic/basements/stamping.rs::a_stamp_the_result_owns_writes_the_same_squares_as_a_borrowed_one |
| world | src/basements/stamping.rs::a_tile_the_table_lacks_is_reported_and_places_nothing | new: crates/plugins/simulation/world/src/logic/basements/stamping.rs::a_tile_the_table_lacks_is_reported_and_places_nothing |
| world | src/build/builder.rs::a_save_file_beats_drawing_the_basements_unless_the_recipe_chose_a_file_or_none | new: crates/plugins/simulation/world/src/logic/build/builder.rs::a_save_file_beats_drawing_the_basements_unless_the_recipe_chose_a_file_or_none |
| world | src/build/overlay.rs::columns_run_x_outer_and_objects_keep_their_order_kind_special_flag_and_attached_sprites | new: crates/plugins/simulation/world/src/logic/build/overlay.rs::columns_run_x_outer_and_objects_keep_their_order_kind_special_flag_and_attached_sprites |
| world | src/build/overlay.rs::a_barricade_has_no_picture_an_unsaved_object_is_skipped_and_an_unknown_sprite_is_reported_once | new: crates/plugins/simulation/world/src/logic/build/overlay.rs::a_barricade_has_no_picture_an_unsaved_object_is_skipped_and_an_unknown_sprite_is_reported_once |
| world | src/edit/state_tests.rs::an_untouched_object_reads_the_state_of_its_picture_and_has_no_entity | new: crates/plugins/simulation/world/src/logic/edit/state_tests.rs::an_untouched_object_reads_the_state_of_its_picture_and_has_no_entity |
| world | src/edit/state_tests.rs::opening_a_door_shows_to_every_reader_with_the_chunk_revision_and_the_log | new: crates/plugins/simulation/world/src/logic/edit/state_tests.rs::opening_a_door_shows_to_every_reader_with_the_chunk_revision_and_the_log |
| world | src/edit/state_tests.rs::a_locked_door_refuses_without_its_key_and_changes_nothing | new: crates/plugins/simulation/world/src/logic/edit/state_tests.rs::a_locked_door_refuses_without_its_key_and_changes_nothing |
| world | src/edit/state_tests.rs::a_refused_change_on_an_untouched_object_does_not_promote_it | new: crates/plugins/simulation/world/src/logic/edit/state_tests.rs::a_refused_change_on_an_untouched_object_does_not_promote_it |
| world | src/edit/state_tests.rs::planks_follow_the_barricade_rules_and_a_change_that_changes_nothing_is_not_an_edit | new: crates/plugins/simulation/world/src/logic/edit/state_tests.rs::planks_follow_the_barricade_rules_and_a_change_that_changes_nothing_is_not_an_edit |
| world | src/edit/state_tests.rs::windows_curtains_and_switches_take_their_changes | new: crates/plugins/simulation/world/src/logic/edit/state_tests.rs::windows_curtains_and_switches_take_their_changes |
| world | src/edit/state_tests.rs::the_same_commands_give_the_same_states_and_revisions | new: crates/plugins/simulation/world/src/logic/edit/state_tests.rs::the_same_commands_give_the_same_states_and_revisions |
| world | src/edit/tests.rs::random_edits_agree_with_plain_lists_after_every_step | new: crates/plugins/simulation/world/src/logic/edit/tests.rs::random_edits_agree_with_plain_lists_after_every_step |
| world | src/edit/tests.rs::revisions_dirty_bits_and_the_log_follow_the_edits | new: crates/plugins/simulation/world/src/logic/edit/tests.rs::revisions_dirty_bits_and_the_log_follow_the_edits |
| world | src/edit/tests.rs::an_edit_that_cannot_be_made_is_refused_and_changes_nothing | new: crates/plugins/simulation/world/src/logic/edit/tests.rs::an_edit_that_cannot_be_made_is_refused_and_changes_nothing |
| world | src/edit/tests.rs::a_floor_above_ground_closes_the_sky_over_its_column_and_taking_it_away_opens_it | new: crates/plugins/simulation/world/src/logic/edit/tests.rs::a_floor_above_ground_closes_the_sky_over_its_column_and_taking_it_away_opens_it |
| world | src/edit/tests.rs::a_promoted_object_keeps_its_place_and_its_sprites_and_its_record_is_used_again | new: crates/plugins/simulation/world/src/logic/edit/tests.rs::a_promoted_object_keeps_its_place_and_its_sprites_and_its_record_is_used_again |
| world | src/edit/tests.rs::recorded_edits_apply_in_order_and_a_refused_one_does_not_stop_the_rest | new: crates/plugins/simulation/world/src/logic/edit/tests.rs::recorded_edits_apply_in_order_and_a_refused_one_does_not_stop_the_rest |
| world | src/edit/tests.rs::workers_lists_join_worker_by_worker_in_the_order_made | new: crates/plugins/simulation/world/src/logic/edit/tests.rs::workers_lists_join_worker_by_worker_in_the_order_made |
| world | src/erosion.rs::a_missing_draw_table_switches_erosion_off_and_says_so | new: crates/plugins/simulation/world/src/logic/erosion.rs::a_missing_draw_table_switches_erosion_off_and_says_so |
| world | src/erosion.rs::the_default_start_is_game_date_july_eighth | new: crates/plugins/simulation/world/src/logic/erosion.rs::the_default_start_is_game_date_july_eighth |
| world | src/fake.rs::the_objects_of_a_square_keep_their_list_order_and_their_attached_sprites | new: crates/plugins/simulation/world/src/logic/fake.rs::the_objects_of_a_square_keep_their_list_order_and_their_attached_sprites |
| world | src/fake.rs::the_special_list_holds_the_doors_windows_and_curtains_in_list_order | new: crates/plugins/simulation/world/src/logic/fake.rs::the_special_list_holds_the_doors_windows_and_curtains_in_list_order |
| world | src/fake.rs::square_agrees_with_chunk_then_square_also_below_zero_and_on_other_levels | new: crates/plugins/simulation/world/src/logic/fake.rs::square_agrees_with_chunk_then_square_also_below_zero_and_on_other_levels |
| world | src/fake.rs::squares_of_a_level_come_row_by_row_and_chunks_in_row_order | new: crates/plugins/simulation/world/src/logic/fake.rs::squares_of_a_level_come_row_by_row_and_chunks_in_row_order |
| world | src/fake.rs::v1_flags_of_a_wall_square_a_door_square_and_a_see_through_wall_square | new: crates/plugins/simulation/world/src/logic/fake.rs::v1_flags_of_a_wall_square_a_door_square_and_a_see_through_wall_square |
| world | src/fake.rs::cutaway_terms_flags_of_a_wall_run_a_west_wall_and_a_square_with_no_wall | new: crates/plugins/simulation/world/src/logic/fake.rs::cutaway_terms_flags_of_a_wall_run_a_west_wall_and_a_square_with_no_wall |
| world | src/fake.rs::a_column_with_a_floor_above_ground_is_not_open_to_the_sky | new: crates/plugins/simulation/world/src/logic/fake.rs::a_column_with_a_floor_above_ground_is_not_open_to_the_sky |
| world | src/fake.rs::a_flat_world_makes_nothing_on_request_and_reports_the_default_object_states | new: crates/plugins/simulation/world/src/logic/fake.rs::a_flat_world_makes_nothing_on_request_and_reports_the_default_object_states |
| world | src/fake.rs::a_room_id_on_a_square_reads_back_and_the_world_reports_its_seed_and_no_erosion | new: crates/plugins/simulation/world/src/logic/fake.rs::a_room_id_on_a_square_reads_back_and_the_world_reports_its_seed_and_no_erosion |
| world | src/intensity_noise.rs::the_point_hash_of_a_square_follows_the_documented_mixing | new: crates/plugins/simulation/world/src/logic/intensity_noise.rs::the_point_hash_of_a_square_follows_the_documented_mixing |
| world | src/intensity_noise.rs::a_chunk_is_cut_by_the_stock_layers_the_way_the_reference_says | new: crates/plugins/simulation/world/src/logic/intensity_noise.rs::a_chunk_is_cut_by_the_stock_layers_the_way_the_reference_says |
| world | src/intensity_noise.rs::zero_stays_zero_and_a_cut_chunk_reads_zero | new: crates/plugins/simulation/world/src/logic/intensity_noise.rs::zero_stays_zero_and_a_cut_chunk_reads_zero |
| world | src/intensity_noise.rs::the_same_seed_text_gives_the_same_mask_and_another_text_another_one | new: crates/plugins/simulation/world/src/logic/intensity_noise.rs::the_same_seed_text_gives_the_same_mask_and_another_text_another_one |
| world | src/intensity_noise.rs::the_closest_rules_and_odd_tables_give_values_without_a_panic | new: crates/plugins/simulation/world/src/logic/intensity_noise.rs::the_closest_rules_and_odd_tables_give_values_without_a_panic |
| world | src/object_state/barricade.rs::the_health_is_the_whole_number_average_of_the_planks | new: crates/plugins/simulation/world/src/logic/object_state/barricade.rs::the_health_is_the_whole_number_average_of_the_planks |
| world | src/object_state/barricade.rs::four_planks_fit_and_the_most_health_stays_1000 | new: crates/plugins/simulation/world/src/logic/object_state/barricade.rs::four_planks_fit_and_the_most_health_stays_1000 |
| world | src/object_state/barricade.rs::light_and_sight_follow_the_number_of_planks | new: crates/plugins/simulation/world/src/logic/object_state/barricade.rs::light_and_sight_follow_the_number_of_planks |
| world | src/object_state/barricade.rs::metal_health_follows_welding_from_level_two_else_carpentry | new: crates/plugins/simulation/world/src/logic/object_state/barricade.rs::metal_health_follows_welding_from_level_two_else_carpentry |
| world | src/object_state/barricade.rs::mixing_kinds_follows_the_order_they_came | new: crates/plugins/simulation/world/src/logic/object_state/barricade.rs::mixing_kinds_follows_the_order_they_came |
| world | src/object_state/barricade.rs::removing_planks_leaves_the_average_of_the_rest | new: crates/plugins/simulation/world/src/logic/object_state/barricade.rs::removing_planks_leaves_the_average_of_the_rest |
| world | src/object_state/change.rs::a_locked_door_opens_only_for_a_key_with_its_number | new: crates/plugins/simulation/world/src/logic/object_state/change.rs::a_locked_door_opens_only_for_a_key_with_its_number |
| world | src/object_state/change.rs::the_lock_changes_do_not_touch_the_open_flag | new: crates/plugins/simulation/world/src/logic/object_state/change.rs::the_lock_changes_do_not_touch_the_open_flag |
| world | src/object_state/change.rs::smashing_a_window_then_removing_the_glass | new: crates/plugins/simulation/world/src/logic/object_state/change.rs::smashing_a_window_then_removing_the_glass |
| world | src/object_state/change.rs::planks_go_on_and_come_off_and_some_doors_take_none | new: crates/plugins/simulation/world/src/logic/object_state/change.rs::planks_go_on_and_come_off_and_some_doors_take_none |
| world | src/object_state/change.rs::curtains_and_switches_take_their_own_changes_only | new: crates/plugins/simulation/world/src/logic/object_state/change.rs::curtains_and_switches_take_their_own_changes_only |
| world | src/object_state/door.rs::a_shut_door_and_a_barricade_block_walking_and_the_lock_does_not | new: crates/plugins/simulation/world/src/logic/object_state/door.rs::a_shut_door_and_a_barricade_block_walking_and_the_lock_does_not |
| world | src/object_state/initial.rs::a_door_is_open_exactly_when_its_picture_is_the_open_one | new: crates/plugins/simulation/world/src/logic/object_state/initial.rs::a_door_is_open_exactly_when_its_picture_is_the_open_one |
| world | src/object_state/initial.rs::a_curtain_is_drawn_exactly_when_its_picture_is_the_drawn_one | new: crates/plugins/simulation/world/src/logic/object_state/initial.rs::a_curtain_is_drawn_exactly_when_its_picture_is_the_drawn_one |
| world | src/object_state/initial.rs::outdoor_lamps_start_on_and_street_lights_and_indoor_switches_off | new: crates/plugins/simulation/world/src/logic/object_state/initial.rs::outdoor_lamps_start_on_and_street_lights_and_indoor_switches_off |
| world | src/object_state/initial.rs::garage_and_double_doors_take_no_barricade | new: crates/plugins/simulation/world/src/logic/object_state/initial.rs::garage_and_double_doors_take_no_barricade |
| world | src/object_state/window.rs::a_window_passes_when_it_has_an_opening_and_no_barricade | new: crates/plugins/simulation/world/src/logic/object_state/window.rs::a_window_passes_when_it_has_an_opening_and_no_barricade |
| world | src/objects/tests.rs::a_diamond_floor_on_a_diamond_floor_replaces_its_sprite_unless_it_is_an_entity | new: crates/plugins/simulation/world/src/logic/objects/tests.rs::a_diamond_floor_on_a_diamond_floor_replaces_its_sprite_unless_it_is_an_entity |
| world | src/objects/tests.rs::walls_go_before_the_last_door_and_only_objects_at_the_end_are_special | new: crates/plugins/simulation/world/src/logic/objects/tests.rs::walls_go_before_the_last_door_and_only_objects_at_the_end_are_special |
| world | src/objects/tests.rs::a_window_frame_attaches_to_a_wall_cut_on_its_side_or_stands_alone | new: crates/plugins/simulation/world/src/logic/objects/tests.rs::a_window_frame_attaches_to_a_wall_cut_on_its_side_or_stands_alone |
| world | src/objects/tests.rs::a_smashed_window_tile_makes_the_intact_window_and_changes_the_definitions_for_later_squares | new: crates/plugins/simulation/world/src/logic/objects/tests.rs::a_smashed_window_tile_makes_the_intact_window_and_changes_the_definitions_for_later_squares |
| world | src/objects/tests.rs::wall_overlays_need_a_host_and_floor_overlays_need_a_floor | new: crates/plugins/simulation/world/src/logic/objects/tests.rs::wall_overlays_need_a_host_and_floor_overlays_need_a_floor |
| world | src/objects/tests.rs::closed_curtains_show_the_open_sprite_and_keep_their_tile | new: crates/plugins/simulation/world/src/logic/objects/tests.rs::closed_curtains_show_the_open_sprite_and_keep_their_tile |
| world | src/objects/tests.rs::vegetation_trees_need_a_natural_floor_and_a_tree_replaces_an_earlier_tree | new: crates/plugins/simulation/world/src/logic/objects/tests.rs::vegetation_trees_need_a_natural_floor_and_a_tree_replaces_an_earlier_tree |
| world | src/objects/tests.rs::containers_come_from_the_container_property_and_the_freezer | new: crates/plugins/simulation/world/src/logic/objects/tests.rs::containers_come_from_the_container_property_and_the_freezer |
| world | src/objects/tests.rs::stack_replacement_takes_the_sprite_that_many_ids_further | new: crates/plugins/simulation/world/src/logic/objects/tests.rs::stack_replacement_takes_the_sprite_that_many_ids_further |
| world | src/objects/tests.rs::a_window_placed_after_a_door_stays_after_it_because_placement_reads_the_definitions | new: crates/plugins/simulation/world/src/logic/objects/tests.rs::a_window_placed_after_a_door_stays_after_it_because_placement_reads_the_definitions |
| world | src/objects/tests.rs::a_countertop_attaches_to_the_last_counter_or_becomes_a_plain_object | new: crates/plugins/simulation/world/src/logic/objects/tests.rs::a_countertop_attaches_to_the_last_counter_or_becomes_a_plain_object |
| world | src/objects/tests.rs::the_highest_folder_gives_the_columns_it_has_tiles_for | new: crates/plugins/simulation/world/src/logic/objects/tests.rs::the_highest_folder_gives_the_columns_it_has_tiles_for |
| world | src/spawn_draw.rs::the_option_reads_three_whole_numbers_and_trims_blanks | new: crates/plugins/simulation/world/src/logic/spawn_draw.rs::the_option_reads_three_whole_numbers_and_trims_blanks |
| world | src/spawn_draw.rs::an_empty_or_default_option_is_unset | new: crates/plugins/simulation/world/src/logic/spawn_draw.rs::an_empty_or_default_option_is_unset |
| world | src/spawn_draw.rs::a_malformed_option_is_invalid | new: crates/plugins/simulation/world/src/logic/spawn_draw.rs::a_malformed_option_is_invalid |
| world | src/spawn_draw.rs::with_player_regions_need_a_slot_from_one_to_four | new: crates/plugins/simulation/world/src/logic/spawn_draw.rs::with_player_regions_need_a_slot_from_one_to_four |
| world | src/spawn_draw.rs::the_profession_key_is_the_part_after_the_colon | new: crates/plugins/simulation/world/src/logic/spawn_draw.rs::the_profession_key_is_the_part_after_the_colon |
| world | src/spawn_draw.rs::the_faithful_draw_never_chooses_the_last_point_and_the_rest_are_even | new: crates/plugins/simulation/world/src/logic/spawn_draw.rs::the_faithful_draw_never_chooses_the_last_point_and_the_rest_are_even |
| world | src/spawn_draw.rs::the_clean_draw_reaches_every_point | new: crates/plugins/simulation/world/src/logic/spawn_draw.rs::the_clean_draw_reaches_every_point |
| world | src/spawn_draw.rs::lists_of_one_or_two_points_give_the_first_when_the_quirk_is_on | new: crates/plugins/simulation/world/src/logic/spawn_draw.rs::lists_of_one_or_two_points_give_the_first_when_the_quirk_is_on |
| world | src/spawn_draw.rs::the_same_seed_draws_the_same_points | new: crates/plugins/simulation/world/src/logic/spawn_draw.rs::the_same_seed_draws_the_same_points |
| world | src/spawn_draw.rs::a_valid_option_gives_every_player_its_square_whatever_the_region | new: crates/plugins/simulation/world/src/logic/spawn_draw.rs::a_valid_option_gives_every_player_its_square_whatever_the_region |
| world | src/spawn_draw.rs::an_option_at_the_origin_is_the_only_candidate_of_the_fallback_list | new: crates/plugins/simulation/world/src/logic/spawn_draw.rs::an_option_at_the_origin_is_the_only_candidate_of_the_fallback_list |
| world | src/spawn_draw.rs::an_invalid_option_is_logged_and_the_fallback_list_decides | new: crates/plugins/simulation/world/src/logic/spawn_draw.rs::an_invalid_option_is_logged_and_the_fallback_list_decides |
| world | src/spawn_draw.rs::a_point_at_the_origin_falls_back_to_the_list_of_all_points | new: crates/plugins/simulation/world/src/logic/spawn_draw.rs::a_point_at_the_origin_falls_back_to_the_list_of_all_points |
| world | src/spawn_draw.rs::a_profession_without_a_list_uses_the_unemployed_list | new: crates/plugins/simulation/world/src/logic/spawn_draw.rs::a_profession_without_a_list_uses_the_unemployed_list |
| world | src/spawn_draw.rs::no_regions_at_all_leaves_the_player_at_the_origin | new: crates/plugins/simulation/world/src/logic/spawn_draw.rs::no_regions_at_all_leaves_the_player_at_the_origin |
| world | src/spawn_draw.rs::a_with_player_region_uses_that_players_square_when_allowed | new: crates/plugins/simulation/world/src/logic/spawn_draw.rs::a_with_player_region_uses_that_players_square_when_allowed |
| world | src/spawn_draw.rs::a_safehouse_that_allows_respawn_wins_and_swaps_the_halves | new: crates/plugins/simulation/world/src/logic/spawn_draw.rs::a_safehouse_that_allows_respawn_wins_and_swaps_the_halves |
| world | src/spawn_draw.rs::a_center_point_draws_a_square_of_the_central_block | new: crates/plugins/simulation/world/src/logic/spawn_draw.rs::a_center_point_draws_a_square_of_the_central_block |
| world | src/spawn_draw.rs::points_that_are_not_tables_or_lack_a_position_give_no_square | new: crates/plugins/simulation/world/src/logic/spawn_draw.rs::points_that_are_not_tables_or_lack_a_position_give_no_square |
| world | src/terrain/arena.rs::a_stored_list_reads_back_in_order_and_an_empty_one_takes_no_room | new: crates/plugins/simulation/world/src/logic/terrain/arena.rs::a_stored_list_reads_back_in_order_and_an_empty_one_takes_no_room |
| world | src/terrain/arena.rs::insert_keeps_the_order_and_a_full_list_moves_to_a_bigger_room | new: crates/plugins/simulation/world/src/logic/terrain/arena.rs::insert_keeps_the_order_and_a_full_list_moves_to_a_bigger_room |
| world | src/terrain/arena.rs::a_room_that_was_left_is_used_again_by_the_next_list_that_needs_one_of_its_size | new: crates/plugins/simulation/world/src/logic/terrain/arena.rs::a_room_that_was_left_is_used_again_by_the_next_list_that_needs_one_of_its_size |
| world | src/terrain/arena.rs::the_arena_asks_for_room_in_steps_of_sixty_four_elements | new: crates/plugins/simulation/world/src/logic/terrain/arena.rs::the_arena_asks_for_room_in_steps_of_sixty_four_elements |
| world | src/terrain/chunk.rs::squares_come_back_row_by_row_per_level_and_levels_span_the_squares | new: crates/plugins/simulation/world/src/logic/terrain/chunk.rs::squares_come_back_row_by_row_per_level_and_levels_span_the_squares |
| world | src/terrain/chunk.rs::a_square_put_again_replaces_the_old_one_and_a_room_keeps_its_slot | new: crates/plugins/simulation/world/src/logic/terrain/chunk.rs::a_square_put_again_replaces_the_old_one_and_a_room_keeps_its_slot |
| world | src/terrain/chunk.rs::the_sky_open_mask_has_one_bit_per_column_row_by_row | new: crates/plugins/simulation/world/src/logic/terrain/chunk.rs::the_sky_open_mask_has_one_bit_per_column_row_by_row |
| world | src/terrain/element.rs::every_kind_and_flag_comes_back_out_of_the_twelve_bytes | new: crates/plugins/simulation/world/src/logic/terrain/element.rs::every_kind_and_flag_comes_back_out_of_the_twelve_bytes |
| world | src/terrain/element.rs::an_attached_run_is_kept_in_the_state_bytes_and_replaced_without_touching_the_rest | new: crates/plugins/simulation/world/src/logic/terrain/element.rs::an_attached_run_is_kept_in_the_state_bytes_and_replaced_without_touching_the_rest |
| world | src/terrain/element.rs::an_entity_place_replaces_the_attached_run_and_leaves_the_sprite_kind_and_flags | new: crates/plugins/simulation/world/src/logic/terrain/element.rs::an_entity_place_replaces_the_attached_run_and_leaves_the_sprite_kind_and_flags |
| world | src/terrain/flags.rs::a_floor_alone_is_a_solid_floor_and_nothing_else | new: crates/plugins/simulation/world/src/logic/terrain/flags.rs::a_floor_alone_is_a_solid_floor_and_nothing_else |
| world | src/terrain/flags.rs::v1_a_wall_on_the_north_edge_blocks_it_a_door_piece_and_a_see_through_one_do_not | new: crates/plugins/simulation/world/src/logic/terrain/flags.rs::v1_a_wall_on_the_north_edge_blocks_it_a_door_piece_and_a_see_through_one_do_not |
| world | src/terrain/flags.rs::v1_solid_blocks_sight_and_trans_are_separate_bits | new: crates/plugins/simulation/world/src/logic/terrain/flags.rs::v1_solid_blocks_sight_and_trans_are_separate_bits |
| world | src/terrain/flags.rs::cutaway_terms_a_cut_piece_with_a_wall_like_property_makes_the_square_wall_like | new: crates/plugins/simulation/world/src/logic/terrain/flags.rs::cutaway_terms_a_cut_piece_with_a_wall_like_property_makes_the_square_wall_like |
| world | src/terrain/flags.rs::c26_the_cut_flag_and_the_wall_like_property_may_come_from_two_objects_but_a_window_alone_is_not_enough | new: crates/plugins/simulation/world/src/logic/terrain/flags.rs::c26_the_cut_flag_and_the_wall_like_property_may_come_from_two_objects_but_a_window_alone_is_not_enough |
| world | src/terrain/flags.rs::cutaway_terms_the_corner_post_is_its_own_bit_and_curtains_are_noted | new: crates/plugins/simulation/world/src/logic/terrain/flags.rs::cutaway_terms_the_corner_post_is_its_own_bit_and_curtains_are_noted |
| world | src/terrain/flags.rs::v31_a_wall_piece_takes_the_transparency_of_its_square_away_a_door_flag_stays | new: crates/plugins/simulation/world/src/logic/terrain/flags.rs::v31_a_wall_piece_takes_the_transparency_of_its_square_away_a_door_flag_stays |
| world | src/terrain/flags.rs::v31_a_railing_and_a_see_through_tile_pass_but_a_bare_cut_piece_of_the_same_edge_closes_them | new: crates/plugins/simulation/world/src/logic/terrain/flags.rs::v31_a_railing_and_a_see_through_tile_pass_but_a_bare_cut_piece_of_the_same_edge_closes_them |
| world | src/terrain/model_tests.rs::random_squares_and_edits_agree_with_a_plain_list_per_square_after_every_step | new: crates/plugins/simulation/world/src/logic/terrain/model_tests.rs::random_squares_and_edits_agree_with_a_plain_list_per_square_after_every_step |
| world | src/terrain/model_tests.rs::a_list_of_hundreds_of_objects_grows_through_every_room_size_and_keeps_its_order | new: crates/plugins/simulation/world/src/logic/terrain/model_tests.rs::a_list_of_hundreds_of_objects_grows_through_every_room_size_and_keeps_its_order |
| world | src/terrain/model_tests.rs::steady_churn_reuses_the_rooms_it_leaves_instead_of_growing_the_arena | new: crates/plugins/simulation/world/src/logic/terrain/model_tests.rs::steady_churn_reuses_the_rooms_it_leaves_instead_of_growing_the_arena |
| world | src/terrain/model_tests.rs::an_edit_raises_the_revision_and_building_a_chunk_does_not | new: crates/plugins/simulation/world/src/logic/terrain/model_tests.rs::an_edit_raises_the_revision_and_building_a_chunk_does_not |
| world | src/terrain/promotion.rs::a_record_freed_by_removing_its_object_is_used_by_the_next_promotion | new: crates/plugins/simulation/world/src/logic/terrain/promotion.rs::a_record_freed_by_removing_its_object_is_used_by_the_next_promotion |
| world | src/terrain/slab.rs::a_slab_is_904_bytes_and_a_square_index_runs_row_by_row | new: crates/plugins/simulation/world/src/logic/terrain/slab.rs::a_slab_is_904_bytes_and_a_square_index_runs_row_by_row |
| world | src/terrain/store.rs::chunks_are_found_by_position_and_walked_in_row_order | new: crates/plugins/simulation/world/src/logic/terrain/store.rs::chunks_are_found_by_position_and_walked_in_row_order |
| world | src/tiles/catalog.rs::names_and_ids_agree_and_definitions_give_facts | new: crates/plugins/simulation/world/src/logic/tiles/catalog.rs::names_and_ids_agree_and_definitions_give_facts |
| world | src/tiles/catalog.rs::a_name_without_a_definition_is_added_once_and_has_no_facts | new: crates/plugins/simulation/world/src/logic/tiles/catalog.rs::a_name_without_a_definition_is_added_once_and_has_no_facts |
| world | src/tiles/catalog.rs::making_a_window_works_out_the_facts_of_the_sprites_it_changed_again | new: crates/plugins/simulation/world/src/logic/tiles/catalog.rs::making_a_window_works_out_the_facts_of_the_sprites_it_changed_again |
| world | src/tiles/facts.rs::a_plain_wall_is_a_colliding_cut_piece_and_wall_like_on_its_own_edge_only | new: crates/plugins/simulation/world/src/logic/tiles/facts.rs::a_plain_wall_is_a_colliding_cut_piece_and_wall_like_on_its_own_edge_only |
| world | src/tiles/facts.rs::a_see_through_cut_piece_is_a_cut_piece_but_does_not_take_transparency_away | new: crates/plugins/simulation/world/src/logic/tiles/facts.rs::a_see_through_cut_piece_is_a_cut_piece_but_does_not_take_transparency_away |
| world | src/tiles/facts.rs::the_corner_post_is_not_a_cut_piece | new: crates/plugins/simulation/world/src/logic/tiles/facts.rs::the_corner_post_is_not_a_cut_piece |
| world | src/tiles/facts.rs::a_window_property_alone_is_wall_like_but_not_a_cut_piece | new: crates/plugins/simulation/world/src/logic/tiles/facts.rs::a_window_property_alone_is_wall_like_but_not_a_cut_piece |
| world | src/tiles/walk_facts.rs::a_low_fence_hops_on_its_own_edge_only | new: crates/plugins/simulation/world/src/logic/tiles/walk_facts.rs::a_low_fence_hops_on_its_own_edge_only |
| world | src/tiles/walk_facts.rs::a_tall_fence_is_not_a_low_one | new: crates/plugins/simulation/world/src/logic/tiles/walk_facts.rs::a_tall_fence_is_not_a_low_one |
| world | src/tiles/walk_facts.rs::the_window_name_counts_as_flag_or_property | new: crates/plugins/simulation/world/src/logic/tiles/walk_facts.rs::the_window_name_counts_as_flag_or_property |
| world | src/tiles/walk_facts.rs::a_wall_with_a_gap_for_a_door_is_a_door_gap_not_a_collision | new: crates/plugins/simulation/world/src/logic/tiles/walk_facts.rs::a_wall_with_a_gap_for_a_door_is_a_door_gap_not_a_collision |
| world | src/tiles/walk_facts.rs::furniture_vegetation_and_stairs_are_read_from_flags_and_object_type | new: crates/plugins/simulation/world/src/logic/tiles/walk_facts.rs::furniture_vegetation_and_stairs_are_read_from_flags_and_object_type |
| world | src/view/area.rs::a_square_knows_its_chunk_and_its_place_in_it_also_for_negative_coordinates | new: crates/plugins/simulation/world/src/logic/view/area.rs::a_square_knows_its_chunk_and_its_place_in_it_also_for_negative_coordinates |
| world | src/view/area.rs::the_chunks_of_an_area_run_row_by_row_from_the_north_west | new: crates/plugins/simulation/world/src/logic/view/area.rs::the_chunks_of_an_area_run_row_by_row_from_the_north_west |
| world | src/view/area.rs::an_empty_area_touches_no_chunk_and_the_far_edge_is_not_inside | new: crates/plugins/simulation/world/src/logic/view/area.rs::an_empty_area_touches_no_chunk_and_the_far_edge_is_not_inside |
| world | src/view/area.rs::a_place_in_a_chunk_must_be_inside_it | new: crates/plugins/simulation/world/src/logic/view/area.rs::a_place_in_a_chunk_must_be_inside_it |
| world | tests/basements.rs::the_golden_seed_places_the_house_basement_and_its_access_stamp | new: crates/plugins/simulation/world/tests/basements.rs::the_golden_seed_places_the_house_basement_and_its_access_stamp |
| world | tests/basements.rs::another_seed_places_as_many_stamps_but_not_the_same_ones | new: crates/plugins/simulation/world/tests/basements.rs::another_seed_places_as_many_stamps_but_not_the_same_ones |
| world | tests/basements.rs::every_saved_world_of_the_original_equals_the_draw_from_its_seed_text | new: crates/plugins/simulation/world/tests/basements.rs::every_saved_world_of_the_original_equals_the_draw_from_its_seed_text |
| world | tests/basements.rs::placement_is_the_same_every_time_and_equals_the_saved_file_of_the_oracle_run | new: crates/plugins/simulation/world/tests/basements.rs::placement_is_the_same_every_time_and_equals_the_saved_file_of_the_oracle_run |
| world | tests/basements.rs::the_stairs_row_holds_the_stamp_objects_the_oracle_has_and_the_plain_map_does_not | new: crates/plugins/simulation/world/tests/basements.rs::the_stairs_row_holds_the_stamp_objects_the_oracle_has_and_the_plain_map_does_not |
| world | tests/basements.rs::the_basement_room_and_building_exist_with_placement_and_not_without | new: crates/plugins/simulation/world/tests/basements.rs::the_basement_room_and_building_exist_with_placement_and_not_without |
| world | tests/basements.rs::the_house_the_access_stamp_joined_has_the_rectangle_the_stock_client_reports | new: crates/plugins/simulation/world/tests/basements.rs::the_house_the_access_stamp_joined_has_the_rectangle_the_stock_client_reports |
| world | tests/basements.rs::only_squares_inside_a_stamp_box_differ_from_the_world_without_placement_for_either_seed | new: crates/plugins/simulation/world/tests/basements.rs::only_squares_inside_a_stamp_box_differ_from_the_world_without_placement_for_either_seed |
| world | tests/basements.rs::a_world_built_from_the_saved_placement_file_equals_the_world_drawn_from_the_seed | new: crates/plugins/simulation/world/tests/basements.rs::a_world_built_from_the_saved_placement_file_equals_the_world_drawn_from_the_seed |
| world | tests/basements.rs::two_builds_of_one_recipe_are_equal | new: crates/plugins/simulation/world/tests/basements.rs::two_builds_of_one_recipe_are_equal |
| world | tests/basements_dump.rs::the_buildings_rooms_and_cells_equal_the_oracle_dump | new: crates/plugins/simulation/world/tests/basements_dump.rs::the_buildings_rooms_and_cells_equal_the_oracle_dump |
| world | tests/basements_dump.rs::the_stamped_chunks_equal_the_oracle_dump | new: crates/plugins/simulation/world/tests/basements_dump.rs::the_stamped_chunks_equal_the_oracle_dump |
| world | tests/saved_chunks.rs::the_golden_chunk_files_load_and_read_back_as_the_decoded_files_say | new: crates/plugins/simulation/world/tests/saved_chunks.rs::the_golden_chunk_files_load_and_read_back_as_the_decoded_files_say |
| world | tests/saved_chunks.rs::the_squares_of_a_loaded_chunk_have_their_rooms_and_the_flags_the_edit_path_works_out | new: crates/plugins/simulation/world/tests/saved_chunks.rs::the_squares_of_a_loaded_chunk_have_their_rooms_and_the_flags_the_edit_path_works_out |
| world | tests/saved_chunks.rs::a_chunk_the_save_lacks_is_made_from_the_map_and_a_save_changes_nothing_else | new: crates/plugins/simulation/world/tests/saved_chunks.rs::a_chunk_the_save_lacks_is_made_from_the_map_and_a_save_changes_nothing_else |
| world | tests/saved_chunks.rs::the_61_saved_placement_files_give_the_placements_the_codec_reads | new: crates/plugins/simulation/world/tests/saved_chunks.rs::the_61_saved_placement_files_give_the_placements_the_codec_reads |
| world | tests/wall_cases.rs::every_measured_wall_case_gives_the_games_verdict_in_any_object_order | new: crates/plugins/simulation/world/tests/wall_cases.rs::every_measured_wall_case_gives_the_games_verdict_in_any_object_order |
| world | tests/world_map.rs::a_built_world_has_no_chunks_and_reads_absent_until_asked_to_make_them | new: crates/plugins/simulation/world/tests/world_map.rs::a_built_world_has_no_chunks_and_reads_absent_until_asked_to_make_them |
| world | tests/world_map.rs::ensure_area_makes_each_chunk_once_in_row_order_and_the_house_square_then_exists | new: crates/plugins/simulation/world/tests/world_map.rs::ensure_area_makes_each_chunk_once_in_row_order_and_the_house_square_then_exists |
| world | tests/world_map.rs::a_kitchen_square_knows_its_room_and_its_building | new: crates/plugins/simulation/world/tests/world_map.rs::a_kitchen_square_knows_its_room_and_its_building |
| world | tests/world_map.rs::two_worlds_of_one_recipe_hold_the_same_lists | new: crates/plugins/simulation/world/tests/world_map.rs::two_worlds_of_one_recipe_hold_the_same_lists |
| world | tests/world_map.rs::without_a_draw_table_erosion_is_off_says_why_and_the_map_objects_stay | new: crates/plugins/simulation/world/tests/world_map.rs::without_a_draw_table_erosion_is_off_says_why_and_the_map_objects_stay |
| world | tests/world_map.rs::with_the_draw_table_the_ground_gets_erosion_objects | new: crates/plugins/simulation/world/tests/world_map.rs::with_the_draw_table_the_ground_gets_erosion_objects |
| world | tests/world_map.rs::release_drops_only_unreferenced_chunks_and_only_down_to_the_budget | new: crates/plugins/simulation/world/tests/world_map.rs::release_drops_only_unreferenced_chunks_and_only_down_to_the_budget |
| world | tests/world_map.rs::a_world_without_a_budget_keeps_every_chunk | new: crates/plugins/simulation/world/tests/world_map.rs::a_world_without_a_budget_keeps_every_chunk |
| world | tests/world_map.rs::a_room_belongs_to_the_first_building_that_lists_it | new: crates/plugins/simulation/world/tests/world_map.rs::a_room_belongs_to_the_first_building_that_lists_it |
| world | tests/world_map.rs::the_flag_word_and_the_room_of_every_square_equal_what_the_objects_and_the_meta_grid_say | new: crates/plugins/simulation/world/tests/world_map.rs::the_flag_word_and_the_room_of_every_square_equal_what_the_objects_and_the_meta_grid_say |
| world | tests/world_parity.rs::the_squares_of_the_world_equal_the_squares_the_render_world_listed | new: crates/plugins/simulation/world/tests/world_parity.rs::the_squares_of_the_world_equal_the_squares_the_render_world_listed |
| zombies | src/hearing.rs::the_worth_falls_with_the_square_of_the_distance | new: crates/plugins/simulation/zombies/src/logic/hearing.rs::the_worth_falls_with_the_square_of_the_distance |
| zombies | src/hearing.rs::the_hearing_statistic_scales_the_reach | new: crates/plugins/simulation/zombies/src/logic/hearing.rs::the_hearing_statistic_scales_the_reach |
| zombies | src/hearing.rs::the_places_change_the_worth_by_the_measured_factors | new: crates/plugins/simulation/zombies/src/logic/hearing.rs::the_places_change_the_worth_by_the_measured_factors |
| zombies | src/hearing.rs::a_level_counts_three_squares | new: crates/plugins/simulation/zombies/src/logic/hearing.rs::a_level_counts_three_squares |
| zombies | src/hearing.rs::a_zombie_is_judged_from_its_whole_number_square | new: crates/plugins/simulation/zombies/src/logic/hearing.rs::a_zombie_is_judged_from_its_whole_number_square |
| zombies | src/hearing.rs::zombie_made_and_zero_radius_sounds_draw_nobody | new: crates/plugins/simulation/zombies/src/logic/hearing.rs::zombie_made_and_zero_radius_sounds_draw_nobody |
| zombies | src/hearing.rs::rooms_are_read_from_the_world | new: crates/plugins/simulation/zombies/src/logic/hearing.rs::rooms_are_read_from_the_world |
| zombies | src/hearing.rs::the_spot_is_near_the_sound_in_proportion_to_the_distance | new: crates/plugins/simulation/zombies/src/logic/hearing.rs::the_spot_is_near_the_sound_in_proportion_to_the_distance |
| zombies | src/hearing.rs::a_blocked_line_gives_a_small_random_spot | new: crates/plugins/simulation/zombies/src/logic/hearing.rs::a_blocked_line_gives_a_small_random_spot |
| zombies | src/population/amount.rs::the_curve_is_flat_up_to_the_stock_setting_and_rises_three_fold_at_twice_it | new: crates/plugins/simulation/zombies/src/logic/population/amount.rs::the_curve_is_flat_up_to_the_stock_setting_and_rises_three_fold_at_twice_it |
| zombies | src/population/amount.rs::the_ramp_follows_the_straight_line_of_p19 | new: crates/plugins/simulation/zombies/src/logic/population/amount.rs::the_ramp_follows_the_straight_line_of_p19 |
| zombies | src/population/amount.rs::a_zero_peak_multiplier_on_the_peak_day_removes_the_outdoor_population | new: crates/plugins/simulation/zombies/src/logic/population/amount.rs::a_zero_peak_multiplier_on_the_peak_day_removes_the_outdoor_population |
| zombies | src/population/amount.rs::the_group_chance_follows_the_stored_value_and_ignores_it_when_uniform | new: crates/plugins/simulation/zombies/src/logic/population/amount.rs::the_group_chance_follows_the_stored_value_and_ignores_it_when_uniform |
| zombies | src/population/amount.rs::a_factor_of_three_gives_groups_of_three_or_none | new: crates/plugins/simulation/zombies/src/logic/population/amount.rs::a_factor_of_three_gives_groups_of_three_or_none |
| zombies | src/population/area.rs::the_town_shape_is_384_chunks_and_two_players_on_one_square_are_the_same_area | new: crates/plugins/simulation/zombies/src/logic/population/area.rs::the_town_shape_is_384_chunks_and_two_players_on_one_square_are_the_same_area |
| zombies | src/population/options.rs::a_source_with_nothing_gives_the_stock_server | new: crates/plugins/simulation/zombies/src/logic/population/options.rs::a_source_with_nothing_gives_the_stock_server |
| zombies | src/population/options.rs::the_listed_options_are_read_by_their_sandbox_names | new: crates/plugins/simulation/zombies/src/logic/population/options.rs::the_listed_options_are_read_by_their_sandbox_names |
| zombies | src/population/outfits.rs::about_three_quarters_of_outdoor_zombies_wear_a_generic_outfit | new: crates/plugins/simulation/zombies/src/logic/population/outfits.rs::about_three_quarters_of_outdoor_zombies_wear_a_generic_outfit |
| zombies | src/population/outfits.rs::a_skirt_outfit_is_only_worn_by_women_outdoors | new: crates/plugins/simulation/zombies/src/logic/population/outfits.rs::a_skirt_outfit_is_only_worn_by_women_outdoors |
| zombies | src/population/streams.rs::the_same_subject_gives_the_same_draws_and_another_subject_other_draws | new: crates/plugins/simulation/zombies/src/logic/population/streams.rs::the_same_subject_gives_the_same_draws_and_another_subject_other_draws |
| zombies | src/population/system/absence.rs::respawn_needs_the_unseen_hours_and_scales_with_the_multiplier | new: crates/plugins/simulation/zombies/src/logic/population/system/absence.rs::respawn_needs_the_unseen_hours_and_scales_with_the_multiplier |
| zombies | src/population/system/absence.rs::redistribution_refills_only_after_its_hours_and_only_when_on | new: crates/plugins/simulation/zombies/src/logic/population/system/absence.rs::redistribution_refills_only_after_its_hours_and_only_when_on |
| zombies | src/population/system/arrivals.rs::a_line_from_the_east_enters_at_the_east_edge | new: crates/plugins/simulation/zombies/src/logic/population/system/arrivals.rs::a_line_from_the_east_enters_at_the_east_edge |
| zombies | src/population/system/arrivals.rs::a_call_that_starts_inside_enters_where_it_starts | new: crates/plugins/simulation/zombies/src/logic/population/system/arrivals.rs::a_call_that_starts_inside_enters_where_it_starts |
| zombies | src/population/system/arrivals.rs::the_stand_is_inside_the_edge_and_spread_along_it | new: crates/plugins/simulation/zombies/src/logic/population/system/arrivals.rs::the_stand_is_inside_the_edge_and_spread_along_it |
| zombies | src/population/tests.rs::chunks_without_intensity_hold_no_outdoor_zombie | new: crates/plugins/simulation/zombies/src/logic/population/tests.rs::chunks_without_intensity_hold_no_outdoor_zombie |
| zombies | src/population/tests.rs::a_chunk_with_intensity_holds_one_zombie_about_half_the_time | new: crates/plugins/simulation/zombies/src/logic/population/tests.rs::a_chunk_with_intensity_holds_one_zombie_about_half_the_time |
| zombies | src/population/tests.rs::zombies_option_six_is_none_and_the_other_levels_change_nothing | new: crates/plugins/simulation/zombies/src/logic/population/tests.rs::zombies_option_six_is_none_and_the_other_levels_change_nothing |
| zombies | src/population/tests.rs::the_uniform_distribution_reaches_chunks_without_intensity | new: crates/plugins/simulation/zombies/src/logic/population/tests.rs::the_uniform_distribution_reaches_chunks_without_intensity |
| zombies | src/population/tests.rs::the_multipliers_scale_the_count_and_zero_removes_it | new: crates/plugins/simulation/zombies/src/logic/population/tests.rs::the_multipliers_scale_the_count_and_zero_removes_it |
| zombies | src/population/tests.rs::a_late_first_load_follows_the_peak_ramp | new: crates/plugins/simulation/zombies/src/logic/population/tests.rs::a_late_first_load_follows_the_peak_ramp |
| zombies | src/population/tests.rs::a_watched_area_does_not_change_over_hours | new: crates/plugins/simulation/zombies/src/logic/population/tests.rs::a_watched_area_does_not_change_over_hours |
| zombies | src/population/tests.rs::a_reloaded_area_keeps_places_outfits_and_sex_and_draws_health_again | new: crates/plugins/simulation/zombies/src/logic/population/tests.rs::a_reloaded_area_keeps_places_outfits_and_sex_and_draws_health_again |
| zombies | src/population/tests.rs::a_removed_zombie_stays_removed | new: crates/plugins/simulation/zombies/src/logic/population/tests.rs::a_removed_zombie_stays_removed |
| zombies | src/population/tests.rs::two_players_on_one_square_load_the_same_area | new: crates/plugins/simulation/zombies/src/logic/population/tests.rs::two_players_on_one_square_load_the_same_area |
| zombies | src/population/tests.rs::an_away_cell_is_rearranged_but_not_the_cell_the_world_started_in | new: crates/plugins/simulation/zombies/src/logic/population/tests.rs::an_away_cell_is_rearranged_but_not_the_cell_the_world_started_in |
| zombies | src/population/tests.rs::respawn_refills_an_emptied_area_in_proportion_to_its_multiplier | new: crates/plugins/simulation/zombies/src/logic/population/tests.rs::respawn_refills_an_emptied_area_in_proportion_to_its_multiplier |
| zombies | src/population/tests.rs::redistribution_refills_an_emptied_area_only_when_it_is_on | new: crates/plugins/simulation/zombies/src/logic/population/tests.rs::redistribution_refills_an_emptied_area_only_when_it_is_on |
| zombies | src/population/tests.rs::console_events_bring_zombies_to_the_north_row_and_the_helicopter_none | new: crates/plugins/simulation/zombies/src/logic/population/tests.rs::console_events_bring_zombies_to_the_north_row_and_the_helicopter_none |
| zombies | src/population/tests.rs::a_horde_arrives_whole_at_the_border | new: crates/plugins/simulation/zombies/src/logic/population/tests.rs::a_horde_arrives_whole_at_the_border |
| zombies | src/population/tests.rs::the_same_seed_gives_the_same_population | new: crates/plugins/simulation/zombies/src/logic/population/tests.rs::the_same_seed_gives_the_same_population |
| zombies | src/population/tests.rs::a_sitting_zombie_is_beside_a_wall | new: crates/plugins/simulation/zombies/src/logic/population/tests.rs::a_sitting_zombie_is_beside_a_wall |
| zombies | src/population/tests.rs::a_zombie_made_by_a_script_is_recorded_without_an_outfit | new: crates/plugins/simulation/zombies/src/logic/population/tests.rs::a_zombie_made_by_a_script_is_recorded_without_an_outfit |
| zombies | src/reaction.rs::draws_stay_in_the_measured_ranges_with_the_measured_medians | new: crates/plugins/simulation/zombies/src/logic/reaction.rs::draws_stay_in_the_measured_ranges_with_the_measured_medians |
| zombies | src/reaction.rs::the_ends_of_the_unit_interval_give_the_ends_of_the_range | new: crates/plugins/simulation/zombies/src/logic/reaction.rs::the_ends_of_the_unit_interval_give_the_ends_of_the_range |
| zombies | src/route.rs::each_edge_piece_is_a_kind_of_crossing | new: crates/plugins/simulation/zombies/src/logic/route.rs::each_edge_piece_is_a_kind_of_crossing |
| zombies | src/sight.rs::the_share_follows_the_measured_cells | new: crates/plugins/simulation/zombies/src/logic/sight.rs::the_share_follows_the_measured_cells |
| zombies | src/sight.rs::the_sight_statistic_moves_the_distance_law | new: crates/plugins/simulation/zombies/src/logic/sight.rs::the_sight_statistic_moves_the_distance_law |
| zombies | src/sight.rs::the_cone_edge_lies_between_110_and_120_degrees | new: crates/plugins/simulation/zombies/src/logic/sight.rs::the_cone_edge_lies_between_110_and_120_degrees |
| zombies | src/sight.rs::a_wall_blocks_the_line_and_open_ground_does_not | new: crates/plugins/simulation/zombies/src/logic/sight.rs::a_wall_blocks_the_line_and_open_ground_does_not |
| zombies | src/sight.rs::a_zombie_whose_roll_is_over_the_share_does_not_notice_far_away | new: crates/plugins/simulation/zombies/src/logic/sight.rs::a_zombie_whose_roll_is_over_the_share_does_not_notice_far_away |
| zombies | src/sight.rs::a_few_zombies_notice_a_player_behind_them | new: crates/plugins/simulation/zombies/src/logic/sight.rs::a_few_zombies_notice_a_player_behind_them |
| zombies | src/stats.rs::a_fixed_speed_option_makes_every_zombie_that_kind | new: crates/plugins/simulation/zombies/src/logic/stats.rs::a_fixed_speed_option_makes_every_zombie_that_kind |
| zombies | src/stats.rs::the_stock_random_speed_is_an_even_split_without_sprinters | new: crates/plugins/simulation/zombies/src/logic/stats.rs::the_stock_random_speed_is_an_even_split_without_sprinters |
| zombies | src/stats.rs::random_acuity_options_draw_from_their_sets | new: crates/plugins/simulation/zombies/src/logic/stats.rs::random_acuity_options_draw_from_their_sets |
| zombies | src/stats.rs::the_strength_option_sets_the_thump_damage | new: crates/plugins/simulation/zombies/src/logic/stats.rs::the_strength_option_sets_the_thump_damage |
| zombies | src/stats.rs::a_crawler_walks_at_the_crawler_speed | new: crates/plugins/simulation/zombies/src/logic/stats.rs::a_crawler_walks_at_the_crawler_speed |
| zombies | src/stats.rs::walk_speeds_are_the_measured_walk_type_speeds | new: crates/plugins/simulation/zombies/src/logic/stats.rs::walk_speeds_are_the_measured_walk_type_speeds |
| xtask | src/deps.rs::accepts_graph_within_table | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/deps.rs::rejects_forbidden_edge | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/deps.rs::rejects_unlisted_crate_and_missing_crate | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/deps.rs::reports_cycle | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/deps.rs::parses_metadata_keeping_only_workspace_edges | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/deps.rs::a_crate_listing_itself_as_a_dev_dependency_has_no_edge | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/deps.rs::the_table_allows_only_what_it_lists | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/deps.rs::vanilla_view_may_depend_only_on_the_shared_renderer_and_its_own_inputs | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/deps.rs::vanilla_view_may_not_depend_on_an_unlisted_crate | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/deps.rs::vanilla_view_may_not_depend_on_enhanced_view | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/deps.rs::enhanced_view_may_depend_only_on_shared | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/shared.rs::parses_rows_and_ignores_comments_and_blank_lines | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/shared.rs::rejects_wrong_column_count_and_unknown_mode | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/shared.rs::a_table_whose_files_are_unchanged_passes | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/shared.rs::a_changed_old_file_fails_until_the_row_is_updated | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/shared.rs::missing_files_and_missing_reasons_fail | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/shared.rs::refresh_updates_identical_rows_whose_copy_was_brought_up_to_date | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/shared.rs::without_the_old_tree_its_rows_are_checked_on_the_new_side_only | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/shared.rs::without_the_old_tree_a_missing_new_file_a_missing_reason_and_a_changed_library_file_still_fail | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/silence.rs::a_file_that_starts_our_client_needs_the_audio_variable | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/silence.rs::a_file_that_only_builds_or_names_the_client_is_not_a_launcher | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/silence.rs::a_file_that_starts_the_stock_game_needs_the_silent_environment | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/silence.rs::the_capture_launcher_must_keep_its_stream_watch | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/silence.rs::only_tool_scripts_are_candidates | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/tree.rs::rejects_game_extensions_in_any_case | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/tree.rs::accepts_ordinary_files | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/tree.rs::rejects_anything_under_local | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/tree.rs::lua_only_in_oracle_mod_and_tests | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/tree.rs::lua_is_allowed_below_a_crates_lua_folder | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/tree.rs::lua_in_a_folder_of_the_old_tree_is_rejected | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/tree.rs::lua_is_rejected_next_to_but_not_in_a_crates_lua_folder | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/tree.rs::lua_is_allowed_below_a_new_tree_crates_lua_folder | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/tree.rs::lua_is_rejected_elsewhere_in_the_new_tree | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/tree.rs::new_tree_engine_lua_paths_are_found_by_folder_and_extension | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/tree.rs::other_files_below_a_crates_lua_folder_keep_their_old_rules | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/tree.rs::engine_lua_paths_are_found_by_folder_and_extension | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/tree.rs::an_engine_script_with_the_marker_line_is_accepted | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/tree.rs::an_engine_script_without_the_marker_line_is_rejected | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/tree.rs::the_marker_must_be_the_whole_first_line | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/tree.rs::an_engine_script_is_still_scanned_for_decompiled_source | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/tree.rs::the_marker_equals_the_one_the_engine_embeds | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/tree.rs::detects_markers_in_text_only | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/trees.rs::no_flag_leaves_the_words_alone | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/trees.rs::the_flag_may_stand_before_or_after_the_task | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/trees.rs::the_environment_is_checked_and_the_flag_wins | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/trees.rs::the_old_tree_is_gone_and_names_are_checked | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| content | src/loaded/tests/entity_links.rs (3 tests) | shared (moves to libs) |
| content | src/loaded/tests/evolved_join.rs (11 tests) | shared (moves to libs) |
| content | src/loaded/tests/recipe_values.rs (11 tests) | shared (moves to libs) |
| content | src/loaded/tests/script_errors.rs (5 tests) | shared (moves to libs) |
| content | src/loaded/tests/world_start.rs (10 tests) | shared (moves to libs) |
| content | src/mods/info.rs (9 tests) | shared (moves to libs) |
| content | src/mods/version.rs (2 tests) | shared (moves to libs) |
| content | src/mods/world.rs (5 tests) | shared (moves to libs) |
| core | src/calendar.rs (7 tests) | shared (moves to libs) |
| core | src/hash.rs (1 tests) | shared (moves to libs) |
| core | src/ids.rs (2 tests) | shared (moves to libs) |
| core | src/local_config.rs (2 tests) | shared (moves to libs) |
| core | src/rng.rs (8 tests) | shared (moves to libs) |
| core | src/rng/seed_random.rs (2 tests) | shared (moves to libs) |
| core | src/seed.rs (3 tests) | shared (moves to libs) |
| core | src/time.rs (7 tests) | shared (moves to libs) |
| data | src/hashing.rs (4 tests) | shared (moves to libs) |
| data | src/json.rs (4 tests) | shared (moves to libs) |
| data | src/misc_formats/sprite_padding.rs (2 tests) | shared (moves to libs) |
| data | src/misc_formats/tracer.rs (3 tests) | shared (moves to libs) |
| data | src/misc_formats/workshop_tags.rs (1 tests) | shared (moves to libs) |
| data | src/profanity.rs (5 tests) | shared (moves to libs) |
| data | src/script/blocks.rs (10 tests) | shared (moves to libs) |
| data | src/script/files.rs (7 tests) | shared (moves to libs) |
| data | src/script/legacy_entries.rs (5 tests) | shared (moves to libs) |
| data | src/script/mod.rs (4 tests) | shared (moves to libs) |
| data | src/script/nested.rs (2 tests) | shared (moves to libs) |
| data | src/script/registry.rs (4 tests) | shared (moves to libs) |
| data | src/script/switches.rs (3 tests) | shared (moves to libs) |
| data | src/script/text.rs (9 tests) | shared (moves to libs) |
| data | src/script/values.rs (8 tests) | shared (moves to libs) |
| data | src/tables.rs (3 tests) | shared (moves to libs) |
| data | src/text_number.rs (6 tests) | shared (moves to libs) |
| data | src/xml.rs (4 tests) | shared (moves to libs) |
| data-appearance | src/beard.rs (3 tests) | shared (moves to libs) |
| data-appearance | src/clothing_item.rs (5 tests) | shared (moves to libs) |
| data-appearance | src/clothing_table.rs (1 tests) | shared (moves to libs) |
| data-appearance | src/decals.rs (5 tests) | shared (moves to libs) |
| data-appearance | src/files.rs (3 tests) | shared (moves to libs) |
| data-appearance | src/guid_table.rs (5 tests) | shared (moves to libs) |
| data-appearance | src/hair.rs (7 tests) | shared (moves to libs) |
| data-appearance | src/merge.rs (3 tests) | shared (moves to libs) |
| data-appearance | src/outfits.rs (3 tests) | shared (moves to libs) |
| data-appearance | src/reading.rs (6 tests) | shared (moves to libs) |
| data-appearance | src/sorted_names.rs (3 tests) | shared (moves to libs) |
| data-appearance | src/tests.rs (5 tests) | shared (moves to libs) |
| data-appearance | src/text_order.rs (2 tests) | shared (moves to libs) |
| data-appearance | src/voice.rs (3 tests) | shared (moves to libs) |
| data-appearance | src/xml_binding.rs (5 tests) | shared (moves to libs) |
| data-characters | src/animsets/tests.rs (12 tests) | shared (moves to libs) |
| data-characters | src/character_definitions/tests.rs (9 tests) | shared (moves to libs) |
| data-characters | src/ragdolls/tests.rs (23 tests) | shared (moves to libs) |
| data-characters | src/ragdolls/values.rs (4 tests) | shared (moves to libs) |
| data-characters | src/timed_actions/tests.rs (10 tests) | shared (moves to libs) |
| data-entity-scripts | src/entities/overlays.rs (2 tests) | shared (moves to libs) |
| data-entity-scripts | src/entities/resources.rs (4 tests) | shared (moves to libs) |
| data-entity-scripts | src/entities/sprite_config.rs (7 tests) | shared (moves to libs) |
| data-entity-scripts | src/entities/tag_query.rs (3 tests) | shared (moves to libs) |
| data-entity-scripts | src/entities/tests.rs (13 tests) | shared (moves to libs) |
| data-entity-scripts | src/xui_skins/color.rs (5 tests) | shared (moves to libs) |
| data-entity-scripts | src/xui_skins/script.rs (1 tests) | shared (moves to libs) |
| data-entity-scripts | src/xui_skins/tests.rs (13 tests) | shared (moves to libs) |
| data-entity-scripts | src/xui_skins/texts.rs (3 tests) | shared (moves to libs) |
| data-entity-scripts | src/xui_skins/variables.rs (5 tests) | shared (moves to libs) |
| data-items | src/evolved_recipes/tests.rs (10 tests) | shared (moves to libs) |
| data-items | src/fixings/fixer.rs (7 tests) | shared (moves to libs) |
| data-items | src/fixings/tests.rs (8 tests) | shared (moves to libs) |
| data-items | src/fluids/names.rs (2 tests) | shared (moves to libs) |
| data-items | src/fluids/tests.rs (6 tests) | shared (moves to libs) |
| data-items | src/items/convert.rs (5 tests) | shared (moves to libs) |
| data-items | src/items/evolved_entry.rs (5 tests) | shared (moves to libs) |
| data-items | src/items/keys.rs (3 tests) | shared (moves to libs) |
| data-items | src/items/models.rs (4 tests) | shared (moves to libs) |
| data-items | src/items/tags.rs (2 tests) | shared (moves to libs) |
| data-items | src/items/tests.rs (22 tests) | shared (moves to libs) |
| data-items | src/items/tests/derived.rs (11 tests) | shared (moves to libs) |
| data-items | src/items/tests/robustness.rs (3 tests) | shared (moves to libs) |
| data-items | src/recipes/names.rs (2 tests) | shared (moves to libs) |
| data-items | src/recipes/view.rs (1 tests) | shared (moves to libs) |
| data-items | src/unused_kinds/tests.rs (11 tests) | shared (moves to libs) |
| data-maps | src/basements/definitions.rs (5 tests) | shared (moves to libs) |
| data-maps | src/basements/locations.rs (5 tests) | shared (moves to libs) |
| data-maps | src/basements/save.rs (4 tests) | shared (moves to libs) |
| data-maps | src/basements/stamp.rs (3 tests) | shared (moves to libs) |
| data-maps | src/bytes.rs (2 tests) | shared (moves to libs) |
| data-maps | src/chunkdata.rs (1 tests) | shared (moves to libs) |
| data-maps | src/grid.rs (2 tests) | shared (moves to libs) |
| data-maps | src/info.rs (3 tests) | shared (moves to libs) |
| data-maps | src/lua_tables.rs (8 tests) | shared (moves to libs) |
| data-maps | src/rooms.rs (2 tests) | shared (moves to libs) |
| data-maps | src/spawn_points.rs (5 tests) | shared (moves to libs) |
| data-maps | src/tests.rs (10 tests) | shared (moves to libs) |
| data-maps | src/worldmap.rs (2 tests) | shared (moves to libs) |
| data-maps | src/zones/files.rs (3 tests) | shared (moves to libs) |
| data-maps | src/zones/index.rs (6 tests) | shared (moves to libs) |
| data-maps | src/zones/outline.rs (5 tests) | shared (moves to libs) |
| data-maps | src/zones/plain.rs (4 tests) | shared (moves to libs) |
| data-maps | src/zones/streets.rs (8 tests) | shared (moves to libs) |
| data-options | src/client.rs (6 tests) | shared (moves to libs) |
| data-options | src/ini.rs (3 tests) | shared (moves to libs) |
| data-options | src/lua_data.rs (4 tests) | shared (moves to libs) |
| data-options | src/mod_options.rs (4 tests) | shared (moves to libs) |
| data-options | src/option.rs (4 tests) | shared (moves to libs) |
| data-options | src/sandbox/derived.rs (2 tests) | shared (moves to libs) |
| data-options | src/sandbox/files.rs (8 tests) | shared (moves to libs) |
| data-options | src/sandbox/mod.rs (2 tests) | shared (moves to libs) |
| data-options | src/sandbox/save_file.rs (2 tests) | shared (moves to libs) |
| data-options | src/sandbox/upgrade.rs (2 tests) | shared (moves to libs) |
| data-options | src/server.rs (5 tests) | shared (moves to libs) |
| data-options | src/server_start.rs (3 tests) | shared (moves to libs) |
| data-options | src/tables.rs (2 tests) | shared (moves to libs) |
| data-presentation | src/model_scripts/attachment.rs (2 tests) | shared (moves to libs) |
| data-presentation | src/model_scripts/tests.rs (11 tests) | shared (moves to libs) |
| data-presentation | src/small_kinds/tests.rs (20 tests) | shared (moves to libs) |
| data-presentation | src/sound_scripts/tests.rs (11 tests) | shared (moves to libs) |
| data-text | src/radio/air_time.rs (1 tests) | shared (moves to libs) |
| data-text | src/radio/reader.rs (5 tests) | shared (moves to libs) |
| data-text | src/radio/registry.rs (3 tests) | shared (moves to libs) |
| data-text | src/translations/credits.rs (2 tests) | shared (moves to libs) |
| data-text | src/translations/format.rs (5 tests) | shared (moves to libs) |
| data-text | src/translations/language.rs (3 tests) | shared (moves to libs) |
| data-text | src/translations/translator.rs (4 tests) | shared (moves to libs) |
| data-tiles | src/companion/depth.rs (2 tests) | shared (moves to libs) |
| data-tiles | src/companion/geometry.rs (4 tests) | shared (moves to libs) |
| data-tiles | src/companion/grammar.rs (6 tests) | shared (moves to libs) |
| data-tiles | src/companion/mod.rs (1 tests) | shared (moves to libs) |
| data-tiles | src/companion/seams.rs (4 tests) | shared (moves to libs) |
| data-tiles | src/companion/seating.rs (5 tests) | shared (moves to libs) |
| data-tiles | src/companion/sprite_models.rs (4 tests) | shared (moves to libs) |
| data-tiles | src/companion/tileset.rs (2 tests) | shared (moves to libs) |
| data-tiles | src/file.rs (2 tests) | shared (moves to libs) |
| data-tiles | src/registry.rs (1 tests) | shared (moves to libs) |
| data-tiles | src/tests.rs (7 tests) | shared (moves to libs) |
| data-tiles | src/view.rs (1 tests) | shared (moves to libs) |
| data-vehicles | src/entries.rs (2 tests) | shared (moves to libs) |
| data-vehicles | src/glob.rs (2 tests) | shared (moves to libs) |
| data-vehicles | src/lua_table.rs (4 tests) | shared (moves to libs) |
| data-vehicles | src/part.rs (4 tests) | shared (moves to libs) |
| data-vehicles | src/part_blocks.rs (2 tests) | shared (moves to libs) |
| data-vehicles | src/passenger.rs (4 tests) | shared (moves to libs) |
| data-vehicles | src/templates.rs (3 tests) | shared (moves to libs) |
| data-vehicles | src/tests.rs (39 tests) | shared (moves to libs) |
| data-vehicles | src/values.rs (2 tests) | shared (moves to libs) |
| erosion | src/bloom.rs (4 tests) | shared (moves to libs) |
| erosion | src/calendar.rs (9 tests) | shared (moves to libs) |
| erosion | src/chunk.rs (5 tests) | shared (moves to libs) |
| erosion | src/clock.rs (5 tests) | shared (moves to libs) |
| erosion | src/decision/tests.rs (29 tests) | shared (moves to libs) |
| erosion | src/display_season.rs (7 tests) | shared (moves to libs) |
| erosion | src/draw_table.rs (8 tests) | shared (moves to libs) |
| erosion | src/kinds.rs (6 tests) | shared (moves to libs) |
| erosion | src/noise.rs (8 tests) | shared (moves to libs) |
| erosion | src/pictures.rs (9 tests) | shared (moves to libs) |
| erosion | src/plant_pictures.rs (7 tests) | shared (moves to libs) |
| erosion | src/position.rs (8 tests) | shared (moves to libs) |
| erosion | src/record.rs (10 tests) | shared (moves to libs) |
| erosion | src/square_tests.rs (14 tests) | shared (moves to libs) |
| erosion | src/tables.rs (9 tests) | shared (moves to libs) |
| lua | src/engine_script.rs (6 tests) | shared (moves to libs) |
| lua | src/units.rs (7 tests) | shared (moves to libs) |
| lua | tests/bridge.rs (20 tests) | shared (moves to libs) |
| lua | tests/coroutines.rs (3 tests) | shared (moves to libs) |
| lua | tests/handles.rs (8 tests) | shared (moves to libs) |
| lua | tests/math_results.rs (3 tests) | shared (moves to libs) |
| lua | tests/number_format.rs (7 tests) | shared (moves to libs) |
| lua | tests/pcall.rs (16 tests) | shared (moves to libs) |
| lua | tests/unicode.rs (5 tests) | shared (moves to libs) |
| lua | tests/vm.rs (22 tests) | shared (moves to libs) |
| probe-kit | src/ordered.rs (1 tests) | shared (moves to libs) |
| probe-kit | src/rule_values.rs (2 tests) | shared (moves to libs) |
| probe-kit | src/sim_cases.rs (1 tests) | shared (moves to libs) |
| protocol | tests/fields.rs (12 tests) | shared (moves to libs) |
| protocol | tests/packet_table.rs (1 tests) | shared (moves to libs) |
| protocol | tests/packets.rs (25 tests) | shared (moves to libs) |
| protocol | tests/packets_second.rs (18 tests) | shared (moves to libs) |
| protocol | tests/raknet.rs (19 tests) | shared (moves to libs) |
| protocol | tests/robustness.rs (6 tests) | shared (moves to libs) |
| protocol | tests/streams.rs (7 tests) | shared (moves to libs) |
| save | src/character/description.rs (2 tests) | shared (moves to libs) |
| save | src/character/statistics.rs (1 tests) | shared (moves to libs) |
| save | src/character/visual.rs (3 tests) | shared (moves to libs) |
| save | src/chunk/erosion.rs (6 tests) | shared (moves to libs) |
| save | src/chunk/square.rs (3 tests) | shared (moves to libs) |
| save | src/crc32.rs (2 tests) | shared (moves to libs) |
| save | src/item/device.rs (3 tests) | shared (moves to libs) |
| save | src/item/food.rs (4 tests) | shared (moves to libs) |
| save | src/item/gear.rs (6 tests) | shared (moves to libs) |
| save | src/item/mod.rs (1 tests) | shared (moves to libs) |
| save | src/item/options.rs (4 tests) | shared (moves to libs) |
| save | src/item/visual.rs (2 tests) | shared (moves to libs) |
| save | src/item/weapon.rs (3 tests) | shared (moves to libs) |
| save | src/lua_table.rs (5 tests) | shared (moves to libs) |
| save | src/object/common.rs (8 tests) | shared (moves to libs) |
| save | src/object/floor_item.rs (1 tests) | shared (moves to libs) |
| save | src/object/mod.rs (10 tests) | shared (moves to libs) |
| save | src/reader.rs (10 tests) | shared (moves to libs) |
| save | src/world/dictionary.rs (4 tests) | shared (moves to libs) |
| save | src/world/small_files.rs (7 tests) | shared (moves to libs) |
| save | src/writer.rs (7 tests) | shared (moves to libs) |
| save | tests/golden_roundtrip.rs (1 tests) | shared (moves to libs) |
| save | tests/invented_characters.rs (25 tests) | shared (moves to libs) |
| save | tests/invented_records.rs (15 tests) | shared (moves to libs) |

## Files

| old crate | old file | new location |
|---|---|---|
| actors | Cargo.toml | new: crates/plugins/simulation/actors (module root or manifest, written new) |
| actors | examples/actors_probe/looks/dress.rs | new: crates/plugins/simulation/actors/examples/actors_probe/looks/dress.rs |
| actors | examples/actors_probe/looks/hair.rs | new: crates/plugins/simulation/actors/examples/actors_probe/looks/hair.rs |
| actors | examples/actors_probe/looks/tables.rs | new: crates/plugins/simulation/actors/examples/actors_probe/looks/tables.rs |
| actors | examples/actors_probe/looks/world.rs | new: crates/plugins/simulation/actors/examples/actors_probe/looks/world.rs |
| actors | examples/actors_probe/looks.rs | new: crates/plugins/simulation/actors/examples/actors_probe/looks.rs |
| actors | examples/actors_probe/main.rs | new: crates/plugins/simulation/actors/examples/actors_probe/main.rs |
| actors | examples/actors_probe/trait_exclusions.rs | new: crates/plugins/simulation/actors/examples/actors_probe/trait_exclusions.rs |
| actors | src/body_parts.rs | new: crates/plugins/simulation/actors/src/logic/body_parts.rs |
| actors | src/body_rates.rs | new: crates/plugins/simulation/actors/src/logic/body_rates.rs |
| actors | src/carrying.rs | new: crates/plugins/simulation/actors/src/logic/carrying.rs |
| actors | src/combat/config.rs | new: crates/plugins/simulation/actors/src/logic/combat/config.rs |
| actors | src/combat/critical.rs | new: crates/plugins/simulation/actors/src/logic/combat/critical.rs |
| actors | src/combat/jam.rs | new: crates/plugins/simulation/actors/src/logic/combat/jam.rs |
| actors | src/combat/melee_damage.rs | new: crates/plugins/simulation/actors/src/logic/combat/melee_damage.rs |
| actors | src/combat/mod.rs | new: crates/plugins/simulation/actors/src/logic/combat/mod.rs |
| actors | src/combat/weapon_skills.rs | new: crates/plugins/simulation/actors/src/logic/combat/weapon_skills.rs |
| actors | src/experience.rs | new: crates/plugins/simulation/actors/src/logic/experience.rs |
| actors | src/lib.rs | new: crates/plugins/simulation/actors (module root or manifest, written new) |
| actors | src/looks/dressing/choose.rs | new: crates/plugins/simulation/actors/src/logic/looks/dressing/choose.rs |
| actors | src/looks/dressing/colour.rs | new: crates/plugins/simulation/actors/src/logic/looks/dressing/colour.rs |
| actors | src/looks/dressing/defaults.rs | new: crates/plugins/simulation/actors/src/logic/looks/dressing/defaults.rs |
| actors | src/looks/dressing/dresser.rs | new: crates/plugins/simulation/actors/src/logic/looks/dressing/dresser.rs |
| actors | src/looks/dressing/locations.rs | new: crates/plugins/simulation/actors/src/logic/looks/dressing/locations.rs |
| actors | src/looks/dressing/mod.rs | new: crates/plugins/simulation/actors/src/logic/looks/dressing/mod.rs |
| actors | src/looks/dressing/scripts.rs | new: crates/plugins/simulation/actors/src/logic/looks/dressing/scripts.rs |
| actors | src/looks/dressing/worn.rs | new: crates/plugins/simulation/actors/src/logic/looks/dressing/worn.rs |
| actors | src/looks/hair_choice/chances.rs | new: crates/plugins/simulation/actors/src/logic/looks/hair_choice/chances.rs |
| actors | src/looks/hair_choice/chooser.rs | new: crates/plugins/simulation/actors/src/logic/looks/hair_choice/chooser.rs |
| actors | src/looks/hair_choice/definitions.rs | new: crates/plugins/simulation/actors/src/logic/looks/hair_choice/definitions.rs |
| actors | src/looks/hair_choice/mod.rs | new: crates/plugins/simulation/actors/src/logic/looks/hair_choice/mod.rs |
| actors | src/looks/mod.rs | new: crates/plugins/simulation/actors/src/logic/looks/mod.rs |
| actors | src/looks/tests.rs | new: crates/plugins/simulation/actors/src/logic/looks/tests.rs |
| actors | src/moodles.rs | new: crates/plugins/simulation/actors/src/logic/moodles.rs |
| actors | src/movement/base_speed.rs | new: crates/plugins/simulation/actors/src/logic/movement/base_speed.rs |
| actors | src/movement/constants.rs | new: crates/plugins/simulation/actors/src/logic/movement/constants.rs |
| actors | src/movement/gear.rs | new: crates/plugins/simulation/actors/src/logic/movement/gear.rs |
| actors | src/movement/leg_injury.rs | new: crates/plugins/simulation/actors/src/logic/movement/leg_injury.rs |
| actors | src/movement/levels.rs | new: crates/plugins/simulation/actors/src/logic/movement/levels.rs |
| actors | src/movement/mod.rs | new: crates/plugins/simulation/actors/src/logic/movement/mod.rs |
| actors | src/movement/quirks.rs | new: crates/plugins/simulation/actors/src/logic/movement/quirks.rs |
| actors | src/movement/variables.rs | new: crates/plugins/simulation/actors/src/logic/movement/variables.rs |
| actors | src/perks.rs | new: crates/plugins/simulation/actors/src/logic/perks.rs |
| actors | src/placement.rs | new: crates/plugins/simulation/actors/src/logic/placement.rs |
| actors | src/stats.rs | new: crates/plugins/simulation/actors/src/logic/stats.rs |
| actors | src/trait_exclusions.rs | new: crates/plugins/simulation/actors/src/logic/trait_exclusions.rs |
| actors | src/traits.rs | new: crates/plugins/simulation/actors/src/logic/traits.rs |
| actors | src/tunables.rs | new: crates/plugins/simulation/actors/src/logic/tunables.rs |
| actors | tests/sim_cases/golden.rs | new: crates/plugins/simulation/actors/tests/sim_cases/golden.rs |
| actors | tests/sim_cases/main.rs | new: crates/plugins/simulation/actors/tests/sim_cases/main.rs |
| actors | tests/sim_cases/names.rs | new: crates/plugins/simulation/actors/tests/sim_cases/names.rs |
| actors | tests/sim_cases/player.rs | new: crates/plugins/simulation/actors/tests/sim_cases/player.rs |
| actors | tests/sim_cases/report.rs | new: crates/plugins/simulation/actors/tests/sim_cases/report.rs |
| actors | tests/sim_cases/scenario.rs | new: crates/plugins/simulation/actors/tests/sim_cases/scenario.rs |
| actors | tests/spec_rules.rs | new: crates/plugins/simulation/actors/tests/spec_rules.rs |
| actors | tests/tunables.rs | new: crates/plugins/simulation/actors/tests/tunables.rs |
| animals | Cargo.toml | new: crates/plugins/simulation/animals (module root or manifest, written new) |
| animals | src/lib.rs | new: crates/plugins/simulation/animals (module root or manifest, written new) |
| assets | Cargo.toml | new: crates/plugins/runtime/assets (module root or manifest, written new) |
| assets | examples/probe/main.rs | new: crates/plugins/runtime/assets/examples/probe/main.rs |
| assets | examples/probe/texturepacks.rs | new: crates/plugins/runtime/assets/examples/probe/texturepacks.rs |
| assets | src/depth_map.rs | new: crates/plugins/runtime/assets/src/logic/depth_map.rs |
| assets | src/image.rs | new: crates/plugins/runtime/assets/src/logic/image.rs |
| assets | src/lib.rs | new: crates/plugins/runtime/assets (module root or manifest, written new) |
| assets | src/texture_pack.rs | new: crates/plugins/runtime/assets/src/logic/texture_pack.rs |
| audio | Cargo.toml | new: crates/plugins/runtime/audio (module root or manifest, written new) |
| audio | examples/banks_probe/main.rs | new: crates/plugins/runtime/audio/examples/banks_probe/main.rs |
| audio | src/backend.rs | new: crates/plugins/runtime/audio/src/logic/sound_backend.rs |
| audio | src/banks.rs | new: crates/plugins/runtime/audio/src/logic/banks.rs |
| audio | src/catalogue.rs | new: crates/plugins/runtime/audio/src/logic/catalogue.rs |
| audio | src/emitter.rs | new: crates/plugins/runtime/audio/src/logic/emitter.rs |
| audio | src/fmod/commands.rs | new: crates/plugins/runtime/audio/src/backend/fmod/commands.rs |
| audio | src/fmod/engine.rs | new: crates/plugins/runtime/audio/src/backend/fmod/engine.rs |
| audio | src/fmod/fake.rs | new: crates/plugins/runtime/audio/src/backend/fmod/fake.rs |
| audio | src/fmod/mod.rs | new: crates/plugins/runtime/audio/src/backend/fmod/mod.rs |
| audio | src/fmod/sys/mod.rs | new: crates/plugins/runtime/audio/src/backend/fmod/sys/mod.rs |
| audio | src/fmod/sys/raw.rs | new: crates/plugins/runtime/audio/src/backend/fmod/sys/raw.rs |
| audio | src/fmod/sys/studio.rs | new: crates/plugins/runtime/audio/src/backend/fmod/sys/studio.rs |
| audio | src/fmod/sys/table.rs | new: crates/plugins/runtime/audio/src/backend/fmod/sys/table.rs |
| audio | src/fmod/sys/types.rs | new: crates/plugins/runtime/audio/src/backend/fmod/sys/types.rs |
| audio | src/fmod/tests.rs | new: crates/plugins/runtime/audio/src/backend/fmod/tests.rs |
| audio | src/ids.rs | new: crates/plugins/runtime/audio/src/logic/ids.rs |
| audio | src/lib.rs | new: crates/plugins/runtime/audio (module root or manifest, written new) |
| audio | src/mode.rs | new: crates/plugins/runtime/audio/src/backend/mode.rs |
| audio | src/pose.rs | new: crates/plugins/runtime/audio/src/logic/pose.rs |
| audio | src/recording.rs | new: crates/plugins/runtime/audio/src/backend/recording.rs |
| audio | src/silent.rs | new: crates/plugins/runtime/audio/src/backend/silent.rs |
| audio | src/sound_table.rs | new: crates/plugins/runtime/audio/src/logic/sound_table.rs |
| client | Cargo.toml | new: crates/apps/client (module root or manifest, written new) |
| client | examples/canvas_probe.rs | new: crates/plugins/runtime/renderer/vanilla/examples/canvas_probe.rs |
| client | examples/check_bench.rs | new: crates/plugins/runtime/renderer/shared/examples/check_bench.rs |
| client | examples/common/random_views.rs | new: crates/plugins/runtime/renderer/vanilla/examples/common/random_views.rs |
| client | examples/partition_probe.rs | new: crates/plugins/runtime/renderer/vanilla/examples/partition_probe.rs |
| client | src/app.rs | new: crates/plugins/runtime/renderer/window/src/run.rs |
| client | src/audio.rs | new: crates/plugins/core/settings/src/logic/audio.rs |
| client | src/blit.wgsl | new: crates/plugins/runtime/renderer/window/src/blit.wgsl |
| client | src/credits.rs | new: crates/plugins/runtime/audio/src/logic/credits.rs |
| client | src/display.rs | new: crates/plugins/runtime/renderer/window/src/display.rs |
| client | src/gpu.rs | new: crates/plugins/runtime/renderer/window/src/window_gpu.rs |
| client | src/lib.rs | new: crates/apps/client (module root or manifest, written new) |
| client | src/main.rs | new: crates/apps/client (module root or manifest, written new) |
| client | src/options.rs | new: crates/plugins/runtime/renderer/window/src/logic/options.rs |
| client | src/scene.rs | new: crates/plugins/runtime/renderer/shared/src/logic/frame/canvas_area.rs |
| client | src/timing.rs | new: crates/plugins/runtime/renderer/window/src/logic/timing.rs |
| client | src/view.rs | new: crates/plugins/runtime/camera/src/logic/camera.rs |
| client | src/views.rs | new: crates/plugins/runtime/renderer/window/src/renderer_choice.rs |
| client | src/world.rs | new: crates/plugins/runtime/renderer/window/src/client_world.rs |
| client | src/zoom.rs | new: crates/plugins/runtime/camera/src/logic/zoom.rs |
| climate | Cargo.toml | new: crates/plugins/simulation/climate (module root or manifest, written new) |
| climate | src/lib.rs | new: crates/plugins/simulation/climate (module root or manifest, written new) |
| content | Cargo.toml | shared (moves to libs) |
| core | Cargo.toml | shared (moves to libs) |
| data | Cargo.toml | shared (moves to libs) |
| data-appearance | Cargo.toml | shared (moves to libs) |
| data-characters | Cargo.toml | shared (moves to libs) |
| data-entity-scripts | Cargo.toml | shared (moves to libs) |
| data-items | Cargo.toml | shared (moves to libs) |
| data-maps | Cargo.toml | shared (moves to libs) |
| data-options | Cargo.toml | shared (moves to libs) |
| data-presentation | Cargo.toml | shared (moves to libs) |
| data-text | Cargo.toml | shared (moves to libs) |
| data-tiles | Cargo.toml | shared (moves to libs) |
| data-vehicles | Cargo.toml | shared (moves to libs) |
| entities | Cargo.toml | new: crates/core (module root or manifest, written new) |
| entities | examples/entities_bench/big_base.rs | dropped: benchmarks of the old store and of sharding; the new core has its own benches (crates/core/benches) and the storage spike is archived in spikes/el-store-port |
| entities | examples/entities_bench/edit_layouts.rs | dropped: benchmarks of the old store and of sharding; the new core has its own benches (crates/core/benches) and the storage spike is archived in spikes/el-store-port |
| entities | examples/entities_bench/edit_rate.rs | dropped: benchmarks of the old store and of sharding; the new core has its own benches (crates/core/benches) and the storage spike is archived in spikes/el-store-port |
| entities | examples/entities_bench.rs | dropped: benchmarks of the old store and of sharding; the new core has its own benches (crates/core/benches) and the storage spike is archived in spikes/el-store-port |
| entities | examples/shard_bench/micro.rs | dropped: benchmarks of the old store and of sharding; the new core has its own benches (crates/core/benches) and the storage spike is archived in spikes/el-store-port |
| entities | examples/shard_bench/model.rs | dropped: benchmarks of the old store and of sharding; the new core has its own benches (crates/core/benches) and the storage spike is archived in spikes/el-store-port |
| entities | examples/shard_bench/sharded.rs | dropped: benchmarks of the old store and of sharding; the new core has its own benches (crates/core/benches) and the storage spike is archived in spikes/el-store-port |
| entities | examples/shard_bench/single_world.rs | dropped: benchmarks of the old store and of sharding; the new core has its own benches (crates/core/benches) and the storage spike is archived in spikes/el-store-port |
| entities | examples/shard_bench/stats.rs | dropped: benchmarks of the old store and of sharding; the new core has its own benches (crates/core/benches) and the storage spike is archived in spikes/el-store-port |
| entities | examples/shard_bench.rs | dropped: benchmarks of the old store and of sharding; the new core has its own benches (crates/core/benches) and the storage spike is archived in spikes/el-store-port |
| entities | src/bundle.rs | dropped: the store with handles, kinds, shards, dirty sets and events is replaced by hecs::World used directly (ecs.md 24; sharding measured as not needed, 7.7) |
| entities | src/commands.rs | dropped: the store with handles, kinds, shards, dirty sets and events is replaced by hecs::World used directly (ecs.md 24; sharding measured as not needed, 7.7) |
| entities | src/directory.rs | dropped: the store with handles, kinds, shards, dirty sets and events is replaced by hecs::World used directly (ecs.md 24; sharding measured as not needed, 7.7) |
| entities | src/dirty.rs | dropped: the store with handles, kinds, shards, dirty sets and events is replaced by hecs::World used directly (ecs.md 24; sharding measured as not needed, 7.7) |
| entities | src/error.rs | dropped: the store with handles, kinds, shards, dirty sets and events is replaced by hecs::World used directly (ecs.md 24; sharding measured as not needed, 7.7) |
| entities | src/events.rs | dropped: the store with handles, kinds, shards, dirty sets and events is replaced by hecs::World used directly (ecs.md 24; sharding measured as not needed, 7.7) |
| entities | src/handle.rs | dropped: the store with handles, kinds, shards, dirty sets and events is replaced by hecs::World used directly (ecs.md 24; sharding measured as not needed, 7.7) |
| entities | src/kind.rs | dropped: the store with handles, kinds, shards, dirty sets and events is replaced by hecs::World used directly (ecs.md 24; sharding measured as not needed, 7.7) |
| entities | src/lib.rs | dropped: the store with handles, kinds, shards, dirty sets and events is replaced by hecs::World used directly (ecs.md 24; sharding measured as not needed, 7.7) |
| entities | src/shard.rs | dropped: the store with handles, kinds, shards, dirty sets and events is replaced by hecs::World used directly (ecs.md 24; sharding measured as not needed, 7.7) |
| entities | src/store.rs | dropped: the store with handles, kinds, shards, dirty sets and events is replaced by hecs::World used directly (ecs.md 24; sharding measured as not needed, 7.7) |
| entities | tests/dirty_and_events.rs | dropped: dirty marks are a bit and a revision per chunk (collect_dirty_chunks, tests in the save plugin) and events are mailboxes and handoffs (tests in core/tests/scheduler.rs and in each plugin); no dirty set or event queue exists in the core |
| entities | tests/handle_migration.rs | dropped: shards and migration between them are gone (one hecs world, 7.7); a stale id is hecs's own generation check |
| entities | tests/handles_and_commands.rs | dropped: Handle, kind, reservation and raw-form types are not in the new core (ecs.md 24); hecs::Entity carries a generation, so a stale id never reads the entity that took its slot (also tested through the Lua handles: plugins/runtime/lua/tests/handles.rs) |
| erosion | Cargo.toml | shared (moves to libs) |
| harness | Cargo.toml | dropped: an empty stub (one doc line, no code, no user) that depends on the old pz-sim and pz-lua-api, so it cannot move to libs; the headless runner and the scenario interpreters are the plugins' case runners and apps/sim-determinism; ecs.md 12.3's apps/harness is built when a harness needs it |
| harness | src/lib.rs | dropped: an empty stub (one doc line, no code, no user) that depends on the old pz-sim and pz-lua-api, so it cannot move to libs; the headless runner and the scenario interpreters are the plugins' case runners and apps/sim-determinism; ecs.md 12.3's apps/harness is built when a harness needs it |
| items | Cargo.toml | new: crates/plugins/simulation/items (module root or manifest, written new) |
| items | examples/probe/initial_amounts.rs | new: crates/plugins/simulation/items/examples/probe/initial_amounts.rs |
| items | examples/probe/items/components.rs | new: crates/plugins/simulation/items/examples/probe/items/components.rs |
| items | examples/probe/items/getters.rs | new: crates/plugins/simulation/items/examples/probe/items/getters.rs |
| items | examples/probe/items/inputs.rs | new: crates/plugins/simulation/items/examples/probe/items/inputs.rs |
| items | examples/probe/items/props.rs | new: crates/plugins/simulation/items/examples/probe/items/props.rs |
| items | examples/probe/items.rs | new: crates/plugins/simulation/items/examples/probe/items.rs |
| items | examples/probe/main.rs | new: crates/plugins/simulation/items/examples/probe/main.rs |
| items | examples/probe/moveable_weights.rs | new: crates/plugins/simulation/items/examples/probe/moveable_weights.rs |
| items | src/capacity.rs | new: crates/plugins/simulation/items/src/logic/capacity.rs |
| items | src/condition.rs | new: crates/plugins/simulation/items/src/logic/condition.rs |
| items | src/drainable.rs | new: crates/plugins/simulation/items/src/logic/drainable.rs |
| items | src/environment.rs | new: crates/plugins/simulation/items/src/logic/environment.rs |
| items | src/fluid_spawn.rs | new: crates/plugins/simulation/items/src/logic/fluid_spawn.rs |
| items | src/fluids/blend.rs | new: crates/plugins/simulation/items/src/logic/fluids/blend.rs |
| items | src/fluids/book.rs | new: crates/plugins/simulation/items/src/logic/fluids/book.rs |
| items | src/fluids/container.rs | new: crates/plugins/simulation/items/src/logic/fluids/container.rs |
| items | src/fluids/mod.rs | new: crates/plugins/simulation/items/src/logic/fluids/mod.rs |
| items | src/fluids/tests.rs | new: crates/plugins/simulation/items/src/logic/fluids/tests.rs |
| items | src/fluids/transfer.rs | new: crates/plugins/simulation/items/src/logic/fluids/transfer.rs |
| items | src/food/aging.rs | new: crates/plugins/simulation/climate/src/logic/age.rs |
| items | src/food/mod.rs | new: crates/plugins/simulation/items/src/logic/food/mod.rs |
| items | src/food/script.rs | new: crates/plugins/simulation/items/src/logic/food/script.rs |
| items | src/food/state.rs | new: crates/plugins/simulation/items/src/logic/food/state.rs |
| items | src/food/values.rs | new: crates/plugins/simulation/items/src/logic/food/values.rs |
| items | src/food/weight.rs | new: crates/plugins/simulation/items/src/logic/food/weight.rs |
| items | src/inventory/acceptor.rs | new: crates/plugins/simulation/items/src/logic/inventory/acceptor.rs |
| items | src/inventory/capacity_reads.rs | new: crates/plugins/simulation/items/src/logic/inventory/capacity_reads.rs |
| items | src/inventory/character.rs | new: crates/plugins/simulation/items/src/logic/inventory/character.rs |
| items | src/inventory/container.rs | new: crates/plugins/simulation/items/src/logic/inventory/container.rs |
| items | src/inventory/ids.rs | new: crates/plugins/simulation/items/src/logic/inventory/ids.rs |
| items | src/inventory/item.rs | new: crates/plugins/simulation/items/src/logic/inventory/item.rs |
| items | src/inventory/mod.rs | new: crates/plugins/simulation/items/src/logic/inventory/mod.rs |
| items | src/inventory/store.rs | new: crates/plugins/simulation/items/src/logic/inventory/store.rs |
| items | src/inventory/tests.rs | new: crates/plugins/simulation/items/src/logic/inventory/tests.rs |
| items | src/inventory/weight_reads.rs | new: crates/plugins/simulation/items/src/logic/inventory/weight_reads.rs |
| items | src/lib.rs | new: crates/plugins/simulation/items (module root or manifest, written new) |
| items | src/loot.rs | new: crates/plugins/simulation/items/src/logic/loot.rs |
| items | src/moveable_weight.rs | new: crates/plugins/simulation/items/src/logic/moveable_weight.rs |
| items | src/quirks.rs | new: crates/plugins/simulation/items/src/logic/quirks.rs |
| items | src/room.rs | new: crates/plugins/simulation/items/src/logic/room.rs |
| items | src/script_values.rs | new: crates/plugins/simulation/items/src/logic/script_values.rs |
| items | src/test_support.rs | new: crates/plugins/simulation/items/src/logic/test_support.rs |
| items | src/tunables.rs | new: crates/plugins/simulation/items/src/logic/tunables.rs |
| items | src/use_rules.rs | new: crates/plugins/simulation/items/src/logic/use_rules.rs |
| items | src/weapon.rs | new: crates/plugins/simulation/items/src/logic/weapon.rs |
| items | src/weights.rs | new: crates/plugins/simulation/items/src/logic/weights.rs |
| items | tests/sim_cases/calls_container.rs | new: crates/plugins/simulation/items/tests/sim_cases/calls_container.rs |
| items | tests/sim_cases/calls_fluid.rs | new: crates/plugins/simulation/items/tests/sim_cases/calls_fluid.rs |
| items | tests/sim_cases/calls_item.rs | new: crates/plugins/simulation/items/tests/sim_cases/calls_item.rs |
| items | tests/sim_cases/golden.rs | new: crates/plugins/simulation/items/tests/sim_cases/golden.rs |
| items | tests/sim_cases/main.rs | new: crates/plugins/simulation/items/tests/sim_cases/main.rs |
| items | tests/sim_cases/report.rs | new: crates/plugins/simulation/items/tests/sim_cases/report.rs |
| items | tests/sim_cases/scenario.rs | new: crates/plugins/simulation/items/tests/sim_cases/scenario.rs |
| items | tests/sim_cases/value.rs | new: crates/plugins/simulation/items/tests/sim_cases/value.rs |
| items | tests/sim_cases/world.rs | new: crates/plugins/simulation/items/tests/sim_cases/world.rs |
| light | Cargo.toml | new: crates/plugins/runtime/light (module root or manifest, written new) |
| light | src/lib.rs | new: crates/plugins/runtime/light (module root or manifest, written new) |
| lua | Cargo.toml | shared (moves to libs) |
| lua | build.rs | shared (moves to libs) |
| lua-api | Cargo.toml | new: crates/plugins/runtime/lua (module root or manifest, written new) |
| lua-api | examples/lua_api_probe.rs | new: crates/plugins/runtime/lua/examples/lua_api_probe.rs |
| lua-api | examples/lua_audio_probe.rs | new: crates/plugins/runtime/lua/examples/lua_audio_probe.rs |
| lua-api | lua/boot_loader.lua | new: crates/plugins/runtime/lua/lua/boot_loader.lua |
| lua-api | lua/copy_table.lua | new: crates/plugins/runtime/lua/lua/copy_table.lua |
| lua-api | lua/event_registry.lua | new: crates/plugins/runtime/lua/lua/event_registry.lua |
| lua-api | lua/library_shim.lua | new: crates/plugins/runtime/lua/lua/library_shim.lua |
| lua-api | lua/list_script_functions.lua | new: crates/plugins/runtime/lua/lua/list_script_functions.lua |
| lua-api | lua/table_survey.lua | new: crates/plugins/runtime/lua/lua/table_survey.lua |
| lua-api | lua/time_library.lua | new: crates/plugins/runtime/lua/lua/time_library.lua |
| lua-api | src/boot/files.rs | new: crates/plugins/runtime/lua/src/logic/boot/files.rs |
| lua-api | src/boot/mod.rs | new: crates/plugins/runtime/lua/src/logic/boot/mod.rs |
| lua-api | src/boot/report.rs | new: crates/plugins/runtime/lua/src/logic/boot/report.rs |
| lua-api | src/boot/runner.rs | new: crates/plugins/runtime/lua/src/logic/boot/runner.rs |
| lua-api | src/boot/shim_source.rs | new: crates/plugins/runtime/lua/src/logic/boot/shim_source.rs |
| lua-api | src/boot/start.rs | new: crates/plugins/runtime/lua/src/logic/boot/start.rs |
| lua-api | src/handles.rs | new: crates/plugins/runtime/lua/src/ecs/handles.rs |
| lua-api | src/host/events.rs | new: crates/plugins/runtime/lua/src/logic/host/events.rs |
| lua-api | src/host/holders.rs | new: crates/plugins/runtime/lua/src/logic/host/holders.rs |
| lua-api | src/host/lists.rs | new: crates/plugins/runtime/lua/src/logic/host/lists.rs |
| lua-api | src/host/mod.rs | new: crates/plugins/runtime/lua/src/logic/host/mod.rs |
| lua-api | src/host/tables.rs | new: crates/plugins/runtime/lua/src/logic/host/tables.rs |
| lua-api | src/install.rs | new: crates/plugins/runtime/lua/src/logic/install.rs |
| lua-api | src/lib.rs | new: crates/plugins/runtime/lua (module root or manifest, written new) |
| lua-api | src/oddities.rs | new: crates/plugins/runtime/lua/src/logic/oddities.rs |
| lua-api | src/packages.rs | new: crates/plugins/runtime/lua/src/logic/packages.rs |
| lua-api | src/probe/lines.rs | new: crates/plugins/runtime/lua/src/logic/probe/lines.rs |
| lua-api | src/probe/mod.rs | new: crates/plugins/runtime/lua/src/logic/probe/mod.rs |
| lua-api | src/probe/survey.rs | new: crates/plugins/runtime/lua/src/logic/probe/survey.rs |
| lua-api | src/sim_api/builder.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/builder.rs |
| lua-api | src/sim_api/classes/character.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/classes/character.rs |
| lua-api | src/sim_api/classes/combat.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/classes/combat.rs |
| lua-api | src/sim_api/classes/fluids.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/classes/fluids.rs |
| lua-api | src/sim_api/classes/globals.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/classes/globals.rs |
| lua-api | src/sim_api/classes/inventory.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/classes/inventory.rs |
| lua-api | src/sim_api/classes/item.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/classes/item.rs |
| lua-api | src/sim_api/classes/mod.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/classes/mod.rs |
| lua-api | src/sim_api/classes/options.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/classes/options.rs |
| lua-api | src/sim_api/classes/scene.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/classes/scene.rs |
| lua-api | src/sim_api/classes/time.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/classes/time.rs |
| lua-api | src/sim_api/enums.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/enums.rs |
| lua-api | src/sim_api/host.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/host.rs |
| lua-api | src/sim_api/mod.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/mod.rs |
| lua-api | src/sim_api/options.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/options.rs |
| lua-api | src/sim_api/resolver.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/resolver.rs |
| lua-api | src/sim_api/sound/ambient.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/sound/ambient.rs |
| lua-api | src/sim_api/sound/bank.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/sound/bank.rs |
| lua-api | src/sim_api/sound/emitter.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/sound/emitter.rs |
| lua-api | src/sim_api/sound/globals.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/sound/globals.rs |
| lua-api | src/sim_api/sound/manager.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/sound/manager.rs |
| lua-api | src/sim_api/sound/mod.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/sound/mod.rs |
| lua-api | src/sim_api/sound/scripts.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/sound/scripts.rs |
| lua-api | src/sim_api/sound/state.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/sound/state.rs |
| lua-api | src/sim_api/target.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/target.rs |
| lua-api | src/stubs.rs | new: crates/plugins/runtime/lua/src/logic/stubs.rs |
| lua-api | src/surface/mod.rs | new: crates/plugins/runtime/lua/src/logic/surface/mod.rs |
| lua-api | src/surface/text.rs | new: crates/plugins/runtime/lua/src/logic/surface/text.rs |
| lua-api | tests/boot.rs | new: crates/plugins/runtime/lua/tests/boot.rs |
| lua-api | tests/handles.rs | new: crates/plugins/runtime/lua/tests/handles.rs |
| lua-api | tests/host_api.rs | new: crates/plugins/runtime/lua/tests/host_api.rs |
| lua-api | tests/math_digits.rs | new: crates/plugins/runtime/lua/tests/math_digits.rs |
| lua-api | tests/os_time_date.rs | new: crates/plugins/runtime/lua/tests/os_time_date.rs |
| lua-api | tests/sim_api_smoke.rs | new: crates/plugins/runtime/lua/tests/sim_api_smoke.rs |
| lua-api | tests/sim_body_lua.rs | new: crates/plugins/runtime/lua/tests/sim_body_lua.rs |
| lua-api | tests/sim_combat_lua.rs | new: crates/plugins/runtime/lua/tests/sim_combat_lua.rs |
| lua-api | tests/sim_items_lua.rs | new: crates/plugins/runtime/lua/tests/sim_items_lua.rs |
| lua-api | tests/sim_lua/cases_lua.rs | new: crates/plugins/runtime/lua/tests/sim_lua/cases_lua.rs |
| lua-api | tests/sim_lua/inputs.rs | new: crates/plugins/runtime/lua/tests/sim_lua/inputs.rs |
| lua-api | tests/sim_lua/mod.rs | new: crates/plugins/runtime/lua/tests/sim_lua/mod.rs |
| lua-api | tests/sim_move_lua.rs | new: crates/plugins/runtime/lua/tests/sim_move_lua.rs |
| lua-api | tests/sim_time_lua.rs | new: crates/plugins/runtime/lua/tests/sim_time_lua.rs |
| lua-api | tests/sound_api.rs | new: crates/plugins/runtime/lua/tests/sound_api.rs |
| lua-api | tests/surface_list.rs | new: crates/plugins/runtime/lua/tests/surface_list.rs |
| lua-ports | Cargo.toml | new: crates/plugins/runtime/lua_ports (module root or manifest, written new) |
| lua-ports | src/lib.rs | new: crates/plugins/runtime/lua_ports (module root or manifest, written new) |
| nav | Cargo.toml | new: crates/plugins/simulation/nav (module root or manifest, written new) |
| nav | examples/nav_map_probe/main.rs | new: crates/plugins/simulation/nav/examples/nav_map_probe/main.rs |
| nav | examples/nav_probe/main.rs | new: crates/plugins/simulation/nav/examples/nav_probe/main.rs |
| nav | examples/nav_probe/scenario.rs | new: crates/plugins/simulation/nav/examples/nav_probe/scenario.rs |
| nav | examples/shared/case_rows.rs | new: crates/plugins/simulation/nav/examples/shared/case_rows.rs |
| nav | src/arena.rs | new: crates/plugins/simulation/nav/src/logic/arena.rs |
| nav | src/clearance.rs | new: crates/plugins/simulation/nav/src/logic/clearance.rs |
| nav | src/finder.rs | new: crates/plugins/simulation/nav/src/logic/finder.rs |
| nav | src/hull.rs | new: crates/plugins/simulation/nav/src/logic/hull.rs |
| nav | src/lib.rs | new: crates/plugins/simulation/nav (module root or manifest, written new) |
| nav | src/queue.rs | new: crates/plugins/simulation/nav/src/logic/queue.rs |
| nav | src/request.rs | new: crates/plugins/simulation/nav/src/logic/request.rs |
| nav | src/route.rs | new: crates/plugins/simulation/nav/src/logic/route.rs |
| nav | src/search.rs | new: crates/plugins/simulation/nav/src/logic/search.rs |
| nav | src/squares.rs | new: crates/plugins/simulation/nav/src/logic/squares.rs |
| nav | src/steps.rs | new: crates/plugins/simulation/nav/src/logic/steps.rs |
| nav | src/tunables.rs | new: crates/plugins/simulation/nav/src/logic/tunables.rs |
| nav | src/view.rs | new: crates/plugins/simulation/nav/src/logic/view.rs |
| nav | src/world_square.rs | new: crates/plugins/simulation/nav/src/logic/world_square.rs |
| nav | src/world_view.rs | new: crates/plugins/simulation/nav/src/logic/world_view.rs |
| nav | tests/oracle_routes.rs | new: crates/plugins/simulation/nav/tests/oracle_routes.rs |
| nav | tests/real_map.rs | new: crates/plugins/simulation/nav/tests/real_map.rs |
| nav | tests/rules.rs | new: crates/plugins/simulation/nav/tests/rules.rs |
| nav | tests/timing.rs | new: crates/plugins/simulation/nav/tests/timing.rs |
| nav | tests/world_view.rs | new: crates/plugins/simulation/nav/tests/world_view.rs |
| net | Cargo.toml | new: crates/plugins/runtime/net (module root or manifest, written new) |
| net | examples/probe/main.rs | new: crates/plugins/runtime/net/examples/probe/main.rs |
| net | examples/probe/report.rs | new: crates/plugins/runtime/net/examples/probe/report.rs |
| net | examples/pump_probe/main.rs | new: crates/plugins/runtime/net (module root or manifest, written new) |
| net | examples/stub_server/main.rs | new: crates/plugins/runtime/net/examples/stub_server/main.rs |
| net | src/clock.rs | new: crates/plugins/runtime/net/src/types/clock.rs |
| net | src/lib.rs | new: crates/plugins/runtime/net (module root or manifest, written new) |
| net | src/replay_content/loader.rs | new: crates/plugins/runtime/net/src/backend/replay_content/loader.rs |
| net | src/replay_content/mod.rs | new: crates/plugins/runtime/net/src/backend/replay_content/mod.rs |
| net | src/server/accounts.rs | new: crates/plugins/runtime/net/src/types/refusal.rs |
| net | src/server/content.rs | new: crates/plugins/runtime/net/src/types/content.rs |
| net | src/server/events.rs | new: crates/plugins/runtime/net/src/types/events.rs |
| net | src/server/mod.rs | new: crates/plugins/runtime/net (module root or manifest, written new) |
| net | src/server/options.rs | new: crates/plugins/runtime/net/src/types/options.rs |
| net | src/server/session/dispatch.rs | new: crates/plugins/runtime/net/src/logic/script/dispatch.rs |
| net | src/server/session/login.rs | new: crates/plugins/runtime/net/src/logic/script/login.rs |
| net | src/server/session/mod.rs | new: crates/plugins/runtime/net/src/logic/script/mod.rs |
| net | src/server/session/schedule.rs | new: crates/plugins/runtime/net/src/logic/schedule.rs |
| net | src/server/session/world.rs | new: crates/plugins/runtime/net/src/logic/script/world.rs |
| net | src/session/character.rs | new: crates/plugins/runtime/net/src/logic/client_session/character.rs |
| net | src/session/chunks.rs | new: crates/plugins/runtime/net/src/logic/client_session/chunks.rs |
| net | src/session/config.rs | new: crates/plugins/runtime/net/src/logic/client_session/config.rs |
| net | src/session/downloads.rs | new: crates/plugins/runtime/net/src/logic/client_session/downloads.rs |
| net | src/session/events.rs | new: crates/plugins/runtime/net/src/logic/client_session/events.rs |
| net | src/session/ids.rs | new: crates/plugins/runtime/net/src/logic/client_session/ids.rs |
| net | src/session/login.rs | new: crates/plugins/runtime/net/src/logic/client_session/login.rs |
| net | src/session/mod.rs | new: crates/plugins/runtime/net/src/logic/client_session/mod.rs |
| net | src/session/movement.rs | new: crates/plugins/runtime/net/src/logic/client_session/movement.rs |
| net | src/session/password.rs | new: crates/plugins/runtime/net/src/logic/client_session/password.rs |
| net | src/session/world.rs | new: crates/plugins/runtime/net/src/logic/client_session/world.rs |
| net | src/socket/client.rs | new: crates/plugins/runtime/net/src/backend/socket/client.rs |
| net | src/socket/mod.rs | new: crates/plugins/runtime/net/src/backend/socket/mod.rs |
| net | src/socket/server.rs | new: crates/plugins/runtime/net/src/logic/transport/server.rs |
| net | src/transport/client.rs | new: crates/plugins/runtime/net/src/logic/transport/client.rs |
| net | src/transport/connection.rs | new: crates/plugins/runtime/net/src/logic/transport/connection.rs |
| net | src/transport/delivery.rs | new: crates/plugins/runtime/net/src/logic/transport/delivery.rs |
| net | src/transport/incoming.rs | new: crates/plugins/runtime/net/src/logic/transport/incoming.rs |
| net | src/transport/mod.rs | new: crates/plugins/runtime/net/src/logic/transport/mod.rs |
| net | src/transport/ordering.rs | new: crates/plugins/runtime/net/src/logic/transport/ordering.rs |
| net | src/transport/outgoing.rs | new: crates/plugins/runtime/net/src/logic/transport/outgoing.rs |
| net | src/transport/server.rs | new: crates/plugins/runtime/net/src/logic/transport/server.rs |
| net | src/transport/settings.rs | new: crates/plugins/runtime/net/src/logic/transport/settings.rs |
| net | tests/common/link.rs | new: crates/plugins/runtime/net/tests/common/link.rs |
| net | tests/common/mod.rs | new: crates/plugins/runtime/net/tests/common/mod.rs |
| net | tests/common/synthetic.rs | new: crates/plugins/runtime/net/tests/common/synthetic.rs |
| net | tests/handshake.rs | new: crates/plugins/runtime/net/tests/handshake.rs |
| net | tests/lossy_link.rs | new: crates/plugins/runtime/net/tests/lossy_link.rs |
| net | tests/replay_session.rs | new: crates/plugins/runtime/net/tests/replay_session.rs |
| net | tests/replay_transport.rs | new: crates/plugins/runtime/net/tests/replay_transport.rs |
| net | tests/server_link.rs | new: crates/plugins/runtime/net/tests/server_link.rs |
| net | tests/server_session.rs | new: crates/plugins/runtime/net/tests/server_session.rs |
| net | tests/server_transport.rs | new: crates/plugins/runtime/net/tests/server_transport.rs |
| platform | Cargo.toml | new: crates/plugins/core/window (module root or manifest, written new) |
| platform | src/convert.rs | new: crates/plugins/core/window/src/logic/convert.rs |
| platform | src/event.rs | new: crates/plugins/core/window/src/types/event.rs |
| platform | src/keys.rs | new: crates/plugins/core/window/src/types/keys.rs |
| platform | src/lib.rs | new: crates/plugins/core/window (module root or manifest, written new) |
| platform | src/player.rs | new: crates/plugins/core/window/src/types/player.rs |
| platform | src/tick.rs | new: crates/plugins/core/window/src/logic/tick.rs |
| platform | src/window.rs | new: crates/plugins/core/window/src/ecs/components/window.rs |
| probe-kit | Cargo.toml | shared (moves to libs) |
| protocol | Cargo.toml | shared (moves to libs) |
| render-enhanced | Cargo.toml | new: crates/plugins/runtime/renderer/enhanced (module root or manifest, written new) |
| render-enhanced | src/lib.rs | new: crates/plugins/runtime/renderer/enhanced/src/lib.rs |
| render-shared | Cargo.toml | new: crates/plugins/runtime/renderer/shared (module root or manifest, written new) |
| render-shared | examples/render_settings.rs | new: crates/plugins/runtime/renderer/shared/examples/render_settings.rs |
| render-shared | src/fast_hash.rs | new: crates/plugins/runtime/renderer/shared/src/logic/fast_hash.rs |
| render-shared | src/frame/atlas.rs | new: crates/plugins/runtime/renderer/shared/src/logic/frame/atlas.rs |
| render-shared | src/frame/build.rs | new: crates/plugins/runtime/renderer/shared/src/logic/frame/build.rs |
| render-shared | src/frame/canvas_budget.rs | new: crates/plugins/runtime/renderer/shared/src/logic/frame/canvas_budget.rs |
| render-shared | src/frame/cutaway_look.rs | new: crates/plugins/runtime/renderer/shared/src/logic/frame/cutaway_look.rs |
| render-shared | src/frame/cutaway_plan.rs | new: crates/plugins/runtime/renderer/shared/src/logic/frame/cutaway_plan.rs |
| render-shared | src/frame/furniture_order.rs | new: crates/plugins/runtime/renderer/shared/src/logic/frame/furniture_order.rs |
| render-shared | src/frame/gather.rs | new: crates/plugins/runtime/renderer/shared/src/logic/frame/gather.rs |
| render-shared | src/frame/gather_tests.rs | new: crates/plugins/runtime/renderer/shared/src/logic/frame/gather_tests.rs |
| render-shared | src/frame/load_area.rs | new: crates/plugins/runtime/renderer/shared/src/logic/frame/load_area.rs |
| render-shared | src/frame/mod.rs | new: crates/plugins/runtime/renderer/shared/src/logic/frame/mod.rs |
| render-shared | src/frame/placement.rs | new: crates/plugins/runtime/renderer/shared/src/logic/frame/placement.rs |
| render-shared | src/frame/region.rs | new: crates/plugins/runtime/renderer/shared/src/logic/frame/region.rs |
| render-shared | src/frame/sampling.rs | new: crates/plugins/runtime/renderer/shared/src/logic/frame/sampling.rs |
| render-shared | src/frame/tree_depth.rs | new: crates/plugins/runtime/renderer/shared/src/logic/frame/tree_depth.rs |
| render-shared | src/gpu/block_on.rs | new: crates/plugins/runtime/renderer/shared/src/gpu/block_on.rs |
| render-shared | src/gpu/context.rs | new: crates/plugins/runtime/renderer/shared/src/gpu/context.rs |
| render-shared | src/gpu/mod.rs | new: crates/plugins/runtime/renderer/shared/src/gpu/mod.rs |
| render-shared | src/gpu/video_memory.rs | new: crates/plugins/runtime/renderer/shared/src/gpu/video_memory.rs |
| render-shared | src/lib.rs | new: crates/plugins/runtime/renderer/shared/src/lib.rs |
| render-shared | src/output.rs | new: crates/plugins/runtime/renderer/shared/src/output.rs |
| render-shared | src/projection.rs | new: crates/plugins/runtime/renderer/shared/src/logic/projection.rs |
| render-shared | src/rules.rs | new: crates/plugins/runtime/renderer/shared/src/types/rules.rs |
| render-shared | src/scene/error.rs | new: crates/plugins/runtime/renderer/shared/src/logic/scene/error.rs |
| render-shared | src/scene/facing.rs | new: crates/plugins/runtime/renderer/shared/src/logic/scene/facing.rs |
| render-shared | src/scene/file.rs | new: crates/plugins/runtime/renderer/shared/src/logic/scene/file.rs |
| render-shared | src/scene/mod.rs | new: crates/plugins/runtime/renderer/shared/src/logic/scene/mod.rs |
| render-shared | src/scene/objects.rs | new: crates/plugins/runtime/renderer/shared/src/logic/scene/objects.rs |
| render-shared | src/scene/shot.rs | new: crates/plugins/runtime/renderer/shared/src/logic/scene/shot.rs |
| render-shared | src/scene/support.rs | new: crates/plugins/runtime/renderer/shared/src/logic/scene/support.rs |
| render-shared | src/sidecar/checks.rs | new: crates/plugins/runtime/renderer/shared/src/logic/sidecar/checks.rs |
| render-shared | src/sidecar/climate.rs | new: crates/plugins/runtime/renderer/shared/src/logic/sidecar/climate.rs |
| render-shared | src/sidecar/mod.rs | new: crates/plugins/runtime/renderer/shared/src/logic/sidecar/mod.rs |
| render-shared | src/sidecar/projection_block.rs | new: crates/plugins/runtime/renderer/shared/src/logic/sidecar/projection_block.rs |
| render-shared | src/sidecar/squares.rs | new: crates/plugins/runtime/renderer/shared/src/logic/sidecar/squares.rs |
| render-shared | src/sprites/cut_masks.rs | new: crates/plugins/runtime/renderer/shared/src/logic/sprites/cut_masks.rs |
| render-shared | src/sprites/depth_source.rs | new: crates/plugins/runtime/renderer/shared/src/logic/sprites/depth_source.rs |
| render-shared | src/sprites/library.rs | new: crates/plugins/runtime/renderer/shared/src/logic/sprites/library.rs |
| render-shared | src/sprites/mod.rs | new: crates/plugins/runtime/renderer/shared/src/logic/sprites/mod.rs |
| render-shared | src/sprites/packs.rs | new: crates/plugins/runtime/assets/src/ecs/resources/texture_packs.rs |
| render-shared | src/sprites/strays.rs | new: crates/plugins/runtime/renderer/shared/src/logic/sprites/strays.rs |
| render-shared | src/stopwatch.rs | new: crates/plugins/runtime/renderer/shared/src/logic/stopwatch.rs |
| render-shared | src/switches.rs | new: crates/plugins/runtime/renderer/shared/src/logic/switches.rs |
| render-shared | src/view/description.rs | new: crates/plugins/runtime/renderer/shared/src/view/description.rs |
| render-shared | src/view/frame_maker.rs | new: crates/plugins/runtime/renderer/shared/src/view/frame_maker.rs |
| render-shared | src/view/mod.rs | new: crates/plugins/runtime/renderer/shared/src/view/mod.rs |
| render-shared | src/view/painter.rs | new: crates/plugins/runtime/renderer/shared/src/view/painter.rs |
| render-shared | src/view/target.rs | new: crates/plugins/runtime/renderer/shared/src/view/target.rs |
| render-shared | src/view/traits.rs | new: crates/plugins/runtime/renderer/shared/src/view/traits.rs |
| render-shared | src/world/contents.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/contents.rs |
| render-shared | src/world/cutaway/chunk_facts.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway/chunk_facts.rs |
| render-shared | src/world/cutaway/collapsed.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway/collapsed.rs |
| render-shared | src/world/cutaway/fences.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway/fences.rs |
| render-shared | src/world/cutaway/flags.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway/flags.rs |
| render-shared | src/world/cutaway/interior.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway/interior.rs |
| render-shared | src/world/cutaway/mask_choice.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway/mask_choice.rs |
| render-shared | src/world/cutaway/mod.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway/mod.rs |
| render-shared | src/world/cutaway/runs.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway/runs.rs |
| render-shared | src/world/cutaway/squares.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway/squares.rs |
| render-shared | src/world/cutaway_facts.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway_facts.rs |
| render-shared | src/world/cutaway_map.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/cutaway_map.rs |
| render-shared | src/world/door_skins.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/door_skins.rs |
| render-shared | src/world/door_states.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/door_states.rs |
| render-shared | src/world/lamps.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/lamps.rs |
| render-shared | src/world/levels.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/levels.rs |
| render-shared | src/world/mod.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/mod.rs |
| render-shared | src/world/neutral_lists.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/neutral_lists.rs |
| render-shared | src/world/open.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/open.rs |
| render-shared | src/world/overlays.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/overlays.rs |
| render-shared | src/world/passes.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/passes.rs |
| render-shared | src/world/player_sight.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/player_sight.rs |
| render-shared | src/world/render_world.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/render_world.rs |
| render-shared | src/world/roles.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/roles.rs |
| render-shared | src/world/sight_cache.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/sight_cache.rs |
| render-shared | src/world/square_cache.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/square_cache.rs |
| render-shared | src/world/stacking.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/stacking.rs |
| render-shared | src/world/tile_facts.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/tile_facts.rs |
| render-shared | src/world/vision.rs | new: crates/plugins/runtime/renderer/shared/src/logic/world/vision.rs |
| render-shared | tests/object_states.rs | new: crates/plugins/runtime/renderer/shared/tests/object_states.rs |
| render-shared | tests/player_sight.rs | new: crates/plugins/runtime/renderer/shared/tests/player_sight.rs |
| render-shared | tests/unloaded_area.rs | new: crates/plugins/runtime/renderer/shared/tests/unloaded_area.rs |
| render-vanilla | Cargo.toml | new: crates/plugins/runtime/renderer/vanilla (module root or manifest, written new) |
| render-vanilla | examples/offscreen/main.rs | new: crates/plugins/runtime/renderer/vanilla/examples/offscreen/main.rs |
| render-vanilla | examples/offscreen/manifest.rs | new: crates/plugins/runtime/renderer/vanilla/examples/offscreen/manifest.rs |
| render-vanilla | examples/offscreen/options.rs | new: crates/plugins/runtime/renderer/vanilla/examples/offscreen/options.rs |
| render-vanilla | examples/offscreen/pixel_probe.rs | new: crates/plugins/runtime/renderer/vanilla/examples/offscreen/pixel_probe.rs |
| render-vanilla | examples/offscreen/seam_checks.rs | new: crates/plugins/runtime/renderer/vanilla/examples/offscreen/seam_checks.rs |
| render-vanilla | examples/offscreen/shot_run.rs | new: crates/plugins/runtime/renderer/vanilla/examples/offscreen/shot_run.rs |
| render-vanilla | examples/offscreen/stock_sight.rs | new: crates/plugins/runtime/renderer/vanilla/examples/offscreen/stock_sight.rs |
| render-vanilla | src/final_pass.rs | new: crates/plugins/runtime/renderer/vanilla/src/final_pass.rs |
| render-vanilla | src/lib.rs | new: crates/plugins/runtime/renderer/vanilla/src/lib.rs |
| render-vanilla | src/renderer.rs | new: crates/plugins/runtime/renderer/vanilla/src/renderer.rs |
| render-vanilla | src/shaders/final_pass.wgsl | new: crates/plugins/runtime/renderer/vanilla/src/shaders/final_pass.wgsl |
| render-vanilla | src/shaders/tile.wgsl | new: crates/plugins/runtime/renderer/vanilla/src/shaders/tile.wgsl |
| render-vanilla | src/targets.rs | new: crates/plugins/runtime/renderer/vanilla/src/targets.rs |
| render-vanilla | src/tile_pipelines.rs | new: crates/plugins/runtime/renderer/vanilla/src/tile_pipelines.rs |
| render-vanilla | src/vertices.rs | new: crates/plugins/runtime/renderer/vanilla/src/vertices.rs |
| render-vanilla | src/view.rs | new: crates/plugins/runtime/renderer/vanilla/src/view.rs |
| render-vanilla | tests/draw_order.rs | new: crates/plugins/runtime/renderer/vanilla/tests/draw_order.rs |
| save | Cargo.toml | shared (moves to libs) |
| server | Cargo.toml | dropped: an empty shell (a main that does nothing and a doc line); the dedicated server is the sim-determinism scene plus the net plugin's ServerHost until the server app is built (ecs.md 12.4 step PB) |
| server | src/lib.rs | dropped: an empty shell (a main that does nothing and a doc line); the dedicated server is the sim-determinism scene plus the net plugin's ServerHost until the server app is built (ecs.md 12.4 step PB) |
| server | src/main.rs | dropped: an empty shell (a main that does nothing and a doc line); the dedicated server is the sim-determinism scene plus the net plugin's ServerHost until the server app is built (ecs.md 12.4 step PB) |
| settings | Cargo.toml | new: crates/plugins/core/settings (module root or manifest, written new) |
| settings | examples/settings_probe/known_switches.rs | new: crates/plugins/core/settings/examples/settings_probe/known_switches.rs |
| settings | examples/settings_probe/main.rs | new: crates/plugins/core/settings/examples/settings_probe/main.rs |
| settings | src/audio.rs | new: crates/plugins/core/settings/src/logic/audio.rs |
| settings | src/error.rs | new: crates/plugins/core/settings/src/logic/error.rs |
| settings | src/file.rs | new: crates/plugins/core/settings/src/logic/file.rs |
| settings | src/layer.rs | new: crates/plugins/core/settings/src/logic/layer.rs |
| settings | src/lib.rs | new: crates/plugins/core/settings (module root or manifest, written new) |
| settings | src/namespace.rs | new: crates/plugins/core/settings/src/logic/namespace.rs |
| settings | src/profile.rs | new: crates/plugins/core/settings/src/logic/profile.rs |
| settings | src/registry.rs | new: crates/plugins/core/settings/src/logic/registry.rs |
| settings | src/render.rs | new: crates/plugins/core/settings/src/logic/render.rs |
| settings | src/resolve.rs | new: crates/plugins/core/settings/src/logic/resolve.rs |
| settings | src/server.rs | new: crates/plugins/core/settings/src/logic/server.rs |
| settings | src/switch.rs | new: crates/plugins/core/settings/src/logic/switch.rs |
| settings | tests/built_in_profiles.rs | new: crates/plugins/core/settings/tests/built_in_profiles.rs |
| settings | tests/common/mod.rs | new: crates/plugins/core/settings/tests/common/mod.rs |
| settings | tests/known_switches.rs | new: crates/plugins/core/settings/tests/known_switches.rs |
| settings | tests/namespace_tree.rs | new: crates/plugins/core/settings/tests/namespace_tree.rs |
| settings | tests/server_split.rs | new: crates/plugins/core/settings/tests/server_split.rs |
| settings | tests/validation.rs | new: crates/plugins/core/settings/tests/validation.rs |
| sim | Cargo.toml | new: crates/plugins/core (module root or manifest, written new) |
| sim | examples/path_request.rs | dropped: a demonstration run (two askers, the stairs of a real building); the same flow is nav_map_probe and nav/tests/real_map.rs on the path service |
| sim | examples/shared/zombie_scenes.rs | new: crates/plugins/simulation/zombies/examples/shared/zombie_scenes.rs |
| sim | examples/state_trace.rs | new: crates/plugins/simulation/zombies/tests/state_hash.rs |
| sim | examples/world_doors_probe/main.rs | new: crates/plugins/simulation/nav/examples/world_doors_probe/main.rs |
| sim | examples/zombie_probe/attract.rs | new: crates/plugins/simulation/zombies/examples/zombie_probe/attract.rs |
| sim | examples/zombie_probe/busy.rs | new: crates/plugins/simulation/zombies/examples/zombie_probe/busy.rs |
| sim | examples/zombie_probe/follow.rs | new: crates/plugins/simulation/zombies/examples/zombie_probe/follow.rs |
| sim | examples/zombie_probe/main.rs | new: crates/plugins/simulation/zombies/examples/zombie_probe/main.rs |
| sim | examples/zombie_probe/react.rs | new: crates/plugins/simulation/zombies/examples/zombie_probe/react.rs |
| sim | examples/zombie_probe/sight.rs | new: crates/plugins/simulation/zombies/examples/zombie_probe/sight.rs |
| sim | examples/zombie_probe/speed.rs | new: crates/plugins/simulation/zombies/examples/zombie_probe/speed.rs |
| sim | src/character/mod.rs | new: crates/plugins/simulation/actors/src/ecs/components |
| sim | src/character/movement_update.rs | new: crates/plugins/simulation/actors/src/ecs/systems |
| sim | src/character/skills.rs | new: crates/plugins/simulation/actors/src/ecs/components/skills.rs |
| sim | src/character/update.rs | new: crates/plugins/simulation/actors/src/ecs/systems |
| sim | src/clock.rs | new: crates/plugins/simulation/climate/src/logic/clock.rs |
| sim | src/collision.rs | new: crates/plugins/simulation/nav/src/logic/collision.rs |
| sim | src/context.rs | dropped: PhaseContext is replaced by the parameters of a system (Res, ResMut, Query, Commands, handoffs; ecs.md 24) |
| sim | src/error.rs | dropped: one error enum for the whole world is replaced by an error type per plugin (PathAnswer::Failed, ComponentError, SettingsError, ClockError, WorldEditError) |
| sim | src/fluids.rs | new: crates/plugins/simulation/items/src/logic/fluid_tanks.rs |
| sim | src/hooks.rs | dropped: HookPoint is replaced by the SimStage order and the Lua plugin's two boundary steps (events are delivered at the start and the end of the tick); no per-phase AfterPhase hook has a user (ecs.md 43.3) |
| sim | src/lib.rs | new: crates/plugins/core (module root or manifest, written new) |
| sim | src/mode.rs | new: crates/plugins/core/time/src/logic/mode.rs |
| sim | src/multiplier.rs | new: crates/plugins/core/time/src/logic/multiplier.rs |
| sim | src/noise.rs | new: crates/plugins/simulation/zombies/src/ecs/resources/noise_queue.rs |
| sim | src/options.rs | new: crates/plugins/simulation/actors/src/ecs/resources/options.rs |
| sim | src/paths.rs | new: crates/plugins/simulation/nav/src/ecs/resources/path_service.rs |
| sim | src/phases.rs | new: crates/libs/stages/src/lib.rs |
| sim | src/population.rs | new: crates/plugins/simulation/zombies/src/ecs/resources/population.rs |
| sim | src/shutoff.rs | new: crates/plugins/simulation/world/src/logic/shutoff.rs |
| sim | src/tunables.rs | new: crates/plugins/simulation/actors/src/ecs/resources/tunables.rs |
| sim | src/world/characters.rs | new: crates/plugins/simulation/actors/src/ecs/calls |
| sim | src/world/combat.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/classes/combat.rs |
| sim | src/world/items.rs | new: crates/plugins/runtime/lua/src/ecs/sim_api/classes/item.rs |
| sim | src/world/movement.rs | new: crates/plugins/simulation/actors/src/ecs/calls/movement.rs |
| sim | src/world/paths.rs | new: crates/plugins/simulation/nav/src/ecs/resources/path_service.rs |
| sim | src/world/zombies.rs | new: crates/plugins/simulation/zombies/src/headless.rs |
| sim | src/world.rs | new: crates/core/src/app.rs |
| sim | src/zombie_desk.rs | new: crates/plugins/simulation/zombies/src/ecs/zombie_desk.rs |
| sim | tests/characters.rs | new: crates/plugins/simulation/actors/tests/characters_tick.rs |
| sim | tests/collision_real_world.rs | new: crates/plugins/simulation/nav/tests/collision_real_world.rs |
| sim | tests/door_states.rs | new: crates/plugins/simulation/zombies/tests/door_states.rs |
| sim | tests/movement_combat.rs | new: crates/plugins/simulation/actors/tests/characters_tick.rs |
| sim | tests/paths.rs | new: crates/plugins/simulation/nav/tests/path_requests.rs |
| sim | tests/population.rs | new: crates/plugins/simulation/zombies/tests/population_in_a_world.rs |
| sim | tests/scenario/calls_container.rs | new: crates/plugins/simulation/actors/tests/scenario/calls_container.rs |
| sim | tests/scenario/calls_fluid.rs | new: crates/plugins/simulation/actors/tests/scenario/calls_fluid.rs |
| sim | tests/scenario/calls_item.rs | new: crates/plugins/simulation/actors/tests/scenario/calls_item.rs |
| sim | tests/scenario/calls_movement.rs | new: crates/plugins/simulation/actors/tests/scenario/calls_movement.rs |
| sim | tests/scenario/calls_player.rs | new: crates/plugins/simulation/actors/tests/scenario/calls_player.rs |
| sim | tests/scenario/calls_weapon.rs | new: crates/plugins/simulation/actors/tests/scenario/calls_weapon.rs |
| sim | tests/scenario/golden.rs | new: crates/plugins/simulation/actors/tests/scenario/golden.rs |
| sim | tests/scenario/jam.rs | new: crates/plugins/simulation/actors/tests/scenario/jam.rs |
| sim | tests/scenario/mod.rs | new: crates/plugins/simulation/actors/tests/scenario/mod.rs |
| sim | tests/scenario/names.rs | new: crates/plugins/simulation/actors/tests/scenario/names.rs |
| sim | tests/scenario/parse.rs | new: crates/plugins/simulation/actors/tests/scenario/parse.rs |
| sim | tests/scenario/report.rs | new: crates/plugins/simulation/actors/tests/scenario/report.rs |
| sim | tests/scenario/run.rs | new: crates/plugins/simulation/actors/tests/scenario/run.rs |
| sim | tests/scenario/setup.rs | new: crates/plugins/simulation/actors/tests/scenario/setup.rs |
| sim | tests/scenario/value.rs | new: crates/plugins/simulation/actors/tests/scenario/value.rs |
| sim | tests/sim_body_cases.rs | new: crates/plugins/simulation/actors/tests/sim_body_cases.rs |
| sim | tests/sim_combat_cases.rs | new: crates/plugins/simulation/actors/tests/sim_combat_cases.rs |
| sim | tests/sim_items_cases.rs | new: crates/plugins/simulation/actors/tests/sim_items_cases.rs |
| sim | tests/sim_move_cases.rs | new: crates/plugins/simulation/actors/tests/sim_move_cases.rs |
| sim | tests/ticks.rs | new: crates/libs/stages/tests/tick_order.rs |
| sim | tests/world_edits.rs | new: crates/plugins/simulation/world/tests/parallel_edits.rs |
| sim | tests/zombies.rs | new: crates/plugins/simulation/zombies/tests/zombies.rs |
| vehicles | Cargo.toml | new: crates/plugins/simulation/vehicles (module root or manifest, written new) |
| vehicles | examples/vehicles_probe/crawl_offsets.rs | new: crates/plugins/simulation/vehicles/examples/vehicles_probe/crawl_offsets.rs |
| vehicles | examples/vehicles_probe/main.rs | new: crates/plugins/simulation/vehicles/examples/vehicles_probe/main.rs |
| vehicles | src/crawl.rs | new: crates/plugins/simulation/vehicles/src/logic/crawl.rs |
| vehicles | src/lib.rs | new: crates/plugins/simulation/vehicles (module root or manifest, written new) |
| vision | Cargo.toml | new: crates/plugins/simulation/vision (module root or manifest, written new) |
| vision | examples/vision_probe/listing.rs | new: crates/plugins/simulation/vision/examples/vision_probe/listing.rs |
| vision | examples/vision_probe/main.rs | new: crates/plugins/simulation/vision/examples/vision_probe/main.rs |
| vision | examples/vision_probe/tiles.rs | new: crates/plugins/simulation/vision/examples/vision_probe/tiles.rs |
| vision | src/block.rs | new: crates/plugins/simulation/vision/src/logic/block.rs |
| vision | src/client.rs | new: crates/plugins/simulation/vision/src/logic/client.rs |
| vision | src/cone.rs | new: crates/plugins/simulation/vision/src/logic/cone.rs |
| vision | src/field.rs | new: crates/plugins/simulation/vision/src/logic/field.rs |
| vision | src/lazy.rs | new: crates/plugins/simulation/vision/src/logic/lazy.rs |
| vision | src/lib.rs | new: crates/plugins/simulation/vision/src/logic/mod.rs |
| vision | src/line.rs | new: crates/plugins/simulation/vision/src/logic/line.rs |
| vision | src/memory.rs | new: crates/plugins/simulation/vision/src/logic/memory.rs |
| vision | src/objects.rs | new: crates/plugins/simulation/vision/src/logic/objects.rs |
| vision | src/server.rs | new: crates/plugins/simulation/vision/src/logic/server.rs |
| vision | src/step.rs | new: crates/plugins/simulation/vision/src/logic/step.rs |
| vision | src/tunables.rs | new: crates/plugins/simulation/vision/src/logic/tunables.rs |
| vision | src/viewer.rs | new: crates/plugins/simulation/vision/src/logic/viewer.rs |
| vision | tests/door_states.rs | new: crates/plugins/simulation/vision/tests/door_states.rs |
| vision | tests/lazy_sight.rs | new: crates/plugins/simulation/vision/tests/lazy_sight.rs |
| vision | tests/line_through_openings.rs | new: crates/plugins/simulation/vision/tests/line_through_openings.rs |
| world | Cargo.toml | new: crates/plugins/simulation/world (module root or manifest, written new) |
| world | examples/world_map_probe/extras.rs | new: crates/plugins/simulation/world/examples/world_map_probe/extras.rs |
| world | examples/world_map_probe/extras_basements.rs | new: crates/plugins/simulation/world/examples/world_map_probe/extras_basements.rs |
| world | examples/world_map_probe/extras_chunkdata.rs | new: crates/plugins/simulation/world/examples/world_map_probe/extras_chunkdata.rs |
| world | examples/world_map_probe/extras_spawn.rs | new: crates/plugins/simulation/world/examples/world_map_probe/extras_spawn.rs |
| world | examples/world_map_probe/extras_worldmap.rs | new: crates/plugins/simulation/world/examples/world_map_probe/extras_worldmap.rs |
| world | examples/world_map_probe/extras_zones.rs | new: crates/plugins/simulation/world/examples/world_map_probe/extras_zones.rs |
| world | examples/world_map_probe/main.rs | new: crates/plugins/simulation/world/examples/world_map_probe/main.rs |
| world | examples/world_map_probe/map_basements.rs | new: crates/plugins/simulation/world/examples/world_map_probe/map_basements.rs |
| world | examples/world_map_probe/map_extras.rs | new: crates/plugins/simulation/world/examples/world_map_probe/map_extras.rs |
| world | examples/world_map_probe/map_lines.rs | new: crates/plugins/simulation/world/examples/world_map_probe/map_lines.rs |
| world | examples/world_map_probe/map_noise.rs | new: crates/plugins/simulation/world/examples/world_map_probe/map_noise.rs |
| world | examples/world_map_probe/maps.rs | new: crates/plugins/simulation/world/examples/world_map_probe/maps.rs |
| world | examples/world_map_probe/spawn_draw.rs | new: crates/plugins/simulation/world/examples/world_map_probe/spawn_draw.rs |
| world | examples/world_probe/main.rs | new: crates/plugins/simulation/world/examples/world_probe/main.rs |
| world | src/basements/buildings/tests.rs | new: crates/plugins/simulation/world/src/logic/basements/buildings/tests.rs |
| world | src/basements/buildings.rs | new: crates/plugins/simulation/world/src/logic/basements/buildings.rs |
| world | src/basements/merge.rs | new: crates/plugins/simulation/world/src/logic/basements/merge.rs |
| world | src/basements/mod.rs | new: crates/plugins/simulation/world/src/logic/basements/mod.rs |
| world | src/basements/placement/tests.rs | new: crates/plugins/simulation/world/src/logic/basements/placement/tests.rs |
| world | src/basements/placement.rs | new: crates/plugins/simulation/world/src/logic/basements/placement.rs |
| world | src/basements/stamping.rs | new: crates/plugins/simulation/world/src/logic/basements/stamping.rs |
| world | src/build/basements.rs | new: crates/plugins/simulation/world/src/logic/build/basements.rs |
| world | src/build/builder.rs | new: crates/plugins/simulation/world/src/logic/build/builder.rs |
| world | src/build/create.rs | new: crates/plugins/simulation/world/src/logic/build/create.rs |
| world | src/build/mod.rs | new: crates/plugins/simulation/world/src/logic/build/mod.rs |
| world | src/build/overlay.rs | new: crates/plugins/simulation/world/src/logic/build/overlay.rs |
| world | src/edit/changes.rs | new: crates/plugins/simulation/world/src/logic/edit/changes.rs |
| world | src/edit/commands.rs | new: crates/plugins/simulation/world/src/logic/edit/commands.rs |
| world | src/edit/editable.rs | new: crates/plugins/simulation/world/src/logic/edit/editable.rs |
| world | src/edit/editor.rs | new: crates/plugins/simulation/world/src/logic/edit/editor.rs |
| world | src/edit/entity.rs | new: crates/plugins/simulation/world/src/ecs/components/current_state.rs |
| world | src/edit/error.rs | new: crates/plugins/simulation/world/src/logic/edit/error.rs |
| world | src/edit/mod.rs | new: crates/plugins/simulation/world/src/logic/edit/mod.rs |
| world | src/edit/state_tests.rs | new: crates/plugins/simulation/world/src/logic/edit/state_tests.rs |
| world | src/edit/tests.rs | new: crates/plugins/simulation/world/src/logic/edit/tests.rs |
| world | src/erosion.rs | new: crates/plugins/simulation/world/src/logic/erosion.rs |
| world | src/fake.rs | new: crates/plugins/simulation/world/src/logic/fake.rs |
| world | src/intensity_noise.rs | new: crates/plugins/simulation/world/src/logic/intensity_noise.rs |
| world | src/lib.rs | new: crates/plugins/simulation/world/src/lib.rs |
| world | src/map.rs | new: crates/plugins/simulation/world/src/logic/map.rs |
| world | src/object_state/barricade.rs | new: crates/plugins/simulation/world/src/logic/object_state/barricade.rs |
| world | src/object_state/change.rs | new: crates/plugins/simulation/world/src/logic/object_state/change.rs |
| world | src/object_state/door.rs | new: crates/plugins/simulation/world/src/logic/object_state/door.rs |
| world | src/object_state/initial.rs | new: crates/plugins/simulation/world/src/logic/object_state/initial.rs |
| world | src/object_state/mod.rs | new: crates/plugins/simulation/world/src/logic/object_state/mod.rs |
| world | src/object_state/window.rs | new: crates/plugins/simulation/world/src/logic/object_state/window.rs |
| world | src/objects/chunk.rs | new: crates/plugins/simulation/world/src/logic/objects/chunk.rs |
| world | src/objects/kinds.rs | new: crates/plugins/simulation/world/src/logic/objects/kinds.rs |
| world | src/objects/mod.rs | new: crates/plugins/simulation/world/src/logic/objects/mod.rs |
| world | src/objects/sprites.rs | new: crates/plugins/simulation/world/src/logic/objects/sprites.rs |
| world | src/objects/square.rs | new: crates/plugins/simulation/world/src/logic/objects/square.rs |
| world | src/objects/tests.rs | new: crates/plugins/simulation/world/src/logic/objects/tests.rs |
| world | src/rooms/index.rs | new: crates/plugins/simulation/world/src/logic/rooms/index.rs |
| world | src/rooms/mod.rs | new: crates/plugins/simulation/world/src/logic/rooms/mod.rs |
| world | src/spawn_draw.rs | new: crates/plugins/simulation/world/src/logic/spawn_draw.rs |
| world | src/terrain/arena.rs | new: crates/plugins/simulation/world/src/logic/terrain/arena.rs |
| world | src/terrain/chunk.rs | new: crates/plugins/simulation/world/src/logic/terrain/chunk.rs |
| world | src/terrain/edit.rs | new: crates/plugins/simulation/world/src/logic/terrain/edit.rs |
| world | src/terrain/element.rs | new: crates/plugins/simulation/world/src/logic/terrain/element.rs |
| world | src/terrain/exterior.rs | new: crates/plugins/simulation/world/src/logic/terrain/exterior.rs |
| world | src/terrain/flags.rs | new: crates/plugins/simulation/world/src/logic/terrain/flags.rs |
| world | src/terrain/mod.rs | new: crates/plugins/simulation/world/src/logic/terrain/mod.rs |
| world | src/terrain/model_tests.rs | new: crates/plugins/simulation/world/src/logic/terrain/model_tests.rs |
| world | src/terrain/objects.rs | new: crates/plugins/simulation/world/src/logic/terrain/objects.rs |
| world | src/terrain/promotion.rs | new: crates/plugins/simulation/world/src/logic/terrain/promotion.rs |
| world | src/terrain/slab.rs | new: crates/plugins/simulation/world/src/logic/terrain/slab.rs |
| world | src/terrain/store.rs | new: crates/plugins/simulation/world/src/logic/terrain/store.rs |
| world | src/tiles/catalog.rs | new: crates/plugins/simulation/world/src/logic/tiles/catalog.rs |
| world | src/tiles/facts.rs | new: crates/plugins/simulation/world/src/logic/tiles/facts.rs |
| world | src/tiles/mod.rs | new: crates/plugins/simulation/world/src/logic/tiles/mod.rs |
| world | src/tiles/walk_facts.rs | new: crates/plugins/simulation/world/src/logic/tiles/walk_facts.rs |
| world | src/view/area.rs | new: crates/plugins/simulation/world/src/logic/view/area.rs |
| world | src/view/mod.rs | new: crates/plugins/simulation/world/src/logic/view/mod.rs |
| world | src/view/refs.rs | new: crates/plugins/simulation/world/src/logic/view/refs.rs |
| world | src/view/state.rs | new: crates/plugins/simulation/world/src/logic/view/state.rs |
| world | src/view/traits.rs | new: crates/plugins/simulation/world/src/logic/view/traits.rs |
| world | src/zombie_map.rs | new: crates/plugins/simulation/world/src/logic/zombie_map.rs |
| world | tests/basements.rs | new: crates/plugins/simulation/world/tests/basements.rs |
| world | tests/basements_dump.rs | new: crates/plugins/simulation/world/tests/basements_dump.rs |
| world | tests/common/mod.rs | new: crates/plugins/simulation/world/tests/common/mod.rs |
| world | tests/saved_chunks.rs | new: crates/plugins/simulation/world/tests/saved_chunks.rs |
| world | tests/wall_cases.rs | new: crates/plugins/simulation/world/tests/wall_cases.rs |
| world | tests/world_map.rs | new: crates/plugins/simulation/world/tests/world_map.rs |
| world | tests/world_parity.rs | new: crates/plugins/simulation/world/tests/world_parity.rs |
| zombies | Cargo.toml | new: crates/plugins/simulation/zombies (module root or manifest, written new) |
| zombies | examples/population_probe/census.rs | new: crates/plugins/simulation/zombies/examples/population_probe/census.rs |
| zombies | examples/population_probe/main.rs | new: crates/plugins/simulation/zombies/examples/population_probe/main.rs |
| zombies | examples/population_probe/replay.rs | new: crates/plugins/simulation/zombies/examples/population_probe/replay.rs |
| zombies | examples/population_probe/scenario.rs | new: crates/plugins/simulation/zombies/examples/population_probe/scenario.rs |
| zombies | src/crossing.rs | new: crates/plugins/simulation/zombies/src/logic/crossing.rs |
| zombies | src/hearing.rs | new: crates/plugins/simulation/zombies/src/logic/hearing.rs |
| zombies | src/lib.rs | new: crates/plugins/simulation/zombies (module root or manifest, written new) |
| zombies | src/mind.rs | new: crates/plugins/simulation/zombies/src/logic/mind.rs |
| zombies | src/population/amount.rs | new: crates/plugins/simulation/zombies/src/logic/population/amount.rs |
| zombies | src/population/area.rs | new: crates/plugins/simulation/zombies/src/logic/population/area.rs |
| zombies | src/population/ground.rs | new: crates/plugins/simulation/zombies/src/logic/population/ground.rs |
| zombies | src/population/indoor.rs | new: crates/plugins/simulation/zombies/src/logic/population/indoor.rs |
| zombies | src/population/look.rs | new: crates/plugins/simulation/zombies/src/logic/population/look.rs |
| zombies | src/population/mod.rs | new: crates/plugins/simulation/zombies/src/logic/population/mod.rs |
| zombies | src/population/options.rs | new: crates/plugins/simulation/zombies/src/logic/population/options.rs |
| zombies | src/population/outfits.rs | new: crates/plugins/simulation/zombies/src/logic/population/outfits.rs |
| zombies | src/population/spawn.rs | new: crates/plugins/simulation/zombies/src/logic/population/spawn.rs |
| zombies | src/population/streams.rs | new: crates/plugins/simulation/zombies/src/logic/population/streams.rs |
| zombies | src/population/system/absence.rs | new: crates/plugins/simulation/zombies/src/logic/population/system/absence.rs |
| zombies | src/population/system/arrivals.rs | new: crates/plugins/simulation/zombies/src/logic/population/system/arrivals.rs |
| zombies | src/population/system/load.rs | new: crates/plugins/simulation/zombies/src/logic/population/system/load.rs |
| zombies | src/population/system.rs | new: crates/plugins/simulation/zombies/src/logic/population/system.rs |
| zombies | src/population/tests.rs | new: crates/plugins/simulation/zombies/src/logic/population/tests.rs |
| zombies | src/population/tunables.rs | new: crates/plugins/simulation/zombies/src/logic/population/tunables.rs |
| zombies | src/reaction.rs | new: crates/plugins/simulation/zombies/src/logic/reaction.rs |
| zombies | src/route.rs | new: crates/plugins/simulation/zombies/src/logic/route.rs |
| zombies | src/sight.rs | new: crates/plugins/simulation/zombies/src/logic/sight.rs |
| zombies | src/sound.rs | new: crates/plugins/simulation/zombies/src/logic/sound.rs |
| zombies | src/stats.rs | new: crates/plugins/simulation/zombies/src/logic/stats.rs |
| zombies | src/step.rs | new: crates/plugins/simulation/zombies/src/logic/step.rs |
| zombies | src/system.rs | new: crates/plugins/simulation/zombies/src/ecs/systems (the chain of single-purpose systems of ecs.md 17.7) |
| zombies | src/tunables.rs | new: crates/plugins/simulation/zombies/src/logic/tunables.rs |
| xtask | Cargo.toml | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/allowed_new.rs | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/deps.rs | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/main.rs | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/shared.rs | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/silence.rs | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/tree.rs | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
| xtask | src/trees.rs | new: xtask (the one xtask serves both trees through --tree, edited in place; it is not moved) |
