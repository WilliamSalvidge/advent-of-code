pub fn part_a_solution(grid_vec: &Vec<Vec<&str>>) -> i32 {
    let mut total_squares = 0;
    let lines_iter = grid_vec.iter();
    let mut lines_enumeration = lines_iter.enumerate();

    loop {
        match lines_enumeration.next() {
            Some((index, line)) => {
                // println!("line {}", index);
                let mut line_iter = line.iter().enumerate();
                loop {
                    match line_iter.next() {
                        Some((num, line_val)) => {
                            // println!("line {} inner index {}", index, num);
                            if num < (line.len() - 1) && *line_val == "#" {
                                let line_again = &(*line)[(num + 1)..];
                                let mut line_again_iter = line_again.iter().enumerate();
                                loop {
                                    match line_again_iter.next() {
                                        Some((next_num, next_val)) => {
                                            /*
                                            println!(
                                                "line {} inner index {} and {}",
                                                index, num, next_num
                                            );
                                            */
                                            if *next_val == "#" {
                                                let distance = next_num + 1;
                                                let inside = grid_vec.len() as i32
                                                    - (index as i32 + distance as i32)
                                                    > 0;
                                                if inside
                                                    && grid_vec[index + distance][num] == "#"
                                                    && grid_vec[index + distance][num + distance]
                                                        == "#"
                                                {
                                                    total_squares = total_squares + 1;
                                                }
                                            }
                                        }
                                        None => break,
                                    }
                                }
                            }
                        }
                        None => break,
                    }
                }
            }
            None => break,
        }
    }

    println!("total squares {}", total_squares);
    total_squares
}
