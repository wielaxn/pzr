//! Vehicle rules on invented scripts (spec vehicles.md; cases mirror experiment E29).

use crate::LoadedScripts;
use crate::test_support::load;
use crate::vehicle_scripts::{VehicleScript, VehicleTemplate};

fn vehicles(text: &str) -> LoadedScripts {
    load(&[("v.txt", &format!("module Base {{ {text} }}"))])
}

fn vehicle<'l>(loaded: &'l LoadedScripts, name: &str) -> Option<&'l VehicleScript> {
    loaded
        .vehicles
        .vehicles
        .iter()
        .find(|v| v.identity.name == name)
}

fn template<'l>(loaded: &'l LoadedScripts, name: &str) -> Option<&'l VehicleTemplate> {
    loaded
        .vehicles
        .templates
        .iter()
        .find(|t| t.identity.name == name)
}

fn is_listed(loaded: &LoadedScripts, name: &str) -> bool {
    vehicle(loaded, name).is_some()
}

fn area_ids(vehicle: &VehicleScript) -> Vec<&str> {
    vehicle
        .areas
        .iter()
        .filter_map(|a| a.id.as_deref())
        .collect()
}

fn part_ids(vehicle: &VehicleScript) -> Vec<&str> {
    vehicle
        .parts
        .iter()
        .filter_map(|p| p.id.as_deref())
        .collect()
}

// G3: top level entries

#[test]
fn an_entry_with_no_value_removes_the_vehicle() {
    let loaded = vehicles(
        "vehicle NoEquals { mass 5, } vehicle EmptyAfterEquals { zombieType =, } \
         vehicle DoubleEquals { mass==5, } vehicle EmptyEntry { mass = 5,, } \
         vehicle BlankEntry { mass = 5,    , } vehicle Fine { mass = 5, }",
    );
    for gone in [
        "NoEquals",
        "EmptyAfterEquals",
        "DoubleEquals",
        "EmptyEntry",
        "BlankEntry",
    ] {
        assert!(!is_listed(&loaded, gone), "{gone}");
    }
    assert!(is_listed(&loaded, "Fine"));
    assert_eq!(loaded.vehicles.problems.len(), 5);
}

#[test]
fn an_entry_is_cut_at_every_equals_and_a_blank_value_is_the_empty_text() {
    let loaded =
        vehicles("vehicle Cut { mass = 5 = 6, engineForce = 7=, zombieType = , = 5, seats = 3, }");
    let v = vehicle(&loaded, "Cut").unwrap();
    assert_eq!((v.mass, v.engine_force, v.seats), (5.0, 7.0, 3));
    assert_eq!(v.zombie_types, Some(vec![String::new()]));
}

#[test]
fn bad_numbers_integers_and_vectors_remove_the_vehicle() {
    let loaded = vehicles(
        "vehicle Number { mass = abc, } vehicle Integer { seats = 2.5, } vehicle Short { extents = 1 2, } \
         vehicle Spaced { extents = 1  2 3, } vehicle Tabbed { extents = 1\t2\t3, } \
         vehicle Gears { gearRatio3 = x, } vehicle Fine { extents = 1 2 3 4, }",
    );
    for gone in ["Number", "Integer", "Short", "Spaced", "Tabbed", "Gears"] {
        assert!(!is_listed(&loaded, gone), "{gone}");
    }
    assert_eq!(vehicle(&loaded, "Fine").unwrap().extents, [1.0, 2.0, 3.0]);
}

#[test]
fn number_forms_of_item_scripts_are_read() {
    let loaded = vehicles(
        "vehicle Forms { mass = 1.5f, engineForce = .5, steeringIncrement = 1e-2, suspensionStiffness = 0x1p3, \
         wheelFriction = 7d, rollInfluence = +3, }",
    );
    let v = vehicle(&loaded, "Forms").unwrap();
    assert_eq!(
        (
            v.mass,
            v.engine_force,
            v.steering_increment,
            v.suspension_stiffness,
            v.wheel_friction,
            v.roll_influence
        ),
        (1.5, 0.5, 0.01, 8.0, 7.0, 3.0)
    );
}

// V8: keys

