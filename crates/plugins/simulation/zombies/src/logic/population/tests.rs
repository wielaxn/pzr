//! The population rules in small worlds. Expected values are the spec's measured numbers (`spec/sim/zombie-population.md`), never
//! derived from the code under test; the statistical ones are held to about 5 standard errors.

use std::collections::{BTreeSet, HashMap};

use pz_actors::placement::Position;
use pz_entities::hecs::{Entity, With, World};
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog};
use pz_world::view::{ChunkPos, SquarePos};
use pz_world::zombie_map::{CHUNK_SQUARES, ZombieIntensity};

use super::*;
use crate::headless::update_population_directly;
use crate::logic::stats::{ZombieLore, ZombieStats};
use crate::logic::tunables::ZombieTunables;

/// The stored intensity of a few chunks; every other chunk is 0.
#[derive(Default)]
struct Table(HashMap<ChunkPos, u8>);

impl ZombieIntensity for Table {
	fn zombie_intensity(
		&self,
		chunk: ChunkPos,
	) -> u8 {
		self.0.get(&chunk).copied().unwrap_or(0)
	}
}

/// A square block of chunks all of one intensity, from chunk (0, 0).
fn block(
	side: i32,
	intensity: u8,
) -> Table {
	Table((0..side).flat_map(|x| (0..side).map(move |y| ((x, y), intensity))).collect())
}

fn area(side: i32) -> BTreeSet<ChunkPos> {
	area_at((0, 0), side)
}

fn area_at(
	(x0, y0): ChunkPos,
	side: i32,
) -> BTreeSet<ChunkPos> {
	(0..side).flat_map(|x| (0..side).map(move |y| (x0 + x, y0 + y))).collect()
}

/// A population, its entities and the small world it reads.
struct Scene {
	world: FlatWorld,
	intensity: Table,
	zombie_tunables: ZombieTunables,
	lore: ZombieLore,
	entities: World,
	population: PopulationSystem,
}

impl Scene {
	fn new(
		seed: u64,
		intensity: Table,
		options: PopulationOptions,
	) -> Scene {
		Scene::with_world(seed, intensity, options, FlatWorld::new(flat_catalog(&[])))
	}

	fn with_world(
		seed: u64,
		intensity: Table,
		options: PopulationOptions,
		world: FlatWorld,
	) -> Scene {
		Scene {
			world,
			intensity,
			zombie_tunables: ZombieTunables::default(),
			lore: ZombieLore::STOCK,
			entities: World::new(),
			population: PopulationSystem::new(seed, options, PopulationTunables::default()),
		}
	}

	fn update(
		&mut self,
		now_hours: f64,
		loaded: &BTreeSet<ChunkPos>,
	) -> PopulationReport {
		let env = PopulationEnv {
			world: &self.world,
			intensity: &self.intensity,
			zombie_tunables: &self.zombie_tunables,
			lore: &self.lore,
		};
		update_population_directly(
			&mut self.entities,
			&mut self.population,
			&env,
			(now_hours, loaded),
		)
	}

	fn count(&self) -> usize {
		self.entities.len() as usize
	}

	/// Every zombie as (x, y, outfit, female, health), sorted by place.
	fn zombies(&self) -> Vec<(f64, f64, String, bool, f64)> {
		let mut query =
			self.entities.query::<With<(&Position, &ZombieLook, &ZombieHealth), &ZombieStats>>();
		let mut all: Vec<_> = query
			.iter()
			.map(|(position, look, health)| {
				(position.x, position.y, look.outfit.0.clone(), look.female, health.0)
			})
			.collect();
		all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
		all
	}

	fn clear(&mut self) {
		let all: Vec<Entity> = self.entities.iter().map(|entry| entry.entity()).collect();
		for entity in all {
			let _ = self.entities.despawn(entity);
		}
	}
}

fn options(change: impl FnOnce(&mut PopulationOptions)) -> PopulationOptions {
	let mut options = PopulationOptions::default();
	change(&mut options);
	options
}

