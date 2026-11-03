//! Vehicle templates and how a vehicle takes things from them (spec vehicles.md R4, R5, V19 to V21, Y2, P4).

use std::collections::HashMap;
use std::rc::Rc;

use crate::script::{read_generic_block, trim_script};

use super::script::VehicleScript;

const PATH_SEPARATOR: char = '/';
const MAX_PATH_PIECES: usize = 3;

/// The templates a vehicle can copy from: the text of each, and the script read from it the first time it is
/// needed (V21).
#[derive(Default)]
pub struct TemplateLibrary {
    texts: HashMap<String, String>,
    scripts: HashMap<String, Rc<VehicleScript>>,
    /// Templates being read now, so a template cannot be read from inside itself.
    reading: Vec<String>,
    /// Templates being pasted with `template!` now.
    replaying: Vec<String>,
}

impl TemplateLibrary {
    /// R5: a template defined again replaces the earlier one completely.
    pub fn register(&mut self, name: &str, block_text: &str) {
        self.texts.insert(name.to_owned(), block_text.to_owned());
        self.scripts.remove(name);
    }

    /// V21: the script of a template, read once with the rules of a vehicle without the finishing step. A
    /// reading error is ignored and the part read before it is used. `None` for an unknown template, and for a
    /// template asked for while it is being read.
    pub fn script(&mut self, name: &str) -> Option<Rc<VehicleScript>> {
        if let Some(script) = self.scripts.get(name) {
            return Some(Rc::clone(script));
        }
        if self.reading.iter().any(|reading| reading == name) {
            return None;
        }
        let text = self.texts.get(name)?.clone();
        self.reading.push(name.to_owned());
        let mut script = VehicleScript::unnamed();
        if let Some(block) = read_generic_block(&text) {
            // V21: the error is logged by the game and the part read before it stays.
            let _ = script.apply_parts(&block, self);
        }
        self.reading.pop();
        let script = Rc::new(script);
        self.scripts.insert(name.to_owned(), Rc::clone(&script));
        Some(script)
    }
}

