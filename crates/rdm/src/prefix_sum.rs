fn get_prefix_sum(arr: &[i32]) -> Vec<i64> {
    // with leading 0
    let mut psa: Vec<i64> = Vec::with_capacity(arr.len() + 1);
    psa.push(0);

    for &val in arr {
        psa.push(psa[psa.len() - 1] + i64::from(val));
    }

    psa
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prefix_sum_correctness() {
        let arr: [i32; 3] = [1, 2, 3];
        let res = get_prefix_sum(&arr);
        assert_eq!(res, vec![0, 1, 3, 6]);
        // just show all results
        for item in res {
            println!("{item}");
        }
    }
}