#[test]
fn keys_are_case_sensitive_except_two_and_the_unread_stock_keys_do_nothing() {
    let loaded = vehicles(
        "vehicle Keys { Mass = 5, OFFROADEFFICIENCY = 2, animaltrailersize = 3, seats = 9, \
         frontEndHealth = 150, rearEndHealth = 150, brakingForce = 90, seatNumber = 4, bogus = 1, \
         frontEndDurability = 77, engineQuality = 50, engineQuality = 60, }",
    );
    let v = vehicle(&loaded, "Keys").unwrap();
    assert_eq!(
        (v.mass, v.offroad_efficiency, v.animal_trailer_size),
        (800.0, 2.0, 3.0)
    );
    assert_eq!(
        (
            v.seats,
            v.front_end_health,
            v.rear_end_health,
            v.engine_quality
        ),
        (9, 77, 100, 60)
    );
}

#[test]
fn enabled_and_debug_only_leave_a_vehicle_out_of_the_lists_whatever_their_case() {
    let loaded = vehicles(
        "vehicle Off { enabled = FALSE, } vehicle Debug { DEBUGONLY = true, } \
         vehicle Back { Enabled = false, ENABLED = true, } vehicle Plain { }",
    );
    assert!(!is_listed(&loaded, "Off") && !is_listed(&loaded, "Debug"));
    assert!(is_listed(&loaded, "Back") && is_listed(&loaded, "Plain"));
}

#[test]
fn defaults_of_a_vehicle_that_sets_nothing() {
    let loaded = vehicles("vehicle Empty { }");
    let v = vehicle(&loaded, "Empty").unwrap();
    assert_eq!(
        (v.mass, v.engine_force, v.seats, v.engine_rpm_type.as_str()),
        (800.0, 3000.0, 2, "jeep")
    );
    assert_eq!(v.forced_color, [-1.0; 3]);
    assert!(v.has_lighter && v.use_chassis_physics_collision && !v.has_siren);
    assert_eq!(
        (v.extents, v.extents_offset),
        ([0.75, 0.5, 2.0], [0.5, 0.5])
    );
    assert_eq!(v.visible_special_key_ring_chance(), 0);
}

#[test]
fn the_key_ring_chance_shows_only_with_a_key_ring_list() {
    let loaded = vehicles(
        "vehicle Both { specialKeyRing = Base.A, specialKeyRingChance = 40, } \
         vehicle ChanceOnly { specialKeyRingChance = 40, } vehicle Blank { specialKeyRing = ;, specialKeyRingChance = 40, }",
    );
    assert_eq!(
        vehicle(&loaded, "Both")
            .unwrap()
            .visible_special_key_ring_chance(),
        40
    );
    assert_eq!(
        vehicle(&loaded, "ChanceOnly")
            .unwrap()
            .visible_special_key_ring_chance(),
        0
    );
    assert_eq!(
        vehicle(&loaded, "Blank")
            .unwrap()
            .visible_special_key_ring_chance(),
        0
    );
}

#[test]
fn zombie_types_keep_empty_middle_elements() {
    let loaded = vehicles("vehicle Z { zombieType = A; B ;;C, }");
    let types = vehicle(&loaded, "Z").unwrap().zombie_types.clone().unwrap();
    assert_eq!(types, vec!["A", "B", "", "C"]);
}

#[test]
fn key_ring_items_get_their_full_names() {
    let loaded = load(&[(
        "v.txt",
        "module Base { item KeyRing_Hotdog { Type = Normal, } \
         vehicle Rings { specialKeyRing = KeyRing_Hotdog; NoSuchItem; Base.Nonexistent; ;, } } \
         module Other { item OnlyOther { Type = Normal, } vehicle R2 { specialKeyRing = OnlyOther, } }",
    )]);
    assert_eq!(
        vehicle(&loaded, "Rings").unwrap().special_key_ring,
        Some(vec![
            "Base.KeyRing_Hotdog".to_owned(),
            "???.NoSuchItem".to_owned(),
            "Base.Nonexistent".to_owned()
        ])
    );
    assert_eq!(
        vehicle(&loaded, "R2").unwrap().special_key_ring,
        Some(vec!["Other.OnlyOther".to_owned()])
    );
}

// G2: the character after a closing brace

