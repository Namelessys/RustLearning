pub trait Named {
	fn name(&self) -> &str;
}

pub trait NamedMut: Named {
	fn set_name(&mut self, name: impl Into<String>);
}

pub trait Greeter: Named {
	fn greet(&self) {
		println!("Name: {}", self.name());
	}
}