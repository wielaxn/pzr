//! The state machine of the client (spec/ui/boot-and-flow.md B3, B7, B11 to B17, B21 to B25): one frame runs on the screen the machine is on, in the
//! order of B7, and moves the machine to the next screen when the screen's update says so.

use pz_lua::{LuaError, Value};
use pz_lua_classes::support::client::screen_kind::ScreenKind;
use pz_ui::UiFrame;

use super::context::FlowContext;
use super::game_screen::{GameScreen, Leave, draw_world, enter_game, update_game};
use super::loading_draw::{draw_loading, tip_key};
use super::loading_step::{Loading, enter_loading};
use super::moodle_feed::share_moodle_levels;
use super::screen::Screen;
use super::title_background::{TitleBackground, draw_title_background};
use super::title_video::TitleVideo;
use crate::logic::boot::StartKind;
use crate::logic::frame::{
	FrameReport, begin_frame, fire_key_events, follow_display, process_text_queue,
	render_interface, sample_devices, update_interface,
};

/// The menu's per-update event, with the argument that is always 0 (B6).
const EVENT_FRONT_END_TICK: &str = "OnFETick";
/// The event after the whole frame is built, when the Lua switched render events on (B23).
const EVENT_RENDER_TICK: &str = "OnRenderTick";
/// The event of the main menu's entry (B6).
const EVENT_MAIN_MENU_ENTER: &str = "OnMainMenuEnter";
/// The interface sound that ends the loading screen (B15, spec/ui/ui-sounds.md U4).
const CLICK_TO_START_SOUND: &str = "UIClickToStart";
/// The mouse button that ends the loading screen (B15, edge cases: only the left button).
const LEFT_BUTTON: usize = 0;
/// The frame time a quick tip needs to change: the tick count of B15 d in seconds at thirty ticks a second.
const TIP_SEED_STEP_MS: f64 = 1000.0;

/// How the process ends when the Lua asks for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProcessExit {
	/// `getCore():quit()`: the options are saved and the process ends with code 0.
	Quit,
	/// `getCore():quitToDesktop()`: the window's close flag.
	QuitToDesktop,
}

/// The machine: the screen it is on and the state of that screen.
#[derive(Default)]
pub struct Machine {
	screen: Option<Screen>,
	loading: Option<Loading>,
	game: GameScreen,
	tip: Option<String>,
	tips_shown: usize,
	title: TitleBackground,
	title_video: TitleVideo,
}

impl Machine {
	/// A machine that starts on the main menu (the boot has entered it).
	pub fn at_main_menu() -> Machine {
		Machine {
			screen: Some(Screen::MainMenu),
			..Machine::default()
		}
	}

	/// The music reported its `Lightning` marker: the title screen flashes (spec/audio/ui.md UA6).
	pub fn lightning_marker(
		&mut self,
		now_ms: f64,
	) {
		self.title.lightning_marker(now_ms);
	}

	/// The screen the machine is on.
	pub fn screen(&self) -> Screen {
		self.screen.unwrap_or(Screen::MainMenu)
	}

	/// One frame at the time `now_ms`, in the order of B7.
	pub fn run_frame(
		&mut self,
		cx: &FlowContext<'_>,
		now_ms: f64,
	) -> Result<FrameReport, LuaError> {
		let mut report = FrameReport::default();
		begin_frame(cx.client, now_ms);
		sample_devices(cx.client);
		report.event_errors.extend(follow_display(cx.client, cx.events)?);
		let interface_runs = matches!(self.screen(), Screen::MainMenu | Screen::InGame);
		if interface_runs {
			share_moodle_levels(cx);
			report.event_errors.extend(fire_key_events(cx.lua, cx.client, cx.events)?);
			let updated = update_interface(cx.lua, cx.client, cx.events, now_ms)?;
			report.ticked = updated.ticked;
			report.parented_root = updated.parented_root;
			report.event_errors.extend(updated.event_errors);
		}
		self.update_screen(cx, &mut report, now_ms)?;
		self.draw_screen(cx, &mut report, now_ms)?;
		report.event_errors.extend(process_text_queue(cx.lua, cx.client, cx.events)?);
		if cx.client.render_event.get() {
			report.event_errors.extend(cx.fire(EVENT_RENDER_TICK, &[])?);
		}
		self.collect_requests(cx, &mut report);
		report.screen = self.screen();
		Ok(report)
	}

