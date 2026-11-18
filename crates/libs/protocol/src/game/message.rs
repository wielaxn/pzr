//! The decoded message of each (direction, type id) pair the spec covers.

use crate::error::Result;
use crate::game::direction::Direction;
use crate::messages::animals::AnimalSync;
use crate::messages::character::{
	CreatePlayerReply, CreatePlayerRequest, LoadProfileReply, LoadProfileRequest, PlayerConnect,
	PlayerConnected,
};
use crate::messages::chat::{
	ChatCommand, ChatInit, ChatJoin, ChatLeave, ChatMessage, ChatTabId, PlayerNotFound,
	StartPrivateChat,
};
use crate::messages::climate::ClimateManager;
use crate::messages::checksum::{ChecksumReport, ChecksumVerdict};
use crate::messages::chunks::{ChunkObjectStateRequest, ChunkPiece, ChunkRequestList};
use crate::messages::combat::{PlayerHit, ZombieBitesPlayer};
use crate::messages::commands::{
	ClientCommand, GlobalObjectCommand, GlobalObjectEvent, ObjectChange, ObjectModData,
	ServerCommand,
};
use crate::messages::downloads::{DataDownload, DataRequest};
use crate::messages::iso_region::IsoRegionData;
use crate::messages::items::{
	AddItemsToContainer, EquipAnnouncement, EquipRequest, ItemTransaction,
	RemoveItemsFromContainer, RequestItemsForContainer,
};
use crate::messages::map_objects::{AddItemToMap, ChunkObjectState, SyncZone};
use crate::messages::login::{AccessDenied, Login, LoginQueueDone, LoginQueueReply};
use crate::messages::notices::{
	Kicked, MetaDataCounts, PlayerExperienceHead, PlayerTimeout, Teleport,
};
use crate::messages::player::{
	AnimalRequest, CharacterState, PlayerUpdate, RadioFrequencies, SkillLevels, ZombieControl,
	ZombieRequest,
};
use crate::messages::radio::{RadioDeviceChange, RadioRouting, RadioServerData};
use crate::messages::vehicles::{VehicleRemoved, VehicleSeat, VehicleSeatSwitch};
use crate::messages::vitals::{
	PlayerDamage, PlayerEffects, PlayerHealth, PlayerInjuries, PlayerStatsHead,
};
use crate::messages::weather::WeatherState;
use crate::messages::world::{
	AddBlood, ClockSync, ExtraInfo, FishingData, GameEntityHead, OverlaySprite, Puddles,
	RemoveItemFromSquare, Scoreboard, ServerMapCells, SpawnRegion, TileObjectSync, TimeSync,
	VehicleTowingState,
};
use crate::messages::zombies::{ZombieList, ZombieSimulation, ZombieSynchronization};
use crate::reader::Reader;
use crate::writer::Writer;

/// Client-to-server type ids that are requests with no body (login queue request, scoreboard request, iso-region
/// update request, mod data request, fishing data request, radio data request).
const BODYLESS_REQUEST_IDS: [u16; 6] = [2, 187, 194, 208, 218, 294];

