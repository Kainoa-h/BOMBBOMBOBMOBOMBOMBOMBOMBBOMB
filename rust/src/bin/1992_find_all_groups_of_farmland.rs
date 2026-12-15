impl Solution {
    pub fn find_last(
        land: &[Vec<i32>],
        mut offset: (usize, usize),
        dir: (usize, usize),
    ) -> (usize, usize) {
        let mut next = (offset.0 + dir.0, offset.1 + dir.1);
        while let Some(&cell) = land.get(next.0).and_then(|x| x.get(next.1))
            && cell == 1
        {
            offset = next;
            next = (offset.0 + dir.0, offset.1 + dir.1);
        }
        offset
    }

    pub fn find_farmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut groups = Vec::new();
        for (r, row) in land.iter().enumerate() {
            for (c, &cell) in row.iter().enumerate() {
                if cell == 0 {
                    continue;
                }
                if (r == 0 || land[r - 1][c] == 0) && (c == 0 || land[r][c - 1] == 0) {
                    let last_row = Self::find_last(&land, (r, c), (1, 0)).0 as i32;
                    let last_col = Self::find_last(&land, (r, c), (0, 1)).1 as i32;
                    groups.push(vec![r as i32, c as i32, last_row, last_col]);
                }
            }
        }
        groups
    }
}

struct Solution {}
