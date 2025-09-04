use std::env;
mod counter;
mod hello_world;

fn usage(name: &str) -> ! {
    panic!("Usage: {name} <hello|count>")
}

fn main() {
    let mut argv = env::args();
    let arg0 = argv.next().unwrap();
    let Some(project) = argv.next() else { usage(&arg0) };
    match project.as_str() {
        "hello" => hello_world::main().unwrap(),
        "count" => counter::main().unwrap(),
        _ => usage(&arg0),
    }
}