/// A packet body decoded up to the fields the spec defines. Bytes after those fields are kept by
/// [`crate::game::Packet`] as its tail.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
	/// A request whose body is empty.
	BodylessRequest,
	/// Id 0, client to server.
	ChecksumReport(ChecksumReport),
	/// Id 0, server to client.
	ChecksumVerdict(ChecksumVerdict),
	/// Id 1.
	Login(Login),
	/// Id 2, server to client.
	LoginQueueReply(LoginQueueReply),
	/// Id 3, both ways.
	LoginQueueDone(LoginQueueDone),
	/// Id 4, client to server.
	LoadProfileRequest(LoadProfileRequest),
	/// Id 4, server to client.
	LoadProfileReply(LoadProfileReply),
	/// Id 5, client to server.
	CreatePlayerRequest(CreatePlayerRequest),
	/// Id 5, server to client.
	CreatePlayerReply(CreatePlayerReply),
	/// Id 6.
	PlayerConnect(PlayerConnect),
	/// Id 7.
	PlayerConnected(PlayerConnected),
	/// Ids 13 and 14, both ways.
	PlayerUpdate(PlayerUpdate),
	/// Id 39.
	ServerMapCells(ServerMapCells),
	/// Id 40.
	ChunkPiece(ChunkPiece),
	/// Id 41.
	ChunkRequestList(ChunkRequestList),
	/// Id 43, client to server.
	DataRequest(DataRequest),
	/// Id 43, server to client.
	DataDownload(DataDownload),
	/// Id 51.
	ZombieRequest(ZombieRequest),
	/// Id 55.
	ZombieControl(ZombieControl),
	/// Id 61, client to server.
	AnimalRequest(AnimalRequest),
	/// Id 75.
	VehicleTowingState(VehicleTowingState),
	/// Id 87, both ways.
	CharacterState(CharacterState),
	/// Id 94.
	AddBlood(AddBlood),
	/// Id 100, both ways.
	TimeSync(TimeSync),
	/// Id 102.
	AccessDenied(AccessDenied),
	/// Id 106.
	ClockSync(ClockSync),
	/// Id 117.
	SpawnRegion(SpawnRegion),
	/// Id 132.
	RemoveItemFromSquare(RemoveItemFromSquare),
	/// Id 144, client to server.
	GlobalObjectCommand(GlobalObjectCommand),
	/// Id 144, server to client.
	GlobalObjectEvent(GlobalObjectEvent),
	/// Id 167.
	PlayerDamage(PlayerDamage),
	/// Id 168.
	PlayerStatsHead(PlayerStatsHead),
	/// Id 169.
	PlayerHealth(PlayerHealth),
	/// Id 170.
	PlayerInjuries(PlayerInjuries),
	/// Id 171.
	PlayerEffects(PlayerEffects),
	/// Id 187, server to client.
	Scoreboard(Scoreboard),
	/// Id 191, both ways.
	ClimateManager(ClimateManager),
	/// Id 192.
	Puddles(Puddles),
	/// Id 197.
	TileObjectSync(TileObjectSync),
	/// Id 198, client to server.
	ClientCommand(ClientCommand),
	/// Id 198, server to client.
	ServerCommand(ServerCommand),
	/// Id 199.
	ObjectModData(ObjectModData),
	/// Id 200.
	ObjectChange(ObjectChange),
	/// Id 209.
	SkillLevels(SkillLevels),
	/// Id 210.
	RadioFrequencies(RadioFrequencies),
	/// Id 211.
	OverlaySprite(OverlaySprite),
	/// Id 216.
	ChunkObjectStateRequest(ChunkObjectStateRequest),
	/// Id 222.
	ExtraInfo(ExtraInfo),
	/// Id 301, both ways.
	GameEntityHead(GameEntityHead),
	/// Id 19, client to server.
	EquipRequest(EquipRequest),
	/// Id 19, server to client.
	EquipAnnouncement(EquipAnnouncement),
	/// Id 45, server to client.
	ZombieList(ZombieList),
	/// Ids 46 and 47, client to server.
	ZombieSimulation(ZombieSimulation),
	/// Ids 48 and 49, server to client.
	ZombieSynchronization(ZombieSynchronization),
	/// Id 76, server to client.
	VehicleRemoved(VehicleRemoved),
	/// Ids 81 and 82, both ways.
	VehicleSeat(VehicleSeat),
	/// Id 83, both ways.
	VehicleSeatSwitch(VehicleSeatSwitch),
	/// Id 105, server to client.
	PlayerTimeout(PlayerTimeout),
	/// Id 110, server to client.
	MetaDataCounts(MetaDataCounts),
	/// Id 113, client to server.
	ChatCommand(ChatCommand),
	/// Id 115, server to client.
	Kicked(Kicked),
	/// Id 120, both ways.
	ItemTransaction(ItemTransaction),
	/// Id 125, server to client.
	AddItemsToContainer(AddItemsToContainer),
	/// Id 126, both ways.
	RemoveItemsFromContainer(RemoveItemsFromContainer),
	/// Id 134, client to server.
	RequestItemsForContainer(RequestItemsForContainer),
	/// Id 152, both ways.
	PlayerHit(PlayerHit),
	/// Id 159, both ways.
	ZombieBitesPlayer(Box<ZombieBitesPlayer>),
	/// Id 172, server to client.
	PlayerExperienceHead(PlayerExperienceHead),
	/// Id 188, server to client.
	WeatherState(WeatherState),
	/// Id 223, both ways.
	Teleport(Teleport),
	/// Id 269, server to client.
	ChatInit(ChatInit),
	/// Id 270, server to client.
	ChatJoin(ChatJoin),
	/// Id 271, server to client.
	ChatLeave(ChatLeave),
	/// Ids 272 (client to server) and 273 (server to client).
	ChatMessage(ChatMessage),
	/// Id 274, client to server.
	StartPrivateChat(StartPrivateChat),
	/// Ids 275 and 276, server to client.
	ChatTabId(ChatTabId),
	/// Id 277, server to client: the chat system is connected; the body is empty.
	ChatConnected,
	/// Id 278, server to client.
	PlayerNotFound(PlayerNotFound),
	/// Ids 61 and 62, server to client.
	AnimalSync(AnimalSync),
	/// Id 129, server to client.
	AddItemToMap(AddItemToMap),
	/// Id 193, server to client.
	IsoRegionData(IsoRegionData),
	/// Id 215, server to client.
	ChunkObjectState(ChunkObjectState),
	/// Id 218, server to client.
	FishingData(FishingData),
	/// Id 244, both ways.
	SyncZone(SyncZone),
	/// Id 294, server to client.
	RadioServerData(RadioServerData),
	/// Id 295, server to client.
	RadioDeviceToClient(RadioDeviceChange),
	/// Id 295, client to server.
	RadioDeviceToServer(RadioDeviceChange),
	/// Id 297, both ways; the server's relay names the player first.
	RadioRouting(RadioRouting),
}

