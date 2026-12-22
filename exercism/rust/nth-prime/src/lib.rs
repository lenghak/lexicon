pub fn nth(n: u32) -> u32 {
    let limit = sieve_limit(n);
    let mut is_prime = vec![true; limit + 1];

    is_prime[0] = false;
    is_prime[1] = false;

    let mut p = 2;
    while p <= (limit / p) {
        if is_prime[p] {
            let mut multiple = p * p;
            while multiple <= limit {
                is_prime[multiple] = false;
                multiple += p
            }
        }
        p += 1
    }

    // Count
    let mut count = 0;
    for (x, v) in is_prime.iter().enumerate().skip(2) {
        if *v {
            count += 1;

            if count == n + 1 {
                return x as u32;
            }
        }
    }

    count
}

fn sieve_limit(m: u32) -> usize {
    let m = u64::from(m) + 1;

    if m < 6 {
        return 15;
    }

    let fm = m as f64;

    (fm * (fm.ln() + fm.ln().ln())).ceil() as usize
}
