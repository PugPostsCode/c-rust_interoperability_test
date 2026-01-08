/*
	Simple c interoperation test.
*/
mod bindings_greet;
use bindings_greet::greet;

// main
fn main() {
	unsafe {
		match greet("world") {
			Ok(_) => println!("Greet successful!"),
			Err(_) => println!("Greet failed :(")
		};
	}
}