/// V19: what a `template = ...` entry asks for.
enum Request<'a> {
    /// Areas, parts, passengers, wheels and physics shapes.
    Everything,
    Area(&'a str),
    Part(&'a str),
    Passenger(&'a str),
    Wheel(&'a str),
    PhysicsShapes,
}

/// V19: the template name and what is asked of it, or `None` for a malformed request (the game logs it and
/// carries on).
fn read_request(spec: &str) -> Option<(&str, Request<'_>)> {
    if !spec.contains(PATH_SEPARATOR) {
        return Some((trim_script(spec), Request::Everything));
    }
    let pieces: Vec<&str> = split_path(spec).into_iter().map(trim_script).collect();
    if pieces.len() < 2 || pieces.len() > MAX_PATH_PIECES || pieces.iter().any(|p| p.is_empty()) {
        return None;
    }
    let (name, kind, id) = (pieces[0], pieces[1], pieces.get(2).copied());
    let request = match (kind, id) {
        ("area", Some(id)) => Request::Area(id),
        ("part", Some(id)) => Request::Part(id),
        ("passenger", Some(id)) => Request::Passenger(id),
        ("wheel", Some(id)) => Request::Wheel(id),
        ("physics", Some(_)) => Request::PhysicsShapes,
        _ => return None,
    };
    Some((name, request))
}

/// The pieces of a request cut at `/`, empty pieces at the end dropped.
fn split_path(spec: &str) -> Vec<&str> {
    let mut pieces: Vec<&str> = spec.split(PATH_SEPARATOR).collect();
    while pieces.last().is_some_and(|piece| piece.is_empty()) {
        pieces.pop();
    }
    pieces
}

/// V19: an element whose id the list already has replaces it at the same position, otherwise it is appended.
fn put_by_id<T: Clone>(list: &mut Vec<T>, element: &T, id_of: impl Fn(&T) -> Option<&str>) {
    let existing = id_of(element).and_then(|id| list.iter().position(|e| id_of(e) == Some(id)));
    match existing {
        Some(at) => list[at] = element.clone(),
        None => list.push(element.clone()),
    }
}

impl VehicleScript {
    /// V19: `template = Name[/kind/id]` copies from the template at this point of the script. Errors are
    /// ignored: an unknown template, a malformed request, an element the template does not have.
    pub(super) fn copy_from_template(&mut self, spec: &str, library: &mut TemplateLibrary) {
        let Some((name, request)) = read_request(spec) else {
            return;
        };
        let Some(template) = library.script(name) else {
            return;
        };
        match request {
            Request::Everything => self.copy_everything(&template),
            Request::Area(id) => {
                if let Some(area) = template.areas.iter().find(|a| a.id.as_deref() == Some(id)) {
                    put_by_id(&mut self.areas, area, |a| a.id.as_deref());
                }
            }
            Request::Part(id) => {
                if let Some(part) = template.parts.iter().find(|p| p.id.as_deref() == Some(id)) {
                    put_by_id(&mut self.parts, part, |p| p.id.as_deref());
                }
            }
            Request::Passenger(id) => {
                if let Some(seat) = template
                    .passengers
                    .iter()
                    .find(|p| p.id.as_deref() == Some(id))
                {
                    put_by_id(&mut self.passengers, &seat.copy_from_template(), |p| {
                        p.id.as_deref()
                    });
                }
            }
            Request::Wheel(id) => {
                if let Some(wheel) = template.wheels.iter().find(|w| w.id.as_deref() == Some(id)) {
                    put_by_id(&mut self.wheels, wheel, |w| w.id.as_deref());
                }
            }
            Request::PhysicsShapes => self.copy_physics_shapes(&template),
        }
    }

    fn copy_everything(&mut self, template: &VehicleScript) {
        for area in &template.areas {
            put_by_id(&mut self.areas, area, |a| a.id.as_deref());
        }
        for part in &template.parts {
            put_by_id(&mut self.parts, part, |p| p.id.as_deref());
        }
        for seat in &template.passengers {
            put_by_id(&mut self.passengers, &seat.copy_from_template(), |p| {
                p.id.as_deref()
            });
        }
        for wheel in &template.wheels {
            put_by_id(&mut self.wheels, wheel, |w| w.id.as_deref());
        }
        self.copy_physics_shapes(template);
    }

    /// Y2: the vehicle's whole shape list is replaced and the chassis collision setting comes from the template.
    fn copy_physics_shapes(&mut self, template: &VehicleScript) {
        self.physics_shapes = template.physics_shapes.clone();
        self.use_chassis_physics_collision = template.use_chassis_physics_collision;
    }

    /// V20: `template! = Name` runs the template's whole text as if it stood here. An unknown template is
    /// ignored; an error in the text, or a template that pastes itself, removes the vehicle.
    pub(super) fn replay_template(
        &mut self,
        name: &str,
        library: &mut TemplateLibrary,
    ) -> Result<(), String> {
        let name = trim_script(name);
        let Some(text) = library.texts.get(name).cloned() else {
            return Ok(());
        };
        if library.replaying.iter().any(|replaying| replaying == name) {
            return Err(format!("template {name} pastes itself"));
        }
        library.replaying.push(name.to_owned());
        let result = match read_generic_block(&text) {
            Some(block) => self.apply_parts(&block, library),
            None => Ok(()),
        };
        library.replaying.pop();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_name_a_template_alone_or_one_element() {
        assert!(matches!(
            read_request(" A "),
            Some(("A", Request::Everything))
        ));
        assert!(matches!(
            read_request("A / area / X"),
            Some(("A", Request::Area("X")))
        ));
        assert!(matches!(
            read_request("A/physics/anything"),
            Some(("A", Request::PhysicsShapes))
        ));
    }

    #[test]
    fn malformed_requests_are_refused() {
        for bad in [
            "A/area",
            "A/area/",
            "A//X",
            "A/bogus/X",
            "A/area/X/extra",
            "/area/X",
            "A/part/",
            "A/",
        ] {
            assert!(read_request(bad).is_none(), "{bad:?}");
        }
    }

    #[test]
    fn a_template_asked_for_while_it_is_read_is_unknown() {
        let mut library = TemplateLibrary::default();
        library.register(
            "Loop",
            "template vehicle Loop { template = Loop, area A { xywh = 1 1 1 1, } }",
        );
        let script = library.script("Loop").unwrap();
        assert_eq!(script.areas.len(), 1);
    }
}
