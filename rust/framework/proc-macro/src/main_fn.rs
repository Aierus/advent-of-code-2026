use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, quote};
use syn::Ident;

pub(crate) struct MainFn<'a, 'b> {
	compute_1: Option<&'a Ident>,
	compute_2: Option<&'b Ident>,
}

impl<'a, 'b> MainFn<'a, 'b> {
	#[must_use]
	pub(crate) const fn new(compute_1: Option<&'a Ident>, compute_2: Option<&'b Ident>) -> Self {
		Self {
			compute_1,
			compute_2,
		}
	}
}

impl ToTokens for MainFn<'_, '_> {
	fn to_tokens(&self, tokens: &mut TokenStream2) {
		let Self {
			compute_1,
			compute_2,
		} = self;

		let compute_1 = compute_1.map(|compute| {
			quote! {
				::std::println!(
					"Computed `{:?}` for part 1",
					#compute(self::data::part_1::puzzle::INPUT)
				);
			}
		});
		let compute_2 = compute_2.map(|compute| {
			quote! {
				::std::println!(
					"Computed `{:?}` for part 2",
					#compute(self::data::part_2::puzzle::INPUT)
				);
			}
		});

		let fn_body = match (compute_1, compute_2) {
			(Some(compute_1), Some(compute_2)) => quote! {
				#compute_1
				#compute_2
			},
			(Some(compute), None) | (None, Some(compute)) => compute,
			(None, None) => quote! {
				::std::println!("Nothing to compute");
			},
		};

		tokens.extend(quote! {
			fn main() {
				#fn_body
			}
		});
	}
}
