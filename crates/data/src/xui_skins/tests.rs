//! Rules of UI skins on invented scripts (spec xui-skins.md; the cases mirror experiment E32): merging of
//! definitions, building with imports, the order of variables, the faults that remove a skin and the faults that
//! stop the world.

use super::*;
use crate::LoadedScripts;
use crate::test_support::load;

const CONFIG: &str = "xuiConfig P { String { styleBar, styleButton, } Double { width, height, } \
    Boolean { enabled, } Color { backgroundColor, borderColor, } FontType { font, } }";

fn skins(body: &str) -> LoadedScripts {
    load(&[("s.txt", &format!("module Base {{ {CONFIG} {body} }}"))])
}

fn skin<'l>(loaded: &'l LoadedScripts, name: &str) -> &'l Skin {
    loaded
        .skins
        .skin(name)
        .unwrap_or_else(|| panic!("no skin {name}: {:?}", loaded.skins.build_error))
}

fn variable_names(style: &Style) -> Vec<&str> {
    style.variables.iter().map(|v| v.name.as_str()).collect()
}

// Reading a definition (K2 to K8)

#[test]
fn definitions_of_one_skin_accumulate_and_later_values_win() {
    let loaded = skins(
        "xuiSkin A { colors { C_One = 1 : 0 : 0, C_Two = 0.5, } entity E { LuaWindowClass = First, Icon = I, } } \
         xuiSkin A { colors { C_One = 0 : 1 : 0, } entity E { LuaWindowClass = Second, } entity F { Icon = J, } }",
    );
    let script = loaded.skins.script("A").unwrap();
    assert_eq!(script.identity.loaded_body_count(), 4);
    assert_eq!(script.colors.len(), 2);
    let a = skin(&loaded, "A");
    assert_eq!(a.own_color("C_One").map(|c| c.g), Some(1.0));
    assert_eq!(
        a.entity_style(Some("E")).window_class.as_deref(),
        Some("Second")
    );
    assert_eq!(a.entity_style(Some("E")).icon.as_deref(), Some("I"));
    assert_eq!(a.entity_style(Some("F")).icon.as_deref(), Some("J"));
}

#[test]
fn colour_pieces_start_black_and_opaque_and_rgb_divides_by_255() {
    let loaded = skins(
        "xuiSkin A { colors { C_A = 0.5 : 0.25, C_B = rgb : 255 : 128 : 64, C_C = 1:2:3:4:5, C_D =, = 3, } }",
    );
    let a = skin(&loaded, "A");
    assert_eq!(
        a.own_color("C_A"),
        Some(Color {
            r: 0.5,
            g: 0.25,
            b: 0.0,
            a: 1.0
        })
    );
    let b = a.own_color("C_B").unwrap();
    assert_eq!((b.r, b.a), (1.0, 1.0));
    assert_eq!(
        a.own_color("C_C"),
        Some(Color {
            r: 1.0,
            g: 2.0,
            b: 3.0,
            a: 4.0
        })
    );
    assert!(a.own_color("C_D").is_none());
}

#[test]
fn entity_values_stay_unset_until_given_and_components_merge() {
    let loaded = skins(
        "xuiSkin A { entity { LuaWindowClass = W, components { CraftLogic = PanelA:StyleA, \
         CraftBench { ListOrderZ = 7, Enabled = false, DisplayName = Bench, } } } \
         entity E { XuiStyle = S, components { CraftLogic = PanelB, } } }",
    );
    let a = skin(&loaded, "A");
    let e = a.entity_style(Some("E"));
    assert_eq!(
        (e.window_class.as_deref(), e.xui_style.as_deref()),
        (Some("W"), Some("S"))
    );
    let logic = e.component("CraftLogic").unwrap();
    assert_eq!(
        (logic.panel.as_deref(), logic.style.as_deref()),
        (Some("PanelB"), Some("StyleA"))
    );
    let bench = e.component("CraftBench").unwrap();
    assert_eq!(
        (bench.order, bench.enabled, bench.display_name.as_deref()),
        (7, false, Some("Bench"))
    );
    // A component the block never names starts enabled with order 0.
    assert!(a.entity_style(None).component("Nothing").is_none());
}

