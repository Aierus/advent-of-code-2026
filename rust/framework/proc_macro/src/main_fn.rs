use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, format_ident, quote};
use syn::Ident;

use crate::part_result;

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

		let run_part = |compute: &Ident, number: u8| {
			let part = format_ident!("part_{number}");
			let result = part_result(compute, &quote!(self::data::#part::puzzle::INPUT));
			quote! {
				match #result {
					::std::result::Result::Ok(answer) => {
						::std::println!("Computed `{:?}` for part {}", answer, #number);
					}
					::std::result::Result::Err(error) => {
						::std::eprintln!("Part {} failed: {:?}", #number, error);
						return ::std::process::ExitCode::FAILURE;
					}
				}
			}
		};
		let compute_1 = compute_1.map(|compute| run_part(compute, 1));
		let compute_2 = compute_2.map(|compute| run_part(compute, 2));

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
			fn main() -> ::std::process::ExitCode {
				#fn_body
				::std::process::ExitCode::SUCCESS
			}
		});
	}
}
