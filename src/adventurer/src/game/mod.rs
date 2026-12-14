mod traits;
mod player;

use traits::{
	Named, NamedMut,
};
use player::Player;

struct Game {
	player: Player,
}

impl Game {
	fn new() -> Self {
		println!("Start initialization");	
		let game = Self {
			player: Player::new("Dieter")
		};
		println!("Initialization done");
		game
	}
	
	fn tick(&mut self) {
		println!("{}", self.player.name());
		self.player.set_name("Dietalamor");
		println!("{}", self.player.name());
	}
}

impl Default for Game {
	fn default() -> Self {
		Self::new()
	}
}

pub fn run() {
	Game::default().tick();
}