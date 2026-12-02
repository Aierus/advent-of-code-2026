use std::{fmt::Debug, num::NonZero, str::FromStr};

pub trait IntoSolution {
	type Output: Debug + FromStr + PartialEq;

	fn into_solution(self) -> Self::Output;
}

impl<T> IntoSolution for Option<T>
where
	T: IntoSolution,
{
	type Output = T::Output;

	fn into_solution(self) -> Self::Output {
		self.expect("Solution should be Some").into_solution()
	}
}

impl<T, E> IntoSolution for Result<T, E>
where
	T: IntoSolution,
	E: Debug,
{
	type Output = T::Output;

	fn into_solution(self) -> Self::Output {
		self.expect("Solution should be Ok").into_solution()
	}
}

macro_rules! solution_int {
	($t:ty $(,)?) => {
		impl IntoSolution for $t {
			type Output = Self;

			fn into_solution(self) -> Self::Output {
				self
			}
		}

		impl IntoSolution for NonZero<$t> {
			type Output = $t;

			fn into_solution(self) -> Self::Output {
				self.get()
			}
		}
	};

	($t:ty, $($ts:ty),+ $(,)?) => {
		solution_int!($t);
		solution_int!($($ts,)+);
	};
}

solution_int!(u8, u16, u32, u64, u128, usize);
solution_int!(i8, i16, i32, i64, i128, isize);
