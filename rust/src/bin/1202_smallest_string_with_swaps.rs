use std::collections::HashMap;

impl Solution {
    pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
        let mut dsu = (0..s.len()).collect();

        fn find_root(dsu: &mut Vec<usize>, idx: usize) -> usize {
            if dsu[idx] == idx {
                return idx;
            }
            dsu[idx] = find_root(dsu, dsu[idx]);
            dsu[idx]
        }

        for pair in pairs {
            let a = pair[0] as usize;
            let b = pair[1] as usize;
            let root_a = find_root(&mut dsu, a);
            let root_b = find_root(&mut dsu, b);
            dsu[root_b] = root_a;
        }

        let mut index_map = HashMap::<usize, Vec<usize>>::new();
        for i in 0..dsu.len() {
            let root = find_root(&mut dsu, i);
            index_map.entry(root).or_default().push(i);
        }

        let mut smallest_string = vec![0; s.len()];
        let sb = s.as_bytes();
        for (_, indexes) in index_map {
            let mut group = indexes.iter().map(|&i| sb[i]).collect::<Vec<u8>>();
            group.sort_unstable();
            for (&idx, ch) in indexes.iter().zip(group) {
                smallest_string[idx] = ch;
            }
        }

        for (idx, ch) in smallest_string.iter_mut().enumerate() {
            if *ch == 0 {
                *ch = sb[idx];
            }
        }

        unsafe { String::from_utf8_unchecked(smallest_string) }
    }
}

struct Solution {}
