pub fn quicksort(nums: &mut Vec<i32>, left: usize, right: usize) {

    if left < right {
        let pi = partition(nums, left, right);

        if pi > 0 {
            quicksort(nums, left, pi - 1);
        }
        quicksort(nums, pi + 1, right);
    }
}

fn partition(nums: &mut Vec<i32>, left: usize, right: usize) -> usize
{
    let pivot = nums[right];

    let mut i = left as isize - 1;

    for j in left..right {
        if nums[j] <= pivot {
            i += 1;
            nums.swap(i as usize, j);
        }
    }

    nums.swap((i + 1) as usize, right);

    return (i + 1) as usize;
}