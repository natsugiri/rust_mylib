fn unique<T: Ord + Clone>(v: &mut Vec<T>) {
    v.sort();
    let mut len = 0;
    for i in 0..v.len() {
	if len == 0 || v[len-1] != v[i] {
	    let tmp = v[i].clone();
	    v[len] = tmp;
	    len += 1;
	}
    }
    while len < v.len() { v.pop(); }
}

fn unique_key_value<Key: Eq + Ord + Clone, Value: Clone + std::ops::AddAssign>(v: &mut Vec<(Key, Value)>) {
    if v.is_empty() { return; }
    v.sort_by(|x, y| x.0.cmp(&y.0));
    let mut last = 0;
    for i in 1..v.len() {
	if v[last].0 == v[i].0 {
	    let tmp = v[i].1.clone();
	    v[last].1 += tmp;
	} else {
	    last += 1;
	    v[last] = v[i].clone();
	}
    }
    v.truncate(last + 1);
}

