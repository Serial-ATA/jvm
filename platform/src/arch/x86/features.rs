use std::fmt::{Display, Formatter};

/// The "well known" CPU features from `jdk/test/whitebox/CPUInfoTest.java`
#[derive(Copy, Clone, Debug)]
#[repr(u8)]
#[allow(non_camel_case_types)]
pub enum CpuFeature {
	CX8 = 0,
	CMOV,
	FXSR,
	HT,
	AMD_3DNOW_PREFETCH,
	SSE,
	SSE2,
	SSE3,
	SSSE3,
	SSE4A,
	SSE4_1,
	SSE4_2,
	POPCNT,
	LZCNT,
	TSC,
	TSCINV_BIT,
	TSCINV,
	AVX,
	AVX2,
	AES,
	ERMS,
	CLMUL,
	BMI1,
	BMI2,
	RTM,
	ADX,
	AVX512F,
	AVX512DQ,
	AVX512PF,
	AVX512ER,
	AVX512CD,
	AVX512BW,
	AVX512VL,
	SHA,
	FMA,
	VZEROUPPER,
	AVX512_VPOPCNTDQ,
	AVX512_VPCLMULQDQ,
	VAES,
	AVX512_VNNI,
	FLUSHOPT,
	CLWB,
	AVX512_VBMI2,
	AVX512_VBMI,
	HV,
	SERIALIZE,
	RDTSCP,
	RDPID,
	FSRM,
	GFNI,
	AVX512_BITALG,
	F16C,
	PKU,
	OSPKE,
	CET_IBT,
	CET_SS,
	AVX512_IFMA,
	AVX_IFMA,
	APX_F,
	SHA512,
	AVX512_FP16,
	AVX10_1,
	AVX10_2,
	HYBRID,
}

impl AsRef<str> for CpuFeature {
	fn as_ref(&self) -> &str {
		match self {
			Self::CX8 => "cx8",
			Self::CMOV => "cmov",
			Self::FXSR => "fxsr",
			Self::HT => "ht",
			Self::AMD_3DNOW_PREFETCH => "3dnowpref",
			Self::SSE => "sse",
			Self::SSE2 => "sse2",
			Self::SSE3 => "sse3",
			Self::SSSE3 => "ssse3",
			Self::SSE4A => "sse4a",
			Self::SSE4_1 | Self::SSE4_2 => "sse4",
			Self::POPCNT => "popcnt",
			Self::LZCNT => "lzcnt",
			Self::TSC => "tsc",
			Self::TSCINV_BIT => "tscinvbit",
			Self::TSCINV => "tscinv",
			Self::AVX => "avx",
			Self::AVX2 => "avx2",
			Self::AES => "aes",
			Self::ERMS => "erms",
			Self::CLMUL => "clmul",
			Self::BMI1 => "bmi1",
			Self::BMI2 => "bmi2",
			Self::RTM => "rtm",
			Self::ADX => "adx",
			Self::AVX512F => "avx512f",
			Self::AVX512DQ => "avx512dq",
			Self::AVX512PF => "avx512pf",
			Self::AVX512ER => "avx512er",
			Self::AVX512CD => "avx512cd",
			Self::AVX512BW => "avx512bw",
			Self::AVX512VL => "avx512vl",
			Self::SHA => "sha",
			Self::FMA => "fma",
			Self::VZEROUPPER => "vzeroupper",
			Self::AVX512_VPOPCNTDQ => "avx512_vpopcntdq",
			Self::AVX512_VPCLMULQDQ => "avx512_vpclmulqdq",
			Self::VAES => "vaes",
			Self::AVX512_VNNI => "avx512_vnni",
			Self::FLUSHOPT => "clflushopt",
			Self::CLWB => "clwb",
			Self::AVX512_VBMI2 => "avx512_vbmi2",
			Self::AVX512_VBMI => "avx512_vbmi",
			Self::HV => "hv",
			Self::SERIALIZE => "serialize",
			Self::RDTSCP => "rdtscp",
			Self::RDPID => "rdpid",
			Self::FSRM => "fsrm",
			Self::GFNI => "gfni",
			Self::AVX512_BITALG => "avx512_bitalg",
			Self::F16C => "f16c",
			Self::PKU => "pku",
			Self::OSPKE => "ospke",
			Self::CET_IBT => "cet_ibt",
			Self::CET_SS => "cet_ss",
			Self::AVX512_IFMA => "avx512_ifma",
			Self::AVX_IFMA => "avx_ifma",
			Self::APX_F => "apx_f",
			Self::SHA512 => "sha512",
			Self::AVX512_FP16 => "avx512_fp16",
			Self::AVX10_1 => "avx10_1",
			Self::AVX10_2 => "avx10_2",
			Self::HYBRID => "hybrid",
		}
	}
}

/// A collection of [`CpuFeature`]s.
#[derive(Copy, Clone, PartialEq, Eq, Default)]
pub struct CpuFeatureSet(u128);

impl CpuFeatureSet {
	pub const fn insert(&mut self, feature: CpuFeature) {
		self.0 |= 1 << (feature as u8);
	}

	/// Checks if the tag is contained in the set.
	pub fn contains(&self, feature: CpuFeature) -> bool {
		self.0 & (1 << (feature as u8)) != 0
	}

	pub fn iter(&self) -> impl Iterator<Item = CpuFeature> {
		let mut bits = self.0;
		std::iter::from_fn(move || {
			if bits == 0 {
				return None;
			}

			let tag = unsafe {
				std::mem::transmute::<u8, CpuFeature>(
					u8::try_from(bits.trailing_zeros())
						.expect("the maximum feature value should be less than 16"),
				)
			};

			bits ^= bits & bits.overflowing_neg().0;
			Some(tag)
		})
	}
}

impl Display for CpuFeatureSet {
	fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
		let mut tags = String::new();
		let len = self.iter().count();

		for (idx, tag) in self.iter().enumerate() {
			tags.push_str(tag.as_ref());
			if idx != len - 1 {
				tags.push_str(", ");
			}
		}

		f.pad(&tags)
	}
}
