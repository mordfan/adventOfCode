use std::collections::{HashMap,HashSet, VecDeque};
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

///Key is a page number that should appear after these in Value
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

        if !deps.contains_key(&p2) {
            deps.insert(p2, HashSet::new());
        }
        if let Some(r) = deps.get_mut(&p2) && !r.contains(&p1) {
            r.insert(p1);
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

fn topological_sort(dependencies: &HashMap<usize, HashSet<usize>>) -> Option<Vec<usize>> {
    //source: https://github.com/taylorjohn/rust/blob/main/topological-sort-md.md
    let mut sorted = Vec::<usize>::new();

    let mut indegree: HashMap<usize, usize> = dependencies.keys().map(|&k| (k, 0)).collect();
    for neighbors in dependencies.values() {
        for &n in neighbors {
            *indegree.entry(n).or_insert(0) += 1;
        }
    }

    let mut queue: VecDeque<usize> =
        indegree.iter()
                .filter_map(|(&node, &degree)| (degree == 0).then_some(node))
                .collect();

    while let Some(node) = queue.pop_front() {
        sorted.push(node);

        if let Some(neighbors) = dependencies.get(&node) {
            for &n in neighbors {
                let degree = indegree.get_mut(&n).unwrap();
                *degree -= 1;
                if *degree == 0 {
                    queue.push_back(n);
                }
            }
        }
    }

    if sorted.len() == dependencies.len() {
        return Some(sorted)
    }

    return None;
}

fn main() {
    let path = get_path();
    let Data{deps, updates} = get_data(&path).expect("could not get data due to error");
    let mut score_ok = 0usize;
    let mut score_not_ok = 0usize;

    for pages in updates {
        if pages.len() == 0 {
            panic!("no pages");
        } else if pages.len() % 2 != 1 {
            panic!("even number of pages");
        }

        //prepare graph
        let mut graph: Dependencies =
            pages.iter()
                 .map(|&p| (p, HashSet::<usize>::new()))
                 .collect();

        for (key, values) in &deps {
            if let Some(g) = graph.get_mut(&key) {
                g.extend(values.iter().filter(|&f| pages.contains(f)));
            }
        }

        //sort it
        let mut sorted = topological_sort(&graph).expect("circular dependencies detected");
        sorted.reverse(); //so theese with the least dependencies at the end

        if pages == sorted {
            score_ok += sorted[sorted.len() / 2];
        } else {
            score_not_ok += sorted[sorted.len() / 2];
        }
    }

    println!("ok={}", separate_with_commas(&score_ok));
    println!("not_ok={}", separate_with_commas(&score_not_ok));
}