impl Message {
	/// Decodes the head of a body. `Ok(None)` means the spec has no layout for this (direction, type id). The reader
	/// is left after the decoded fields; the caller keeps the rest as the tail.
	pub fn read(direction: Direction, type_id: u16, r: &mut Reader) -> Result<Option<Self>> {
		match direction {
			Direction::ClientToServer => Self::read_from_client(type_id, r),
			Direction::ServerToClient => Self::read_from_server(type_id, r),
		}
	}

	fn read_from_client(type_id: u16, r: &mut Reader) -> Result<Option<Self>> {
		Ok(Some(match type_id {
			id if BODYLESS_REQUEST_IDS.contains(&id) => Self::BodylessRequest,
			0 => Self::ChecksumReport(ChecksumReport::read(r)?),
			1 => Self::Login(Login::read(r)?),
			3 => Self::LoginQueueDone(LoginQueueDone::read(r)?),
			4 => Self::LoadProfileRequest(LoadProfileRequest::read(r)?),
			5 => Self::CreatePlayerRequest(CreatePlayerRequest::read(r)?),
			6 => Self::PlayerConnect(PlayerConnect::read(r)?),
			13 | 14 => Self::PlayerUpdate(PlayerUpdate::read(r)?),
			41 => Self::ChunkRequestList(ChunkRequestList::read(r)?),
			43 => Self::DataRequest(DataRequest::read(r)?),
			51 => Self::ZombieRequest(ZombieRequest::read(r)?),
			61 => Self::AnimalRequest(AnimalRequest::read(r)?),
			87 => Self::CharacterState(CharacterState::read(r)?),
			100 => Self::TimeSync(TimeSync::read(r)?),
			144 => Self::GlobalObjectCommand(GlobalObjectCommand::read(r)?),
			198 => Self::ClientCommand(ClientCommand::read(r)?),
			209 => Self::SkillLevels(SkillLevels::read(r)?),
			210 => Self::RadioFrequencies(RadioFrequencies::read(r)?),
			216 => Self::ChunkObjectStateRequest(ChunkObjectStateRequest::read(r)?),
			19 => Self::EquipRequest(EquipRequest::read(r)?),
			46 | 47 => Self::ZombieSimulation(ZombieSimulation::read(r)?),
			81 | 82 => Self::VehicleSeat(VehicleSeat::read(r)?),
			83 => Self::VehicleSeatSwitch(VehicleSeatSwitch::read(r)?),
			113 => Self::ChatCommand(ChatCommand::read(r)?),
			120 => Self::ItemTransaction(ItemTransaction::read(r)?),
			126 => Self::RemoveItemsFromContainer(RemoveItemsFromContainer::read(r)?),
			134 => Self::RequestItemsForContainer(RequestItemsForContainer::read(r)?),
			152 => Self::PlayerHit(PlayerHit::read(r)?),
			159 => Self::ZombieBitesPlayer(Box::new(ZombieBitesPlayer::read(r)?)),
			223 => Self::Teleport(Teleport::read(r)?),
			272 => Self::ChatMessage(ChatMessage::read(r)?),
			274 => Self::StartPrivateChat(StartPrivateChat::read(r)?),
			191 => Self::ClimateManager(ClimateManager::read(r)?),
			244 => Self::SyncZone(SyncZone::read(r)?),
			295 => Self::RadioDeviceToServer(RadioDeviceChange::read(r, false)?),
			297 => Self::RadioRouting(RadioRouting::read(r, false)?),
			301 => Self::GameEntityHead(GameEntityHead::read(r)?),
			_ => return Ok(None),
		}))
	}