#[test]
fn the_character_after_a_nested_close_is_not_read() {
    let loaded = vehicles(
        "vehicle Comma { area A { xywh = 1 2 3 4, }, mass = 9, seats = 3, } \
         vehicle Blocks { area A { xywh = 1 1 1 1, }area B { xywh = 2 2 2 2, } mass = 9, } \
         vehicle Open { area A { xywh = 1 1 1 1, }{ xywh = 2 2 2 2, } mass = 9, } \
         vehicle Close { part P { table t { a = b, }} area A { xywh = 1 1 1 1, } mass = 9, } \
         vehicle SpaceThenComma { area A { xywh = 1 2 3 4, } , mass = 9, }",
    );
    let comma = vehicle(&loaded, "Comma").unwrap();
    assert_eq!((comma.mass, comma.seats), (800.0, 3));
    let blocks = vehicle(&loaded, "Blocks").unwrap();
    assert_eq!((area_ids(blocks), blocks.mass), (vec!["A", "B"], 9.0));
    let open = vehicle(&loaded, "Open").unwrap();
    assert_eq!((open.areas.len(), open.mass), (1, 800.0));
    let close = vehicle(&loaded, "Close").unwrap();
    assert!(close.areas.is_empty());
    assert_eq!(close.mass, 800.0);
    // A space before the comma keeps the comma an entry end, and the entry in front of it is blank: an error.
    assert!(!is_listed(&loaded, "SpaceThenComma"));
}

// R2 to R6: registration

#[test]
fn definitions_merge_without_resetting_and_one_error_removes_the_vehicle() {
    let loaded = load(&[
        (
            "a.txt",
            "module Base { vehicle V { seats = 4, model { scale = 2, } area A { xywh = 1 1 1 1, } } vehicle W { seats = 4, } }",
        ),
        (
            "b.txt",
            "module Base { vehicle V { mass = 5, area B { xywh = 1 1 1 1, } area A { xywh = 2 2 2 2, } } vehicle W { mass = bad, } }",
        ),
        ("c.txt", "module Base { vehicle W { seats = 6, } }"),
    ]);
    let v = vehicle(&loaded, "V").unwrap();
    assert_eq!((v.seats, v.mass, v.model_scale()), (4, 5.0, 2.0));
    assert_eq!(area_ids(v), vec!["A", "B"]);
    assert_eq!(v.identity.loaded_body_count(), 4);
    assert!(!is_listed(&loaded, "W"));
}

#[test]
fn a_vehicle_may_use_a_template_defined_in_a_later_file() {
    let loaded = load(&[
        ("a.txt", "module Base { vehicle V { template = Late, } }"),
        (
            "b.txt",
            "module Base { template vehicle Late { area FromLate { xywh = 1 1 1 1, } } }",
        ),
    ]);
    assert_eq!(area_ids(vehicle(&loaded, "V").unwrap()), vec!["FromLate"]);
}

#[test]
fn only_two_word_vehicle_template_headers_register_a_template() {
    let loaded = vehicles(
        "template vehicle Spaced { } template   vehicle   Many   Spaces { } \
         template vehicle Words Three { } template entity Other { } template vehicle { }",
    );
    let names: Vec<&str> = loaded
        .vehicles
        .templates
        .iter()
        .map(|t| t.identity.name.as_str())
        .collect();
    assert_eq!(names, vec!["Spaced"]);
}

#[test]
fn a_template_defined_again_is_replaced_completely_and_has_no_version() {
    let loaded = load(&[
        (
            "a.txt",
            "module Base { template vehicle T { area A { xywh = 1 1 1 1, } mass = 5, } }",
        ),
        (
            "b.txt",
            "module Base { template vehicle T { area B { xywh = 1 1 1 1, } } vehicle V { template = T, } }",
        ),
    ]);
    let t = template(&loaded, "T").unwrap();
    assert_eq!((area_ids(&t.script), t.script.mass), (vec!["B"], 800.0));
    assert_eq!(t.identity.loaded_body_count(), 0);
    assert_eq!(t.script.identity.full_name(), "Base.null");
    assert_eq!(area_ids(vehicle(&loaded, "V").unwrap()), vec!["B"]);
}

#[test]
fn the_name_loses_every_vehicle_word_and_spaces_stay() {
    let loaded = vehicles("vehicle Zz vehicle Spaced { }");
    assert!(is_listed(&loaded, "Zz  Spaced"));
}

// V19 to V21: templates

