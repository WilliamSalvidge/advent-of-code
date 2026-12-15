use std::ops::{Index, IndexMut, Range};

fn scorer(left: &str, right: &str, val: &str, vals: [&str; 5], score: &mut i32) -> bool {
    if *left == *val {
        if *right == **Index::index(&vals, 0) {
            *score = *score + 1;
        }
        if *right == **Index::index(&vals, 1) {
            *score = *score + 2;
        }
        if *right == **Index::index(&vals, 2) {
            *score = *score + 3;
        }
        if *right == **Index::index(&vals, 3) {
            *score = *score + 4;
        }
        if *right == **Index::index(&vals, 4) {
            *score = *score + 5;
        }
        return true;
    }
    false
}

// main function has a string
// program is a mutable vector of string slices
// it is mutable the underlying string is not!
// so we can move around the references
//
// rust docs for indexing say that
// https://doc.rust-lang.org/std/ops/trait.Index.html
// https://doc.rust-lang.org/std/ops/trait.IndexMut.html
// thing[i] is equal to *thing.index(i) or *thing.index_mut(i) depending on whether thing is mutable
// and being mutated (written not just read)
//

// a = &str it will be a copy of the reference in the vector
// both a and thing[i] point to the same thing.
// That underlying thing cannot change while both are valid
// next_index = a copy of the the ref at thing[i + 1];
//
// *IndexMut::index_mut(program, i)
// returns a &mut &str or a refernce which can use to mutate the underlying thing
// So
// go to mutable string slice address and assign a copy of *Index::index(program, i + 1);

fn sorter(program: &mut Vec<&str>, start: i32, order: [&str; 5]) -> i32 {
    let mut range = Range {
        start: start,
        end: program.len() as i32 - 1,
    };
    let mut end_index = program.len() as i32 - 1;
    let mut done = false;

    let mut next_start: i32 = 0;

    while !done {
        match range.next() {
            Some(num) => {
                println!("outer {}", num);
                let mut inner_range = Range {
                    start: start,
                    end: end_index,
                };
                let mut inner_done = false;
                while !inner_done {
                    match inner_range.next() {
                        Some(i) => {
                            println!("inner {}", i);
                            let a = *Index::index(program, i);
                            if *a == **Index::index(&order, 0) {
                                continue;
                            }
                            if *a == **Index::index(&order, 1) {
                                let next_index = *Index::index(program, i + 1);
                                if *next_index == *("r") {
                                    *IndexMut::index_mut(program, i) = next_index;
                                    *IndexMut::index_mut(program, i + 1) = a;
                                }
                                continue;
                            }
                            if *a == *("y") {
                                let next_index = *Index::index(program, i + 1);
                                if *next_index == *("r") || *next_index == *("o") {
                                    *IndexMut::index_mut(program, i) = next_index;
                                    *IndexMut::index_mut(program, i + 1) = a;
                                }
                                continue;
                            }
                            if *a == *("g") {
                                let next_index = *Index::index(program, i + 1);
                                if *next_index == *("r")
                                    || *next_index == *("o")
                                    || *next_index == *("y")
                                {
                                    *IndexMut::index_mut(program, i) = next_index;
                                    *IndexMut::index_mut(program, i + 1) = a;
                                }
                                continue;
                            }
                            if *a == *("b") {
                                let next_index = *Index::index(program, i + 1);
                                if *next_index == *("r")
                                    || *next_index == *("o")
                                    || *next_index == *("y")
                                    || *next_index == *("b")
                                {
                                    *IndexMut::index_mut(program, i) = next_index;
                                    *IndexMut::index_mut(program, i + 1) = a;
                                }
                                continue;
                            }
                            if *a == *("v") {
                                let next_index = *Index::index(program, i + 1);
                                *IndexMut::index_mut(program, i) = next_index;
                                *IndexMut::index_mut(program, i + 1) = a;
                                continue;
                            }
                        }
                        None => {
                            inner_done = true;
                            end_index = end_index - 1;
                        }
                    };
                }
            }
            None => {
                done = true;
            }
        };
    }
    next_start
}

