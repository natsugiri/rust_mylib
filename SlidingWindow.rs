mod sliding_window {
    #[derive(Debug, Clone)]
    pub struct SlidingWindow<T> {
	front: Vec<T>,
	back: Vec<T>,
	back_total: T,
    }

    pub trait Seg: std::fmt::Debug + Clone + std::ops::Add<Output=Self> {
	fn identity() -> Self;
    }

    impl<T: Seg> SlidingWindow<T> {
	pub fn new() -> Self {
	    Self {
		front: Vec::new(),
		back: Vec::new(),
		back_total: T::identity(),
	    }
	}

	pub fn len(&self) -> usize {
	    self.front.len() + self.back.len()
	}

	pub fn is_empty(&self) -> bool {
	    self.front.is_empty() && self.back.is_empty()
	}

	pub fn push_back(&mut self, x: T) {
	    self.back.push(x.clone());
	    self.back_total = self.back_total.clone() + x.clone();
	}

	pub fn pop_front(&mut self) {
	    assert!(!self.is_empty());
	    if self.front.is_empty() {
		self.replace();
	    }
	    self.front.pop();
	}

	fn replace(&mut self) {
	    if self.back.is_empty() { return; }
	    let old_len = self.front.len();
	    self.front.resize(self.len(), T::identity());
	    for i in (0..old_len).rev() {
		self.front[i + self.back.len()] = self.front[i].clone() + self.back_total.clone();
	    }
	    let mut x = T::identity();
	    for i in 0..self.back.len() {
		x = self.back[self.back.len() - 1 - i].clone() + x.clone();
		self.front[i] = x.clone();
	    }
	    self.back_total = T::identity();
	    self.back.clear();
	}

	pub fn sum(&self) -> T {
	    self.front.last().cloned().unwrap_or_else(||T::identity())
		+ self.back_total.clone()
	}
    }
}


