use std::{fs, vec};

static mut curr_pos: u64 = 0;

fn travel(c: &char, travel: &mut u64) {
    let waypoints = String::from("roygbv");

    let mut i = unsafe { curr_pos };
    let mut target_found = false;
    loop {
        i += 1;
        *travel += 1;

        if i == 6 {
            i = 0;
        }

        if *c == waypoints.chars().nth(i as usize).unwrap() {
            break;
        }
    }
    unsafe {
        curr_pos = i;
    }
}

fn convert(s: String) {
    let mut vector = Vec::new();
    let order = String::from("rvbgyo");

    for target in order.chars() {
        for c in s.chars() {
            if c == target {
                vector.push(c);
            }
        }
    }

    let mut t = 0;
    for c in vector {
        travel(&c, &mut t);
    }

    println!("travel = {}", t);
}

fn main() -> std::io::Result<()> {
    let mut content = fs::read_to_string("input.txt")?;

    convert(content);
    Ok(())
}
