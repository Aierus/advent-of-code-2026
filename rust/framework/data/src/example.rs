use std::{fs::read_dir, io, path::Path};

use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, format_ident, quote};

use crate::{Input, Solution};

pub struct Example {
	pub n: u8,
	pub input: Input,
	pub solution: Solution,
}

impl Example {
	fn try_new<P>(dir: P, n: u8) -> io::Result<Self>
	where
		P: AsRef<Path>,
	{
		let path = dir.as_ref().join(format!("example-{n}"));

		read_dir(&path).map_err(|error| Self::map_error(&path, &error))?;

		Ok(Self {
			n,
			input: Input::try_new(&path)?,
			solution: Solution::try_new(&path)?,
		})
	}

	fn try_new_optional<P>(dir: P, n: u8) -> io::Result<Option<Self>>
	where
		P: AsRef<Path>,
	{
		let path = dir.as_ref().join(format!("example-{n}"));

		if let Err(error) = read_dir(&path) {
			return match error.kind() {
				io::ErrorKind::NotFound => Ok(None),
				_ => Err(Self::map_error(&path, &error)),
			};
		}

		Ok(Some(Self {
			n,
			input: Input::try_new(&path)?,
			solution: Solution::try_new(&path)?,
		}))
	}

	pub(crate) fn try_new_vec<P>(dir: P) -> io::Result<Vec<Self>>
	where
		P: AsRef<Path>,
	{
		let example_1 = Self::try_new(&dir, 1)?;

		let mut examples = (2u8..)
			.map(|n| Self::try_new_optional(&dir, n))
			.map_while(Result::transpose)
			.collect::<io::Result<Vec<_>>>()?;

		examples.insert(0, example_1);

		Ok(examples)
	}

	#[must_use]
	fn map_error<P>(path: P, error: &io::Error) -> io::Error
	where
		P: AsRef<Path>,
	{
		let path = path.as_ref().display();

		io::Error::other(format!(
			"Failed to read example directory at `{path}`: {error}"
		))
	}
}

impl ToTokens for Example {
	fn to_tokens(&self, tokens: &mut TokenStream2) {
		let Self { n, input, solution } = self;

		let example_ident = format_ident!("example_{n}");

		tokens.extend(quote! {
			pub(crate) mod #example_ident {
				#input
				#solution
		 }
		});
	}
}
