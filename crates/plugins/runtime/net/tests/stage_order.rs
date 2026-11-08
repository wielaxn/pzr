//! The pump of the `Net` stage: the systems in the order they run, and the plan's chains.

use pz_entities::App;
use pz_net::{NetPlugin, ReplayContent, ServerOptions};
use pz_stages::SimStage;

const PUMP_IN_ORDER: [&str; 18] = [
	"net::read_socket",
	"net::feed_link",
	"net::take_link_events",
	"net::open_sessions",
	"net::collect_changed_chunks",
	"net::decode_packets",
	"net::count_received_packets",
	"net::handle_client_packets",
	"net::raise_periodic",
	"net::build_content",
	"net::build_periodic",
	"net::encode_packets",
	"net::count_sent_packets",
	"net::send_packets",
	"net::close_sessions",
	"net::step_link",
	"net::collect_datagrams",
	"net::write_socket",
];

#[test]
fn the_pump_runs_in_the_order_of_a_packets_life() {
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(NetPlugin::new(ServerOptions::default(), Box::new(ReplayContent::default()), 0));
	let runner = app.finish().expect("the plugin plans");
	assert_eq!(runner.order(SimStage::Net), PUMP_IN_ORDER);
}