const TEMPLATES: &str = "template vehicle Full { \
    mass = 111, seats = 7, model { scale = 3, } skin { texture = TplSkin, } \
    area AreaA { xywh = 1 1 1 1, } area AreaB { xywh = 2 2 2 2, } \
    wheel WheelA { offset = 1 1 1, } part PartA { category = tpl, } part PartB { category = tpl, } \
    passenger Seat { area = SeatArea, position outside { area = OutArea, offset = 1 2 3, } } \
    physics box { extents = 1 1 1, } useChassisPhysicsCollision = false, } ";

#[test]
fn a_whole_template_copies_pieces_but_not_numbers_models_or_skins() {
    let loaded = vehicles(&format!("{TEMPLATES} vehicle V {{ template = Full, }}"));
    let v = vehicle(&loaded, "V").unwrap();
    assert_eq!(
        (area_ids(v), part_ids(v)),
        (vec!["AreaA", "AreaB"], vec!["PartA", "PartB"])
    );
    assert_eq!(
        (v.wheels.len(), v.physics_shapes.len(), v.passengers.len()),
        (1, 1, 1)
    );
    assert_eq!(
        (v.mass, v.seats, v.models.len(), v.skins.len()),
        (800.0, 2, 0, 0)
    );
    assert!(!v.use_chassis_physics_collision);
}

#[test]
fn a_copied_passenger_loses_the_area_of_its_positions() {
    let loaded = vehicles(&format!(
        "{TEMPLATES} vehicle V {{ template = Full, }} vehicle P {{ template = Full/passenger/Seat, }}"
    ));
    for name in ["V", "P"] {
        let seat = &vehicle(&loaded, name).unwrap().passengers[0];
        assert_eq!(seat.area.as_deref(), Some("SeatArea"));
        assert_eq!(seat.positions[0].area, None);
        assert_eq!(seat.positions[0].offset, [1.0, 2.0, 3.0]);
    }
}

#[test]
fn a_copied_element_replaces_the_same_id_in_place_and_new_ones_are_appended() {
    let loaded = vehicles(&format!(
        "{TEMPLATES} vehicle V {{ area First {{ xywh = 9 9 9 9, }} area AreaA {{ xywh = 8 8 8 8, }} area Last {{ xywh = 7 7 7 7, }} \
         template = Full, }} vehicle One {{ area AreaB {{ xywh = 9 9 9 9, }} area Z {{ xywh = 1 1 1 1, }} template = Full / area / AreaB, }}"
    ));
    let v = vehicle(&loaded, "V").unwrap();
    assert_eq!(area_ids(v), vec!["First", "AreaA", "Last", "AreaB"]);
    assert_eq!(v.areas[1].x, 1.0);
    let one = vehicle(&loaded, "One").unwrap();
    assert_eq!(area_ids(one), vec!["AreaB", "Z"]);
    assert_eq!(one.areas[0].x, 2.0);
}

#[test]
fn copying_physics_shapes_replaces_the_list_and_takes_the_collision_setting() {
    let loaded = vehicles(&format!(
        "{TEMPLATES} vehicle V {{ physics box {{ extents = 5 5 5, }} physics box {{ extents = 6 6 6, }} template = Full/physics/any, }}"
    ));
    let v = vehicle(&loaded, "V").unwrap();
    assert_eq!(v.physics_shapes.len(), 1);
    assert_eq!(v.physics_shapes[0].extents, [1.0, 1.0, 1.0]);
    assert!(!v.use_chassis_physics_collision);
}

#[test]
fn copy_errors_are_ignored_and_the_vehicle_still_loads() {
    let loaded = vehicles(&format!(
        "{TEMPLATES} vehicle V {{ template = Nothing, template = Full/area, template = Full/bogus/x, \
         template = Full/area/Missing, template = Full//x, template = Full/area/AreaA/extra, \
         template = Full/part/PartA, seats = 3, }}"
    ));
    let v = vehicle(&loaded, "V").unwrap();
    assert_eq!((part_ids(v), v.areas.len(), v.seats), (vec!["PartA"], 0, 3));
}

