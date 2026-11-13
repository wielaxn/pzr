//! A function of the table seen as something that can be called with a tuple of arguments and traced: one impl per number of arguments.
//!
//! The arguments travel as one tuple so the compiler fits each to the function's own parameter type (a `&mut` to a `*mut`, a `&` to a
//! `*const`) at the call site, as it would for a direct call.

use super::super::types::FmodResult;
use super::arg::TraceArg;
use super::value::Value;

/// What a trace needs of a function pointer of the table.
pub trait FmodFn: Copy {
	/// The arguments as one tuple.
	type Args;

	/// Calls the function.
	///
	/// # Safety
	/// The arguments must be valid for the function: handles FMOD gave, pointers to live places, C strings that live through the call.
	unsafe fn call(
		self,
		args: &Self::Args,
	) -> FmodResult;

	/// The values the call read, in order of the arguments.
	fn inputs(args: &Self::Args) -> Vec<Value>;

	/// The values the call wrote, in order of the arguments.
	fn outputs(args: &Self::Args) -> Vec<Value>;
}

macro_rules! fmod_fn_arity {
	($($type:ident : $index:tt),*) => {
		impl<$($type: TraceArg),*> FmodFn for unsafe extern "C" fn($($type),*) -> FmodResult {
			type Args = ($($type,)*);

			#[allow(unused_variables)]
			unsafe fn call(self, args: &Self::Args) -> FmodResult {
				// SAFETY: the caller of `call` promises the arguments are valid for this function.
				unsafe { self($(args.$index),*) }
			}

			#[allow(unused_variables)]
			fn inputs(args: &Self::Args) -> Vec<Value> {
				[$(args.$index.input()),*].into_iter().flatten().collect()
			}

			#[allow(unused_variables)]
			fn outputs(args: &Self::Args) -> Vec<Value> {
				[$(args.$index.output()),*].into_iter().flatten().collect()
			}
		}
	};
}

fmod_fn_arity!(A: 0);
fmod_fn_arity!(A: 0, B: 1);
fmod_fn_arity!(A: 0, B: 1, C: 2);
fmod_fn_arity!(A: 0, B: 1, C: 2, D: 3);
fmod_fn_arity!(A: 0, B: 1, C: 2, D: 3, E: 4);
fmod_fn_arity!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5);
fmod_fn_arity!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6);
fmod_fn_arity!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6, H: 7);
