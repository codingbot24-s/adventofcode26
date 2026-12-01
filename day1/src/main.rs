use std::{
    collections::{BTreeMap, HashMap},
    fs,
};

fn main() -> std::io::Result<()> {
    // AOC DAY 1 puzzle 1 solution
    //let content = fs::read_to_string("input.txt")?;

    //let mut id_freq: HashMap<&str, u8> = HashMap::new();

    //for line in content.lines() {
    //    let count = id_freq.entry(line).or_insert(0);
    //    *count += 1;
    //}

    //let b_len = id_freq.len();
    //let mut v: Vec<Vec<u16>> = vec![Vec::new(); b_len];

    //for (id, freq) in id_freq {
    //    if let Some(inner) = v.get_mut(usize::from(freq)) {
    //        let num = id.parse::<u16>().expect("Not a valid u8");
    //        inner.push(num);
    //    }
    //}

    //for i in 0..b_len {
    //    let inner = &v[i];
    //    if inner.len() == 0 {
    //        continue;
    //    }

    //    for j in 0..inner.len() {
    //        println!("on i = {} we have {}", i, inner[j]);
    //    }
    //}

    Ok(())
}