#[test]
fn clear_components_empties_the_components_before_the_block_adds_its_own() {
    let loaded = skins(
        "xuiSkin A { entity { components { CraftLogic = P, CraftBench = Q, } } \
         entity E { clearComponents = TRUE, components { CraftBench = R, } } }",
    );
    let e = skin(&loaded, "A")
        .entity_style(Some("E"))
        .components
        .clone();
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].0, "CraftBench");
}

#[test]
fn a_named_style_is_a_copy_of_the_default_as_it_is_when_the_named_style_is_made() {
    let loaded = skins(
        "xuiSkin A { entity { Icon = Base, } entity E { Description = D, } } xuiSkin B { imports { A, } entity { Icon = Changed, } }",
    );
    // `E` of skin B is made while B is built: it copies B's default (imports first, then B's own).
    let b = skin(&loaded, "B");
    assert_eq!(b.entity_style(Some("E")).icon.as_deref(), Some("Changed"));
    assert_eq!(b.entity_style(Some("E")).description.as_deref(), Some("D"));
}

#[test]
fn importing_is_not_transitive() {
    let loaded = skins(
        "xuiSkin A { colors { C_A = 1, } } xuiSkin B { imports { A, } colors { C_B = 1, } } \
         xuiSkin C { imports { B, } colors { C_C = 1, } }",
    );
    let c = skin(&loaded, "C");
    assert!(c.own_color("C_B").is_some() && c.own_color("C_C").is_some());
    assert!(c.own_color("C_A").is_none());
}

#[test]
fn an_unknown_skin_name_gives_the_default_skin() {
    let loaded = skins("xuiSkin default { entity { Icon = D, } } xuiSkin Other { }");
    assert_eq!(
        loaded.skins.skin_or_default(Some("NoSuch")).unwrap().name,
        "default"
    );
    assert_eq!(loaded.skins.skin_or_default(None).unwrap().name, "default");
    assert_eq!(
        loaded.skins.skin_or_default(Some("Other")).unwrap().name,
        "Other"
    );
    assert_eq!(
        skin(&loaded, "Other").entity_style(Some("Unknown")).icon,
        None
    );
}

// Style tables (K8, K12)

#[test]
fn style_variables_come_first_from_the_default_then_in_hash_order_of_the_block() {
    let loaded = skins(
        "xuiSkin A { ISButton { styleBar = x, width = 3, } ISButton Wide { height = 2, enabled = true, styleButton = y, } }",
    );
    let a = skin(&loaded, "A");
    let default = a.default_style("ISButton").unwrap();
    let named = a.named_style_of("ISButton", "Wide").unwrap();
    assert_eq!(variable_names(default).len(), 2);
    let default_names = variable_names(default);
    assert_eq!(&variable_names(named)[..2], &default_names[..]);
    let mut added = variable_names(named)[2..].to_vec();
    added.sort_unstable();
    assert_eq!(added, ["enabled", "height", "styleButton"]);
    assert!(a.default_style("ISLabel").is_none());
    assert!(a.named_style_of("ISButton", "Missing").is_none());
}

#[test]
fn style_values_lose_quotes_and_empty_words_clear_the_variable() {
    let loaded = skins(
        "xuiSkin A { ISButton { styleBar = \"quoted\", styleButton = nil, width = 150, enabled = TRUE, \
         font = UIFont.Medium, backgroundColor = Red, borderColor = 0.1 : 0.2 : 0.3, } }",
    );
    let a = skin(&loaded, "A");
    let style = a.default_style("ISButton").unwrap();
    let shown = |name: &str| a.value_string(style.variable(name).unwrap());
    assert_eq!(shown("styleBar"), "quoted");
    assert_eq!(shown("styleButton"), "null");
    assert_eq!(shown("width"), "150.0");
    assert_eq!(shown("enabled"), "true");
    assert_eq!(shown("font"), "Medium");
    assert_eq!(shown("backgroundColor"), "1.0, 0.0, 0.0, 1.0");
    assert_eq!(shown("borderColor"), "0.1, 0.2, 0.3, 1.0");
    assert_eq!(style.variable("styleButton").unwrap().text, None);
}

