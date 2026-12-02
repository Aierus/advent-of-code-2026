use std::{fs::read_to_string, io, path::Path};

use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, quote};

pub struct Solution {
	data: String,
}

impl Solution {
	pub(crate) fn try_new<P>(dir: P) -> io::Result<Self>
	where
		P: AsRef<Path>,
	{
		let path = dir.as_ref().join("solution");

		Ok(Self {
			data: read_to_string(&path).map_err(|error| Self::map_error(&path, &error))?,
		})
	}

	pub(crate) fn try_new_optional<P>(dir: P) -> io::Result<Option<Self>>
	where
		P: AsRef<Path>,
	{
		let path = dir.as_ref().join("solution");

		let data = match read_to_string(&path) {
			Ok(data) => Some(data),
			Err(error) => match error.kind() {
				io::ErrorKind::NotFound => None,
				_ => return Err(Self::map_error(&path, &error)),
			},
		};

		Ok(data.map(|d| Self { data: d }))
	}

	#[must_use]
	fn map_error<P>(path: P, error: &io::Error) -> io::Error
	where
		P: AsRef<Path>,
	{
		let path = path.as_ref().display();

		io::Error::other(format!("Failed to read solution file at `{path}`: {error}"))
	}
}

impl ToTokens for Solution {
	fn to_tokens(&self, tokens: &mut TokenStream2) {
		let Self { data } = self;

		tokens.extend(quote! {
			pub(crate) const SOLUTION: &str = #data;
		});
	}
}