#[test]
fn a_template_with_a_bad_value_gives_what_was_read_before_it_when_copied() {
    let loaded = vehicles(
        "template vehicle Bad { area Before { xywh = 1 1 1 1, } mass = bad, area After { xywh = 2 2 2 2, } } \
         vehicle Copy { template = Bad, area Own { xywh = 3 3 3 3, } } vehicle Paste { template! = Bad, }",
    );
    assert_eq!(
        area_ids(vehicle(&loaded, "Copy").unwrap()),
        vec!["Before", "Own"]
    );
    assert!(!is_listed(&loaded, "Paste"));
}

#[test]
fn a_pasted_template_acts_in_the_place_it_is_written() {
    let loaded = vehicles(
        "template vehicle Tpl { mass = 111, area FromTpl { xywh = 1 1 1 1, } } \
         vehicle Early { mass = 5, template! = Tpl, seats = 3, } vehicle Late { template! = Tpl, mass = 5, } \
         vehicle Unknown { template! = Nothing, seats = 4, }",
    );
    let early = vehicle(&loaded, "Early").unwrap();
    assert_eq!(
        (early.mass, early.seats, area_ids(early)),
        (111.0, 3, vec!["FromTpl"])
    );
    assert_eq!(vehicle(&loaded, "Late").unwrap().mass, 5.0);
    assert_eq!(vehicle(&loaded, "Unknown").unwrap().seats, 4);
}

#[test]
fn a_template_that_pastes_itself_removes_the_vehicle_and_copies_do_not_loop() {
    let loaded = vehicles(
        "template vehicle Loop { template! = Loop, } template vehicle Nest { template = Inner, } \
         template vehicle Inner { area InnerArea { xywh = 1 1 1 1, } } template vehicle Itself { template = Itself, area Own { xywh = 1 1 1 1, } } \
         vehicle Pasting { template! = Loop, } vehicle Copying { template = Nest, template = Itself, }",
    );
    assert!(!is_listed(&loaded, "Pasting"));
    assert_eq!(
        area_ids(vehicle(&loaded, "Copying").unwrap()),
        vec!["InnerArea", "Own"]
    );
}

// V9, V10: finishing

#[test]
fn the_scale_of_the_first_model_multiplies_the_sizes_but_not_the_crawl_through_wheels() {
    let loaded = vehicles(
        "vehicle Scaled { model { scale = 2, offset = 1 1 1, } extents = 1 2 3, centerOfMassOffset = 0.5 0.25 0.125, \
         maxSuspensionTravelCm = 10, suspensionRestLength = 0.2, extentsOffset = 3 3, \
         attachment At { offset = 1 2 3, zoffset = 2, } area Ar { xywh = 1 2 3 4, } \
         wheel WheelLeft { offset = 1 -1 1, radius = 0.5, width = 0.3, } crawlThroughWheel Through { offset = 1 1 1, radius = 0.5, } \
         passenger Seat { position inside { offset = 1 2 3, rotate = 7 8 9, } } \
         physics box { extents = 1 2 3, offset = 1 1 1, } physics sphere { radius = 0.5, } \
         part P { model Pm { offset = 1 1 1, scale = 3, } } }",
    );
    let v = vehicle(&loaded, "Scaled").unwrap();
    assert_eq!(v.extents, [2.0, 4.0, 6.0]);
    assert_eq!(
        (v.max_suspension_travel_cm, v.suspension_rest_length),
        (20.0, 0.4)
    );
    assert_eq!(v.center_of_mass_offset, [1.0, 0.5, 0.25]);
    assert_eq!(v.extents_offset, [3.0, 3.0]);
    assert_eq!(v.models[0].offset, [2.0, 2.0, 2.0]);
    assert_eq!(
        (v.attachments[0].offset, v.attachments[0].z_offset),
        ([2.0, 4.0, 6.0], 2.0)
    );
    assert_eq!(
        [v.areas[0].x, v.areas[0].y, v.areas[0].w, v.areas[0].h],
        [2.0, 4.0, 6.0, 8.0]
    );
    assert_eq!(
        (v.wheels[0].offset, v.wheels[0].radius, v.wheels[0].width),
        ([2.0, -2.0, 2.0], 1.0, 0.3)
    );
    assert_eq!(
        (
            v.crawl_through_wheels[0].offset,
            v.crawl_through_wheels[0].radius
        ),
        ([1.0, 1.0, 1.0], 0.5)
    );
    assert_eq!(
        (
            v.passengers[0].positions[0].offset,
            v.passengers[0].positions[0].rotate
        ),
        ([2.0, 4.0, 6.0], [7.0, 8.0, 9.0])
    );
    assert_eq!(
        (v.physics_shapes[0].extents, v.physics_shapes[1].radius),
        ([2.0, 4.0, 6.0], 1.0)
    );
    assert_eq!(
        (v.parts[0].models[0].offset, v.parts[0].models[0].scale),
        ([1.0, 1.0, 1.0], 3.0)
    );
}

