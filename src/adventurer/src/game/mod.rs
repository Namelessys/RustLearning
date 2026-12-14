mod player;
mod traits;

use player::Player;
use traits::{Named, NamedMut};

#[derive(Debug)]
struct Game {
	player: Player,
}

impl Game {
	fn new() -> Self {
		let game = Self {
			player: Player::new("Dieter"),
		};
		game
	}

	fn tick(&mut self) {
		println!("{}", self.player.name());
		self.player.set_name("Dietalamor");
		println!("{}", self.player.name());
	}
}

pub fn run() {
	println!("Start initialization");
	let mut game = Game::new();
	println!("Initialization done");
	game.tick();
}
