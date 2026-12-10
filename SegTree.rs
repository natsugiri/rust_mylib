mod segtree {
    use std::ops::{ Fn, RangeBounds };
    use std::clone::Clone;

    #[derive(Debug)]
    pub struct SegTreeLazy<Seg, Lazy, Join, Raise, Compose> {
	seg: Vec<Seg>,
	lazy: Vec<Lazy>,
	default_seg: Seg,
	default_lazy: Lazy,
	join: Join,
	raise: Raise,
	compose: Compose,
    }

    impl <Seg, Lazy, Join, Raise, Compose>SegTreeLazy<Seg, Lazy, Join, Raise, Compose>
    where Seg: Clone,
	  Lazy: Clone,
	  Join: Fn(&Seg, &Seg) -> Seg,
	  Raise: Fn(&Seg, &Lazy) -> Seg,
	  Compose: Fn(&Lazy, &Lazy) -> Lazy
    {
	pub fn new(n: usize, default_seg: Seg, default_lazy: Lazy, join: Join, raise: Raise, compose: Compose) -> Self {
	    let m = Self::ceil_power_2(n);
	    Self {
		seg: vec![default_seg.clone(); m * 2],
		lazy: vec![default_lazy.clone(); m * 2],
		default_seg,
		default_lazy,
		join,
		raise,
		compose }
	}

	pub fn from_vec(seg: &Vec<Seg>, default_seg: Seg, default_lazy: Lazy, join: Join, raise: Raise, compose: Compose) -> Self {
	    let m = Self::ceil_power_2(seg.len());
	    let mut a = vec![default_seg.clone(); m * 2];
	    for i in 0..seg.len() { a[m + i] = seg[i].clone(); }
	    for i in (1..m).rev() { a[i] = join(&a[i*2], &a[i*2+1]); }
	    Self {
		seg: a,
		lazy: vec![default_lazy.clone(); m * 2],
		default_seg,
		default_lazy,
		join,
		raise,
		compose }
	}

	fn ceil_power_2(n: usize) -> usize {
	    if n <= 1 {
		1
	    } else {
		1 << (usize::BITS - (n-1).leading_zeros())
	    }
	}

	fn force(&mut self, k: usize) {
	    if k * 2 < self.lazy.len() {
		self.lazy[k*2] = (self.compose)(&self.lazy[k*2], &self.lazy[k]);
		self.lazy[k*2+1] = (self.compose)(&self.lazy[k*2+1], &self.lazy[k]);
		self.seg[k] = (self.join)(&self.eval_node(k * 2), &self.eval_node(k * 2 + 1));
		self.lazy[k] = self.default_lazy.clone();
	    }
	}

	fn force_down(&mut self, i: usize) {
	    let t = usize::BITS - 1 - self.seg.len().leading_zeros();
	    let k = i + self.seg.len() / 2;
	    for s in (1..t).rev() { self.force(k >> s); }
	    self.seg[k] = (self.raise)(&self.seg[k], &self.lazy[k]);
	    self.lazy[k] = self.default_lazy.clone();
	}

	pub fn eval_node(&self, k: usize) -> Seg {
	    (self.raise)(&self.seg[k], &self.lazy[k])
	}

	pub fn get(&self, i: usize) -> Seg {
	    let mut k = i + self.seg.len() / 2;
	    let mut z = self.seg[k].clone();
	    while k > 0 {
		z = (self.raise)(&z, &self.lazy[k]);
		k /= 2;
	    }
	    z
	}

	pub fn modify(&mut self, i: usize, value: Seg) -> Seg {
	    self.force_down(i);
	    let mut k = i + self.seg.len() / 2;
	    let z = self.seg[k].clone();
	    self.seg[k] = value;
	    k /= 2;
	    while k > 0 {
		self.seg[k] = (self.join)(&self.eval_node(k * 2), &self.eval_node(k * 2 + 1));
		k /= 2;
	    }
	    z
	}

	pub fn sum<R: RangeBounds<usize>>(&mut self, range: R) -> Seg {
	    let (l, r) = self.bounds(range);
	    if l >= r { return self.default_seg.clone(); }
	    self.force_down(l);
	    if l + 1 < r { self.force_down(r - 1); }
	    let (mut l, mut r) = (l + self.seg.len() / 2, r + self.seg.len() / 2);
	    let (mut seg_l, mut seg_r) = (self.default_seg.clone(), self.default_seg.clone());
	    while l < r {
		if (l & 1) == 1 {
		    seg_l = (self.join)(&seg_l, &self.eval_node(l));
		    l += 1;
		}
		if (r & 1) == 1 {
		    r -= 1;
		    seg_r = (self.join)(&self.eval_node(r), &seg_r);
		}
		(l, r) = (l / 2, r / 2);
	    }
	    (self.join)(&seg_l, &seg_r)
	}

	pub fn add<R: RangeBounds<usize>>(&mut self, range: R, after: Lazy) {
	    let (l, r) = self.bounds(range);
	    if l >= r { return; }
	    self.force_down(l);
	    if l + 1 < r { self.force_down(r - 1); }
	    {
		let (mut l, mut r) = (l + self.seg.len() / 2, r + self.seg.len() / 2);
		while l < r {
		    if (l & 1) == 1 {
			self.lazy[l] = (self.compose)(&self.lazy[l], &after);
			l += 1;
		    }
		    if (r & 1) == 1 {
			r -= 1;
			self.lazy[r] = (self.compose)(&self.lazy[r], &after);
		    }
		    (l, r) = (l / 2, r / 2);
		}
	    }
	    {
		let mut l = (l + self.seg.len() / 2) / 2;
		while l > 0 {
		    self.seg[l] = (self.join)(&self.eval_node(l * 2), &self.eval_node(l * 2 + 1));
		    l /= 2;
		}
		let mut r = (r - 1 + self.seg.len() / 2) / 2;
		while r > 0 {
		    self.seg[r] = (self.join)(&self.eval_node(r * 2), &self.eval_node(r * 2 + 1));
		    r /= 2;
		}
	    }
	}

	fn bounds<R: RangeBounds<usize>>(&self, range: R) -> (usize, usize) {
	    use std::ops::Bound::{Included, Excluded, Unbounded};
	    (
		match range.start_bound() {
		    Included(&l) => l,
		    Excluded(&l) => l + 1,
		    Unbounded => 0,
		},
		match range.end_bound() {
		    Included(&r) => r + 1,
		    Excluded(&r) => r,
		    Unbounded => self.seg.len() / 2,
		})
	}
    }
}

