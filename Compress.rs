mod compress {
    #[derive(Debug, Clone, Default)]
    pub struct Compress<T: Eq + Ord>(Vec<T>);

    impl<T: Eq + Ord> Compress<T> {
	pub fn new(a: &Vec<T>) -> Self where T: Clone {
	    let mut idx: Vec<usize> = (0..a.len()).collect();
	    idx.sort_by_key(|&i| &a[i]);
	    let mut b = Vec::new();
	    for i in idx {
		match b.last() {
		    Some(x) if *x == a[i] => {},
		    _ => { b.push(a[i].clone()); },
		}
	    }
	    Self(b)
	}

	pub fn rank(&self, key: &T) -> usize {
	    let i = self.lower_bound(key);
	    assert!(i < self.0.len());
	    assert!(self.0[i] == *key);
	    i
	}

	pub fn lower_bound(&self, key: &T) -> usize {
	    let mut left = 0;
	    let mut right = self.0.len();
	    while left != right {
		let middle = (left + right) / 2;
		if self.0[middle] < *key {
		    left = middle + 1;
		} else {
		    right = middle;
		}
	    }
	    left
	}

	pub fn upper_bound(&self, key: &T) -> usize {
	    let mut left = 0;
	    let mut right = self.0.len();
	    while left != right {
		let middle = (left + right) / 2;
		if *key < self.0[middle] {
		    right = middle;
		} else {
		    left = middle + 1;
		}
	    }
	    left
	}
    }
}
