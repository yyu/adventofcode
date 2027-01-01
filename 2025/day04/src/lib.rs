pub mod grid {
    // fields are private so no outsider can build me without calling `from_str()`
    pub struct Grid {
        vec2d: Vec<Vec<char>>, // no `pub`
        width: usize,          // no `pub`
        height: usize,         // no `pub`
    }

    impl std::fmt::Display for Grid {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            for row in &self.vec2d {
                for c in row {
                    write!(f, "{c}")?;
                }
                writeln!(f)?;
            }
            Ok(())
        }
    }

    // This is the only way Grid can be constructed, which is why `width` and `height` are private.
    impl std::str::FromStr for Grid {
        type Err = String;

        fn from_str(s: &str) -> Result<Self, Self::Err> {
            // inefficient to build before checking but who cares
            let vec2d: Vec<Vec<char>> = s
                .trim()
                .lines()
                .map(|line| line.chars().collect())
                .collect();

            // check to make sure it's in even rows (not ragged)
            let height = vec2d.len();
            if height == 0 {
                let width = 0;
                return Ok(Self { vec2d, width, height, });
            }
            let width = vec2d[0].len();
            if vec2d.iter().all(|row| row.len() == width) {
                Ok(Self { vec2d, width, height, })
            } else {
                Err("Ragged grid is not allowed".to_string())
            }
        }
    }

    impl Grid {
        const DIRS: [(isize, isize); 8] = [
            (-1, -1), (-1, 0), (-1, 1),
            (0, -1), (0, 1),
            (1, -1), (1, 0), (1, 1),
        ];
        const ROLL: char = '@';
        const MARKER: char = 'x';

        fn neighbors(&self, i: usize, j: usize) -> impl Iterator<Item = char> {
            Self::DIRS.iter().filter_map(move |&(delta_i, delta_j)| {
                let neighbor_i = i.checked_add_signed(delta_i)?;
                let neighbor_j = j.checked_add_signed(delta_j)?;
                self.vec2d
                    .get(neighbor_i)
                    .and_then(|s| s.get(neighbor_j))
                    .copied()
            })
        }

        pub fn scan(&self) -> u32 {
            let mut n = 0;
            for i in 0..self.height {
                for j in 0..self.width {
                    let c = self.vec2d[i][j];
                    if c != Self::ROLL {
                        print!("{}", c);
                        continue;
                    }
                    if self.neighbors(i, j).filter(|&c| c == Self::ROLL).count() < 4 {
                        print!("{}", Self::MARKER);
                        n += 1;
                    } else {
                        print!("{}", c);
                    }
                }
                println!();
            }
            n
        }

        pub fn modify(&mut self) -> u32 {
            let mut total = 0;
            loop {
                let mut n = 0;
                for i in 0..self.height {
                    for j in 0..self.width {
                        if self.vec2d[i][j] != Self::ROLL {
                            continue;
                        }
                        if self.neighbors(i, j).filter(|&c| c == Self::ROLL).count() < 4 {
                            self.vec2d[i][j] = Self::MARKER;
                            n += 1;
                        }
                    }
                }
                if n > 0 {
                    total += n;
                } else {
                    break;
                }
            }
            total
        }
    }
}
