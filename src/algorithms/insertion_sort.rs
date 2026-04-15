pub fn insertion_sort(nums: &mut Vec<i32>) {

    for j in 1..nums.len() {

        let key = nums[j];
        let mut i = j;

        while i > 0 && nums[i - 1] > key {

            nums[i] = nums[i - 1];
            i -= 1;
        }

        nums[i] = key;
    }

}
