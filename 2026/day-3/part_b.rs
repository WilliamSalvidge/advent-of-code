use std::ops::Index;
// keep going across until horizontal + vertical > grid rows

pub fn part_b_solution(grid: &Vec<Vec<&str>>) -> i32 {
    let mut total_angled_squares = 0;

    let mut grid_lines = grid.iter().enumerate();

    loop {
        match grid_lines.next() {
            Some((row_idx, line)) => {
                let mut line_iterator = line.iter().enumerate();
                loop {
                    match line_iterator.next() {
                        Some((col_idx, col_str)) => {
                            if *col_str == "#" {
                                if col_idx + 1 == line.len() {
                                    continue;
                                }
                                let mut down_range = 1..(col_idx + 1);
                                let mut break_out = false;
                                while !break_out {
                                    match down_range.next() {
                                        Some(val) => {
                                            let how_far_down = row_idx + val;
                                            if how_far_down >= grid.len() {
                                                // gone beyond the grid
                                                break_out = true;
                                                continue;
                                            }
                                            let next_line =
                                                &Index::index(grid, how_far_down)[col_idx + 1..];
                                            let mut next_line_iter = next_line.iter().enumerate();
                                            loop {
                                                match next_line_iter.next() {
                                                    Some((new_idx, hopeful_hash)) => {
                                                        if *hopeful_hash == "#" {
                                                            let horizontal = new_idx + 1;
                                                            let vertical = val;
                                                            let third_down =
                                                                row_idx + horizontal + vertical;
                                                            let third_across: i32 = col_idx as i32
                                                                + (horizontal as i32
                                                                    - vertical as i32);
                                                            if third_down >= grid.len() {
                                                                continue;
                                                            }
                                                            let fourth_back =
                                                                col_idx as i32 - vertical as i32;
                                                            let fourth_down =
                                                                row_idx as i32 + horizontal as i32;
                                                            if fourth_back < 0 {
                                                                continue;
                                                            }
                                                            let third = *Index::index(
                                                                Index::index(grid, third_down),
                                                                third_across as usize,
                                                            );
                                                            let fourth = *Index::index(
                                                                Index::index(
                                                                    grid,
                                                                    fourth_down as usize,
                                                                ),
                                                                fourth_back as usize,
                                                            );
                                                            if third == "#" && fourth == "#" {
                                                                println!(
                                                                    "square [({}, {}), ({}, {}), ({}, {}), ({}, {})]",
                                                                    row_idx,
                                                                    col_idx,
                                                                    how_far_down,
                                                                    new_idx + col_idx + 1,
                                                                    third_down,
                                                                    third_across,
                                                                    fourth_down,
                                                                    fourth_back
                                                                );
                                                                total_angled_squares =
                                                                    total_angled_squares + 1;
                                                            }
                                                        }
                                                    }
                                                    None => break,
                                                }
                                            }
                                        }
                                        None => {
                                            break_out = true;
                                        }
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

    println!("total angled squares {}", total_angled_squares);

    total_angled_squares
}
