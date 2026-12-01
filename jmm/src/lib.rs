mod attributes;
pub use attributes::*;

use std::ffi::c_int;
use std::ops::{BitAnd, BitOr};

pub use jmm_sys as sys;

/// The JMM interface version
#[repr(i32)]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum JmmVersion {
	V1_0 = 0x2001_0000,
	/// JDK 6
	V1_1 = 0x2001_0100,
	/// JDK 7
	V1_2 = 0x2001_0200,
	/// JDK 7 GA
	V1_2_1 = 0x2001_0201,
	V1_2_2 = 0x2001_0202,
	/// JDK 10
	V2 = 0x2002_0000,
	/// JDK 14
	V3 = 0x2003_0000,
	/// JDK 21
	V4 = 0x2004_0000,
	/// JDK 26
	V5 = 0x2005_0000,
}

impl JmmVersion {
	/// The current version of the JMM interface
	pub const LATEST: Self = JmmVersion::V5;
}

impl TryFrom<c_int> for JmmVersion {
	type Error = ();

	fn try_from(value: c_int) -> Result<Self, Self::Error> {
		match value {
			0x2001_0000 => Ok(Self::V1_0),
			0x2001_0100 => Ok(Self::V1_1),
			0x2001_0200 => Ok(Self::V1_2),
			0x2001_0201 => Ok(Self::V1_2_1),
			0x2001_0202 => Ok(Self::V1_2_2),
			0x2002_0000 => Ok(Self::V2),
			0x2003_0000 => Ok(Self::V3),
			0x2004_0000 => Ok(Self::V4),
			0x2005_0000 => Ok(Self::V5),
			_ => Err(()),
		}
	}
}

/// Optional JMM feature support
#[repr(transparent)]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct OptionalSupport(u32);

impl OptionalSupport {
	pub const NONE: Self = Self(0);
	pub const LOW_MEMORY_DETECTION: Self = Self(1 << 0);
	pub const COMPILATION_TIME_MONITORING: Self = Self(1 << 1);
	pub const THREAD_CONTENTION_MONITORING: Self = Self(1 << 2);
	pub const CURRENT_THREAD_CPU_TIME: Self = Self(1 << 3);
	pub const OTHER_THREAD_CPU_TIME: Self = Self(1 << 4);
	pub const OBJECT_MONITOR_USAGE: Self = Self(1 << 5);
	pub const SYNCHRONIZER_USAGE: Self = Self(1 << 6);
	pub const THREAD_ALLOCATED_MEMORY: Self = Self(1 << 7);
	pub const REMOTE_DIAGNOSTIC_COMMANDS: Self = Self(1 << 8);
}

impl BitAnd for OptionalSupport {
	type Output = Self;

	fn bitand(self, rhs: Self) -> Self::Output {
		Self(self.0 & rhs.0)
	}
}

impl BitOr for OptionalSupport {
	type Output = Self;

	fn bitor(self, rhs: Self) -> Self::Output {
		Self(self.0 | rhs.0)
	}
}

impl From<OptionalSupport> for sys::jmmOptionalSupport {
	fn from(value: OptionalSupport) -> Self {
		sys::jmmOptionalSupport { bits: value.0 }
	}
}
