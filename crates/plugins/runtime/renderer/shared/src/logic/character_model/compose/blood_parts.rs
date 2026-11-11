//! The 18 blood body parts and the pictures that belong to them. spec: render.models.materials.001 MM6.

/// A part of the body that dirt and blood are kept for, in the index order the composer works through them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BloodBodyPart {
	HandL,
	HandR,
	ForeArmL,
	ForeArmR,
	UpperArmL,
	UpperArmR,
	TorsoUpper,
	TorsoLower,
	Head,
	Neck,
	Groin,
	UpperLegL,
	UpperLegR,
	LowerLegL,
	LowerLegR,
	FootL,
	FootR,
	Back,
}

impl BloodBodyPart {
	pub const ALL: [BloodBodyPart; 18] = [
		BloodBodyPart::HandL,
		BloodBodyPart::HandR,
		BloodBodyPart::ForeArmL,
		BloodBodyPart::ForeArmR,
		BloodBodyPart::UpperArmL,
		BloodBodyPart::UpperArmR,
		BloodBodyPart::TorsoUpper,
		BloodBodyPart::TorsoLower,
		BloodBodyPart::Head,
		BloodBodyPart::Neck,
		BloodBodyPart::Groin,
		BloodBodyPart::UpperLegL,
		BloodBodyPart::UpperLegR,
		BloodBodyPart::LowerLegL,
		BloodBodyPart::LowerLegR,
		BloodBodyPart::FootL,
		BloodBodyPart::FootR,
		BloodBodyPart::Back,
	];

	/// The name the Lua API uses (`Hand_L`, `Torso_Upper`).
	pub fn lua_name(self) -> &'static str {
		match self {
			BloodBodyPart::HandL => "Hand_L",
			BloodBodyPart::HandR => "Hand_R",
			BloodBodyPart::ForeArmL => "ForeArm_L",
			BloodBodyPart::ForeArmR => "ForeArm_R",
			BloodBodyPart::UpperArmL => "UpperArm_L",
			BloodBodyPart::UpperArmR => "UpperArm_R",
			BloodBodyPart::TorsoUpper => "Torso_Upper",
			BloodBodyPart::TorsoLower => "Torso_Lower",
			BloodBodyPart::Head => "Head",
			BloodBodyPart::Neck => "Neck",
			BloodBodyPart::Groin => "Groin",
			BloodBodyPart::UpperLegL => "UpperLeg_L",
			BloodBodyPart::UpperLegR => "UpperLeg_R",
			BloodBodyPart::LowerLegL => "LowerLeg_L",
			BloodBodyPart::LowerLegR => "LowerLeg_R",
			BloodBodyPart::FootL => "Foot_L",
			BloodBodyPart::FootR => "Foot_R",
			BloodBodyPart::Back => "Back",
		}
	}

	/// The end of the file name of the part's mask pictures (`BloodMask<name>.png`).
	pub fn picture_name(self) -> &'static str {
		match self {
			BloodBodyPart::HandL => "HandL",
			BloodBodyPart::HandR => "HandR",
			BloodBodyPart::ForeArmL => "LArmL",
			BloodBodyPart::ForeArmR => "LArmR",
			BloodBodyPart::UpperArmL => "UArmL",
			BloodBodyPart::UpperArmR => "UArmR",
			BloodBodyPart::TorsoUpper => "Chest",
			BloodBodyPart::TorsoLower => "Stomach",
			BloodBodyPart::Head => "Head",
			BloodBodyPart::Neck => "Neck",
			BloodBodyPart::Groin => "Groin",
			BloodBodyPart::UpperLegL => "ULegL",
			BloodBodyPart::UpperLegR => "ULegR",
			BloodBodyPart::LowerLegL => "LLegL",
			BloodBodyPart::LowerLegR => "LLegR",
			BloodBodyPart::FootL => "FootL",
			BloodBodyPart::FootR => "FootR",
			BloodBodyPart::Back => "Back",
		}
	}
}
