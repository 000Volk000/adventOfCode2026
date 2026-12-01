use std::collections::HashMap;
use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut file = File::open("data/input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let mut map = HashMap::<&str, u32>::new();

    for line in contents.lines() {
        let n = map.get(line).copied().unwrap_or(0);
        map.insert(line, n + 1);
    }

    let mut n1: (&str, u32) = ("", u32::MAX);
    let mut n2: (&str, u32) = ("", u32::MAX);
    let mut n3: (&str, u32) = ("", u32::MAX);
    for (key, value) in map {
        if n1.1 > value {
            n3 = n2;
            n2 = n1;
            n1 = (key, value);
        } else if n2.1 > value {
            n3 = n2;
            n2 = (key, value);
        } else if n3.1 > value {
            n3 = (key, value);
        }
    }

    println!(
        "{}",
        n1.0.parse::<u32>().unwrap() * n2.0.parse::<u32>().unwrap() * n3.0.parse::<u32>().unwrap()
    );

    Ok(())
}
