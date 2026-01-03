use std::collections::HashMap;

fn main() {
    let array = vec![3, 2, 4];

    println!("{:?}", two_sum(&array, 6));
}

fn two_sum(nums: &[i32], target: i32) -> Vec<i32> {
    let mut map = HashMap::new();

    for (i, &num) in nums.iter().enumerate() {
        if let Some(&j) = map.get(&(target - num)) {
            return vec![j as i32, i as i32];
        }
        map.insert(num, i);
    }

    vec![]
}
