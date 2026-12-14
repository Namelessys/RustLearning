#[allow(unused)]
enum Val {
	Int(i32),
	Text(String),
}

pub fn test() {	
	let test = Val::Int(3);
	println!("TEST");
	match test {
		Val::Int(i) => println!("Is Int: {}", i),
		_ => println!("Nothing"),
	}
}

