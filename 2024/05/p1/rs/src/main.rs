use std::collections::{HashMap,HashSet};
use std::path::PathBuf;

fn get_path() -> PathBuf {
    let args: Vec<String> = std::env::args().collect();
    let name: &str;
    if args.len() <= 1 || args[1].len() == 0 {
        name = "example.txt"
    } else {
        name = args[1].as_str();
    }
    return PathBuf::from_iter(["..", "..", "..", "data", name]);
}

#[allow(dead_code)]
fn separate_with_commas(num: &usize) -> String {
    return num.to_string()
              .as_bytes()
              .rchunks(3)
              .rev()
              .map(std::str::from_utf8)
              .collect::<Result<Vec<&str>, _>>()
              .unwrap()
              .join(",");
}

type Dependencies = HashMap<usize, HashSet<usize>>;
type Pages = Vec<usize>;
type Updates = Vec<Pages>;
struct Data {
    deps: Dependencies,
    updates: Updates
}

fn get_data(path: &PathBuf) -> Result<Data, Box<dyn std::error::Error>> {
    println!("opening {:?}", path.canonicalize());

    let content = std::fs::read_to_string(path)?;
    let mut lines_iter = content.lines();

    //dependencies
    let mut deps: Dependencies = HashMap::new();
    while let Some(line) = lines_iter.next() {
        if line.is_empty() { break; }

        let (s1, s2) = line.split_once('|').expect("could split rules");
        let p1 = s1.parse::<usize>().expect("could not parse first value");
        let p2 = s2.parse::<usize>().expect("could not parse second value");

        if !deps.contains_key(&p1) {
            deps.insert(p1, HashSet::new());
        }
        let r = deps.get_mut(&p1).unwrap();
        if !r.contains(&p2) {
            r.insert(p2);
        }
    }

    //updates
    let mut updates: Updates = Vec::new();
    while let Some(line) = lines_iter.next() {
        if line.is_empty() { break; }

        let values = line.split(',')
                         .map(|s| s.parse::<usize>().expect("could not parse updates"))
                         .collect::<Pages>();
        updates.push(values);
    }

    return Ok(Data {
        deps,
        updates
    });
}

fn main() {
    let path = get_path();
    let Data{deps, updates} = get_data(&path).expect("could not get data due to error");

    let mut score = 0usize;
    for pages in updates {
        if pages.len() == 0 {
            panic!("no pages");
        } else if pages.len() % 2 != 1 {
            panic!("even number of pages");
        }

        let mut ok = true;
        for i in (1..pages.len()).rev() {
            if let Some(after) = deps.get(&pages[i]) {
                if pages[0..i].iter().any(|v| after.contains(v)) {
                    ok = false;
                    break;
                }
            }
        }

        if ok {
            score += pages[pages.len() / 2];
        }
    }

    println!("score={}", separate_with_commas(&score));
}
