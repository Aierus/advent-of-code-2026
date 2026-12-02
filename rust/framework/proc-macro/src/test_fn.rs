use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, quote};
use syn::Ident;

pub(crate) enum Solution {
	WithoutSolution,
	WithSolution,
}

impl From<bool> for Solution {
	fn from(value: bool) -> Self {
		if value {
			Self::WithSolution
		} else {
			Self::WithoutSolution
		}
	}
}

pub(crate) struct TestFn<'a, 'b> {
	name: Ident,
	compute: &'a Ident,
	part: &'b Ident,
	solution: Solution,
}

impl<'a, 'b> TestFn<'a, 'b> {
	#[must_use]
	pub(crate) fn new<S>(name: Ident, compute: &'a Ident, part: &'b Ident, solution: S) -> Self
	where
		S: Into<Solution>,
	{
		Self {
			name,
			compute,
			part,
			solution: solution.into(),
		}
	}
}

impl ToTokens for TestFn<'_, '_> {
	fn to_tokens(&self, tokens: &mut TokenStream2) {
		let Self {
			name,
			compute,
			part,
			solution,
		} = self;

		tokens.extend(match solution {
			Solution::WithSolution => quote! {
				#[test]
				fn #name() {
					::std::assert_eq!(
						::framework::IntoSolution::into_solution(
							#compute(data::#part::#name::INPUT)
						),
						::std::result::Result::unwrap(
							str::parse(str::trim_ascii(self::data::#part::#name::SOLUTION))
						)
					);
				}
			},
			Solution::WithoutSolution => quote! {
				#[test]
				fn #name() -> ::std::process::ExitCode {
					::std::eprintln!(
						"No solution defined. Computed: `{:?}`",
						::framework::IntoSolution::into_solution(
							#compute(self::data::#part::#name::INPUT)
						)
					);
					::std::process::ExitCode::FAILURE
				}
			},
		});
	}
}
