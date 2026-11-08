//! How a message is delivered (spec T7).

use pz_protocol::Reliability;

/// The delivery types a sender uses. Unreliable-sequenced and reliable-sequenced frames are never sent: no capture
/// shows a stock client sending them (spec T7.2, T7.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
	/// Reliability 0: no index, never sent again. A message too big for one datagram travels as reliable (spec T7.7).
	Unreliable,
	/// Reliability 2: acknowledged and sent again until it arrives, in any order.
	Reliable,
	/// Reliability 3: reliable, and delivered in order within its channel.
	ReliableOrdered {
		/// The ordering channel, 0 to 14 in use (spec E3.1).
		channel: u8,
	},
}

impl Delivery {
	/// The delivery that goes with a packet table row (`spec/protocol/packet-ids.tsv`). Types the table lists as
	/// sequenced are sent reliable ordered on their channel.
	pub fn from_table(
		reliability: Reliability,
		channel: u8,
	) -> Self {
		match reliability {
			Reliability::Unreliable | Reliability::UnreliableWithReceipt => Self::Unreliable,
			Reliability::Reliable | Reliability::ReliableWithReceipt => Self::Reliable,
			Reliability::UnreliableSequenced
			| Reliability::ReliableOrdered
			| Reliability::ReliableSequenced
			| Reliability::ReliableOrderedWithReceipt => Self::ReliableOrdered {
				channel,
			},
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn table_rows_map_to_the_three_deliveries() {
		assert_eq!(Delivery::from_table(Reliability::Reliable, 4), Delivery::Reliable);
		assert_eq!(
			Delivery::from_table(Reliability::ReliableOrdered, 5),
			Delivery::ReliableOrdered {
				channel: 5
			}
		);
		assert_eq!(
			Delivery::from_table(Reliability::UnreliableSequenced, 5),
			Delivery::ReliableOrdered {
				channel: 5
			}
		);
		assert_eq!(Delivery::from_table(Reliability::Unreliable, 0), Delivery::Unreliable);
	}
}
