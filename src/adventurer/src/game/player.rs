use super::traits::{Named, NamedMut, Greeter};

#[derive(Debug)]
pub struct Player {
	name: String,
}

impl Player {
	pub fn new(name: impl Into<String>) -> Self {
		Self { name: name.into() }
	}
}

impl Named for Player {
	fn name(&self) -> &str {
		&self.name
	}
}

impl NamedMut for Player {
	fn set_name(&mut self, name: impl Into<String>) {
		self.name = name.into();
	}
}

impl Greeter for Player {
	fn greet(&self) {
		println!("Hi, my name is {}", self.name());
	}
}