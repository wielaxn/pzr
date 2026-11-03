//! Health, injury, drug and damage state the server sends about a player (spec P2.1 to P2.5).

use crate::error::Result;
use crate::reader::Reader;
use crate::writer::Writer;

/// Number of body parts in the health packet (spec P2.1).
pub const BODY_PART_COUNT: usize = 17;

/// Health of each body part (id 169, server to client), spec P2.1. The order is Hand_L, Hand_R, ForeArm_L,
/// ForeArm_R, UpperArm_L, UpperArm_R, Torso_Upper, Torso_Lower, Head, Neck, Groin, UpperLeg_L, UpperLeg_R,
/// LowerLeg_L, LowerLeg_R, Foot_L, Foot_R.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerHealth {
    /// Player online id.
    pub player: i16,
    /// Health per body part, 100.0 when unhurt.
    pub body_part_health: [f32; BODY_PART_COUNT],
}

impl PlayerHealth {
    /// Reads the packet.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let player = r.i16()?;
        let mut body_part_health = [0.0; BODY_PART_COUNT];
        for health in &mut body_part_health {
            *health = r.f32()?;
        }
        Ok(Self {
            player,
            body_part_health,
        })
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        w.i16(self.player);
        for &health in &self.body_part_health {
            w.f32(health);
        }
    }
}

/// Movement speeds changed by injuries (id 170, server to client), spec P2.2.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerInjuries {
    /// Player online id.
    pub player: i16,
    /// Idle speed.
    pub idle_speed: f32,
    /// Strafe speed.
    pub strafe_speed: f32,
    /// Walk injury.
    pub walk_injury: f32,
    /// Walk speed.
    pub walk_speed: f32,
    /// Run speed.
    pub run_speed: f32,
}

impl PlayerInjuries {
    /// Reads the packet.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            player: r.i16()?,
            idle_speed: r.f32()?,
            strafe_speed: r.f32()?,
            walk_injury: r.f32()?,
            walk_speed: r.f32()?,
            run_speed: r.f32()?,
        })
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        w.i16(self.player);
        w.f32(self.idle_speed);
        w.f32(self.strafe_speed);
        w.f32(self.walk_injury);
        w.f32(self.walk_speed);
        w.f32(self.run_speed);
    }
}

/// Drug and pain effects (id 171, server to client), spec P2.3.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerEffects {
    /// Player online id.
    pub player: i16,
    /// Sleeping-tablet effect.
    pub sleeping_tablet_effect: f32,
    /// Sleeping-tablet delta.
    pub sleeping_tablet_delta: f32,
    /// Pills taken.
    pub sleeping_pills_taken: i32,
    /// Beta-blocker effect.
    pub beta_effect: f32,
    /// Beta-blocker delta.
    pub beta_delta: f32,
    /// Antidepressant effect.
    pub depress_effect: f32,
    /// Antidepressant delta.
    pub depress_delta: f32,
    /// Pain effect.
    pub pain_effect: f32,
    /// Pain delta.
    pub pain_delta: f32,
}

impl PlayerEffects {
    /// Reads the packet.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            player: r.i16()?,
            sleeping_tablet_effect: r.f32()?,
            sleeping_tablet_delta: r.f32()?,
            sleeping_pills_taken: r.i32()?,
            beta_effect: r.f32()?,
            beta_delta: r.f32()?,
            depress_effect: r.f32()?,
            depress_delta: r.f32()?,
            pain_effect: r.f32()?,
            pain_delta: r.f32()?,
        })
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        w.i16(self.player);
        w.f32(self.sleeping_tablet_effect);
        w.f32(self.sleeping_tablet_delta);
        w.i32(self.sleeping_pills_taken);
        w.f32(self.beta_effect);
        w.f32(self.beta_delta);
        w.f32(self.depress_effect);
        w.f32(self.depress_delta);
        w.f32(self.pain_effect);
        w.f32(self.pain_delta);
    }
}

/// Head of the player damage packet (id 167, server to client); the body-damage save follows in the tail
/// (spec P2.4).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerDamage {
    /// Player online id.
    pub player: i16,
    /// Carry-weight limit.
    pub max_weight: i32,
    /// Corpse-sickness rate.
    pub corpse_sickness_rate: f32,
}

impl PlayerDamage {
    /// Reads the head.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            player: r.i16()?,
            max_weight: r.i32()?,
            corpse_sickness_rate: r.f32()?,
        })
    }

    /// Writes the head.
    pub fn write(&self, w: &mut Writer) {
        w.i16(self.player);
        w.i32(self.max_weight);
        w.f32(self.corpse_sickness_rate);
    }
}

/// Head of the player stats packet (id 168, server to client); the stats save follows in the tail (spec P2.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerStatsHead {
    /// Player online id.
    pub player: i16,
}

impl PlayerStatsHead {
    /// Reads the head.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self { player: r.i16()? })
    }

    /// Writes the head.
    pub fn write(&self, w: &mut Writer) {
        w.i16(self.player);
    }
}
