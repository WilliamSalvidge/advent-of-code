use std::fs::read_to_string;

mod part_a;
mod part_e;
mod setup;

fn main() {
    let file_res = read_to_string("./input.txt");
    let file = match file_res {
        Ok(contents) => contents,
        Err(_) => panic!("failed to read file"),
    };
    let mut program_vector = crate::setup::day_2_setup(&file);

    let part_a_result = crate::part_a::part_a_solution(&program_vector);

    println!("{}", part_a_result);

    crate::part_e::part_e_solution(&mut program_vector);

    println!("{:?}", program_vector);
}
