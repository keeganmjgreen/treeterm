use std::collections::BTreeMap;

pub fn flatten_btreemap<T1: Ord + Clone, T2: Clone>(input: BTreeMap<T1, Vec<T2>>) -> BTreeMap<(T1, usize), T2> {
    let mut output = BTreeMap::new();
    for (outer_key, vec) in input {
        for (index, value) in vec.into_iter().enumerate() {
            output.insert((outer_key.clone(), index), value);
        }
    }
    return output;
}
