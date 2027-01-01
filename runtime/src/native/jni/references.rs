use crate::objects::class::ClassPtr;
use crate::objects::field::Field;
use crate::objects::instance::array::{
	ObjectArrayInstanceRef, PrimitiveArrayInstanceRef, PrimitiveType,
};
use crate::objects::instance::mirror::MirrorInstanceRef;
use crate::objects::method::Method;
use crate::objects::reference::Reference;
use crate::thread::JavaThread;

use std::cell::SyncUnsafeCell;
use std::collections::LinkedList;
use std::marker::ConstParamTy;
use std::ptr::NonNull;
use std::sync::{LazyLock, Mutex};

use ::jni::objects::{
	JArray, JBooleanArray, JByteArray, JCharArray, JClass, JDoubleArray, JFieldId, JFloatArray,
	JIntArray, JLongArray, JMethodId, JObject, JObjectArray, JShortArray, JString, JThrowable,
	JWeak,
};
use ::jni::sys::{
	JNI_ERR, JNI_OK, JNIEnv, jarray, jboolean, jbyte, jchar, jclass, jdouble, jfieldID, jfloat,
	jint, jlong, jmethodID, jobject, jobjectArray, jshort,
};
use common::sync::ForceSendSync;

/// Types that can be converted into JNI objects
pub trait JniObjectType {
	type JniTarget;
	type JniSafeWrapper;

	fn ptr(self) -> Option<NonNull<()>>;

	fn from_ptr(ptr: *mut *mut ()) -> Self::JniTarget;

	unsafe fn wrap(raw: Self::JniTarget) -> Self::JniSafeWrapper;

	fn null() -> Self::JniTarget;
}

impl JniObjectType for Reference {
	type JniTarget = jobject;
	type JniSafeWrapper = JObject;

	fn ptr(self) -> Option<NonNull<()>> {
		if self.is_null() {
			return None;
		}

		// SAFETY: Verified non-null
		Some(unsafe { NonNull::new_unchecked(self.raw_tagged().cast_mut()) })
	}

	fn from_ptr(ptr: *mut *mut ()) -> Self::JniTarget {
		ptr as Self::JniTarget
	}

	unsafe fn wrap(raw: Self::JniTarget) -> Self::JniSafeWrapper {
		if raw.is_null() {
			return JObject::null();
		}

		unsafe { JObject::from_raw(raw) }
	}

	fn null() -> Self::JniTarget {
		std::ptr::null_mut() as Self::JniTarget
	}
}

impl JniObjectType for ClassPtr {
	type JniTarget = jclass;
	type JniSafeWrapper = JClass;

	fn ptr(self) -> Option<NonNull<()>> {
		<Reference as JniObjectType>::ptr(Reference::mirror(self.mirror()))
	}

	fn from_ptr(ptr: *mut *mut ()) -> Self::JniTarget {
		ptr as Self::JniTarget
	}

	unsafe fn wrap(raw: Self::JniTarget) -> Self::JniSafeWrapper {
		debug_assert!(!raw.is_null());
		unsafe { JClass::from_raw(raw) }
	}

	fn null() -> Self::JniTarget {
		unreachable!("null class pointers should never exist")
	}
}

impl JniObjectType for MirrorInstanceRef {
	type JniTarget = jclass;
	type JniSafeWrapper = JClass;

	fn ptr(self) -> Option<NonNull<()>> {
		<Reference as JniObjectType>::ptr(Reference::mirror(self))
	}

	fn from_ptr(ptr: *mut *mut ()) -> Self::JniTarget {
		ptr as Self::JniTarget
	}

	unsafe fn wrap(raw: Self::JniTarget) -> Self::JniSafeWrapper {
		debug_assert!(!raw.is_null());
		unsafe { JClass::from_raw(raw) }
	}

	fn null() -> Self::JniTarget {
		unreachable!("null mirror pointers should never exist")
	}
}

impl JniObjectType for ObjectArrayInstanceRef {
	type JniTarget = jobjectArray;
	type JniSafeWrapper = JObjectArray;

	fn ptr(self) -> Option<NonNull<()>> {
		<Reference as JniObjectType>::ptr(Reference::object_array(self))
	}

	fn from_ptr(ptr: *mut *mut ()) -> Self::JniTarget {
		ptr as Self::JniTarget
	}

	unsafe fn wrap(raw: Self::JniTarget) -> Self::JniSafeWrapper {
		debug_assert!(!raw.is_null());
		unsafe { JObjectArray::from_raw(raw) }
	}

	fn null() -> Self::JniTarget {
		std::ptr::null_mut() as Self::JniTarget
	}
}

