use crate::logging::warn;
use crate::options::error::OptionsError;

use std::cell::SyncUnsafeCell;

macro_rules! define_product_flags {
    (pub enum ProductFlags {
        $(
            $variant:ident = $val:literal
        ),+ $(,)?
    }) => {
        #[derive(Copy, Clone, Debug, PartialEq, Eq)]
        pub enum ProductFlag {
            $($variant),+
        }

        impl ProductFlag {
            pub fn for_name(name: &str) -> Option<Self> {
                match name {
                    $(
                        stringify!($variant) => Some(Self::$variant),
                    )+
                    _ => None,
                }
            }

            pub(super) unsafe fn set(self, val: bool) {
                match self {
                    $(
                        Self::$variant => unsafe { *$variant.get() = val },
                    )+
                }
            }

            pub fn get(self) -> bool {
                match self {
                    $(
                        Self::$variant => unsafe { *$variant.get() },
                    )+
                }
            }
        }

        $(
            #[allow(non_upper_case_globals)]
            static $variant: SyncUnsafeCell<bool> = SyncUnsafeCell::new($val);
        )+
    };
}

define_product_flags! {
	pub enum ProductFlags {
		IgnoreUnrecognizedVMOptions = false,
		WhiteBoxAPI = false,
	}
}

pub(super) fn parse_vm_flag(opt: &str) -> Result<(), OptionsError> {
	let mut chars = opt.chars();

	let toggle = match chars.next() {
		Some('+') => Some(true),
		Some('-') => Some(false),
		_ => None,
	};

	if let Some(toggle) = toggle {
		let Some(flag) = ProductFlag::for_name(chars.as_str()) else {
			return Ok(()); // TODO: This should eventually error when more flags are supported
		};

		unsafe { flag.set(toggle) };
		return Ok(());
	}

	let Some((_key, _val)) = opt.split_once('=') else {
		if ProductFlag::for_name(opt).is_some() {
			return Err(OptionsError::MissingSetting(opt.to_string()));
		}

		return Err(OptionsError::InvalidVmOption(opt.to_string()));
	};

	warn!(TARGETS: (Arguments), "unsupported option `{opt}`");

	Ok(())
}