mod segtree {
    #[derive(Clone)]
    struct SegTree<S, E, Op> {
	n: usize,
	a: Vec<S>,
	e: E,
	op: Op,
    }
    impl<S, E, Op> SegTree<S, E, Op> where S: Clone, E: Fn() -> S, Op: Fn(&S, &S) -> S {
	fn new(n: usize, e: E, op: Op) -> Self {
	    Self { n, a: vec![e(); 2 * n], e, op }
	}

	fn from_vec(x: Vec<S>, e: E, op: Op) -> Self {
	    let n = x.len();
	    let mut a = vec![e(); n];
	    a.extend(x);
	    for i in (1..n).rev() {
		a[i] = op(&a[i * 2], &a[i * 2 + 1]);
	    }
	    Self { n, a, e, op }
	}

	fn from_func(n: usize, e: E, op: Op, f: impl Fn(usize) -> S) -> Self {
	    let mut a = vec![e(); 2 * n];
	    for i in 0..n {
		a[i + n] = f(i);
	    }
	    for i in (1..n).rev() {
		a[i] = op(&a[i * 2], &a[i * 2 + 1]);
	    }
	    Self { n, a, e, op }
	}

	fn get(&self, i: usize) -> &S {
	    assert!(i < self.n);
	    &self.a[i + self.n]
	}

