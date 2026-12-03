use std::fs::read_to_string;

fn main() {
    let file_res = read_to_string("./test.txt");

    let file = match file_res {
        Ok(contents) => contents,
        Err(_) => panic!("failed to read file"),
    };

    let file_str_slice = &file[..];

    let mut split_iter = file_str_slice.split("\n");

    let input = match split_iter.next() {
        Some(newline_removed) => newline_removed,
        None => "end",
    };

    let program = match split_iter.next() {
        Some(newline_removed) => newline_removed,
        None => "end",
    };

    let mut input_split_iter = input.split("");

    let mut input_vec: Vec<&str> = Vec::new();
    loop {
        let input_list_elem = input_split_iter.next();
        match input_list_elem {
            Some(val) => {
                if val != "" {
                    input_vec.push(val)
                }
            }
            None => break,
        }
    }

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

    println!("{:?}", input_vec);
    println!("{:?}", program_vec);

    let mut current_start = 0;
    let mut result = 0;

    let mut program_iter = program_vec.iter();

    loop {
        match program_iter.next() {
            Some(program_entry) => {
                print!("program: {}\n", program_entry);
                print!("current_start: {}\n", current_start);
                print!("current_result: {}\n", result);
                let input_vec_slice = &input_vec[current_start..];
                let mut input_vec_slice_iter = input_vec_slice.iter();
                let mut count = 0;
                loop {
                    match input_vec_slice_iter.next() {
                        Some(val) => {
                            print!("input: {}\n", val);
                            if *val == *program_entry && count != 0 {
                                current_start = current_start + count;
                                result = result + count;
                                break;
                            } else {
                                count = count + 1;
                            }
                        }
                        None => break,
                    }
                }
            }
            None => break,
        }
    }

    println!("{}", result);
}
