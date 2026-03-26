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
    let regular = ['X', 'M', 'A', 'S'];
    let reversed = ['S', 'A', 'M', 'X'];
    let slice_horizontal = [(0,0),(0,1),(0,2),(0,3)];
    let slice_vertical = [(0,0),(1,0),(2,0),(3,0)];
    let slice_diagonal = [(0,0),(1,1),(2,2),(3,3)];

    let mut ret = 0usize;

    for r in 0..rows {
        for c in 0..cols {
            if content[r][c] != 'X' { continue; }

            //east
            if c < cols-3 {
                let slice = slice_horizontal.map(|(sr, sc)| content[r+sr][c+sc]);
                if slice == regular {
                    ret += 1;
                } else if slice == reversed {
                    ret += 1;
                }
            }

            //west
            if c > 2 {
                let slice = slice_horizontal.map(|(sr, sc)| content[r-sr][c-sc]);
                if slice == regular {
                    ret += 1;
                } else if slice == reversed {
                    ret += 1;
                }
            }

            //south
            if r < rows-3 {
                let slice = slice_vertical.map(|(sr, sc)| content[r+sr][c+sc]);
                if slice == regular {
                    ret += 1;
                } else if slice == reversed {
                    ret += 1;
                }
            }

            //north
            if r > 2 {
                let slice = slice_vertical.map(|(sr, sc)| content[r-sr][c-sc]);
                if slice == regular {
                    ret += 1;
                } else if slice == reversed {
                    ret += 1;
                }
            }

            //north-east
            if r > 2 && c < cols-3 {
                let slice = slice_diagonal.map(|(sr, sc)| content[r-sr][c+sc]);
                if slice == regular {
                    ret += 1;
                } else if slice == reversed {
                    ret += 1;
                }
            }

            //north-west
            if r > 2 && c > 2 {
                let slice = slice_diagonal.map(|(sr, sc)| content[r-sr][c-sc]);
                if slice == regular {
                    ret += 1;
                } else if slice == reversed {
                    ret += 1;
                }
            }

            //south-east
            if r < rows-3 && c < cols-3 {
                let slice = slice_diagonal.map(|(sr, sc)| content[r+sr][c+sc]);
                if slice == regular {
                    ret += 1;
                } else if slice == reversed {
                    ret += 1;
                }
            }

            //south-west
            if r < rows-3 && c > 2 {
                let slice = slice_diagonal.map(|(sr, sc)| content[r+sr][c-sc]);
                if slice == regular {
                    ret += 1;
                } else if slice == reversed {
                    ret += 1;
                }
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