fn chunk_of((x, y, _, _, _): &(f64, f64, String, bool, f64)) -> ChunkPos {
	((*x / 8.0).floor() as i32, (*y / 8.0).floor() as i32)
}

// spec: P1. Chunks with stored intensity 0 hold no outdoor zombie at the default distribution.
#[test]
fn chunks_without_intensity_hold_no_outdoor_zombie() {
	let mut scene = Scene::new(1, Table::default(), PopulationOptions::default());
	let report = scene.update(2.0, &area(10));
	assert_eq!(scene.count(), 0);
	assert_eq!(report.made_outdoor, 0);
}

// spec: P2. At the stock options a chunk of value 2 holds a zombie with chance 0.47 (700 chunks), rarely two.
#[test]
fn a_chunk_with_intensity_holds_one_zombie_about_half_the_time() {
	let mut scene = Scene::new(2, block(40, 2), PopulationOptions::default());
	scene.update(2.0, &area(40));
	let mut per_chunk: HashMap<ChunkPos, usize> = HashMap::new();
	for zombie in scene.zombies() {
		*per_chunk.entry(chunk_of(&zombie)).or_default() += 1;
	}
	let chunks = 1600.0;
	let with_one = per_chunk.values().filter(|&&n| n >= 1).count() as f64;
	let share = with_one / chunks;
	let se = (0.47_f64 * 0.53 / chunks).sqrt();
	assert!((share - 0.47).abs() < 5.0 * se + 0.02, "{share}");
	assert!(per_chunk.values().filter(|&&n| n >= 2).count() as f64 / chunks < 0.04);
}

// spec: P3. `Zombies` 6 means none at all; the levels 1 to 5 do not change the count.
#[test]
fn zombies_option_six_is_none_and_the_other_levels_change_nothing() {
	let count_for = |level: u8| {
		let mut scene = Scene::new(3, block(30, 2), options(|o| o.zombies = level));
		scene.update(2.0, &area(30));
		scene.count() as f64
	};
	assert_eq!(count_for(6), 0.0);
	let (one, five) = (count_for(1), count_for(5));
	// The same seed gives the same draws: the level is not read for the outdoor count.
	assert_eq!(one, five);
}

// spec: P4. The uniform distribution puts zombies in every chunk, intensity or not (0.17 per chunk).
#[test]
fn the_uniform_distribution_reaches_chunks_without_intensity() {
	let mut scene =
		Scene::new(4, Table::default(), options(|o| o.distribution = Distribution::Uniform));
	scene.update(2.0, &area(30));
	let per_chunk = scene.count() as f64 / 900.0;
	assert!((per_chunk - 0.175).abs() < 0.05, "{per_chunk}");
}

// spec: P5. A multiplier of 0 removes the outdoor population; the start multiplier acts in proportion (0.5 gives 0.55 times, 2 gives 2.0).
#[test]
fn the_multipliers_scale_the_count_and_zero_removes_it() {
	let count_for = |change: fn(&mut PopulationOptions)| {
		let mut scene = Scene::new(5, block(40, 2), options(change));
		scene.update(2.0, &area(40));
		scene.count() as f64
	};
	let stock = count_for(|_| {});
	assert_eq!(count_for(|o| o.population_multiplier = 0.0), 0.0);
	// P5 saw 2 outdoor zombies at start multiplier 0 on day 0: the ramp has risen a little by the first hours.
	assert!(count_for(|o| o.start_multiplier = 0.0) <= 0.02 * stock);
	let doubled = count_for(|o| o.start_multiplier = 2.0);
	let halved = count_for(|o| o.start_multiplier = 0.5);
	assert!((doubled / stock - 2.0).abs() < 0.3, "{}", doubled / stock);
	assert!((halved / stock - 0.55).abs() < 0.2, "{}", halved / stock);
}

