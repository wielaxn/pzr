//! The chunk windows a session keeps loaded round its players: one window for each player that has a width, centred on the player's chunk and as wide as
//! its own width says, taken back when the player moves to another chunk or leaves, with two players far apart both kept.

use pz_actors::placement::Position;
use pz_entities::hecs::Entity;
use pz_entities::{App, Runner};
use pz_session::{ChunkWindowWidth, SessionPlugin};
use pz_stages::SimStage;
use pz_world::ecs::resources::chunk_demand::ChunkDemand;
use pz_world::fake::flat_catalog;
use pz_world::{ChunkWindow, FlatWorld, SquareArea, Terrain, WorldPlugin};

fn session_app() -> Runner {
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(WorldPlugin::with_terrain(Terrain::new(FlatWorld::new(flat_catalog(&[])))));
	app.add_plugin(SessionPlugin);
	app.finish().expect("the plugins make a plan")
}

fn add_player(
	runner: &mut Runner,
	at: (f64, f64),
	width: i32,
) -> Entity {
	runner.world.spawn((
		Position {
			x: at.0,
			y: at.1,
			level: 0,
		},
		ChunkWindowWidth(width),
	))
}

fn window(
	at: (f64, f64),
	width: i32,
) -> SquareArea {
	ChunkWindow::around_square(at.0 as i32, at.1 as i32, width).tile_bounds()
}

fn demanded(runner: &Runner) -> Vec<SquareArea> {
	runner.resources.read::<ChunkDemand>().expect("the demand").areas.clone()
}

#[test]
fn a_player_with_a_width_has_its_window_demanded_and_a_player_without_one_has_none() {
	let mut runner = session_app();
	add_player(&mut runner, (100.5, 200.5), 13);
	runner.world.spawn((Position {
		x: 5000.5,
		y: 5000.5,
		level: 0,
	},));
	runner.tick();
	assert_eq!(demanded(&runner), vec![window((100.5, 200.5), 13)]);
}

#[test]
fn two_players_far_apart_keep_both_windows_each_with_its_own_width() {
	let mut runner = session_app();
	add_player(&mut runner, (100.5, 200.5), 13);
	add_player(&mut runner, (9000.5, 9500.5), 19);
	runner.tick();
	let areas = demanded(&runner);
	assert_eq!(areas.len(), 2);
	assert!(areas.contains(&window((100.5, 200.5), 13)));
	assert!(areas.contains(&window((9000.5, 9500.5), 19)));
	let (small, wide) = (window((100.5, 200.5), 13), window((9000.5, 9500.5), 19));
	assert_eq!(small.high.0 - small.low.0, 13 * 8);
	assert_eq!(wide.high.0 - wide.low.0, 19 * 8);
}

#[test]
fn a_player_that_leaves_has_its_chunks_let_go_and_the_other_keeps_its_own() {
	let mut runner = session_app();
	let leaving = add_player(&mut runner, (100.5, 200.5), 13);
	add_player(&mut runner, (9000.5, 9500.5), 13);
	runner.tick();
	assert_eq!(demanded(&runner).len(), 2);
	runner.world.despawn(leaving).expect("the player is there");
	runner.tick();
	assert_eq!(demanded(&runner), vec![window((9000.5, 9500.5), 13)]);
}

#[test]
fn a_player_that_crosses_into_another_chunk_gets_its_window_moved() {
	let mut runner = session_app();
	let player = add_player(&mut runner, (100.5, 200.5), 13);
	runner.tick();
	runner.world.get::<&mut Position>(player).expect("a position").x = 108.5;
	runner.tick();
	assert_eq!(demanded(&runner), vec![window((108.5, 200.5), 13)]);
}

#[test]
fn two_players_whose_windows_overlap_keep_the_shared_squares_when_one_leaves() {
	let mut runner = session_app();
	let leaving = add_player(&mut runner, (100.5, 200.5), 13);
	add_player(&mut runner, (100.5, 200.5), 13);
	runner.tick();
	runner.world.despawn(leaving).expect("the player is there");
	runner.tick();
	assert_eq!(demanded(&runner), vec![window((100.5, 200.5), 13)]);
}
