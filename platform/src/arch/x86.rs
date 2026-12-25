mod features;
pub(super) mod linker;

use features::{CpuFeature, CpuFeatureSet};

use std::arch::x86_64 as arch;
use std::arch::x86_64::CpuidResult;
use std::sync::LazyLock;

fn cpu_microcode_version() -> u32 {
	cfg_select! {
		target_os = "linux" => {
			let Ok(version) =
				std::fs::read_to_string("/sys/devices/system/cpu/cpu0/microcode/version")
			else {
				return 0;
			};

			version
				.trim()
				.strip_prefix("0x")
				.and_then(|val| u32::from_str_radix(val, 16).ok())
				.unwrap_or(0)
		},
		_ => {
			unimplemented!("CPU microcode version detection");
		},
	}
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u128)]
enum Vendor {
	Amd,
	Intel,
	Other { ebx: u32, edx: u32, ecx: u32 },
}

impl Vendor {
	const AMD: u128 = 0x4175_7468_656E_7469_6341_4D44; // "AuthenticAMD"
	const INTEL: u128 = 0x4765_6E75_696E_6549_6E74_656C; // "GenuineIntel"
}

impl From<Vendor> for u128 {
	fn from(value: Vendor) -> Self {
		match value {
			Vendor::Amd => Vendor::AMD,
			Vendor::Intel => Vendor::INTEL,
			Vendor::Other { ebx, ecx, edx } => {
				u128::from(ebx) << 64 | u128::from(edx) << 32 | u128::from(ecx)
			},
		}
	}
}

impl From<CpuidResult> for Vendor {
	fn from(value: CpuidResult) -> Self {
		let vendor =
			u128::from(value.ebx) << 64 | u128::from(value.edx) << 32 | u128::from(value.ecx);
		if vendor == Vendor::AMD {
			Self::Amd
		} else if vendor == Vendor::INTEL {
			Self::Intel
		} else {
			Self::Other {
				ebx: value.ebx,
				edx: value.edx,
				ecx: value.ecx,
			}
		}
	}
}

#[derive(Copy, Clone, Debug)]
struct ExtendedFeaturesLeaf0 {
	ebx: u32,
	ecx: u32,
	edx: u32,
}

#[derive(Copy, Clone, Debug)]
struct ExtendedFeaturesLeaf1 {
	eax: u32,
	edx: u32,
}

#[derive(Copy, Clone, Debug)]
struct ExtendedFeatureBits {
	ecx: u32,
	edx: u32,
}

#[derive(Copy, Clone, Debug)]
struct CpuInfo {
	// cpuid(0)
	max_function: u32,
	vendor: Vendor,
	// cpuid(1)
	full_family_id: u16, // Family ID + Extended family ID
	full_model: u8,      // Model + Extended model ID
	stepping_id: u8,
	feature_info_ecx: u32,
	feature_info_edx: u32,
	// cpuid_count(4, 0x8000001D)
	cores_per_cpu: u8,
	l1_line_size: u16,
	// cpuid(7)
	extended_features_leaf0: ExtendedFeaturesLeaf0,
	// cpuid_count(7, 1)
	extended_features_leaf1: ExtendedFeaturesLeaf1,
	// cpuid(24)
	vector_isa_version: u8,
	// cpuid(0x80000001)
	extended_feature_bits: ExtendedFeatureBits,
	// cpuid(0x80000007)
	tsc_invariant: bool,
}

impl CpuInfo {
	fn collect_features(self) -> CpuFeatureSet {
		let mut features = CpuFeatureSet::default();

		if self.threads_per_core() > 1 {
			features.insert(CpuFeature::HT);
		}

		// cpuid(1), EDX
		for (shift, feature) in [
			(4, CpuFeature::TSC),
			(8, CpuFeature::CX8),
			(15, CpuFeature::CMOV),
			(24, CpuFeature::FXSR),
			(25, CpuFeature::SSE),
			(26, CpuFeature::SSE2),
		] {
			if self.feature_info_edx & 1 << shift != 0 {
				features.insert(feature);
			}
		}

		// cpuid(1), ECX
		for (shift, feature) in [
			(0, CpuFeature::SSE3),
			(1, CpuFeature::CLMUL),
			(9, CpuFeature::SSSE3),
			(12, CpuFeature::FMA),
			(19, CpuFeature::SSE4_1),
			(20, CpuFeature::SSE4_2),
			(23, CpuFeature::POPCNT),
			(25, CpuFeature::AES),
			(31, CpuFeature::HV),
		] {
			if self.feature_info_edx & 1 << shift != 0 {
				features.insert(feature);
			}
		}

		// cpuid(7), EBX
		for (shift, feature) in [
			(3, CpuFeature::BMI1),
			(8, CpuFeature::BMI2),
			(9, CpuFeature::ERMS),
			(11, CpuFeature::RTM),
			(19, CpuFeature::ADX),
			(23, CpuFeature::FLUSHOPT),
			(24, CpuFeature::CLWB),
			(29, CpuFeature::SHA),
		] {
			if self.extended_features_leaf0.ebx & 1 << shift != 0 {
				features.insert(feature);
			}
		}

		// cpuid(7), ECX
		for (shift, feature) in [
			(3, CpuFeature::PKU),
			(4, CpuFeature::OSPKE),
			(7, CpuFeature::CET_SS),
			(22, CpuFeature::RDPID),
		] {
			if self.extended_features_leaf0.ebx & 1 << shift != 0 {
				features.insert(feature);
			}
		}

		// cpuid(7), EDX
		for (shift, feature) in [
			(4, CpuFeature::FSRM),
			(20, CpuFeature::CET_IBT),
			(23, CpuFeature::AVX512_FP16),
		] {
			if self.extended_features_leaf0.ebx & 1 << shift != 0 {
				features.insert(feature);
			}
		}

		if self.vendor == Vendor::Intel {
			if self.extended_feature_bits.edx & 1 << 14 != 0 {
				features.insert(CpuFeature::SERIALIZE);
			}

			if self.extended_feature_bits.edx & 1 << 15 != 0 {
				features.insert(CpuFeature::HYBRID);
			}
		}

		// cpuid(0x80000001), ECX
		for (shift, feature) in [(5, CpuFeature::LZCNT), (8, CpuFeature::AMD_3DNOW_PREFETCH)] {
			if self.extended_feature_bits.ecx & 1 << shift != 0 {
				features.insert(feature);
			}
		}

		if self.vendor == Vendor::Amd && self.extended_feature_bits.edx & 1 << 6 != 0 {
			features.insert(CpuFeature::SSE4A);
		}

		// cpuid(0x80000001), EDX
		if self.extended_feature_bits.edx & 1 << 27 != 0 {
			features.insert(CpuFeature::RDTSCP);
		}

		if self.vendor == Vendor::Amd {
			if self.extended_feature_bits.edx & 1 << 24 != 0 {
				features.insert(CpuFeature::FXSR);
			}

			if self.extended_feature_bits.edx & 1 << 31 != 0 {
				features.insert(CpuFeature::AMD_3DNOW_PREFETCH);
			}
		}

		// cpuid(0x80000007), EDX
		if self.tsc_invariant {
			features.insert(CpuFeature::TSCINV_BIT);
		}

		features
	}

