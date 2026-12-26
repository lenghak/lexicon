pub fn factors(n: u64) -> Vec<u64> {
    let mut result: Vec<u64> = vec![];
    let mut remains = n;

    while remains.is_multiple_of(2) {
        remains /= 2;
        result.push(2);
    }

    let mut i = 3;

    while i <= remains / i {
        while remains.is_multiple_of(i) {
            remains /= i;
            result.push(i);
        }

        i += 2
    }

    if remains > 1 {
        result.push(remains);
    }

    result
}
