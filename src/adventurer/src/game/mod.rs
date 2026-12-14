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
		Self {
			player: Player::new("Dieter".to_string())
		}
	}
}

pub fn run() {
	let mut game = init();
	main_loop(&mut game);
}

fn init() -> Game {
	println!("Start initialization");	
	let game = Game::new();
	println!("Initialization done");
	game
}

fn main_loop(game: &mut Game) {
	println!("{}", game.player.name());
	game.player.set_name("Dietalamor".to_string());
	println!("{}", game.player.name());
}