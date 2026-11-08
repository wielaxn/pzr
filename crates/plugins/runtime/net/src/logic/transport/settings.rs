//! Numbers that decide transport timing and sizes, in one place with where each comes from.

use crate::types::clock::Millis;

/// Settings of one connection. [`Settings::client`] holds the values measured against the stock server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
	/// Largest UDP payload we send. MTU 1,492 minus 28 bytes of IP and UDP header (spec T2.1, T8.4).
	pub max_datagram_bytes: usize,
	/// Payload bytes in one piece of a split message (spec T8.1).
	pub split_piece_bytes: usize,
	/// Longest wait before a received datagram is acknowledged; datagrams in the window share one acknowledgement
	/// (spec T9.5: about 10 ms).
	pub ack_delay: Millis,
	/// Time without an acknowledgement before a reliable datagram is sent again. The server's own value is 40 ms
	/// (`checksum-and-loss.md` L1); the stock client's is not measured, so this is the scripted bot's 1 s, which
	/// the stock server accepted.
	pub resend_after: Millis,
	/// Sends before a reliable datagram is given up (the bot's rule; the server never gives up, L1).
	pub max_sends: u32,
	/// Gap between connected pings (spec: about every 5 s).
	pub ping_every: Millis,
	/// Gap between the first and second ping after the connection opens (spec: 11 ms).
	pub second_ping_after: Millis,
	/// Time without any datagram from the peer before the connection counts as dead. The server drops a silent
	/// client after about 10 s (L2); the stock client's limit toward the server is not measured, so a client
	/// waits three times as long, because the server pings every 5 s and a long pause is rare.
	pub silence_timeout: Millis,
	/// Messages held back waiting for an earlier ordering index on one channel. A bound against a peer that
	/// never fills a gap; the spec does not pin one.
	pub max_held_ordered: usize,
}

impl Settings {
	/// The values for a client talking to the stock server.
	pub const fn client() -> Self {
		Self {
			max_datagram_bytes: 1464,
			split_piece_bytes: 1432,
			ack_delay: 10,
			resend_after: 1000,
			max_sends: 10,
			ping_every: 5000,
			second_ping_after: 11,
			silence_timeout: 30_000,
			max_held_ordered: 4096,
		}
	}

	/// The values for the server side: it repeats an unacknowledged frame every 40 ms without giving up and drops
	/// a silent client after 10 s (`checksum-and-loss.md` L1, L2). Not used until the server role exists.
	pub const fn server() -> Self {
		Self {
			resend_after: 40,
			max_sends: u32::MAX,
			silence_timeout: 10_000,
			..Self::client()
		}
	}
}

impl Default for Settings {
	fn default() -> Self {
		Self::client()
	}
}
