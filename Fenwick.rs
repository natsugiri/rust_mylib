mod fenwick {
    use std::ops::{ Sub, AddAssign };

    pub struct Fenwick<T> { d: Vec<T> }

    impl<T> Fenwick<T> where T: Default + Copy + AddAssign {
	pub fn new(n: usize) -> Self {
	    Self { d: vec![T::default(); n] }
	}

	pub fn add(&mut self, mut i: usize, val: T) {
	    while i < self.d.len() {
		self.d[i] += val;
		i |= i + 1;
	    }
	}

	pub fn prefix_sum(&self, mut r: usize) -> T {
	    let mut ret = T::default();
	    while 0 < r {
		ret += self.d[r-1];
		r &= r - 1;
	    }
	    ret
	}

	pub fn sum(&self, l: usize, r: usize) -> T where T : Sub<Output=T> {
	    self.prefix_sum(r) - self.prefix_sum(l)
	}
    }

    impl<T> Fenwick<T> where T: Default + Copy + AddAssign + std::ops::Add<Output=T> + std::cmp::PartialOrd {
	pub fn nth(&self, n: T) -> Option<usize> {
	    // assert!(self.sum(i, i+1) >= 0);
	    let mut sh = 1;
	    while sh < self.d.len() {
		sh += sh;
	    }
	    let mut prefix = T::default();
	    let mut i = 0;
	    while sh > 0 {
		if i + sh <= self.d.len() && prefix + self.d[i + sh - 1] <= n {
		    prefix += self.d[i + sh - 1];
		    i += sh;
		}
		sh /= 2;
	    }
	    if i == self.d.len() {
		None
	    } else {
		Some(i)
	    }
	}
    }
}
