use std::fs::read_to_string;

struct Counts {
    val: u32,
    count: u32,
}

fn main() {
    let file_string_res = read_to_string("./input.txt");

    let file_string = match file_string_res {
        Ok(file) => file,
        Err(_) => panic!("could not read file"),
    };

    // slice different to just normal ref which is just essentially a pointer
    // this is { ptr, len }
    let file_string_slice = &file_string[..];

    let split_string = str::split(file_string_slice, "\n");

    let mut lines: Vec<&str> = Vec::new();

    for line in split_string {
        lines.push(line)
    }

    // lines is a smart pointer on the stack to a collection of string slices (structs with pointer and len)
    // stack { ptr: 0x100, len: 5, cap: 5 } -> heap [ { prt: 0x200, len: 3 }, ... ] -> 0x200 "Hello World!"
    // we want to iterate over the vector of string slices (each string slice points to a line in
    // the String)
    // the iter method is on a slice type not the Vec type.
    // So we need to create a slice which covers the whole vector
    // stack { ptr: 0x100, len: 5 } (note its different from the vec smart pointer)
    let lines_slice = &lines[..];
    // we can call iter on line_slice as it is expects a &self as a param
    // we get returned a struct that we are able to iterate over
    // Iter { ptr, end_or_len }
    // fn next(&mut self) -> Option<$elem>
    //  let ptr = self.ptr;
    //  let end_or_len = self.end_or_len;
    //  if ptr == crate::intrinsics::transmute::<$ptr, NonNull<T>>(end_or_len) { return None; }
    //  self.ptr = ptr.add(1);
    //  Some({ptr}.$into_ref())
    //
    //  make mut as calling next will mutate the iterators internal state
    let mut lines_slice_iter = lines_slice.iter();

    let mut no_empty_lines: Vec<u32> = Vec::new();
    loop {
        let next = lines_slice_iter.next();
        match next {
            Some(ref_to_string_slice) => {
                let temp = *ref_to_string_slice;
                if !temp.is_empty() {
                    let res_val: Result<u32, _> = temp.parse();
                    match res_val {
                        Ok(val) => no_empty_lines.push(val),
                        Err(_) => panic!("cannot convert to number"),
                    }
                }
            }
            None => break,
        };
    }

    let mut counts: Vec<Counts> = Vec::new();

    for line in no_empty_lines {
        // println!("hello, {}", line);
        let counts_mut_ref = &mut counts;
        let mut counts_iter = counts_mut_ref.iter_mut();
        let mut found = false;
        loop {
            let counts_iter_next = counts_iter.next();
            match counts_iter_next {
                Some(mut_ref_to_count_struct) => {
                    if (*mut_ref_to_count_struct).val == line {
                        (*mut_ref_to_count_struct).count += 1;
                        found = true;
                        break;
                    }
                }
                None => break,
            }
        }
        if !found {
            let new_counter = Counts {
                val: line,
                count: 1,
            };
            counts.push(new_counter);
        }
    }

    /*
    for count in &counts {
        println!("{}: {}", count.val, count.count);
    }
    */

    let counts_mut_ref = &mut counts;
    counts_mut_ref.sort_by(|a, b| ((*b).count).cmp(&((*a).count)));

    for count in &counts {
        println!("{}: {}", (*count).val, (*count).count);
    }

    let mut result = 1;
    for i in 0..3 {
        let a = &counts[i];
        result = (*a).val * result;
    }

    println!("{}", result);

    let counts_mut_ref_rev = &mut counts;
    counts_mut_ref_rev.reverse();

    let mut result = 1;
    for i in 0..3 {
        let a = &counts[i];
        result = (*a).val * result;
    }

    println!("{}", counts[0].val);

    println!("{}", result);
}