// spec: P19. A place first loaded on world day 28 with peak multiplier 3 holds about 3 times what it holds on day 0.
#[test]
fn a_late_first_load_follows_the_peak_ramp() {
	let count_at = |hours: f64| {
		let mut scene = Scene::new(6, block(40, 2), options(|o| o.peak_multiplier = 3.0));
		scene.update(hours, &area(40));
		scene.count() as f64
	};
	let ratio = count_at(28.0 * 24.0) / count_at(2.0);
	assert!((ratio - 3.0).abs() < 0.5, "{ratio}");
}

// spec: P20. A loaded, watched area does not change over game time.
#[test]
fn a_watched_area_does_not_change_over_hours() {
	let mut scene = Scene::new(7, block(20, 2), PopulationOptions::default());
	scene.update(2.0, &area(20));
	let before = scene.zombies();
	for hours in [5.0, 10.0, 20.0, 80.0] {
		let report = scene.update(hours, &area(20));
		assert_eq!(report, PopulationReport::default());
	}
	assert_eq!(scene.zombies(), before);
}

// spec: P12 to P14. Leaving turns zombies into records; loading again gives them back on their squares with their outfit and sex and a new health.
#[test]
fn a_reloaded_area_keeps_places_outfits_and_sex_and_draws_health_again() {
	let mut scene = Scene::new(8, block(20, 2), options(|o| o.redistribute_hours = 0.0));
	scene.update(2.0, &area(20));
	let before = scene.zombies();
	assert!(before.len() > 100);
	let away = scene.update(3.0, &area_at((100, 100), 20));
	assert_eq!(away.recorded, before.len());
	assert_eq!(scene.count(), 0);
	assert_eq!(scene.population.state().record_count(), before.len());
	scene.update(40.0, &area(20));
	let after = scene.zombies();
	assert_eq!(after.len(), before.len());
	let same_place: Vec<_> = before
		.iter()
		.filter(|old| {
			after.iter().any(|new| {
				(new.0 - old.0).abs() < 0.2
					&& (new.1 - old.1).abs() < 0.2
					&& new.2 == old.2
					&& new.3 == old.3
			})
		})
		.collect();
	assert!(
		same_place.len() as f64 > 0.8 * before.len() as f64,
		"{} of {}",
		same_place.len(),
		before.len()
	);
	let same_health =
		before.iter().filter(|old| after.iter().any(|new| (new.4 - old.4).abs() < 1e-9)).count();
	assert!(same_health <= 2, "health was kept for {same_health}");
}

// spec: P15. A removed zombie is gone for good while redistribution and respawn are off.
#[test]
fn a_removed_zombie_stays_removed() {
	let mut scene = Scene::new(9, block(20, 2), options(|o| o.redistribute_hours = 0.0));
	scene.update(2.0, &area(20));
	scene.clear();
	scene.update(3.0, &area_at((100, 100), 20));
	scene.update(52.0, &area(20));
	assert_eq!(scene.count(), 0);
}

// spec: P21. Population follows the union of the loaded areas: two players on one square load one area.
#[test]
fn two_players_on_one_square_load_the_same_area() {
	let shape = LoadedAreaShape::default();
	let one = shape.union_around(&[(100.5, 100.5)]);
	assert_eq!(shape.union_around(&[(100.5, 100.5), (101.5, 100.5)]), one);
	let mut scene = Scene::new(10, block(30, 2), PopulationOptions::default());
	scene.update(2.0, &one);
	let before = scene.zombies();
	let report = scene.update(2.1, &one);
	assert_eq!(report, PopulationReport::default());
	assert_eq!(scene.zombies(), before);
}

