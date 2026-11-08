//! Canvas: the answer of a question about the cut-away plan alone.

use pz_entities::{In, Res, ResMut};

use crate::ecs::handoffs::Cutaway;
use crate::ecs::resources::output::PictureOutput;
use crate::ecs::resources::request::RenderRequest;
use crate::types::picture_request::PictureKind;
use crate::types::picture_result::PictureResult;

/// The plan the picture was made under, shared with the picture's statistics.
pub fn publish_plan(
	cutaway: In<Cutaway>,
	request: Res<RenderRequest>,
	mut output: ResMut<PictureOutput>,
) {
	if matches!(request.current().kind, PictureKind::Plan) {
		output.put(PictureResult::Plan(cutaway.value().clone()));
	}
}