#[test]
fn the_shadow_comes_from_the_scaled_extents_unless_the_script_gives_it() {
    let loaded = vehicles(
        "vehicle Given { model { scale = 2, } extents = 1 2 3, shadowExtents = 4 5, shadowOffset = 6 7, } \
         vehicle Derived { model { scale = 2, } extents = 1 2 3, centerOfMassOffset = 0.5 0.25 0.125, } \
         vehicle NoModel { extents = 1 2 3, }",
    );
    let given = vehicle(&loaded, "Given").unwrap();
    assert_eq!(
        (given.shadow_extents, given.shadow_offset),
        (Some([8.0, 10.0]), Some([12.0, 14.0]))
    );
    let derived = vehicle(&loaded, "Derived").unwrap();
    assert_eq!(
        (derived.shadow_extents, derived.shadow_offset),
        (Some([2.0, 6.0]), Some([1.0, 0.25]))
    );
    assert_eq!(
        vehicle(&loaded, "NoModel").unwrap().shadow_extents,
        Some([1.0, 3.0])
    );
}

#[test]
fn a_second_model_scale_merges_through_the_model_without_an_id() {
    let loaded = load(&[
        (
            "a.txt",
            "module Base { vehicle V { model { scale = 2, } model Other { scale = 5, } extents = 1 1 1, } }",
        ),
        (
            "b.txt",
            "module Base { vehicle V { model { scale = 4, } } }",
        ),
    ]);
    let v = vehicle(&loaded, "V").unwrap();
    assert_eq!(
        (v.models.len(), v.model_scale(), v.extents),
        (2, 4.0, [4.0; 3])
    );
}

#[test]
fn crawl_offsets_match_the_oracle_for_an_invented_vehicle() {
    // Expected values: explore run 20261103T185106Z-195bcb, vehicle ZzV29Crawl.
    let loaded = vehicles(
        "vehicle Crawl { model { scale = 1, offset = 0 0 0.1, } extents = 1.2 1 5, centerOfMassOffset = 0 0 0.2, \
         wheel ZzFrontLeft { offset = 0.5 0 1.5, radius = 0.3, } wheel ZzFrontRight { offset = -0.5 0 1.5, radius = 0.3, } \
         wheel ZzRearLeft { offset = 0.5 0 -1.5, radius = 0.3, } \
         crawlThroughWheel ZzMidLeft { offset = 0.5 0 0, radius = 0.1, } crawlThroughWheel ZzMidRight { offset = -0.5 0 0, radius = 0.1, } }",
    );
    let expected: [f32; 9] = [
        0.084_905_68,
        0.311_320_72,
        0.349_056_63,
        0.405_660_4,
        0.481_132_06,
        0.537_735_8,
        0.594_339_55,
        0.650_943_4,
        0.877_358_56,
    ];
    assert_eq!(vehicle(&loaded, "Crawl").unwrap().crawl_offsets, expected);
}

#[test]
fn a_wheel_without_an_id_removes_the_vehicle_after_all_definitions_are_read() {
    let loaded = vehicles(
        "vehicle NoId { extents = 1 1 4, wheel { offset = 0 0 1, } } vehicle Fine { wheel WLeft { offset = 0 0 1, } }",
    );
    assert!(!is_listed(&loaded, "NoId") && is_listed(&loaded, "Fine"));
    assert_eq!(vehicle(&loaded, "Fine").unwrap().wheels[0].radius, 0.5);
}

#[test]
fn the_steering_clamp_falls_from_the_largest_clamp_to_the_scripts_with_speed() {
    let loaded = vehicles("vehicle Steer { steeringClamp = 0.4, maxSpeed = 20, }");
    let v = vehicle(&loaded, "Steer").unwrap();
    assert_eq!(v.steering_clamp_at(0.0), 0.9);
    assert_eq!(v.steering_clamp_at(10.0), 0.65);
    assert_eq!(v.steering_clamp_at(200.0), 0.4);
}

