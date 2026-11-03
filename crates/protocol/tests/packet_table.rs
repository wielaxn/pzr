//! The packet table in the crate matches `spec/protocol/packet-ids.tsv` (rows `net.ids.001`).

use pz_protocol::{Priority, Reliability, packet_info};

const TSV: &str = include_str!("../../../spec/protocol/packet-ids.tsv");

#[test]
fn every_row_of_the_spec_table_is_in_the_crate_table() {
    let mut rows = 0;
    for line in TSV.lines().skip(1) {
        let cols: Vec<&str> = line.split('\t').collect();
        let id: u16 = cols[0].parse().unwrap();
        let info = packet_info(id).unwrap_or_else(|| panic!("id {id} missing"));
        assert_eq!(info.id, id);
        assert_eq!(info.label, cols[1], "label of {id}");
        assert_eq!(info.handled_by, cols[2], "handled by {id}");
        let priority = [
            Priority::Immediate,
            Priority::High,
            Priority::Medium,
            Priority::Low,
        ];
        assert_eq!(
            info.priority,
            priority[cols[3].parse::<usize>().unwrap()],
            "priority of {id}"
        );
        let reliability = [
            Reliability::Unreliable,
            Reliability::UnreliableSequenced,
            Reliability::Reliable,
            Reliability::ReliableOrdered,
        ];
        assert_eq!(
            info.reliability,
            reliability[cols[4].parse::<usize>().unwrap()],
            "reliability of {id}"
        );
        assert_eq!(
            info.channel,
            cols[5].parse::<u8>().unwrap(),
            "channel of {id}"
        );
        rows += 1;
    }
    assert_eq!(rows, 303);
    assert!(packet_info(303).is_none());
}
