use std::{fs::read_dir, io, path::Path};

use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, quote};

use crate::{Input, Solution};

pub struct Puzzle {
	pub input: Input,
	pub solution: Option<Solution>,
}

impl Puzzle {
	pub(crate) fn try_new<P>(dir: P) -> io::Result<Self>
	where
		P: AsRef<Path>,
	{
		let path = dir.as_ref().join("puzzle");

		read_dir(&path).map_err(|error| Self::map_error(&path, &error))?;

		Ok(Self {
			input: Input::try_new(&path)?,
			solution: Solution::try_new_optional(&path)?,
		})
	}

	#[must_use]
	fn map_error<P>(path: P, error: &io::Error) -> io::Error
	where
		P: AsRef<Path>,
	{
		let path = path.as_ref().display();

		io::Error::other(format!(
			"Failed to read puzzle directory at `{path}`: {error}"
		))
	}
}

impl ToTokens for Puzzle {
	fn to_tokens(&self, tokens: &mut TokenStream2) {
		let Self { input, solution } = self;

		tokens.extend(quote! {
			pub(crate) mod puzzle {
				#input
				#solution
		 }
		});
	}
}
