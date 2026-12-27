use std::collections::HashSet;

pub fn sum_of_multiples(limit: u32, factors: &[u32]) -> u32 {
    let mut multiples = HashSet::new();

    for &f in factors {
        if f == 0 {
            continue;
        }

        let mut m = f;
        while m < limit {
            multiples.insert(m);
            m += f;
        }
    }

    multiples.into_iter().sum()
}
