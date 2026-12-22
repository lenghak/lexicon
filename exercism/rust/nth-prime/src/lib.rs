pub fn nth(n: u32) -> u32 {
    let mut count = 0;
    let mut prime = 2;

    for x in 3.. {
        if count == n {
            return prime;
        }

        let _is_prime = is_prime(x);

        if _is_prime {
            count += 1;
            prime = x;
        }
    }

    prime
}

fn is_prime(x: u32) -> bool {
    if x < 2 {
        return false;
    }

    if x == 2 {
        return true;
    }

    if x.is_multiple_of(2) {
        return false;
    }

    for d in (3_u32..).step_by(2) {
        if d.pow(2) > x {
            break;
        }

        if x % d == 0 {
            return false;
        }
    }

    true
}
