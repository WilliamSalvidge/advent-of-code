pub fn part_a_solution(program_vec: &Vec<&str>) -> usize {
    let input = vec!["r", "o", "y", "g", "b", "v"];

    let mut current_start = 1;
    let mut result = 0;

    let mut program_iter = (*program_vec).iter();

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

    result
}
