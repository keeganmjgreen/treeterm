use indexmap::IndexMap;
use std::hash::Hash;

pub fn flatten_indexmap<T1: Clone + Hash + Eq, T2: Clone>(
    input: IndexMap<T1, Vec<T2>>,
) -> IndexMap<(T1, usize), T2> {
    let mut output = IndexMap::new();
    for (outer_key, vec) in input {
        for (index, value) in vec.into_iter().enumerate() {
            output.insert((outer_key.clone(), index), value);
        }
    }
    return output;
}
