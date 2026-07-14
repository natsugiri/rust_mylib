mod irmq {
    fn floor_log2(n: usize) -> usize {
	assert!(n > 0);
	(usize::BITS - n.leading_zeros() - 1) as usize
    }

    #[derive(Debug)]
    pub struct Irmq<T> {
	a: Vec<T>,
	d: Vec<Vec<usize>>
    }

    impl<T: Default + Clone + Ord>Irmq<T> {
	pub fn new() -> Self {
	    Self { a: Vec::new(), d: Vec::new() }
	}

	pub fn from_vec(a: &Vec<T>) -> Self {
	    let m = floor_log2(a.len());
	    let mut d = vec![Vec::new(); m + 1];
	    d[0] = (0..a.len()).collect();

	    for t in 0..m {
		d[t + 1] = d[t].clone();
		for i in 0..a.len() {
		    let j = i + (1 << t);
		    if j < a.len() && a[d[t + 1][i]] > a[d[t][j]] {
			d[t + 1][i] = d[t][j].clone();
		    }
		}
	    }
	    Self { a: a.clone(), d }
	}

	pub fn min_i(&self, l: usize, r: usize) -> usize {
	    assert!(l < r);
	    let t = floor_log2(r - l);
	    let x = self.d[t][l];
	    let y = self.d[t][r - (1<<t)];
	    if self.a[x] > self.a[y] {
		y
	    } else {
		x
	    }
	}

	pub fn min_v(&self, l: usize, r: usize) -> T {
	    self.a[self.min_i(l, r)].clone()
	}
    }

    #[derive(Debug)]
    pub struct Irxq<T> {
	a: Vec<T>,
	d: Vec<Vec<usize>>
    }

    impl<T: Default + Clone + Ord>Irxq<T> {
	pub fn new() -> Self {
	    Self { a: Vec::new(), d: Vec::new() }
	}

	pub fn from_vec(a: &Vec<T>) -> Self {
	    let m = floor_log2(a.len());
	    let mut d = vec![Vec::new(); m + 1];
	    d[0] = (0..a.len()).collect();

	    for t in 0..m {
		d[t + 1] = d[t].clone();
		for i in 0..a.len() {
		    let j = i + (1 << t);
		    if j < a.len() && a[d[t + 1][i]] < a[d[t][j]] {
			d[t + 1][i] = d[t][j].clone();
		    }
		}
	    }
	    Self { a: a.clone(), d }
	}

	pub fn max_i(&self, l: usize, r: usize) -> usize {
	    assert!(l < r);
	    let t = floor_log2(r - l);
	    let x = self.d[t][l];
	    let y = self.d[t][r - (1<<t)];
	    if self.a[x] < self.a[y] {
		y
	    } else {
		x
	    }
	}

	pub fn max_v(&self, l: usize, r: usize) -> T {
	    self.a[self.max_i(l, r)].clone()
	}
    }
}
