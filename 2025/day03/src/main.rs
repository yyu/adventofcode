#![allow(dead_code)]

fn largest_2_digit(line: &str) -> u32 {
    let mut a = 0u32;
    let mut b = 0u32;

    for c in line.chars() {
        let i: u32 = c.to_digit(10).unwrap();
        if b > a {
            a = b;
            b = i;
        } else {
            b = b.max(i);
        }
    }

    let largest = a * 10 + b;

    // println!("{line} => {largest}");

    largest
}

fn line_to_digits(line: &str) -> Vec<u32> {
    line.chars().map(|c| c.to_digit(10).unwrap()).collect()
}

fn digits_to_int(digits: &[u32]) -> u64 {
    let mut r: u64 = 0;
    for i in digits {
        if *i != 0 {
            r = r * 10 + u64::from(*i);
        }
    }
    r
}

// Find the largest 12-digit number from a string of digits.
//
// There is no zeros in the input and we can take advantage of this fact in our algorithm.
//
// We will use two indices i and j to scan the string. If we find that removing one digit will make
// the number with the non-zero digits bigger, we will mark this digit by changing its value to
// zero.
//
// When we scan the string, if we find a zero, that means it's a marker we made previously and we
// will skip this digit.
fn largest_12_digits(line: &str) -> u64 {
    let mut digits = line_to_digits(line);

    for i in 0..line.len() { print!("{i:2},"); }; println!();
    println!("{:?}  i,  j,  k", digits);

    for k in 12..line.len() {
        let (mut i, mut j) = (0, 1);
        let mut digit_to_remove = k;
        loop {
            if j > k {
                break;
            }
            if digits[j] == 0 {
                j += 1;
                continue;
            }
            if digits[i] == 0 {
                i += 1;
                continue;
            }
            if i == j {
                // zeros in the beginning
                j += 1;
                continue;
            }

            assert!(i < j && j <= k);
            assert!(digits[i] * digits[j] != 0); // both are nonzero

            if digits[i] < digits[j] {
                digit_to_remove = i;
                break;
            }
            (i, j) = (i + 1, j + 1);
        }
        println!("{:?} {:2}, {:2}, {:2} removing {}", digits, i, j, k, digit_to_remove);
        digits[digit_to_remove] = 0;
    }

    println!("{:?}", digits);

    let mut nr_digits = 0;
    let mut r: u64 = 0;
    for d in digits {
        if d != 0 {
            r = r * 10 + u64::from(d);
            nr_digits += 1;
            if nr_digits == 12 {
                break;
            }
        }
    }
    assert!(nr_digits == 12);
    println!("{:?}", r);
    r
}

fn main() {
    // let input = include_str!("shortinput.txt");
    let input = include_str!("input.txt");
    // println!("input:\n{}", input);

    let result: u64 = input.trim().lines().map(largest_12_digits).sum();
    assert!(result == 3121910778619 /* short input */ || result == 171039099596062);
    println!("Result: {}", result);
}
