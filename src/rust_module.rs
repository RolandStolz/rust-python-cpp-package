use cpp_rust_module::cr::{Lanelet, Point, State};

pub fn print_point(p: &Point) {
    println!("from fn print_point: ({}, {})", p.x, p.y);
}

pub fn print_state(s: &State) {
    println!(
        "from fn print_state: position=({}, {}), orientation={}, velocity={}, time={}",
        s.position.x, s.position.y, s.orientation, s.velocity, s.time
    );
}

pub fn print_lanelet(l: &Lanelet) {
let left = l.get_left();
      let right = l.get_right();
      print!("Lanelet: id={}, left=[", l.get_id()); // or whatever id accessor exists
      for p in left.iter() { print!("({},{}, addr {:p}) ", p.x, p.y, &p); }
      print!("], right=[");
      for p in right.iter() { print!("({},{}, addr {:p}) ", p.x, p.y, &p); }
      println!("]");
}