// spec: P16. After 12 hours away a cell other than the start cell is rearranged: few zombies stay on their square. The start cell is not.
#[test]
fn an_away_cell_is_rearranged_but_not_the_cell_the_world_started_in() {
	let home = area_at((0, 0), 10);
	let other = area_at((64, 0), 10);
	let mut intensity = block(10, 2).0;
	intensity.extend(block(10, 2).0.into_iter().map(|((x, y), v)| ((x + 64, y), v)));
	let mut scene = Scene::new(11, Table(intensity), PopulationOptions::default());
	scene.update(2.0, &home);
	scene.update(2.1, &other);
	let other_before = scene.zombies();
	scene.update(2.2, &home);
	let home_before: Vec<_> = scene.zombies();
	scene.update(2.3, &area_at((200, 0), 10));
	scene.update(40.0, &other);
	let other_after = scene.zombies();
	scene.update(41.0, &home);
	let in_place = |before: &[(f64, f64, String, bool, f64)],
	                after: &[(f64, f64, String, bool, f64)]| {
		before
			.iter()
			.filter(|old| {
				after.iter().any(|new| (new.0 - old.0).abs() < 0.2 && (new.1 - old.1).abs() < 0.2)
			})
			.count() as f64
			/ before.len().max(1) as f64
	};
	let other_cell: Vec<_> = other_before.iter().filter(|z| z.0 >= 512.0).cloned().collect();
	let moved_share = in_place(&other_cell, &other_after);
	assert!(moved_share < 0.4, "{moved_share} stayed in the rearranged cell");
	let home_cell: Vec<_> = home_before.iter().filter(|z| z.0 < 512.0).cloned().collect();
	let home_after: Vec<_> = scene.zombies().into_iter().filter(|z| z.0 < 512.0).collect();
	assert!(in_place(&home_cell, &home_after) > 0.8);
}

// spec: P18. An emptied area is refilled by respawn once its absence exceeds the unseen hours, in proportion to the multiplier.
#[test]
fn respawn_refills_an_emptied_area_in_proportion_to_its_multiplier() {
	let refill = |multiplier: f64, unseen: f64, seed: u64| {
		let mut scene = Scene::new(
			seed,
			block(20, 2),
			options(|o| {
				o.redistribute_hours = 0.0;
				o.respawn_hours = 12.0;
				o.respawn_unseen_hours = unseen;
				o.respawn_multiplier = multiplier;
			}),
		);
		scene.update(2.0, &area(20));
		scene.clear();
		scene.update(2.1, &area_at((100, 100), 20));
		scene.update(52.0, &area(20));
		scene.count() as f64
	};
	let mean = |multiplier: f64, unseen: f64| {
		(0..6).map(|seed| refill(multiplier, unseen, 100 + seed)).sum::<f64>() / 6.0
	};
	let full = mean(1.0, 6.0);
	let small = mean(0.3, 6.0);
	assert!(full > 20.0, "{full}");
	assert!((0.15..0.45).contains(&(small / full)), "{}", small / full);
	assert_eq!(mean(1.0, 60.0), 0.0, "unseen hours longer than the absence stop respawn");
}

// spec: P17. With redistribution on, an emptied area gets some zombies back; with it off, and respawn off, none.
#[test]
fn redistribution_refills_an_emptied_area_only_when_it_is_on() {
	let back = |hours: f64| {
		let mut scene = Scene::new(12, block(20, 2), options(|o| o.redistribute_hours = hours));
		scene.update(2.0, &area(20));
		scene.clear();
		scene.update(2.1, &area_at((100, 100), 20));
		scene.update(52.0, &area(20));
		scene.count()
	};
	assert!(back(12.0) > 0);
	assert_eq!(back(0.0), 0);
}

