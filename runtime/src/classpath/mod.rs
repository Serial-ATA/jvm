pub mod jar;
pub mod jimage;
pub mod loader;

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::nonpoison::RwLock;

use common::int_types::u1;
use zip::ZipArchive;

#[derive(Default)]
pub struct ClassPath {
	entries: RwLock<Vec<ClassPathEntry>>,
}

impl std::fmt::Debug for ClassPath {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		let entries = self.entries.read();
		let len = entries.len();

		for (index, entry) in entries.iter().enumerate() {
			write!(f, "{entry:?}")?;
			if index + 1 != len {
				f.write_str(":")?;
			}
		}

		Ok(())
	}
}

impl ClassPath {
	/// Append an entry to the classpath
	pub fn add_entry(&self, entry: ClassPathEntry) {
		if !entry.exists() {
			return;
		}

		self.entries.write().push(entry);
	}

	/// Attempt to find an entry on the classpath by name
	///
	/// If the entry is found, the parsed bytes are returned.
	pub fn find_entry(&self, name: &str) -> Option<Vec<u1>> {
		self.entries
			.read()
			.iter()
			.find_map(|entry| entry.find(name))
	}
}

/// A zip (.zip/.jar) classpath entry
pub enum ZipEntry {
	Unopened,
	Open(ZipArchive<File>),
}

pub enum ClassPathEntry {
	Dir(PathBuf),
	Zip {
		path: PathBuf,
		archive: Mutex<ZipEntry>,
	},
}

impl std::fmt::Debug for ClassPathEntry {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			ClassPathEntry::Dir(path) | ClassPathEntry::Zip { path, .. } => write!(f, "{path:?}"),
		}
	}
}

impl ClassPathEntry {
	pub fn new<P: AsRef<Path>>(path: P) -> Self {
		let path = path.as_ref();
		match path.extension().and_then(|ext| ext.to_str()) {
			Some("jar" | "zip") => Self::Zip {
				path: path.to_path_buf(),
				archive: Mutex::new(ZipEntry::Unopened),
			},
			_ => Self::Dir(path.to_path_buf()),
		}
	}

	/// Whether the entry actually exists on disk
	fn exists(&self) -> bool {
		match self {
			ClassPathEntry::Dir(path) | ClassPathEntry::Zip { path, .. } => path.exists(),
		}
	}

	/// Attempt to find an entry by `name`
	fn find(&self, name: &str) -> Option<Vec<u1>> {
		// TODO: Zero error handling... not even a little bit
		match self {
			ClassPathEntry::Dir(path) => {
				let class_path = path.join(name);
				if class_path.exists() {
					return Some(std::fs::read(class_path).unwrap());
				}

				None
			},
			ClassPathEntry::Zip { path, archive } => {
				let mut zip_entry = archive.lock().unwrap();
				if let ZipEntry::Unopened = &*zip_entry {
					let Ok(file) = File::open(path) else {
						return None;
					};

					let archive = ZipArchive::new(file).unwrap();
					*zip_entry = ZipEntry::Open(archive);
				}

				let ZipEntry::Open(archive) = &mut *zip_entry else {
					unreachable!();
				};

				if let Ok(mut file) = archive.by_name(name) {
					let mut file_contents = Vec::with_capacity(file.size() as usize);
					file.read_to_end(&mut file_contents).unwrap();
					return Some(file_contents);
				}

				None
			},
		}
	}
}