impl JniObjectType for PrimitiveArrayInstanceRef {
	type JniTarget = jarray;
	type JniSafeWrapper = JArray;

	fn ptr(self) -> Option<NonNull<()>> {
		<Reference as JniObjectType>::ptr(Reference::array(self))
	}

	fn from_ptr(ptr: *mut *mut ()) -> Self::JniTarget {
		ptr as Self::JniTarget
	}

	unsafe fn wrap(raw: Self::JniTarget) -> Self::JniSafeWrapper {
		debug_assert!(!raw.is_null());
		unsafe { JArray::from_raw(raw) }
	}

	fn null() -> Self::JniTarget {
		std::ptr::null_mut() as Self::JniTarget
	}
}

impl JniObjectType for &'static Field {
	type JniTarget = jfieldID;
	type JniSafeWrapper = JFieldId;

	fn ptr(self) -> Option<NonNull<()>> {
		// SAFETY: Constructed from a valid reference
		Some(unsafe { NonNull::new_unchecked(std::ptr::from_ref(self).cast::<()>().cast_mut()) })
	}

	fn from_ptr(ptr: *mut *mut ()) -> Self::JniTarget {
		ptr as Self::JniTarget
	}

	unsafe fn wrap(raw: Self::JniTarget) -> Self::JniSafeWrapper {
		debug_assert!(!raw.is_null());
		unsafe { JFieldId::from_raw(raw) }
	}

	fn null() -> Self::JniTarget {
		unreachable!("null field pointers should never exist")
	}
}

impl JniObjectType for &'static Method {
	type JniTarget = jmethodID;
	type JniSafeWrapper = JMethodId;

	fn ptr(self) -> Option<NonNull<()>> {
		// SAFETY: Constructed from a valid reference
		Some(unsafe { NonNull::new_unchecked(std::ptr::from_ref(self).cast::<()>().cast_mut()) })
	}

	fn from_ptr(ptr: *mut *mut ()) -> Self::JniTarget {
		ptr as Self::JniTarget
	}

	unsafe fn wrap(raw: Self::JniTarget) -> Self::JniSafeWrapper {
		debug_assert!(!raw.is_null());
		unsafe { JMethodId::from_raw(raw) }
	}

	fn null() -> Self::JniTarget {
		unreachable!("null method pointers should never exist")
	}
}

/// Primitive array type info
///
/// Primitive arrays function the same allocation-wise, but [`JniObjectStorage::allocate_array_wrapped()`] will
/// do an extra component type verification beforehand.
pub trait JniArrayType {
	type Element: PrimitiveType;

	unsafe fn from_raw(raw: jarray) -> Self;
}

macro_rules! jni_array_types {
	($($ty:ty => $elem:ty),* $(,)?) => {
		$(
			impl JniArrayType for $ty {
				type Element = $elem;

				unsafe fn from_raw(raw: jarray) -> Self {
					debug_assert!(!raw.is_null());
					unsafe { <$ty>::from_raw(raw) }
				}
			}
		)*
	};
}

jni_array_types!(
	JBooleanArray => jboolean,
	JCharArray => jchar,
	JFloatArray => jfloat,
	JDoubleArray => jdouble,
	JByteArray => jbyte,
	JShortArray => jshort,
	JIntArray => jint,
	JLongArray => jlong,
);

/// The type of JNI object reference
#[derive(Copy, Clone, Debug, PartialEq, Eq, ConstParamTy)]
pub enum ObjectReferenceType {
	/// The reference is local to the current thread
	Local = 0b0,
	/// The reference is globally available
	Global = 0b1,
}

#[derive(Copy, Clone, Default, Debug)]
enum Slot {
	// We only ever access occupied slots by pointer. We *construct* `Occupied` slots, but never
	// read them as such, so the compiler doesn't know this is significant.
	#[allow(dead_code)]
	Occupied(ForceSendSync<NonNull<()>>),
	#[default]
	Empty,
}

const _: () = {
	assert!(
		size_of::<Slot>() == size_of::<usize>(),
		"`Slot` must be pointer-sized"
	);
};

const CHUNK_SIZE: usize = 4096;

struct Chunk {
	slots: [Slot; CHUNK_SIZE],
	index: usize,
}

impl Chunk {
	/// Add an entry to the chunk
	///
	/// Returns a pointer to the slot and a boolean indicating whether the chunk is exhausted
	fn push(&mut self, slot: Slot) -> (*const Slot, bool) {
		debug_assert!(self.index < CHUNK_SIZE);

		let slot_ptr = unsafe {
			let ptr = self.slots.as_mut_ptr().add(self.index);
			*ptr = slot;

			ptr
		};

		self.index += 1;
		let full = self.index == CHUNK_SIZE;

		(slot_ptr, full)
	}
}