// spec: P22. A gunshot or an alarm brings zombies to the north row of the loaded area a few seconds later and moves none that are loaded; a helicopter brings none.
#[test]
fn console_events_bring_zombies_to_the_north_row_and_the_helicopter_none() {
	let mut scene = Scene::new(13, block(24, 2), PopulationOptions::default());
	let loaded = area_at((10, 50), 24);
	scene.update(2.0, &loaded);
	let before = scene.zombies();
	scene.population.console_event(ConsoleEvent::Chopper, 2.001);
	scene.update(2.2, &loaded);
	assert_eq!(scene.zombies(), before, "a helicopter brings nothing");
	scene.population.console_event(ConsoleEvent::Gunshot, 2.3);
	scene.population.console_event(ConsoleEvent::Alarm, 2.3);
	let soon = scene.update(2.31, &loaded);
	assert_eq!(soon.arrived, 0, "the arrivals take a few seconds");
	let report = scene.update(2.6, &loaded);
	assert!((2..=12).contains(&report.arrived), "{}", report.arrived);
	let north_row = loaded.iter().map(|chunk| chunk.1).min().unwrap_or(0);
	let after = scene.zombies();
	let new: Vec<_> = after.iter().filter(|z| !before.contains(z)).collect();
	assert_eq!(new.len(), report.arrived);
	assert!(new.iter().all(|z| chunk_of(z).1 == north_row));
	assert!(before.iter().all(|old| after.contains(old)), "no loaded zombie moved");
}

// spec: P10. A called horde appears whole at the border of the loaded area on its line, after 11 to 22 seconds, and has several outfits.
#[test]
fn a_horde_arrives_whole_at_the_border() {
	let mut scene = Scene::new(14, Table::default(), PopulationOptions::default());
	let loaded = area_at((0, 0), 24);
	scene.update(2.0, &loaded);
	scene.population.call_horde(30, ((250.0, 90.0), (96.0, 90.0)), 2.0);
	assert_eq!(scene.update(2.04, &loaded).arrived, 0);
	assert_eq!(scene.update(2.2, &loaded).arrived, 30);
	let east_edge = 24.0 * f64::from(CHUNK_SQUARES);
	let horde = scene.zombies();
	assert_eq!(horde.len(), 30);
	assert!(
		horde
			.iter()
			.all(|z| (east_edge - 2.0..east_edge).contains(&z.0) && (z.1 - 90.0).abs() <= 2.0)
	);
	let outfits: BTreeSet<_> = horde.iter().map(|z| z.2.clone()).collect();
	assert!(outfits.len() >= 4);
}

// time-and-determinism: the same seed and the same loads give the same zombies; another seed gives others.
#[test]
fn the_same_seed_gives_the_same_population() {
	let run = |seed: u64| {
		let mut scene = Scene::new(seed, block(20, 2), PopulationOptions::default());
		scene.update(2.0, &area(20));
		scene.update(3.0, &area_at((100, 100), 20));
		scene.update(60.0, &area(20));
		scene.zombies()
	};
	assert_eq!(run(21), run(21));
	assert_ne!(run(21), run(22));
}

// spec: P7. A sitting zombie sits beside a wall; here every square of the chunk has a wall on its north edge.
#[test]
fn a_sitting_zombie_is_beside_a_wall() {
	let catalog =
		flat_catalog(&[("floor_0", &[], &[]), ("wall_n_0", &["collideN", "cutN"], &["WallN"])]);
	let mut world = FlatWorld::new(catalog);
	for x in 0..16 {
		for y in 0..16 {
			let mut objects = vec![FlatObject::plain("floor_0")];
			if y == 5 || y == 11 {
				objects.push(FlatObject::plain("wall_n_0"));
			}
			world = world.with_square(SquarePos::new(x, y, 0), &objects);
		}
	}
	let mut scene = Scene::with_world(15, block(2, 2), options(|_| {}), world);
	let mut sitting = 0;
	let mut total = 0;
	for seed in 0..60 {
		scene.population = PopulationSystem::new(
			seed,
			PopulationOptions::default(),
			PopulationTunables::default(),
		);
		scene.clear();
		scene.update(2.0, &area(2));
		let mut query = scene.entities.query::<(&Position, &SitsAgainstWall)>();
		for (position, seat) in query.iter() {
			total += 1;
			if seat.0 {
				sitting += 1;
				let (x, y, _) = position.square();
				assert!([4, 5, 10, 11].contains(&y), "a seat at ({x}, {y}) is not beside a wall");
			}
		}
	}
	assert!(sitting > 0 && sitting < total / 2, "{sitting} of {total} sit");
}

