//! Puts the content into the answers that asked for it.

use std::net::SocketAddrV4;

use pz_entities::{In, Res, ResMut};
use pz_protocol::Message;
use pz_protocol::messages::chunks::ChunkRequest;

use crate::ecs::handoffs::{ReadyReplies, Replies};
use crate::ecs::resources::content_source::ContentSource;
use crate::ecs::resources::net_events::NetEvents;
use crate::logic::client_session::ids;
use crate::logic::content_packets::{chunk_pieces, download_messages, not_required_body};
use crate::types::content::ServerContent;
use crate::types::events::{ServerEvent, ServerEventKind};
use crate::types::options::{MissingChunk, ServerOptions};
use crate::types::reply::{ContentAsk, Reply, ReplyKind};

/// Replaces each question for the content by the packets that answer it, in place, so the answers keep the order of the requests. What
/// the content cannot answer is reported as unanswered.
pub fn build_content(
	replies: In<Replies>,
	content: Res<ContentSource>,
	options: Res<ServerOptions>,
	mut log: ResMut<NetEvents>,
) -> ReadyReplies {
	let mut builder = Builder {
		content: content.source(),
		options: &options,
		ready: Vec::with_capacity(replies.0.len()),
		unanswered: Vec::new(),
	};
	for reply in &replies.0 {
		match &reply.kind {
			ReplyKind::Ask(ask) => builder.answer(reply.client, ask),
			kind => builder.push(reply.client, kind.clone()),
		}
	}
	for event in builder.unanswered {
		log.record(event);
	}
	ReadyReplies(builder.ready)
}

struct Builder<'a> {
	content: &'a dyn ServerContent,
	options: &'a ServerOptions,
	ready: Vec<Reply>,
	unanswered: Vec<ServerEvent>,
}

impl Builder<'_> {
	fn answer(
		&mut self,
		client: SocketAddrV4,
		ask: &ContentAsk,
	) {
		match ask {
			ContentAsk::SpawnRegions => {
				for body in self.content.spawn_regions() {
					self.body(client, ids::SPAWN_REGION, body.clone());
				}
			}
			ContentAsk::DataSet(set) => self.data_set(client, *set),
			ContentAsk::RadioData => {
				self.optional_body(client, ids::RADIO_DATA_REQUEST, self.content.radio_data())
			}
			ContentAsk::FishingData => {
				self.optional_body(client, ids::FISHING_DATA_REQUEST, self.content.fishing_data());
			}
			ContentAsk::RegionUpdates => {
				for body in self.content.region_updates() {
					self.body(client, ids::ISO_REGION_DATA, body.clone());
				}
			}
			ContentAsk::EntryPackets => {
				for packet in self.content.entry_packets() {
					self.body(client, packet.type_id, packet.body.clone());
				}
			}
			ContentAsk::Chunks(requests) => self.chunks(client, requests),
			ContentAsk::ChunkStates(chunks) => {
				for &(chunk_x, chunk_y) in chunks {
					for body in self.content.chunk_states(chunk_x, chunk_y) {
						self.body(client, ids::CHUNK_STATE_REPLY, body.clone());
					}
				}
			}
		}
	}

	/// A data set, whole when it is under 1,024 bytes, otherwise in parts of 1,024 (spec L4.1, L4.2).
	fn data_set(
		&mut self,
		client: SocketAddrV4,
		set: u8,
	) {
		let Some(bytes) = self.content.data_set(set) else {
			self.unanswered(client, ids::DATA_DOWNLOAD);
			return;
		};
		for download in download_messages(set, bytes) {
			self.push(
				client,
				ReplyKind::Message(ids::DATA_DOWNLOAD, Message::DataDownload(download)),
			);
		}
	}

	/// Each requested chunk is answered in pieces (spec P3.1, P3.2); a chunk the content lacks gets the stand-in, "not required", or nothing,
	/// as the options say.
	fn chunks(
		&mut self,
		client: SocketAddrV4,
		requests: &[ChunkRequest],
	) {
		let mut not_required = Vec::new();
		for request in requests {
			let stream = self.content.chunk(request.chunk_x, request.chunk_y);
			match stream.or_else(|| self.stand_in()) {
				Some(stream) => {
					for piece in chunk_pieces(request.number, stream) {
						self.push(
							client,
							ReplyKind::Message(ids::CHUNK_DATA, Message::ChunkPiece(piece)),
						);
					}
				}
				None if self.options.missing_chunk == MissingChunk::NotRequired => {
					not_required.push(request.number)
				}
				None => {}
			}
		}
		if !not_required.is_empty()
			&& let Some(body) = not_required_body(&not_required)
		{
			self.body(client, ids::CHUNKS_NOT_REQUIRED, body);
		}
	}

	fn stand_in(&self) -> Option<&[u8]> {
		(self.options.missing_chunk == MissingChunk::StandIn)
			.then(|| self.content.stand_in_chunk())
			.flatten()
	}

	fn optional_body(
		&mut self,
		client: SocketAddrV4,
		type_id: u16,
		body: Option<&[u8]>,
	) {
		match body {
			Some(body) => self.body(client, type_id, body.to_vec()),
			None => self.unanswered(client, type_id),
		}
	}

	fn body(
		&mut self,
		client: SocketAddrV4,
		type_id: u16,
		body: Vec<u8>,
	) {
		self.push(client, ReplyKind::Body(type_id, body));
	}

	fn push(
		&mut self,
		client: SocketAddrV4,
		kind: ReplyKind,
	) {
		self.ready.push(Reply {
			client,
			kind,
		});
	}

	fn unanswered(
		&mut self,
		client: SocketAddrV4,
		type_id: u16,
	) {
		// pzr:dev D037 a packet the content cannot answer is reported after the tick's other notices, not between them as the earlier server did
		self.unanswered.push(ServerEvent {
			client,
			kind: ServerEventKind::Unanswered {
				type_id,
			},
		});
	}
}
