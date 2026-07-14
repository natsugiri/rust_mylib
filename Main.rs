mod input {
    use std::str::FromStr;

    pub fn read_line() -> String {
	let mut line = String::new();
	std::io::stdin().read_line(&mut line).ok();
	line.trim().into()
    }

    pub fn read<T: FromStr>() -> T {
	read_line().parse().ok().unwrap()
    }

    pub fn read_vec<T: FromStr>() -> Vec<T> {
	read_line().split_whitespace().map(|t| t.parse().ok().unwrap()).collect()
    }

    pub trait ReadableTuple {
	fn read_from_tokens<'a, I>(tokens: &mut I) -> Self where I: Iterator<Item = &'a str>;
    }

    macro_rules! impl_readable_tuple {
	( $($ty:ident),+ ) => {
	    impl<$($ty: FromStr),+> ReadableTuple for ($($ty,)+) {
		fn read_from_tokens<'a, I>(tokens: &mut I) -> Self where I: Iterator<Item = &'a str>,
		{
		    ($(tokens.next().unwrap().parse::<$ty>().ok().unwrap(),)+)
		}
	    }
	};
    }

    impl_readable_tuple!(A, B);
    impl_readable_tuple!(A, B, C);
    impl_readable_tuple!(A, B, C, D);
    impl_readable_tuple!(A, B, C, D, E);
    impl_readable_tuple!(A, B, C, D, E, F);

    pub fn read_tuple<T: ReadableTuple>() -> T {
	let line = read_line();
	let mut tokens = line.split_whitespace();
	T::read_from_tokens(&mut tokens)
    }

    #[derive(Debug, Copy, Clone)]
    pub struct Usize1(pub usize);

    impl FromStr for Usize1 {
	type Err = std::num::ParseIntError;
	fn from_str(s: &str) -> Result<Self, Self::Err> {
	    let val = s.parse::<usize>()?;
	    Ok(Usize1(val - 1))
	}
    }

    pub fn read_chars() -> Vec<char> {
	read_line().chars().collect()
    }

    pub fn read_bytes() -> Vec<u8> {
	read_line().into_bytes()
    }
}
use input::*;

fn main() {
    let n: usize = read();

    println!("{}", n);
}
