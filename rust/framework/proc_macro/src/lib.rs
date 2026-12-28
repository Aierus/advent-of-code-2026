use proc_macro::TokenStream;

use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, format_ident, quote};
use syn::{
	Ident, Token,
	parse::{Parse, ParseStream},
	parse_macro_input,
};

use framework_data::Data;

mod part_mod;
use part_mod::PartMod;

mod test_fn;

mod main_fn;
use main_fn::MainFn;

fn part_result(compute: &Ident, input: &TokenStream2) -> TokenStream2 {
	// Method resolution prefers the inherent method for Result and uses the
	// trait method for plain answers.
	quote! {{
		struct PartOutput<T> {
			value: T,
		}

		trait IntoPartResult<T> {
			fn into_part_result(self) -> ::std::result::Result<T, ::std::convert::Infallible>;
		}

		impl<T> IntoPartResult<T> for PartOutput<T> {
			fn into_part_result(self) -> ::std::result::Result<T, ::std::convert::Infallible> {
				::std::result::Result::Ok(self.value)
			}
		}

		impl<T, E> PartOutput<::std::result::Result<T, E>> {
			fn into_part_result(self) -> ::std::result::Result<T, E> {
				self.value
			}
		}

		PartOutput { value: #compute(#input) }.into_part_result()
	}}
}

struct AdventDef {
	data: Data,
	compute_1: Option<Ident>,
	compute_2: Option<Ident>,
}

impl Parse for AdventDef {
	fn parse(input: ParseStream) -> syn::Result<Self> {
		let data: Data = input.parse()?;
		let comma = input.parse::<Token![,]>();

		if input.is_empty() {
			return Ok(Self {
				data,
				compute_1: None,
				compute_2: None,
			});
		}

		comma?;

		let part_1: Ident = input.parse()?;
		let comma = input.parse::<Token![,]>();

		if input.is_empty() {
			return Ok(Self {
				data,
				compute_1: Some(part_1),
				compute_2: None,
			});
		}

		comma?;

		let part_2: Ident = input.parse()?;
		let _comma = input.parse::<Token![,]>();

		Ok(Self {
			data,
			compute_1: Some(part_1),
			compute_2: Some(part_2),
		})
	}
}

impl ToTokens for AdventDef {
	fn to_tokens(&self, tokens: &mut TokenStream2) {
		let Self {
			data,
			compute_1,
			compute_2,
		} = self;

		let day_year_ident = format_ident!("day_{}_{}", &data.day, &data.year);

		let part_1_mod = PartMod::new(compute_1.as_ref(), Some(&data.part_1));
		let part_2_mod = PartMod::new(compute_2.as_ref(), data.part_2.as_ref());

		let main_fn = MainFn::new(compute_1.as_ref(), compute_2.as_ref());

		tokens.extend(quote! {
			#data

			#[cfg(test)]
			mod solution {
				use super::*;

				mod #day_year_ident {
					use super::*;

					#part_1_mod
					#part_2_mod
				}
			}

			#main_fn
		});
	}
}

#[proc_macro]
pub fn advent_def(input: TokenStream) -> TokenStream {
	let def = parse_macro_input!(input as AdventDef);

	quote! { #def }.into()
}