pub fn part_b_solution(program: &mut Vec<&str>) {
    println!("{:?}", program);
    println!("{}", program.len());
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
                while !inner_done {
                    match inner_range.next() {
                        Some(i) => {
                            println!("inner {}", i);
                            let a = *Index::index(program, i);
                            if *a == *("r") {
                                continue;
                            }
                            if *a == *("o") {
                                let next_index = *Index::index(program, i + 1);
                                if *next_index == *("r") {
                                    *IndexMut::index_mut(program, i) = next_index;
                                    *IndexMut::index_mut(program, i + 1) = a;
                                }
                                continue;
                            }
                            if *a == *("y") {
                                let next_index = *Index::index(program, i + 1);
                                if *next_index == *("r") || *next_index == *("o") {
                                    *IndexMut::index_mut(program, i) = next_index;
                                    *IndexMut::index_mut(program, i + 1) = a;
                                }
                                continue;
                            }
                            if *a == *("g") {
                                let next_index = *Index::index(program, i + 1);
                                if *next_index == *("r")
                                    || *next_index == *("o")
                                    || *next_index == *("y")
                                {
                                    *IndexMut::index_mut(program, i) = next_index;
                                    *IndexMut::index_mut(program, i + 1) = a;
                                }
                                continue;
                            }
                            if *a == *("b") {
                                let next_index = *Index::index(program, i + 1);
                                if *next_index == *("r")
                                    || *next_index == *("o")
                                    || *next_index == *("y")
                                    || *next_index == *("b")
                                {
                                    *IndexMut::index_mut(program, i) = next_index;
                                    *IndexMut::index_mut(program, i + 1) = a;
                                }
                                continue;
                            }
                            if *a == *("v") {
                                let next_index = *Index::index(program, i + 1);
                                *IndexMut::index_mut(program, i) = next_index;
                                *IndexMut::index_mut(program, i + 1) = a;
                                continue;
                            }
                        }
                        None => {
                            inner_done = true;
                            end_index = end_index - 1;
                        }
                    };
                }
            }
            None => {
                done = true;
            }
        };
    }

    let mut score = 0;

    let mut program_range = Range {
        start: 0,
        end: program.len() - 1,
    };

    loop {
        match program_range.next() {
            Some(index) => {
                let left = *Index::index(program, index);
                let right = *Index::index(program, index + 1);
                if *left == *right {
                    score = score + 6;
                    continue;
                }
                if scorer(left, right, "r", ["o", "y", "g", "b", "v"], &mut score) {
                    continue;
                }
                if scorer(left, right, "o", ["y", "g", "b", "v", "r"], &mut score) {
                    continue;
                }
                if scorer(left, right, "y", ["g", "b", "v", "r", "o"], &mut score) {
                    continue;
                }
                if scorer(left, right, "g", ["b", "v", "r", "o", "y"], &mut score) {
                    continue;
                }
                if scorer(left, right, "b", ["v", "r", "o", "y", "g"], &mut score) {
                    continue;
                }
                if scorer(left, right, "v", ["r", "o", "y", "g", "b"], &mut score) {
                    continue;
                }
            }
            None => break,
        }
    }

    println!("score {}", score)
    /*
    let mut i = 0;
    while i < (program.len() - 1) {
        // program is a mutable ref
        // but here index takes an immutable ref to program
        // so we cannot move parts of copy around while index is being called
        // after is done we can.
        // But only because of the deref *
        // Its also important that the ref
        // is copy so that we don't move ownership out of the program vector
        let a = *Index::index(program, i);
        if *a == *("r") {
            i = i + 1;
            continue;
        }
        if *a == *("o") {
            let next_index = *Index::index(program, i + 1);
            if *next_index == *("r") {
                *IndexMut::index_mut(program, i) = next_index;
                *IndexMut::index_mut(program, i + 1) = a;
            }
            i = i + 1;
            continue;
        }
        if *a == *("y") {
            let next_index = *Index::index(program, i + 1);
            if *next_index == *("r") || *next_index == *("o") {
                *IndexMut::index_mut(program, i) = next_index;
                *IndexMut::index_mut(program, i + 1) = a;
            }
            i = i + 1;
            continue;
        }
        if *a == *("g") {
            let next_index = *Index::index(program, i + 1);
            if *next_index == *("r") || *next_index == *("o") || *next_index == *("y") {
                *IndexMut::index_mut(program, i) = next_index;
                *IndexMut::index_mut(program, i + 1) = a;
            }
            i = i + 1;
            continue;
        }
        if *a == *("b") {
            let next_index = *Index::index(program, i + 1);
            if *next_index == *("r")
                || *next_index == *("o")
                || *next_index == *("y")
                || *next_index == *("b")
            {
                *IndexMut::index_mut(program, i) = next_index;
                *IndexMut::index_mut(program, i + 1) = a;
            }
            i = i + 1;
            continue;
        }
        if *a == *("v") {
            let next_index = *Index::index(program, i + 1);
            *IndexMut::index_mut(program, i) = next_index;
            *IndexMut::index_mut(program, i + 1) = a;
            i = i + 1;
            continue;
        }
        i = i + 1;
    }

    let mut program_iter = (*program).iter_mut();

    let mut i = 0;
    while i < (*program).len() {
        let program_next = program_iter.next();
        match program_next {
            Some(thing) => match (*thing) {
                "r" => {}
                "o" => {}
                "b" => {}
                "g" => {}
                "y" => {}
                "v" => {}
            },
            None => {}
        }
    }
    */
}