	fn read_from_server(type_id: u16, r: &mut Reader) -> Result<Option<Self>> {
		Ok(Some(match type_id {
			0 => Self::ChecksumVerdict(ChecksumVerdict::read(r)?),
			2 => Self::LoginQueueReply(LoginQueueReply::read(r)?),
			3 => Self::LoginQueueDone(LoginQueueDone::read(r)?),
			4 => Self::LoadProfileReply(LoadProfileReply::read(r)?),
			5 => Self::CreatePlayerReply(CreatePlayerReply::read(r)?),
			7 => Self::PlayerConnected(PlayerConnected::read(r)?),
			13 | 14 => Self::PlayerUpdate(PlayerUpdate::read(r)?),
			39 => Self::ServerMapCells(ServerMapCells::read(r)?),
			40 => Self::ChunkPiece(ChunkPiece::read(r)?),
			43 => Self::DataDownload(DataDownload::read(r)?),
			55 => Self::ZombieControl(ZombieControl::read(r)?),
			75 => Self::VehicleTowingState(VehicleTowingState::read(r)?),
			87 => Self::CharacterState(CharacterState::read(r)?),
			94 => Self::AddBlood(AddBlood::read(r)?),
			100 => Self::TimeSync(TimeSync::read(r)?),
			102 => Self::AccessDenied(AccessDenied::read(r)?),
			106 => Self::ClockSync(ClockSync::read(r)?),
			117 => Self::SpawnRegion(SpawnRegion::read(r)?),
			132 => Self::RemoveItemFromSquare(RemoveItemFromSquare::read(r)?),
			144 => Self::GlobalObjectEvent(GlobalObjectEvent::read(r)?),
			167 => Self::PlayerDamage(PlayerDamage::read(r)?),
			168 => Self::PlayerStatsHead(PlayerStatsHead::read(r)?),
			169 => Self::PlayerHealth(PlayerHealth::read(r)?),
			170 => Self::PlayerInjuries(PlayerInjuries::read(r)?),
			171 => Self::PlayerEffects(PlayerEffects::read(r)?),
			187 => Self::Scoreboard(Scoreboard::read(r)?),
			191 => Self::ClimateManager(ClimateManager::read(r)?),
			192 => Self::Puddles(Puddles::read(r)?),
			197 => Self::TileObjectSync(TileObjectSync::read(r)?),
			198 => Self::ServerCommand(ServerCommand::read(r)?),
			199 => Self::ObjectModData(ObjectModData::read(r)?),
			200 => Self::ObjectChange(ObjectChange::read(r)?),
			211 => Self::OverlaySprite(OverlaySprite::read(r)?),
			222 => Self::ExtraInfo(ExtraInfo::read(r)?),
			19 => Self::EquipAnnouncement(EquipAnnouncement::read(r)?),
			45 => Self::ZombieList(ZombieList::read(r)?),
			48 | 49 => Self::ZombieSynchronization(ZombieSynchronization::read(r)?),
			76 => Self::VehicleRemoved(VehicleRemoved::read(r)?),
			81 | 82 => Self::VehicleSeat(VehicleSeat::read(r)?),
			83 => Self::VehicleSeatSwitch(VehicleSeatSwitch::read(r)?),
			105 => Self::PlayerTimeout(PlayerTimeout::read(r)?),
			110 => Self::MetaDataCounts(MetaDataCounts::read(r)?),
			115 => Self::Kicked(Kicked::read(r)?),
			120 => Self::ItemTransaction(ItemTransaction::read(r)?),
			125 => Self::AddItemsToContainer(AddItemsToContainer::read(r)?),
			126 => Self::RemoveItemsFromContainer(RemoveItemsFromContainer::read(r)?),
			152 => Self::PlayerHit(PlayerHit::read(r)?),
			159 => Self::ZombieBitesPlayer(Box::new(ZombieBitesPlayer::read(r)?)),
			172 => Self::PlayerExperienceHead(PlayerExperienceHead::read(r)?),
			188 => Self::WeatherState(WeatherState::read(r)?),
			223 => Self::Teleport(Teleport::read(r)?),
			269 => Self::ChatInit(ChatInit::read(r)?),
			270 => Self::ChatJoin(ChatJoin::read(r)?),
			271 => Self::ChatLeave(ChatLeave::read(r)?),
			273 => Self::ChatMessage(ChatMessage::read(r)?),
			275 | 276 => Self::ChatTabId(ChatTabId::read(r)?),
			277 => Self::ChatConnected,
			278 => Self::PlayerNotFound(PlayerNotFound::read(r)?),
			61 | 62 => Self::AnimalSync(AnimalSync::read(r)?),
			129 => Self::AddItemToMap(AddItemToMap::read(r)?),
			193 => Self::IsoRegionData(IsoRegionData::read(r)?),
			215 => Self::ChunkObjectState(ChunkObjectState::read(r)?),
			218 => Self::FishingData(FishingData::read(r)?),
			244 => Self::SyncZone(SyncZone::read(r)?),
			294 => Self::RadioServerData(RadioServerData::read(r)?),
			295 => Self::RadioDeviceToClient(RadioDeviceChange::read(r, true)?),
			297 => Self::RadioRouting(RadioRouting::read(r, true)?),
			301 => Self::GameEntityHead(GameEntityHead::read(r)?),
			_ => return Ok(None),
		}))
	}