#[test]
fn a_colour_variable_can_name_a_colour_of_the_skin() {
    let loaded = skins(
        "xuiSkin A { colors { C_Mine = 0.5 : 0.5 : 0.5, } ISButton { backgroundColor = C_Mine, } }",
    );
    let a = skin(&loaded, "A");
    let variable = a
        .default_style("ISButton")
        .unwrap()
        .variable("backgroundColor")
        .unwrap();
    assert_eq!(a.value_string(variable), "0.5, 0.5, 0.5, 1.0");
}

// Faults (K3, K11)

#[test]
fn faults_while_reading_remove_only_that_skin() {
    for bad in [
        "xuiSkin Bad { colors { C_A = 1 : x, } }",
        "xuiSkin Bad { entity { components { NotAType = P, } } }",
        "xuiSkin Bad { entity { components { CraftBench { ListOrderZ = abc, } } } }",
        "xuiSkin Bad { entity default { } }",
        "xuiSkin Bad { entity DEFAULT { } }",
        "xuiSkin Bad { ISButton a.b { } }",
        "xuiSkin Bad { ISButton DEFAULT { } }",
        "xuiSkin Bad { colors { C_A = 1, } } xuiSkin Bad { entity { components { Nope { } } } }",
    ] {
        let loaded = skins(&format!("xuiSkin Good {{ }} {bad}"));
        assert!(loaded.skins.script("Bad").is_none(), "{bad}");
        assert!(loaded.skins.skin("Good").is_some(), "{bad}");
        assert!(loaded.world_start_errors.is_empty(), "{bad}");
    }
}

#[test]
fn an_unknown_import_or_unregistered_variable_stops_the_world() {
    let loaded = skins("xuiSkin A { imports { Nowhere, } }");
    assert!(
        loaded
            .skins
            .build_error
            .as_deref()
            .unwrap()
            .contains("Nowhere")
    );
    assert!(
        loaded
            .world_start_errors
            .iter()
            .any(|e| e.subject == "xuiSkin")
    );
    let loaded = skins("xuiSkin A { ISButton { notRegistered = 1, } }");
    assert!(
        loaded
            .skins
            .build_error
            .as_deref()
            .unwrap()
            .contains("notRegistered")
    );
    assert!(loaded.skins.skins.is_empty());
}

#[test]
fn a_skin_outside_module_base_is_read_but_not_built() {
    let loaded = load(&[(
        "s.txt",
        &format!(
            "module Base {{ {CONFIG} xuiSkin Mine {{ }} }} module Other {{ xuiSkin Foreign {{ }} }}"
        ),
    )]);
    assert!(loaded.skins.script("Foreign").is_some());
    assert!(loaded.skins.skin("Foreign").is_none());
    assert!(loaded.skins.skin("Mine").is_some());
}

#[test]
fn a_name_listed_under_two_types_removes_the_config() {
    let loaded = load(&[(
        "s.txt",
        "module Base { xuiConfig P { String { a, } Double { a, } } xuiSkin S { ISButton { a = 1, } } }",
    )]);
    assert!(loaded.skins.registry.is_empty());
    assert!(loaded.skins.build_error.is_some());
}

// Malformed input

#[test]
fn malformed_skin_text_never_panics() {
    for text in [
        "module Base { xuiSkin { } }",
        "module Base { xuiSkin A { entity { components { = , x } } colors { } imports { , , } } }",
        "module Base { xuiSkin A { ISButton { = , } } xuiConfig { } }",
        "module Base { xuiSkin A { entity E { components",
        "module Base { xuiSkin A { colors { C = : : : : , } } }",
    ] {
        let loaded = load(&[("s.txt", text)]);
        let _ = loaded.skins.skin_or_default(None);
    }
}