	/// The screen update (B7 step 7).
	fn update_screen(
		&mut self,
		cx: &FlowContext<'_>,
		report: &mut FrameReport,
		now_ms: f64,
	) -> Result<(), LuaError> {
		match self.screen() {
			Screen::MainMenu => self.update_main_menu(cx, report, now_ms),
			Screen::LoadingQueue => self.enter_loading_screen(cx, report),
			Screen::GameLoading => self.update_loading(cx, report, now_ms),
			Screen::InGame => self.update_in_game(cx, report),
		}
	}

	/// B6 and B11: a forced screen replaces the menu at once with no update of the menu; otherwise the menu's tick fires.
	fn update_main_menu(
		&mut self,
		cx: &FlowContext<'_>,
		report: &mut FrameReport,
		now_ms: f64,
	) -> Result<(), LuaError> {
		if let Some(kind) = cx.client.flow.take_forced() {
			return self.change_to(cx, report, kind, now_ms);
		}
		report.event_errors.extend(cx.fire(EVENT_FRONT_END_TICK, &[Value::Number(0.0)])?);
		if let Some(reset) = cx.client.flow.take_reset(true) {
			report.reset = Some(StartKind::AfterReset(reset.reason));
		}
		Ok(())
	}

	fn change_to(
		&mut self,
		cx: &FlowContext<'_>,
		report: &mut FrameReport,
		kind: ScreenKind,
		now_ms: f64,
	) -> Result<(), LuaError> {
		match kind {
			ScreenKind::LoadingQueue if cx.client.setup.borrow().is_tutorial() => {
				refuse_the_tutorial(cx, report);
			}
			ScreenKind::LoadingQueue => {
				self.title_video.leave(now_ms);
				self.enter_loading_queue(cx);
			}
			ScreenKind::MainMenu | ScreenKind::Terms => {
				self.screen = Some(Screen::MainMenu);
				report.event_errors.extend(cx.fire(EVENT_MAIN_MENU_ENTER, &[])?);
			}
		}
		Ok(())
	}

	/// The queue screen's entry (B12): the music moves to its loading state; a solo game has nothing to wait for.
	fn enter_loading_queue(
		&mut self,
		cx: &FlowContext<'_>,
	) {
		if let Some(sound) = cx.sound() {
			sound.title_left_for_loading(cx.music_volume_option());
		}
		self.screen = Some(Screen::LoadingQueue);
	}

	/// The queue screen returns `Continue` at its first update, which enters the loading screen (B12, B13).
	fn enter_loading_screen(
		&mut self,
		cx: &FlowContext<'_>,
		report: &mut FrameReport,
	) -> Result<(), LuaError> {
		cx.client.video.borrow_mut().close_all_but(self.title_video.object());
		let mut loading = enter_loading(cx)?;
		report.event_errors.extend(std::mem::take(&mut loading.errors));
		self.tip = tip_key(cx.client, 0);
		self.tips_shown = 0;
		self.loading = Some(loading);
		self.screen = Some(Screen::GameLoading);
		Ok(())
	}

	/// B13 to B16: the world is built a few events a frame; the click that ends the screen enters the game.
	fn update_loading(
		&mut self,
		cx: &FlowContext<'_>,
		report: &mut FrameReport,
		now_ms: f64,
	) -> Result<(), LuaError> {
		let frame_seconds = cx.client.frame_seconds.get().unwrap_or(0.0);
		let Some(loading) = self.loading.as_mut() else {
			return Ok(());
		};
		loading.step(cx, frame_seconds)?;
		report.event_errors.extend(std::mem::take(&mut loading.errors));
		let tips = loading.screen.tips_elapsed();
		if tips != self.tips_shown {
			self.tips_shown = tips;
			self.tip = tip_key(cx.client, (now_ms / TIP_SEED_STEP_MS) as u64);
		}
		let clicked = cx.client.input.mouse.borrow().is_pressed(LEFT_BUTTON);
		if loading.screen.can_end() && clicked {
			play_start_click(cx);
			self.loading = None;
			report.event_errors.extend(enter_game(cx)?);
			self.game = GameScreen::default();
			self.screen = Some(Screen::InGame);
		}
		Ok(())
	}

