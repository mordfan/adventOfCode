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

fn get_data(path: &PathBuf) -> Result<usize, Box<dyn std::error::Error>> {
    println!("opening {:?}", path.canonicalize());

    let content: Vec<Vec<char>> = std::fs::read_to_string(path)?.lines()
                                                                .map(|line| line.chars().collect())
                                                                .collect();

    let rows: usize = content.len();
    let cols: usize = content[0].len();

    let mut ret = 0usize;

    for r in 1..rows-1 {
        for c in 1..cols-1 {
            if content[r][c] != 'A' { continue; }

            if ((content[r-1][c-1] == 'M' && content[r+1][c+1] == 'S') ||
                (content[r-1][c-1] == 'S' && content[r+1][c+1] == 'M')) &&
               ((content[r+1][c-1] == 'M' && content[r-1][c+1] == 'S') ||
                (content[r+1][c-1] == 'S' && content[r-1][c+1] == 'M')) {
                    ret += 1;
                }
        }
    }

    return Ok(ret);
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

fn main() {
    let path = get_path();
    let data = get_data(&path).expect("could not get data due to error");

    println!("{}", separate_with_commas(&data));
}
