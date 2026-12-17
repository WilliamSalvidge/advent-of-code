pub fn setup_fn(file_string: &str) -> Vec<Vec<&str>> {
    let mut file_lines = file_string.split("\n");

    let mut file_lines_vec: Vec<&str> = Vec::new();

    loop {
        match file_lines.next() {
            Some(line) => {
                if line.len() > 0 {
                    file_lines_vec.push(line)
                }
            }
            None => break,
        }
    }

    let mut grid: Vec<Vec<&str>> = Vec::new();

    let mut file_lines_iter = file_lines_vec.iter();

    loop {
        match file_lines_iter.next() {
            Some(line) => {
                let mut inner_vec: Vec<&str> = Vec::new();
                let mut inner_split = (*line).split("");
                loop {
                    match inner_split.next() {
                        Some(val) => {
                            if val.len() > 0 {
                                inner_vec.push(val);
                            }
                        }
                        None => {
                            // move ownership so hopefully does not get dropped
                            grid.push(inner_vec);
                            break;
                        }
                    }
                }
            }
            None => {
                break;
            }
        }
    }

    grid
}
