//! One animation node: what plays in an animation state when its conditions pass (spec `spec/render/animation-state.md` AS9, AS10).

use pz_data::text_number::parse_decimal;
use pz_data::xml::Element;

use super::action_transition::is_true;
use super::blend_entry::{BlendEntry, BoneWeight, read_blend_entry, read_bone_weight};
use super::node_condition::{NodeCondition, read_node_condition};
use super::node_event::{NodeEvent, read_node_event, sort_by_time};
use super::node_transition::{NodeTransition, read_node_transition};

/// AS9: the defaults of a field a node does not write.
const DEFAULT_PRIORITY: i32 = 5;
const DEFAULT_MAX_TORSO_TWIST: f32 = 15.0;
const DEFAULT_SPEED: f32 = 1.0;
/// AS9: a blend-out time of -1 means "use the blend-in time".
const BLEND_OUT_FROM_BLEND_IN: f32 = -1.0;
/// AC15: the bone that carries the clip's movement unless the node names another.
const DEFAULT_DEFERRED_BONE: &str = "Translation_Data";

/// How fast a node's tracks play (AS15).
#[derive(Debug, Clone, PartialEq)]
pub enum NodeSpeed {
	/// `m_SpeedScale` is a number.
	Scale(f32),
	/// `m_SpeedScale` names an animation variable whose current value is the speed.
	Variable(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct AnimNode {
	pub name: String,
	/// The clip of the primary track; empty for a node that only has a blend field or is abstract.
	pub clip: String,
	pub priority: i32,
	pub condition_priority: i32,
	pub looped: bool,
	pub blend_in: f32,
	pub blend_out: f32,
	pub speed: NodeSpeed,
	pub speed_random: (f32, f32),
	/// Other clips the node may play instead of `clip`, one picked at random each time it starts. The element form is unconfirmed: none of
	/// the 3,731 clip names of the install's animation sets, and no workshop mod installed, uses it, so the reader takes the clip name
	/// from the element's text, or from a child `m_AnimName` as the blend field's entries give it.
	pub alternate_clips: Vec<String>,
	/// A looping node starts a random fraction of this much of the clip in (`m_randomAdvanceFraction`).
	pub random_advance: f32,
	/// The variables that give the point in the blend field (`m_Scalar`, `m_Scalar2`).
	pub scalar_x: Option<String>,
	pub scalar_y: Option<String>,
	pub conditions: Vec<NodeCondition>,
	pub events: Vec<NodeEvent>,
	pub transitions: Vec<NodeTransition>,
	pub blend_entries: Vec<BlendEntry>,
	/// Triangles of the blend field as indices into `blend_entries`.
	pub blend_triangles: Vec<[usize; 3]>,
	pub bone_weights: Vec<BoneWeight>,
	pub deferred_bone: String,
	/// The axis letter of `m_deferredBoneAxis`, `Y` when the node gives none (AC15).
	pub deferred_axis: String,
	pub use_deferred_movement: bool,
	pub use_deferred_rotation: bool,
	pub deferred_rotation_scale: f32,
	pub sync_tracking: bool,
	pub early_transition_out: bool,
	pub reversed: bool,
	pub max_torso_twist: f32,
	pub is_ragdoll: bool,
}

impl AnimNode {
	/// AS10: a node with no clip and no blend field is only a template for `x_extends` and is never chosen.
	pub fn is_abstract(&self) -> bool {
		self.clip.is_empty()
			&& self.alternate_clips.is_empty()
			&& self.blend_entries.is_empty()
			&& !self.is_ragdoll
	}

	/// How long the node takes to fall when no entry of a node it gives way to names a time (animation-state AS33 a): the blend-out time of
	/// its own target-less entry, else its blend-out time when that is 0 or more, else its blend time.
	pub fn own_fall_seconds(&self) -> f32 {
		let own_entry = self.transitions.iter().rev().find(|entry| entry.target.is_empty());
		if let Some(blend_out) = own_entry.and_then(|entry| entry.blend_out) {
			return blend_out;
		}
		if self.blend_out >= 0.0 {
			self.blend_out
		} else {
			self.blend_in
		}
	}

	/// A node that plays one clip with every other field at its default (animation-state AS9): for code that builds nodes by hand.
	pub fn with_defaults(name: &str, clip: &str) -> AnimNode {
		AnimNode::read(&Element {
			tag: "animNode".to_owned(),
			children: vec![text_child("m_Name", name), text_child("m_AnimName", clip)],
			..Element::default()
		})
	}

	/// Reads a node from its resolved file root.
	pub fn read(root: &Element) -> AnimNode {
		let text = |tag: &str| root.child(tag).map(|child| child.text.trim());
		let number = |tag: &str| text(tag).and_then(parse_decimal).map(|value| value as f32);
		let flag = |tag: &str, default: bool| text(tag).map_or(default, is_true);
		let all = |tag: &'static str| children_named(root, tag);
		let blend_entries: Vec<BlendEntry> = all("m_2DBlends")
			.enumerate()
			.map(|(i, e)| read_blend_entry(e, i))
			.collect();
		let blend_triangles = all("m_2DBlendTri")
			.filter_map(|tri| read_triangle(tri, &blend_entries))
			.collect();
		let mut events: Vec<NodeEvent> = all("m_Events").map(read_node_event).collect();
		sort_by_time(&mut events);
		AnimNode {
			name: text("m_Name").unwrap_or_default().to_owned(),
			clip: text("m_AnimName").unwrap_or_default().to_owned(),
			priority: number("m_Priority").map_or(DEFAULT_PRIORITY, |value| value as i32),
			condition_priority: number("m_ConditionPriority").map_or(0, |value| value as i32),
			looped: flag("m_Looped", true),
			blend_in: number("m_BlendTime").unwrap_or(0.0),
			blend_out: number("m_BlendOutTime").unwrap_or(BLEND_OUT_FROM_BLEND_IN),
			speed: read_speed(text("m_SpeedScale")),
			speed_random: (
				number("m_SpeedScaleRandomMultiplierMin").unwrap_or(1.0),
				number("m_SpeedScaleRandomMultiplierMax").unwrap_or(1.0),
			),
			scalar_x: text("m_Scalar")
				.filter(|name| !name.is_empty())
				.map(str::to_owned),
			scalar_y: text("m_Scalar2")
				.filter(|name| !name.is_empty())
				.map(str::to_owned),
			alternate_clips: all("m_AlternateAnims")
				.map(alternate_clip_name)
				.filter(|name| !name.is_empty())
				.collect(),
			random_advance: number("m_randomAdvanceFraction").unwrap_or(0.0),
			conditions: all("m_Conditions").map(read_node_condition).collect(),
			events,
			transitions: all("m_Transitions").map(read_node_transition).collect(),
			blend_entries,
			blend_triangles,
			bone_weights: all("m_SubStateBoneWeights").map(read_bone_weight).collect(),
			deferred_bone: text("m_DeferredBoneName")
				.filter(|name| !name.is_empty())
				.unwrap_or(DEFAULT_DEFERRED_BONE)
				.to_owned(),
			deferred_axis: text("m_deferredBoneAxis")
				.filter(|axis| !axis.is_empty())
				.unwrap_or("Y")
				.to_owned(),
			use_deferred_movement: flag("m_useDeferedMovement", true),
			use_deferred_rotation: flag("m_useDeferedRotation", false),
			deferred_rotation_scale: number("m_deferredRotationScale").unwrap_or(1.0),
			sync_tracking: flag("m_SyncTrackingEnabled", true),
			early_transition_out: flag("m_EarlyTransitionOut", false),
			reversed: flag("m_AnimReverse", false),
			max_torso_twist: number("m_maxTorsoTwist").unwrap_or(DEFAULT_MAX_TORSO_TWIST),
			is_ragdoll: flag("m_isRagdoll", false),
		}
	}
}

/// The clip an `m_AlternateAnims` element names: its text, or the text of its `m_AnimName` child.
fn alternate_clip_name(element: &Element) -> String {
	let own = element.text.trim();
	if !own.is_empty() {
		return own.to_owned();
	}
	element
		.child("m_AnimName")
		.map(|child| child.text.trim().to_owned())
		.unwrap_or_default()
}

fn children_named<'a>(root: &'a Element, tag: &'static str) -> impl Iterator<Item = &'a Element> {
	root.children.iter().filter(move |child| child.tag == tag)
}

fn read_speed(text: Option<&str>) -> NodeSpeed {
	match text {
		None | Some("") => NodeSpeed::Scale(DEFAULT_SPEED),
		Some(text) => parse_decimal(text).map_or_else(
			|| NodeSpeed::Variable(text.to_owned()),
			|value| NodeSpeed::Scale(value as f32),
		),
	}
}

/// The corners of a triangle are named by reference id; a number that is no id counts as a 1-based position.
fn read_triangle(triangle: &Element, entries: &[BlendEntry]) -> Option<[usize; 3]> {
	let corner = |tag: &str| {
		let wanted: u32 = triangle.child(tag)?.text.trim().parse().ok()?;
		entries
			.iter()
			.position(|entry| entry.reference_id == wanted)
			.or_else(|| {
				(wanted as usize)
					.checked_sub(1)
					.filter(|index| *index < entries.len())
			})
	};
	Some([corner("node1")?, corner("node2")?, corner("node3")?])
}

fn text_child(tag: &str, text: &str) -> Element {
	Element {
		tag: tag.to_owned(),
		text: text.to_owned(),
		..Element::default()
	}
}
