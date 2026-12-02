use std::{fs::read_dir, io, path::Path};

use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, format_ident, quote};

use crate::{Example, Puzzle};

pub struct Part {
	pub n: u8,
	pub puzzle: Puzzle,
	pub examples: Vec<Example>,
}

impl Part {
	pub(crate) fn try_new<P>(dir: P, n: u8) -> io::Result<Self>
	where
		P: AsRef<Path>,
	{
		let path = dir.as_ref().join(format!("part-{n}"));

		read_dir(&path).map_err(|error| Self::map_error(&path, &error))?;

		Ok(Self {
			n,
			puzzle: Puzzle::try_new(&path)?,
			examples: Example::try_new_vec(&path)?,
		})
	}

	pub(crate) fn try_new_optional<P>(dir: P, n: u8) -> io::Result<Option<Self>>
	where
		P: AsRef<Path>,
	{
		let path = dir.as_ref().join(format!("part-{n}"));

		if let Err(error) = read_dir(&path) {
			return match error.kind() {
				io::ErrorKind::NotFound => Ok(None),
				_ => Err(Self::map_error(&path, &error)),
			};
		}

		Ok(Some(Self {
			n,
			puzzle: Puzzle::try_new(&path)?,
			examples: Example::try_new_vec(&path)?,
		}))
	}

	#[must_use]
	fn map_error<P>(path: P, error: &io::Error) -> io::Error
	where
		P: AsRef<Path>,
	{
		let path = path.as_ref().display();

		io::Error::other(format!(
			"Failed to read part directory at `{path}`: {error}"
		))
	}
}

impl ToTokens for Part {
	fn to_tokens(&self, tokens: &mut TokenStream2) {
		let Self {
			n,
			puzzle,
			examples,
		} = self;

		let mod_ident = format_ident!("part_{n}");

		tokens.extend(quote! {
			pub(crate) mod #mod_ident {
				#puzzle
				#(#examples)*
			}
		});
	}
}
