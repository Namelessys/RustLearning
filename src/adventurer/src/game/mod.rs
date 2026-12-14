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
		println!("Start initialization");
		let game = Self {
			player: Player::new("Dieter"),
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

pub fn run() {
	let mut game = Game::new();
	game.tick();
	
	println!("{:#?}", game);
}
