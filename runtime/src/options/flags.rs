use crate::options::error::OptionsError;

use std::cell::SyncUnsafeCell;

// Matching the type names in Hotspot, since they're user-facing (see `print()`)
#[allow(non_camel_case_types)]
mod type_aliases {
	pub(super) type int = i32;
	pub(super) type intx = isize;
	pub(super) type uint64_t = u64;
	pub(super) type uintx = usize;
	pub(super) type size_t = usize;
	pub(super) type double = f64;
	pub(super) type ccstr = &'static str;
	#[expect(dead_code, reason = "not needed yet")]
	pub(super) type ccstrlist = ();
}

use type_aliases::*;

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

            #[allow(dead_code)] // not all types are filled out yet
            unsafe fn set(self, val: $ty) {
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

        impl AsRef<str> for $enum_name {
            fn as_ref(&self) -> &str {
                match self {
                    $(
                        Self::$variant => stringify!($variant),
                    )*
                    #[allow(unreachable_patterns)] // not all types are filled out yet
                    _ => unreachable!()
                }
            }
        }

        impl std::fmt::Display for $enum_name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{:>9} {:<39} = {:<30}", stringify!($ty), self.as_ref(), self.get())
            }
        }

        $(
            #[allow(non_upper_case_globals)]
            static $variant: SyncUnsafeCell<$ty> = SyncUnsafeCell::new($val);
        )*
    )+

    // TODO: The flags should be sorted alphabetically
    pub fn print() {
        println!("[Global flags]");
        $(
            $(
                println!("{}", $enum_name::$variant);
            )*
        )*
    }

    fn set(full: &str, name: &str, val: &str) -> Result<(), OptionsError> {
        match name {
            $(
                $(
                    stringify!($variant) => {
                        let val = val.parse().map_err(|_| OptionsError::InvalidVmOption(full.to_string()))?;
                        unsafe { $enum_name::$variant.set(val); }
                    },
                )*
            )*
            _ => return Err(OptionsError::UnknownVmOption(name.to_string()))
        }

        Ok(())
    }
    };
}

define_vm_flags! {
	pub enum BooleanFlag: bool {
		IgnoreUnrecognizedVMOptions = false,
		PrintFlagsFinal = false,
		WhiteBoxAPI = false,
		VMContinuations = false,
		UseContainerSupport = true,
		CompactStrings = true,
	};

	pub enum IntFlag: int {
		MaxJavaStackTraceDepth = 1024,
	};

	pub enum IsizeFlag: intx {};

	pub enum UintFlag: uintx {};

	pub enum UsizeFlag: size_t {};

	pub enum U64Flag: uint64_t {};

	pub enum DoubleFlag: double {
		MaxRAMPercentage = 25.0,
		MinRAMPercentage = 50.0,
	};

	pub enum StringFlag: ccstr {};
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

	let Some((key, val)) = opt.split_once('=') else {
		if BooleanFlag::for_name(opt).is_some() {
			return Err(OptionsError::MissingSetting(opt.to_string()));
		}

		return Err(OptionsError::InvalidVmOption(opt.to_string()));
	};

	if let Err(e) = set(opt, key, val) {
		if matches!(e, OptionsError::UnknownVmOption(_)) {
			return Ok(()); // TODO: This should eventually error when more flags are supported
		}

		return Err(e);
	}

	Ok(())
}
