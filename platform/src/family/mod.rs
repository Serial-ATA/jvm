mod signals;
pub use signals::*;

pub mod containers;
pub mod env;
pub mod libs;
pub mod mem;
pub mod properties;
pub mod thread;
pub mod time;

// `target_family` specific exports

cfg_select! {
	unix => {
		mod unix;
		use unix as imp;
	},
	windows => {
		mod windows;
		use windows as imp;
	},
	_ => {
		compile_error!("target family is not supported!");
	},
}
