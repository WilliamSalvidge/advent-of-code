use std::fs::read_to_string;

fn main() {
    let file_res = read_to_string("./input.txt");

    let file = match file_res {
        Ok(contents) => contents,
        Err(_) => panic!("failed to read file"),
    };

    let file_str_slice = &file[..];

    let mut split_iter = file_str_slice.split("\n");

    let program = match split_iter.next() {
        Some(newline_removed) => newline_removed,
        None => "end",
    };

    let mut program_split_iter = program.split("");

    let mut program_vec: Vec<&str> = Vec::new();
    loop {
        let program_list_elem = program_split_iter.next();
        match program_list_elem {
            Some(val) => {
                if val != "" {
                    program_vec.push(val)
                }
            }
            None => break,
        }
    }

    println!("{:?}", program_vec);

    let input = vec!["r", "o", "y", "g", "b", "v"];

    let mut current_start = 1;
    let mut result = 0;

    let mut program_iter = program_vec.iter();

    loop {
        match program_iter.next() {
            Some(program_entry) => {
                print!("program: {}\n", program_entry);
                print!("current_start: {}\n", current_start);
                print!("current_result: {}\n", result);
                let input_vec_slice = &input[current_start..];
                let mut input_vec_slice_iter = input_vec_slice.iter();
                let mut count = 0;
                let mut found = false;
                loop {
                    match input_vec_slice_iter.next() {
                        Some(val) => {
                            print!("input first loop: {}\n", val);
                            if *val == *program_entry {
                                count = count + 1;
                                print!("travelled: {}\n", count);
                                current_start = current_start + count;
                                result = result + count;
                                found = true;
                                break;
                            } else {
                                count = count + 1;
                            }
                        }
                        None => break,
                    }
                }
                if !found {
                    current_start = 0;
                    let mut temp = 0;
                    let whole_input = &input[current_start..];
                    let mut whole_input_iter = whole_input.iter();
                    loop {
                        match whole_input_iter.next() {
                            Some(val) => {
                                print!("input second loop: {}\n", val);
                                if *val == *program_entry {
                                    count = count + 1;
                                    temp = temp + 1;
                                    print!("travelled: {}\n", count);
                                    result = result + count;
                                    current_start = current_start + temp;
                                    break;
                                } else {
                                    count = count + 1;
                                    temp = temp + 1;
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

    println!("{}", result);
}