	fn update_in_game(
		&mut self,
		cx: &FlowContext<'_>,
		report: &mut FrameReport,
	) -> Result<(), LuaError> {
		let update = update_game(cx, &mut self.game)?;
		report.event_errors.extend(update.errors);
		match update.leave {
			Some(Leave::Menu) => report.reset = Some(StartKind::AfterGame),
			None => {}
		}
		Ok(())
	}

	/// The draw (B7 step 10) of the screen the update left the machine on.
	fn draw_screen(
		&mut self,
		cx: &FlowContext<'_>,
		report: &mut FrameReport,
		now_ms: f64,
	) -> Result<(), LuaError> {
		*cx.client.finished_background.borrow_mut() = UiFrame::default();
		match self.screen() {
			Screen::MainMenu => {
				let video = self.title_video.menu_frame(cx.client, now_ms);
				*cx.client.finished_background.borrow_mut() =
					video.unwrap_or_else(|| draw_title_background(cx.client, &self.title, now_ms));
				report.event_errors.extend(render_interface(cx.lua, cx.client, cx.events)?);
			}
			Screen::LoadingQueue => {
				self.draw_title_fade(cx, now_ms);
				blank_frame(cx);
			}
			Screen::GameLoading => {
				self.draw_title_fade(cx, now_ms);
				if let Some(loading) = &self.loading {
					draw_loading(cx.client, &loading.screen, self.tip.as_deref());
				}
			}
			Screen::InGame => {
				report.event_errors.extend(draw_world(cx)?);
				report.event_errors.extend(render_interface(cx.lua, cx.client, cx.events)?);
			}
		}
		Ok(())
	}

	/// The title video fading out under the loading screen after the menu was left (spec/ui/video.md VD11).
	fn draw_title_fade(
		&mut self,
		cx: &FlowContext<'_>,
		now_ms: f64,
	) {
		if let Some(frame) = self.title_video.leaving_frame(cx.client, now_ms) {
			*cx.client.finished_background.borrow_mut() = frame;
		}
	}

	/// The Lua's requests that end the frame: quitting from the menu, the window's close flag, and a reset of the Lua world.
	fn collect_requests(
		&mut self,
		cx: &FlowContext<'_>,
		report: &mut FrameReport,
	) {
		let flow = &cx.client.flow;
		if flow.quit_to_desktop.replace(false) {
			report.exit = Some(ProcessExit::QuitToDesktop);
		}
		if self.screen() == Screen::MainMenu && flow.quit.replace(false) {
			let _ = cx.client.options.borrow_mut().save();
			report.exit = Some(ProcessExit::Quit);
		}
		if report.reset.is_none()
			&& let Some(reset) = flow.take_reset(false)
		{
			report.reset = Some(StartKind::AfterReset(reset.reason));
		}
	}
}

/// The tutorial's start: no world is built, the menu is made again.
const TUTORIAL_NOT_BUILT: &str = "the tutorial is not built yet: back to the main menu";

// pzr:dev D640 a start of the tutorial builds no world: one line says so and the main menu is made again
fn refuse_the_tutorial(
	cx: &FlowContext<'_>,
	report: &mut FrameReport,
) {
	cx.client.log_line(TUTORIAL_NOT_BUILT.to_owned());
	eprintln!("{TUTORIAL_NOT_BUILT}");
	report.reset = Some(StartKind::AfterGame);
}

/// The click that ends the loading screen plays the interface sound `UIClickToStart` (B15).
fn play_start_click(cx: &FlowContext<'_>) {
	if let Some(api) = cx.api {
		api.play_engine_ui_sound(CLICK_TO_START_SOUND);
	}
}

/// A frame with nothing drawn: the queue screen draws nothing.
fn blank_frame(cx: &FlowContext<'_>) {
	cx.client.frame.borrow_mut().items.clear();
	let finished = cx.client.frame.borrow_mut().take();
	*cx.client.finished_frame.borrow_mut() = finished;
}
