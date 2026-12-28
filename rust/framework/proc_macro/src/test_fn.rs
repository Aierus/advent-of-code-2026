use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, quote};
use syn::Ident;

use crate::part_result;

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

		let result = part_result(compute, &quote!(self::data::#part::#name::INPUT));

		tokens.extend(match solution {
			Solution::WithSolution => quote! {
				#[test]
				fn #name() {
					::std::assert_eq!(
						#result.expect("Solver failed"),
						::std::result::Result::unwrap(str::parse(str::trim_ascii(self::data::#part::#name::SOLUTION)))
					);
				}
			},
			Solution::WithoutSolution => quote! {
				#[test]
				fn #name() -> ::std::process::ExitCode {
					let answer = #result.expect("Solver failed");
					::std::eprintln!("No solution defined. Computed: `{:?}`", answer);
					::std::process::ExitCode::FAILURE
				}
			},
		});
	}
}
