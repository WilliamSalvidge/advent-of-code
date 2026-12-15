// ["r", "o", "y", "g", "b", "v"]
// sort r's to the front
// sort v's to the front
// sort o's to the front
// sort b's to the front
// sort y's to the front
// sort g's to the front
//
// bubble sort the whole array
// bubble sort the array from just after the last r
// bubble sort the array from just after the last v
//

use std::ops::{Index, IndexMut, Range};

fn bubble(program: &mut [&str], winner: &str) -> &mut [&str] {
    let mut range = Range {
        start: 0,
        end: program.len() - 1,
    };
    let mut end_index = program.len() - 1;
    let mut done = false;

    while !done {
        match range.next() {
            Some(num) => {
                println!("outer {}", num);
                let mut inner_range = Range {
                    start: 0,
                    end: end_index,
                };
                let mut inner_done = false;
                match inner_range.next() {
                    Some(i) => {
                        println!("inner {}", i);
                        let a = *Index::index(program, i);
                    }
                    None => {
                        inner_done = true;
                        end_index = end_index - 1;
                    }
                }
            }
            None => {
                done = true;
            }
        }
    }

    let a = vec!["a"];
    &mut a[..]
}

pub fn part_d_solution(program: &mut Vec<&str>) {}
