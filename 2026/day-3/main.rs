use std::fs::read_to_string;

mod part_a;
mod part_b;
mod setup;

fn main() {
    let file_result = read_to_string("./input.txt");

    let file = match file_result {
        Ok(text) => text,
        Err(_) => panic!("Could not load file"),
    };

    let grid_vec = crate::setup::setup_fn(&file[..]);

    println!("grid vec {:?}", grid_vec);

    let total_squares = crate::part_a::part_a_solution(&grid_vec);

    let total_angled_squares = crate::part_b::part_b_solution(&grid_vec);

    let part_b_result = total_squares + total_angled_squares;

    println!("total straight and angled squares {}", part_b_result);
}