	fn modify(&mut self, i: usize, x: S) {
	    assert!(i < self.n);
	    let mut i = i + self.n;
	    self.a[i] = x;
	    while i > 1 {
		i /= 2;
		self.a[i] = (self.op)(&self.a[i * 2], &self.a[i * 2 + 1]);
	    }
	}

	fn sum(&self, l: usize, r: usize) -> S {
	    assert!(l <= r && r <= self.n);
	    let mut l = l + self.n;
	    let mut r = r + self.n;
	    let mut left_sum = (self.e)();
	    let mut right_sum = (self.e)();
	    while l < r {
		if l % 2 == 1 {
		    left_sum = (self.op)(&left_sum, &self.a[l]);
		    l += 1;
		}
		if r % 2 == 1 {
		    r -= 1;
		    right_sum = (self.op)(&self.a[r], &right_sum);
		}
		l /= 2;
		r /= 2;
	    }
	    (self.op)(&left_sum, &right_sum)
	}

	/// cond(e) == true を要求する。cond には単調性を要求する
	/// cond(sum(l, r)) == true を満たす最大の r を返す
	fn max_right(&self, l: usize, cond: impl Fn(&S) -> bool) -> usize {
	    assert!(l <= self.n);
	    let mut l_tree = [0; 32];
	    let mut r_tree = [0; 32];
	    let (mut l_len, mut r_len) = (0, 0);
	    let (mut l, mut r) = (l + self.n, self.n * 2);
	    while l < r {
		if l % 2 == 1 {
		    l_tree[l_len] = l;
		    l_len += 1;
		    l += 1;
		}
		if r % 2 == 1 {
		    r -= 1;
		    r_tree[r_len] = r;
		    r_len += 1;
		}
		l /= 2;
		r /= 2;
	    }
	    let mut prefix = (self.e)();
	    for &(mut k) in l_tree[0..l_len].iter().chain(r_tree[0..r_len].iter().rev()) {
		let tmp = (self.op)(&prefix, &self.a[k]);
		if cond(&tmp) {
		    prefix = tmp;
		    continue;
		}
		while k < self.n {
		    k *= 2;
		    let tmp = (self.op)(&prefix, &self.a[k]);
		    if cond(&tmp) {
			prefix = tmp;
			k += 1;
		    }
		}
		return k - self.n;
	    }
	    self.n
	}

	/// cond(e) == true を要求する。cond には単調性を要求する
	/// cond(sum(l, r)) == true を満たす最小の l を返す
	fn min_left(&self, r: usize, cond: impl Fn(&S) -> bool) -> usize {
	    assert!(r <= self.n);
	    let mut l_tree = [0; 32];
	    let mut r_tree = [0; 32];
	    let (mut l_len, mut r_len) = (0, 0);
	    let (mut l, mut r) = (self.n, r + self.n);
	    while l < r {
		if l % 2 == 1 {
		    l_tree[l_len] = l;
		    l_len += 1;
		    l += 1;
		}
		if r % 2 == 1 {
		    r -= 1;
		    r_tree[r_len] = r;
		    r_len += 1;
		}
		l /= 2;
		r /= 2;
	    }
	    let mut suffix = (self.e)();
	    for &(mut k) in r_tree[0..r_len].iter().chain(l_tree[0..l_len].iter().rev()) {
		let tmp = (self.op)(&self.a[k], &suffix);
		if cond(&tmp) {
		    suffix = tmp;
		    continue;
		}
		while k < self.n {
		    k *= 2;
		    let tmp = (self.op)(&self.a[k + 1], &suffix);
		    if cond(&tmp) {
			suffix = tmp;
		    } else {
			k += 1;
		    }
		}
		return 1 + k - self.n;
	    }
	    0
	}
    }
}
