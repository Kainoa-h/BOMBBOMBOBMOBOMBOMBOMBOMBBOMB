use std::collections::HashMap;

impl Solution {
    pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
        let mut dsu = (0..s.len()).collect::<Vec<usize>>();

        fn find_root(dsu: &mut [usize], mut idx: usize) -> usize {
            while dsu[idx] != idx {
                dsu[idx] = dsu[dsu[idx]];
                idx = dsu[idx];
            }
            idx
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

        let mut sb = s.into_bytes();
        for (_, indexes) in index_map {
            if indexes.len() == 1 {
                continue;
            }
            let mut group = indexes.iter().map(|&i| sb[i]).collect::<Vec<u8>>();
            group.sort_unstable();
            for (&idx, ch) in indexes.iter().zip(group) {
                sb[idx] = ch;
            }
        }
        unsafe { String::from_utf8_unchecked(sb) }
    }
}

struct Solution {}
