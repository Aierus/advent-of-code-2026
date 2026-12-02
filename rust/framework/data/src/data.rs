use std::{fs::read_dir, io, path::Path};

use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, quote};
use syn::{
	LitInt,
	parse::{Parse, ParseStream},
};

use crate::kw;

use crate::Part;

pub struct Data {
	pub year: u16,
	pub day: u8,
	pub part_1: Part,
	pub part_2: Option<Part>,
}

impl Data {
	pub fn try_new<P>(dir: P, year: u16, day: u8) -> io::Result<Self>
	where
		P: AsRef<Path>,
	{
		let dir = dir.as_ref();

		read_dir(dir).map_err(|error| {
			io::Error::other(format!(
				"Failed to read data directory at `{}`: {error}",
				dir.display()
			))
		})?;

		let dir = dir.join(format!("{year}"));

		read_dir(&dir).map_err(|error| {
			io::Error::other(format!(
				"Failed to read year directory at `{}`: {error}",
				dir.display()
			))
		})?;

		let dir = dir.join(format!("day-{day}"));

		read_dir(&dir).map_err(|error| {
			io::Error::other(format!(
				"Failed to read day directory at `{}`: {error}",
				dir.display()
			))
		})?;

		Ok(Self {
			year,
			day,
			part_1: Part::try_new(&dir, 1)?,
			part_2: Part::try_new_optional(&dir, 2)?,
		})
	}
}

impl Parse for Data {
	fn parse(input: ParseStream) -> syn::Result<Self> {
		let year_tok = input.parse::<LitInt>()?;

		let year = year_tok
			.base10_parse()
			.map_err(|e| syn::Error::new_spanned(&year_tok, format!("Expected u16 literal: {e}")))?;

		input.parse::<kw::day>()?;

		let day_tok = input.parse::<LitInt>()?;

		let day = day_tok
			.base10_parse()
			.map_err(|e| syn::Error::new_spanned(&day_tok, format!("Expected u8 literal: {e}")))?;

		let data_path = Path::new(env!("CARGO_MANIFEST_DIR"))
			.parent()
			.and_then(|p| p.parent())
			.and_then(|p| p.parent())
			.map(|p| p.join("data"))
			.ok_or_else(|| {
				syn::Error::new_spanned(&day_tok, "Failed to construct data directory path")
			})?;

		Self::try_new(data_path, year, day).map_err(|e| syn::Error::new_spanned(&day_tok, e))
	}
}

impl ToTokens for Data {
	fn to_tokens(&self, tokens: &mut TokenStream2) {
		let Self { part_1, part_2, .. } = self;

		tokens.extend(quote! {
			pub(crate) mod data {
				#part_1
				#part_2
			}
		});
	}
}
