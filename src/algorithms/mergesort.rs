pub fn mergesort(nums: &mut Vec<i32>, start: usize, end: usize) {
    if start < end {
        let pivot = (start + end) >> 1;
        mergesort(nums, start, pivot);
        mergesort(nums, pivot + 1, end);
        merge(nums, start, pivot, end);
    }
}

fn merge(nums: &mut Vec<i32>, start: usize, pivot: usize, end: usize) {

    let left_size = pivot - start + 1;
    let right_size = end - pivot;

    let mut left: Vec<i32> = nums[start..start + left_size].iter().copied().collect();
    let mut right: Vec<i32> = nums[pivot + 1..pivot + 1 + right_size].iter().copied().collect();

    let mut idx_left: usize = 0;
    let mut idx_right: usize = 0;
    for i in start..=end {
        if idx_left < left_size {
            if idx_right < right_size {
                if left[idx_left] <= right[idx_right] {
                    nums[i] = left[idx_left];
                    idx_left += 1;
                }
                else {
                    nums[i] = right[idx_right];
                    idx_right += 1;
                }
            }
            else {
                nums[i] = left[idx_left];
                idx_left += 1;
            }
        } else {
            nums[i] = right[idx_right];
            idx_right += 1;
        }
    }

}