	/// Writes the head of the body (the tail is the packet's business).
	pub fn write(&self, w: &mut Writer) {
		match self {
			Self::BodylessRequest => {}
			Self::ChecksumReport(m) => m.write(w),
			Self::ChecksumVerdict(m) => m.write(w),
			Self::Login(m) => m.write(w),
			Self::LoginQueueReply(m) => m.write(w),
			Self::LoginQueueDone(m) => m.write(w),
			Self::LoadProfileRequest(m) => m.write(w),
			Self::LoadProfileReply(m) => m.write(w),
			Self::CreatePlayerRequest(m) => m.write(w),
			Self::CreatePlayerReply(m) => m.write(w),
			Self::PlayerConnect(m) => m.write(w),
			Self::PlayerConnected(m) => m.write(w),
			Self::PlayerUpdate(m) => m.write(w),
			Self::ServerMapCells(m) => m.write(w),
			Self::ChunkPiece(m) => m.write(w),
			Self::ChunkRequestList(m) => m.write(w),
			Self::DataRequest(m) => m.write(w),
			Self::DataDownload(m) => m.write(w),
			Self::ZombieRequest(m) => m.write(w),
			Self::ZombieControl(m) => m.write(w),
			Self::AnimalRequest(m) => m.write(w),
			Self::VehicleTowingState(m) => m.write(w),
			Self::CharacterState(m) => m.write(w),
			Self::AddBlood(m) => m.write(w),
			Self::TimeSync(m) => m.write(w),
			Self::AccessDenied(m) => m.write(w),
			Self::ClockSync(m) => m.write(w),
			Self::SpawnRegion(m) => m.write(w),
			Self::RemoveItemFromSquare(m) => m.write(w),
			Self::GlobalObjectCommand(m) => m.write(w),
			Self::GlobalObjectEvent(m) => m.write(w),
			Self::PlayerDamage(m) => m.write(w),
			Self::PlayerStatsHead(m) => m.write(w),
			Self::PlayerHealth(m) => m.write(w),
			Self::PlayerInjuries(m) => m.write(w),
			Self::PlayerEffects(m) => m.write(w),
			Self::Scoreboard(m) => m.write(w),
			Self::ClimateManager(m) => m.write(w),
			Self::Puddles(m) => m.write(w),
			Self::TileObjectSync(m) => m.write(w),
			Self::ClientCommand(m) => m.write(w),
			Self::ServerCommand(m) => m.write(w),
			Self::ObjectModData(m) => m.write(w),
			Self::ObjectChange(m) => m.write(w),
			Self::SkillLevels(m) => m.write(w),
			Self::RadioFrequencies(m) => m.write(w),
			Self::OverlaySprite(m) => m.write(w),
			Self::ChunkObjectStateRequest(m) => m.write(w),
			Self::ExtraInfo(m) => m.write(w),
			Self::GameEntityHead(m) => m.write(w),
			Self::EquipRequest(m) => m.write(w),
			Self::EquipAnnouncement(m) => m.write(w),
			Self::ZombieList(m) => m.write(w),
			Self::ZombieSimulation(m) => m.write(w),
			Self::ZombieSynchronization(m) => m.write(w),
			Self::VehicleRemoved(m) => m.write(w),
			Self::VehicleSeat(m) => m.write(w),
			Self::VehicleSeatSwitch(m) => m.write(w),
			Self::PlayerTimeout(m) => m.write(w),
			Self::MetaDataCounts(m) => m.write(w),
			Self::ChatCommand(m) => m.write(w),
			Self::Kicked(m) => m.write(w),
			Self::ItemTransaction(m) => m.write(w),
			Self::AddItemsToContainer(m) => m.write(w),
			Self::RemoveItemsFromContainer(m) => m.write(w),
			Self::RequestItemsForContainer(m) => m.write(w),
			Self::PlayerHit(m) => m.write(w),
			Self::ZombieBitesPlayer(m) => m.write(w),
			Self::PlayerExperienceHead(m) => m.write(w),
			Self::WeatherState(m) => m.write(w),
			Self::Teleport(m) => m.write(w),
			Self::ChatInit(m) => m.write(w),
			Self::ChatJoin(m) => m.write(w),
			Self::ChatLeave(m) => m.write(w),
			Self::ChatMessage(m) => m.write(w),
			Self::StartPrivateChat(m) => m.write(w),
			Self::ChatTabId(m) => m.write(w),
			Self::PlayerNotFound(m) => m.write(w),
			Self::ChatConnected => {}
			Self::AnimalSync(m) => m.write(w),
			Self::AddItemToMap(m) => m.write(w),
			Self::IsoRegionData(m) => m.write(w),
			Self::ChunkObjectState(m) => m.write(w),
			Self::FishingData(m) => m.write(w),
			Self::SyncZone(m) => m.write(w),
			Self::RadioServerData(m) => m.write(w),
			Self::RadioDeviceToClient(m) => m.write(w, true),
			Self::RadioDeviceToServer(m) => m.write(w, false),
			Self::RadioRouting(m) => m.write(w),
		}
	}
}