// spec: P7 and the readers: only a zombie of the population keeps an outfit on record; one made by a script has none.
#[test]
fn a_zombie_made_by_a_script_is_recorded_without_an_outfit() {
	let mut scene = Scene::new(16, Table::default(), PopulationOptions::default());
	let (tunables, lore) = (ZombieTunables::default(), ZombieLore::STOCK);
	let mut rng = pz_core::WorldRng::from_seed(1);
	let bundle = crate::logic::new_zombie::new_zombie(
		&tunables,
		&lore,
		false,
		Position::middle_of_square(4, 4, 0),
		pz_actors::placement::Facing(0.0),
		&mut rng,
	);
	scene.entities.spawn(bundle);
	scene.update(2.0, &area(2));
	let away = scene.update(3.0, &area_at((50, 50), 2));
	assert_eq!(away.recorded, 1);
	scene.update(4.0, &area(2));
	let mut query = scene.entities.query::<With<(Entity, &ZombieLook), &ZombieStats>>();
	let looks: Vec<_> = query.iter().map(|(_, look)| look.outfit.0.clone()).collect();
	assert_eq!(looks, [String::new()]);
}

/// A rectangle of squares as a zombie-free place.
fn free_rectangle(
	low: (i32, i32),
	high: (i32, i32),
) -> pz_world::ZombieFreePlace {
	pz_world::ZombieFreePlace::Rectangle(pz_world::SquareArea::new(low, high))
}

fn stands_in(
	zombie: &(f64, f64, String, bool, f64),
	(low, high): ((i32, i32), (i32, i32)),
) -> bool {
	(f64::from(low.0)..f64::from(high.0)).contains(&zombie.0)
		&& (f64::from(low.1)..f64::from(high.1)).contains(&zombie.1)
}

// spec: live-start LS11. A registered place gets no new zombie while its time runs; the zombies of every other square are the ones an unregistered
// population makes.
#[test]
fn a_zombie_free_place_gets_no_zombie_and_the_rest_of_the_area_is_unchanged() {
	let free = ((8, 8), (40, 40));
	let mut plain = Scene::new(21, block(8, 10), PopulationOptions::default());
	plain.update(2.0, &area(8));
	let mut kept = Scene::new(21, block(8, 10), PopulationOptions::default());
	kept.population.register_zombie_free(free_rectangle(free.0, free.1), 3);
	let report = kept.update(2.0, &area(8));
	let expected: Vec<_> = plain.zombies().into_iter().filter(|z| !stands_in(z, free)).collect();
	assert!(expected.len() < plain.count(), "the unregistered world has zombies in the place");
	assert_eq!(kept.zombies(), expected);
	assert_eq!(report.kept_out, plain.count() - expected.len());
}

// spec: live-start LS11. The place is free for a time only: once its updates have run, a chunk that loads later gets its zombies there.
#[test]
fn a_zombie_free_place_is_free_only_for_its_updates() {
	let free = ((32, 0), (64, 32));
	let mut scene = Scene::new(22, block(8, 10), PopulationOptions::default());
	scene.population.register_zombie_free(free_rectangle(free.0, free.1), 1);
	scene.update(2.0, &area(4));
	scene.update(2.0, &area(8));
	assert!(
		scene.zombies().iter().any(|z| stands_in(z, free)),
		"the chunks that loaded after the time ran out hold zombies"
	);
}

// spec: live-start LS11, P3. With `Zombies` 6 nothing is made, registered place or not.
#[test]
fn with_no_zombies_a_registered_place_has_nothing_to_keep_out() {
	let mut scene = Scene::new(23, block(8, 10), options(|o| o.zombies = 6));
	scene.population.register_zombie_free(free_rectangle((0, 0), (64, 64)), 3);
	let report = scene.update(2.0, &area(8));
	assert_eq!((scene.count(), report.kept_out), (0, 0));
}