impl Default for Chunk {
	fn default() -> Self {
		Self {
			slots: [Slot::Empty; CHUNK_SIZE],
			index: 0,
		}
	}
}

/// A collection of active JNI object references
pub struct JniObjectStorage<
	const REFERENCE_TYPE: ObjectReferenceType = { ObjectReferenceType::Local },
> {
	references: SyncUnsafeCell<LinkedList<Chunk>>,
}

impl<const REFERENCE_TYPE: ObjectReferenceType> Default for JniObjectStorage<REFERENCE_TYPE> {
	fn default() -> Self {
		let mut list = LinkedList::new();
		list.push_front(Chunk::default());

		Self {
			references: SyncUnsafeCell::new(list),
		}
	}
}

impl<const REFERENCE_TYPE: ObjectReferenceType> JniObjectStorage<REFERENCE_TYPE> {
	unsafe fn references(&self) -> &mut LinkedList<Chunk> {
		debug_assert!(
			REFERENCE_TYPE == ObjectReferenceType::Global
				|| JavaThread::current().jni_refs().references.get() == self.references.get()
		);
		unsafe { &mut *self.references.get() }
	}

	/// Allocate a new JNI object reference for the given `target`
	pub fn allocate<T>(&self, target: T) -> T::JniTarget
	where
		T: JniObjectType,
	{
		let Some(target_ptr) = target.ptr() else {
			return T::null(); // No need to allocate nulls
		};

		let slot = Slot::Occupied(ForceSendSync(target_ptr));

		let references = unsafe { self.references() };
		let (target_entry, full) = references
			.back_mut()
			.expect("should always have a chunk")
			.push(slot);
		if full {
			// Allocate a new chunk
			references.push_back(Chunk::default());
		}

		let new_obj_ptr = (target_entry as usize | REFERENCE_TYPE as usize) as *mut *mut ();
		debug_assert_eq!(split_jni_ref(new_obj_ptr).0, REFERENCE_TYPE);

		T::from_ptr(new_obj_ptr)
	}

	/// Same as [`Self::allocate()`], but returns the safe JNI wrapper
	pub fn allocate_wrapped<T>(&self, target: T) -> T::JniSafeWrapper
	where
		T: JniObjectType,
	{
		let raw = self.allocate(target);
		unsafe { T::wrap(raw) }
	}

	/// Same as [`Self::allocate_wrapped()`], but for array types
	pub fn allocate_array_wrapped<T>(&self, target: PrimitiveArrayInstanceRef) -> T
	where
		T: JniArrayType,
	{
		debug_assert_eq!(T::Element::TYPE_CODE, target.type_code());
		let raw = self.allocate(target);
		unsafe { T::from_raw(raw) }
	}

	fn deallocate(&self, obj: jobject) {
		let (ty, target) = split_jni_ref(obj.cast());
		assert_eq!(ty, REFERENCE_TYPE);

		unsafe {
			let refs = self.references();
			std::ptr::write(target.cast::<Slot>(), Slot::Empty);
		}
	}
}

static GLOBAL_REFERENCES: LazyLock<Mutex<JniObjectStorage<{ ObjectReferenceType::Global }>>> =
	LazyLock::new(|| Mutex::new(JniObjectStorage::default()));

/// Methods for JNI object handles
pub trait JObjectExt {
	/// Get the [`ObjectReferenceType`] of the object
	fn ref_ty(self) -> ObjectReferenceType;

	/// Attempt to derive a [`Reference`] from the object
	///
	/// This returns `None` for null pointers
	///
	/// # Safety
	///
	/// This must only be called with objects created via other JNI methods
	unsafe fn to_reference(self) -> Option<Reference>;

	/// Same as [`Self::to_reference()`], but null pointers return [`Reference::null()`]
	///
	/// # Safety
	///
	/// This must only be called with objects created via other JNI methods
	unsafe fn to_reference_maybe_null(self) -> Reference;
}

macro_rules! impl_jobject_ext {
    ($($ty:ty),* $(,)?) => {
        $(
        impl JObjectExt for $ty {
            fn ref_ty(self) -> ObjectReferenceType {
                self.raw().ref_ty()
            }

            unsafe fn to_reference(self) -> Option<Reference> {
                unsafe { self.raw().to_reference() }
            }

            unsafe fn to_reference_maybe_null(self) -> Reference {
                unsafe { self.raw().to_reference_maybe_null() }
            }
        }
        )*
    }
}

impl_jobject_ext!(
	JObject,
	JClass,
	JThrowable,
	JString,
	JWeak,
	JArray,
	JBooleanArray,
	JByteArray,
	JCharArray,
	JShortArray,
	JIntArray,
	JLongArray,
	JFloatArray,
	JDoubleArray,
	JObjectArray
);

