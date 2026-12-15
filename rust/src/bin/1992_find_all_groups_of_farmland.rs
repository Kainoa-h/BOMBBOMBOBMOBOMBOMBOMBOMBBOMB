impl Solution {
    pub fn find_farmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut groups = Vec::new();
        for (r, row) in land.iter().enumerate() {
            for (c, &cell) in row.iter().enumerate() {
                let has_farm_above = r > 0 && land[r - 1][c] == 1;
                let has_farm_before = c > 0 || row[c - 1] == 1;
                if cell == 0 || has_farm_above ||has_farm_before {
                    continue;
                }
                let mut last_row = r;
                while last_row + 1 < land.len() && land[last_row + 1][c] == 1 {
                    last_row += 1;
                }
                let mut last_col = c;
                while last_col + 1 < row.len() && row[last_col + 1] == 1 {
                    last_col += 1;
                }
                groups.push(vec![r as i32, c as i32, last_row as i32, last_col as i32]);
            }
        }
        groups
    }
}

struct Solution {}
