impl Solution {
    pub fn find_farmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        land.iter()
            .enumerate()
            .flat_map(|(r, row)| row.iter().enumerate().map(move |(c, &cell)| (r, c, cell)))
            .filter(|&(r, c, cell)| {
                cell == 1 && (r == 0 || land[r - 1][c] == 0) && (c == 0 || land[r][c - 1] == 0)
            })
            .map(|(r, c, _)| {
                let last_row = r + land[r + 1..].iter().take_while(|row| row[c] == 1).count();

                let last_col = c + land[r][c + 1..]
                    .iter()
                    .take_while(|&&cell| cell == 1)
                    .count();

                vec![r as i32, c as i32, last_row as i32, last_col as i32]
            })
            .collect()
    }
}

struct Solution {}