impl JObjectExt for jobject {
	#[inline]
	fn ref_ty(self) -> ObjectReferenceType {
		let (ty, _) = split_jni_ref(self.cast());
		ty
	}

	#[inline]
	unsafe fn to_reference(self) -> Option<Reference> {
		let (_, obj) = split_jni_ref(self.cast());

		if obj.is_null() {
			return None;
		}

		unsafe { Some(Reference::from_raw(*obj)) }
	}

	#[inline]
	unsafe fn to_reference_maybe_null(self) -> Reference {
		let ref_ = unsafe { self.to_reference() };
		ref_.unwrap_or(Reference::null())
	}
}

/// Methods for JNI class handles
pub trait JClassExt: JObjectExt {
	/// Attempt to derive a [`MirrorInstanceRef`] from the object
	///
	/// This returns `None` for null pointers
	///
	/// # Safety
	///
	/// This must only be called with objects created via other JNI methods
	///
	/// # Panics
	///
	/// Panics if the derived [`Reference`] doesn't represent a mirror.
	unsafe fn to_mirror(self) -> Option<MirrorInstanceRef>;
}

impl JClassExt for jclass {
	unsafe fn to_mirror(self) -> Option<MirrorInstanceRef> {
		let r = unsafe { self.to_reference() };
		r.map(Reference::extract_mirror)
	}
}

impl JClassExt for JClass {
	unsafe fn to_mirror(self) -> Option<MirrorInstanceRef> {
		unsafe { self.raw().to_mirror() }
	}
}

/// Split a JNI reference into its parts
///
/// JNI reference pointers have the following structure:
///
/// ```text
/// [0-1 ] `ObjectReferenceType`
/// [1-63] Address
/// ```
///
/// Where `Address` is a pointer to the object's pointer (e.g., a [`Reference`] tagged pointer).
fn split_jni_ref(obj: *mut *mut ()) -> (ObjectReferenceType, *mut *mut ()) {
	const TYPE_MASK: usize = 0b1;
	const ADDRESS_MASK: usize = !TYPE_MASK;

	let raw = obj as usize;

	let ty = match raw & TYPE_MASK {
		0b0 => ObjectReferenceType::Local,
		0b1 => ObjectReferenceType::Global,
		_ => unreachable!(),
	};

	let ptr = (raw & ADDRESS_MASK) as *mut *mut ();

	(ty, ptr)
}

/// Create a `Field` from a `jfieldID`
pub unsafe fn field_ref_from_jfieldid(field: jfieldID) -> Option<&'static Field> {
	let (_, target) = split_jni_ref(field.cast());

	if target.is_null() {
		return None;
	}

	unsafe {
		let field_ptr = (*target) as *const Field;
		Some(&*field_ptr)
	}
}

/// Create a `Method` from a `jmethodID`
pub unsafe fn method_ref_from_jmethodid(method: jmethodID) -> Option<&'static Method> {
	let (_, target) = split_jni_ref(method.cast());

	if target.is_null() {
		return None;
	}

	unsafe {
		let method_ptr = (*target) as *const Method;
		Some(&*method_ptr)
	}
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn PushLocalFrame(env: *mut JNIEnv, capacity: jint) -> jint {
	unimplemented!("jni::PushLocalFrame");
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn PopLocalFrame(env: *mut JNIEnv, result: jobject) -> jobject {
	unimplemented!("jni::PopLocalFrame");
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn NewGlobalRef(env: *mut JNIEnv, lobj: jobject) -> jobject {
	let Some(obj) = (unsafe { lobj.to_reference() }) else {
		return std::ptr::null_mut();
	};

	GLOBAL_REFERENCES.lock().unwrap().allocate(obj)
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DeleteGlobalRef(env: *mut JNIEnv, gref: jobject) {
	if gref.is_null() {
		return;
	}

	GLOBAL_REFERENCES.lock().unwrap().deallocate(gref)
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DeleteLocalRef(env: *mut JNIEnv, obj: jobject) {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	if obj.is_null() {
		return;
	}

	thread.jni_refs().deallocate(obj)
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn NewLocalRef(env: *mut JNIEnv, ref_: jobject) -> jobject {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	let Some(obj) = (unsafe { ref_.to_reference() }) else {
		return std::ptr::null_mut();
	};

	thread.jni_refs().allocate(obj)
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn EnsureLocalCapacity(env: *mut JNIEnv, capacity: jint) -> jint {
	if capacity < 0 {
		return JNI_ERR;
	}

	// TODO: -Djdk.internal.MaxJNILocalCapacity
	JNI_OK
}