	fn cores_per_cpu(self) -> u8 {
		1 // TODO
	}

	fn threads_per_core(self) -> u8 {
		1 // TODO
	}
}

static CPU_INFO: LazyLock<(CpuInfo, CpuFeatureSet)> = LazyLock::new(|| {
	// Section headers copied from: <https://en.wikipedia.org/wiki/CPUID>

	// EAX=0: Highest Function Parameter and Manufacturer ID
	let vendor_info = arch::__cpuid(0);
	let max_function = vendor_info.eax;
	let vendor = Vendor::from(vendor_info);

	// EAX=1: Processor Info and Feature Bits
	let family_info = arch::__cpuid(1);

	let family_id = (family_info.eax >> 8) & 0b1111;
	let extended_family_id = (family_info.eax >> 20) & 0b1111_1111;
	let full_family_id = (family_id + extended_family_id) as u16;

	let model = ((family_info.eax >> 4) & 0b1111) as u8;
	let extended_model_id = ((family_info.eax >> 16) & 0b1111) as u8;
	let full_model = model + extended_model_id;

	let stepping_id = (family_info.eax & 0b1111) as u8;
	let feature_info_ecx = family_info.ecx;
	let feature_info_edx = family_info.edx;

	// EAX=4 and EAX=8000'001Dh: Cache Hierarchy and Topology
	let cache_hierarchy = arch::__cpuid_count(4, 0x8000_001D);
	let cores_per_cpu = (cache_hierarchy.eax & 0b11_1111) as u8 + 1;
	let l1_line_size = (cache_hierarchy.ebx & 0b111_1111_1111) as u16;

	// EAX=7, ECX=0: Extended Features
	let extended_features_leaf0 = arch::__cpuid(7);
	let extended_features_leaf0 = ExtendedFeaturesLeaf0 {
		ebx: extended_features_leaf0.ebx,
		ecx: extended_features_leaf0.ecx,
		edx: extended_features_leaf0.edx,
	};

	// EAX=7, ECX=1: Extended Features
	let extended_features_leaf1 = arch::__cpuid_count(7, 1);
	let extended_features_leaf1 = ExtendedFeaturesLeaf1 {
		eax: extended_features_leaf1.eax,
		edx: extended_features_leaf1.edx,
	};

	// EAX=24h, ECX=0: AVX10 Converged Vector ISA
	let vector_isa_version = arch::__cpuid(24);
	let vector_isa_version = (vector_isa_version.ebx & 0b1111_1111) as u8;

	// EAX=8000'0001h: Extended Processor Info and Feature Bits
	let extended_feature_bits = arch::__cpuid(0x8000_0001);
	let extended_feature_bits = ExtendedFeatureBits {
		ecx: extended_feature_bits.ecx,
		edx: extended_feature_bits.edx,
	};

	// EAX=8000'0007h: Processor Power Management Information and RAS Capabilities
	let power_management_info = arch::__cpuid(0x8000_0007);
	let tsc_invariant = power_management_info.edx >> 8 > 0;

	let info = CpuInfo {
		max_function,
		vendor,
		full_family_id,
		full_model,
		stepping_id,
		feature_info_ecx,
		feature_info_edx,
		cores_per_cpu,
		l1_line_size,
		extended_features_leaf0,
		extended_features_leaf1,
		vector_isa_version,
		extended_feature_bits,
		tsc_invariant,
	};

	(info, info.collect_features())
});

pub fn cpu_features() -> String {
	let (info, features) = &*CPU_INFO;

	let core_info = if features.contains(CpuFeature::HYBRID) {
		String::from("hybrid")
	} else {
		format!(
			"{} cores per cpu, {} threads per core",
			info.cores_per_cpu(),
			info.threads_per_core()
		)
	};

	format!(
		"({core_info}) family {} model {} stepping {} microcode {:#X}, {features}",
		info.full_family_id,
		info.full_model,
		info.stepping_id,
		cpu_microcode_version()
	)
}
