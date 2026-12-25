use crate::logging::warn;
use crate::options::error::OptionsError;

use std::cell::SyncUnsafeCell;

macro_rules! define_vm_flags {
    ($(pub enum $enum_name:ident: $ty:ty {
        $(
            $variant:ident = $val:literal
        ),* $(,)?
    });+ $(;)?) => {
    $(
        #[derive(Copy, Clone, Debug, PartialEq, Eq)]
        pub enum $enum_name {
            $($variant),*
        }

        impl $enum_name {
            pub fn for_name(name: &str) -> Option<Self> {
                match name {
                    $(
                        stringify!($variant) => Some(Self::$variant),
                    )*
                    _ => None,
                }
            }

            pub(super) unsafe fn set(self, val: $ty) {
                match self {
                    $(
                        Self::$variant => unsafe { *$variant.get() = val },
                    )*
                }
            }

            pub fn get(self) -> $ty {
                match self {
                    $(
                        Self::$variant => unsafe { *$variant.get() },
                    )*
                }
            }
        }

        $(
            #[allow(non_upper_case_globals)]
            static $variant: SyncUnsafeCell<$ty> = SyncUnsafeCell::new($val);
        )*
    )+
    };
}

define_vm_flags! {
	pub enum BooleanFlag: bool {
		IgnoreUnrecognizedVMOptions = false,
		WhiteBoxAPI = false,
		VMContinuations = false,
	};

	pub enum IntFlag: i32 {};

	pub enum IsizeFlag: isize {};

	pub enum UintFlag: u32 {};

	pub enum UsizeFlag: usize {};

	pub enum U64Flag: u64 {};

	pub enum DoubleFlag: f64 {};

	pub enum StringFlag: &'static str {};
}

pub(super) fn parse_vm_flag(opt: &str) -> Result<(), OptionsError> {
	let mut chars = opt.chars();

	let toggle = match chars.next() {
		Some('+') => Some(true),
		Some('-') => Some(false),
		_ => None,
	};

	if let Some(toggle) = toggle {
		let Some(flag) = BooleanFlag::for_name(chars.as_str()) else {
			return Ok(()); // TODO: This should eventually error when more flags are supported
		};

		unsafe { flag.set(toggle) };
		return Ok(());
	}

	let Some((_key, _val)) = opt.split_once('=') else {
		if BooleanFlag::for_name(opt).is_some() {
			return Err(OptionsError::MissingSetting(opt.to_string()));
		}

		return Err(OptionsError::InvalidVmOption(opt.to_string()));
	};

	warn!(TARGETS: (Arguments), "unsupported option `{opt}`");

	Ok(())
}
