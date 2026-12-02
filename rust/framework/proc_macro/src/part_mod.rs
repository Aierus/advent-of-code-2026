use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, format_ident, quote};
use syn::Ident;

use framework_data::Part;

use crate::test_fn::{Solution, TestFn};

pub(crate) struct PartMod<'a, 'b> {
	compute: &'a Ident,
	data: &'b Part,
}

impl<'a, 'b> PartMod<'a, 'b> {
	#[must_use]
	pub(crate) fn new(compute: Option<&'a Ident>, data: Option<&'b Part>) -> Option<Self> {
		Some(Self {
			compute: compute?,
			data: data?,
		})
	}
}

impl ToTokens for PartMod<'_, '_> {
	fn to_tokens(&self, tokens: &mut TokenStream2) {
		let Self { compute, data } = self;

		let part = format_ident!("part_{}", data.n);

		let examples = data.examples.iter().map(|example| {
			TestFn::new(
				format_ident!("example_{}", example.n),
				compute,
				&part,
				Solution::WithSolution,
			)
		});

		let puzzle = TestFn::new(
			format_ident!("puzzle"),
			compute,
			&part,
			data.puzzle.solution.is_some(),
		);

		tokens.extend(quote! {
			mod #part {
				use super::*;

				#(#examples)*
				#puzzle
			}
		});
	}
}