// Blocks

#[test]
fn model_area_attachment_and_wheel_blocks_merge_by_id() {
    let loaded = load(&[
        (
            "a.txt",
            "module Base { vehicle V { area A { xywh = 1 1 1 1, } attachment T { bone = B, canAttach = a;b, } wheel WLeft { radius = 1, } crawlThroughWheel WLeft { width = 2, } crawlThroughWheel C { } } }",
        ),
        (
            "b.txt",
            "module Base { vehicle V { area A { xywh = 2 2 2 2, } attachment T { zoffset = 3, updateconstraint = false, } } }",
        ),
    ]);
    let v = vehicle(&loaded, "V").unwrap();
    assert_eq!((v.areas.len(), v.areas[0].x), (1, 2.0));
    let attachment = &v.attachments[0];
    assert_eq!(attachment.bone.as_deref(), Some("B"));
    assert_eq!(
        attachment.can_attach,
        Some(vec!["a".to_owned(), "b".to_owned()])
    );
    assert_eq!(
        (attachment.z_offset, attachment.update_constraint),
        (3.0, false)
    );
    assert_eq!(
        (
            v.wheels.len(),
            v.wheels[0].width,
            v.crawl_through_wheels.len()
        ),
        (1, 2.0, 1)
    );
}

#[test]
fn a_part_updates_by_id_and_a_star_applies_to_the_parts_that_exist_so_far() {
    let loaded = vehicles(
        "vehicle V { part DoorLeft { category = a, } part DoorRight { category = a, } part Window { category = a, } \
         part Door* { category = glob, } part Nothing* { category = none, } part Late { } part *e* { durability = 4, } }",
    );
    let v = vehicle(&loaded, "V").unwrap();
    let categories: Vec<_> = v.parts.iter().map(|p| p.category.as_deref()).collect();
    assert_eq!(
        categories,
        vec![Some("glob"), Some("glob"), Some("a"), None]
    );
    assert_eq!(v.parts.len(), 4);
    assert_eq!(
        v.parts.iter().map(|p| p.durability).collect::<Vec<_>>(),
        vec![4.0, 0.0, 0.0, 4.0]
    );
}

#[test]
fn the_mechanic_type_is_added_to_item_types_whatever_the_order_of_the_entries() {
    let loaded = vehicles(
        "vehicle V { part Before { itemType = Base.A;Base.B, } mechanicType = 3, part After { itemType = Base.C, } \
         part Plain { itemType = Base.D, specificItem = false, } part None { } }",
    );
    let v = vehicle(&loaded, "V").unwrap();
    let types: Vec<_> = v
        .parts
        .iter()
        .map(|p| p.item_types_for(v.mechanic_type))
        .collect();
    assert_eq!(
        types,
        vec![
            Some(vec!["Base.A3".to_owned(), "Base.B3".to_owned()]),
            Some(vec!["Base.C3".to_owned()]),
            Some(vec!["Base.D".to_owned()]),
            None
        ]
    );
}

#[test]
fn containers_link_to_the_passenger_with_the_seat_id() {
    let loaded = vehicles(
        "vehicle V { passenger SeatA { } passenger SeatB { } \
         part C1 { container { capacity = 10, seat = SeatB, } } part C2 { container { seat = Nobody, } } \
         part C3 { container { capacity = 5, } } }",
    );
    let v = vehicle(&loaded, "V").unwrap();
    let seats: Vec<_> = v
        .parts
        .iter()
        .map(|p| p.container.as_ref().map(|c| c.seat_index))
        .collect();
    assert_eq!(seats, vec![Some(1), Some(-1), Some(-1)]);
    assert!(v.is_seat(&v.parts[0]) && !v.is_seat(&v.parts[1]));
}

#[test]
fn parents_children_and_wheel_indexes_come_from_the_ids() {
    let loaded = vehicles(
        "vehicle V { wheel FrontLeft { } wheel FrontRight { } part Base { } part Child1 { parent = Base, } \
         part Child2 { parent = Base, } part Orphan { parent = Missing, } part Tire { wheel = FrontRight, } part NoWheel { wheel = Nope, } }",
    );
    let v = vehicle(&loaded, "V").unwrap();
    assert_eq!(v.child_count(&v.parts[0]), 2);
    assert_eq!(
        v.parent_of(&v.parts[1]).and_then(|p| p.id.as_deref()),
        Some("Base")
    );
    assert!(v.parent_of(&v.parts[3]).is_none());
    assert_eq!(v.wheel_index("FrontRight"), 1);
    assert_eq!(v.wheel_index("Nope"), -1);
}

