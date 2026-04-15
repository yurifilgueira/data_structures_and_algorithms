pub mod algorithms;

use algorithms::quicksort::quicksort;

pub

fn main() {

    // ########## QUICKSORT ##########
    println!("########## RUNNING QUICKSORT ##########");

    let mut nums = vec![9, 8, 7, 6, 33,5, 4, 3, 2, 1, 1];
    println!("FROM: {:?}", nums);

    let right = nums.len() -1 ;
    quicksort(&mut nums, 0, right);

    println!("TO: {:?}", nums);
    println!("#######################################")
}
