pub fn day_2_setup(file: &String) -> Vec<&str> {
    let file_str_slice = &(*file)[..];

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

    program_vec
}
