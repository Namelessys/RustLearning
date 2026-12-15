mod player;
mod traits;

use player::Player;
use traits::{Named, NamedMut, Greeter};

#[derive(Debug)]
struct Game {
	player: Player,
}

impl Game {
	fn new() -> Self {
		Self {
			player: Player::new("Dieter"),
		}
	}

	fn tick(&mut self) {
		println!("{}", self.player.name());
		self.player.set_name("Dietalamor");
		println!("{}", self.player.name());
		self.player.greet();
	}
}

pub fn run() {
	println!("Start initialization");
	let mut game = Game::new();
	println!("Initialization done");
	game.tick();
}
