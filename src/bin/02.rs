advent_of_code::solution!(2);

const SEQUENCE: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const SEQUENCE_LEN: usize = SEQUENCE.len();

pub fn part_one(input: &str) -> Option<usize> {
    let mut pos = 0; // start red
    let mut wraps = 0usize;

    input.trim().bytes().for_each(|b| {
        let position = match b {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            // using unsafe/unchecked here reduced from ~337ns to 237ns
            _ => unsafe { std::hint::unreachable_unchecked() },
        };

        wraps += (position <= pos) as usize;
        pos = position;
    });

    // final length is number of times it wrapped, plus the current position
    Some(pos + SEQUENCE_LEN * wraps)
}

// Initially solved by sorting the input in reverse order (excepting the 'r's),
// but this counting method is an order of magnitude faster
pub fn part_two(input: &str) -> Option<usize> {
    // build counts of incidencences of letters (treating them as bytes)
    let mut hist = [0usize; 256];
    input.bytes().for_each(|b| {
        hist[b as usize] += 1;
    });

    let mut pos = 0;

    // Add the initial 'r's which should be first and do a full wrap each time
    let mut total = hist[b'r' as usize] * SEQUENCE_LEN;

    // always handle characters in reverse order from the sequence for maximum travel distance
    (1..SEQUENCE_LEN).rev().for_each(|idx| {
        let n = hist[SEQUENCE[idx] as usize];
        if n > 0 {
            total += (idx + SEQUENCE_LEN - pos) % SEQUENCE_LEN + (n - 1) * SEQUENCE_LEN;
            pos = idx;
        }
    });

    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("obbvb"), Some(16));
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("rybryb"), Some(32)); // rrbbyy
        assert_eq!(part_two("vrvbvg"), Some(33)); // rvvvbg
        assert_eq!(part_two("groovyyoyo"), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
    }
}