#[test]
fn physics_shapes_follow_the_drop_and_limit_rules() {
    let boxes: String = (1..=12)
        .map(|n| format!("physics box {{ extents = {n} 1 1, }} "))
        .collect();
    let loaded = vehicles(&format!(
        "vehicle Limit {{ physics box {{ extents = 0 1 1, }} physics BOX {{ extents = 1 1 1, }} physics cylinder {{ }} \
         physics sphere {{ radius = 0, }} physics mesh {{ }} physics mesh {{ physicsShapeScript = Base.S, extents = 0 5 5, }} \
         physics box {{ scale = 2, }} {boxes} }}"
    ));
    let v = vehicle(&loaded, "Limit").unwrap();
    assert_eq!(v.physics_shapes.len(), 10);
    assert_eq!(v.physics_shapes[0].shape_script.as_deref(), Some("Base.S"));
    assert_eq!(v.physics_shapes[0].extents, [1.0, 1.0, 1.0]);
    assert_eq!(v.physics_shapes[1].extents, [2.0, 2.0, 2.0]);
}

#[test]
fn skins_without_a_texture_are_dropped() {
    let loaded = vehicles(
        "vehicle V { skin { } skin { texture = , } skin { textureRust = R, } skin { texture = One, } skin { texture = Two, } }",
    );
    assert_eq!(vehicle(&loaded, "V").unwrap().skins, vec!["One", "Two"]);
}

#[test]
fn a_lightbar_with_an_entry_adds_a_part_unless_there_is_one() {
    let loaded = vehicles(
        "vehicle Bar { lightbar { soundSiren = S, } } vehicle Empty { lightbar { } } \
         vehicle Existing { part lightbar { category = own, } lightbar { leftCol = 1;0;0, } } \
         vehicle BadColour { lightbar { leftCol = 1;0, } }",
    );
    assert_eq!(part_ids(vehicle(&loaded, "Bar").unwrap()), vec!["lightbar"]);
    assert!(!vehicle(&loaded, "Bar").unwrap().has_siren);
    assert!(vehicle(&loaded, "Empty").unwrap().parts.is_empty());
    let existing = vehicle(&loaded, "Existing").unwrap();
    assert_eq!(
        (existing.parts.len(), existing.parts[0].category.as_deref()),
        (1, Some("own"))
    );
    assert!(!is_listed(&loaded, "BadColour"));
}

// List order and malformed input

#[test]
fn vehicles_are_listed_by_module_then_hash_order_of_the_loaded_names() {
    let loaded = load(&[(
        "v.txt",
        "module Mod { vehicle a { } } module Base { vehicle q { } vehicle a { } vehicle gone { mass = bad, } } module Mod { vehicle q { } }",
    )]);
    let names: Vec<String> = loaded
        .vehicles
        .vehicles
        .iter()
        .map(|v| v.identity.full_name())
        .collect();
    assert_eq!(names, vec!["Mod.a", "Mod.q", "Base.q", "Base.a"]);
}

#[test]
fn malformed_text_never_panics() {
    let texts = [
        "vehicle",
        "vehicle { }",
        "vehicle V { { } } , = = }",
        "vehicle V { part { table { { } } } ",
        "vehicle V { area A { xywh = , }, }",
        "vehicle V { template = /, template! = , template = ///, }",
        "template vehicle { } vehicle V { template = , }",
        "vehicle V { part * { } passenger * { } part ** { } }",
        "vehicle V { part P { table t { = , a = , } lua { = , } container { soundMap = , } } }",
        "vehicle V { passenger P { position { } switchSeat { } position x { offset = 1 } } }",
        "vehicle \u{1F680} { mass = \u{1F680}, part \u{e9} { table \u{e9} { \u{e9} = \u{e9}, } } }",
        "vehicle V { }}}}} vehicle W { {{{{ ",
    ];
    for text in texts {
        let _ = vehicles(text);
        let _ = load(&[("v.txt", text)]);
    }
}
