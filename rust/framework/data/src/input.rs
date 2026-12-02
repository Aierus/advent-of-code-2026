use std::{fs::read_to_string, io, path::Path};

use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, quote};

pub struct Input {
	data: String,
}

impl Input {
	pub(crate) fn try_new<P>(dir: P) -> io::Result<Self>
	where
		P: AsRef<Path>,
	{
		let path = dir.as_ref().join("input");

		Ok(Self {
			data: read_to_string(&path).map_err(|error| Self::map_error(&path, &error))?,
		})
	}

	#[must_use]
	fn map_error<P>(path: P, error: &io::Error) -> io::Error
	where
		P: AsRef<Path>,
	{
		let path = path.as_ref().display();

		io::Error::other(format!("Failed to read input file at `{path}`: {error}"))
	}
}

impl ToTokens for Input {
	fn to_tokens(&self, tokens: &mut TokenStream2) {
		let Self { data } = self;

		tokens.extend(quote! {
			pub(crate) const INPUT: &str = #data;
		});
	}
}
