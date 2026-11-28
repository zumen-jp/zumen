//! Apache Arrow C Data Interface / C Stream Interface の実装（決定 0012・#938）。
//!
//! 構造体の配置は `bindings/c/include/zumen.h` の `struct ArrowSchema`・`struct ArrowArray`・
//! `struct ArrowArrayStream` と完全に一致させる。すべてのコールバックはパニックを `catch_unwind` で止め、
//! 取り出したストリームはセッションを閉じたあとも独立して寿命を保つ。

// C ABI の構造体とポインター操作のために unsafe をこのモジュールに閉じ込める（決定 0012）
#![allow(unsafe_code)]

use core::ffi::{c_char, c_int, c_void};
use core::ptr;
use std::ffi::CString;
use std::panic::{AssertUnwindSafe, catch_unwind};

use super::{Column, ColumnData, DataType, Table};

/// `ARROW_FLAG_NULLABLE`（`bindings/c/include/zumen.h`）
const ARROW_FLAG_NULLABLE: i64 = 2;

/// POSIX の `EINVAL`。C Stream Interface のエラーコードに使う
const EINVAL: c_int = 22;

/// 空のデータバッファーを指す 64 バイト整列の番兵（C 側の `memcpy(..., 0)` での NULL 参照を避ける）
#[repr(align(64))]
struct EmptySentinel([u8; 64]);

static EMPTY_SENTINEL: EmptySentinel = EmptySentinel([0; 64]);

fn empty_data_ptr() -> *const c_void {
    EMPTY_SENTINEL.0.as_ptr().cast()
}

/// Arrow C Data Interface の `struct ArrowSchema`
#[repr(C)]
#[derive(Debug)]
pub struct ArrowSchema {
    /// 型を表す書式文字列（NUL 終端）
    pub format: *const c_char,
    /// 列の名前（NUL 終端）
    pub name: *const c_char,
    /// 追加メタデータ。今は NULL
    pub metadata: *const c_char,
    /// フラグ（`ARROW_FLAG_NULLABLE` など）
    pub flags: i64,
    /// 子の数
    pub n_children: i64,
    /// 子のポインター配列
    pub children: *mut *mut ArrowSchema,
    /// 辞書。今は NULL
    pub dictionary: *mut ArrowSchema,
    /// 解放コールバック。解放済みなら NULL
    pub release: Option<unsafe extern "C" fn(*mut ArrowSchema)>,
    /// 所有データのポインター
    pub private_data: *mut c_void,
}

/// Arrow C Data Interface の `struct ArrowArray`
#[repr(C)]
#[derive(Debug)]
pub struct ArrowArray {
    /// 行数
    pub length: i64,
    /// 欠損数
    pub null_count: i64,
    /// 先頭オフセット
    pub offset: i64,
    /// バッファーの数
    pub n_buffers: i64,
    /// 子の数
    pub n_children: i64,
    /// バッファーのポインター配列
    pub buffers: *mut *const c_void,
    /// 子のポインター配列
    pub children: *mut *mut ArrowArray,
    /// 辞書。今は NULL
    pub dictionary: *mut ArrowArray,
    /// 解放コールバック。解放済みなら NULL
    pub release: Option<unsafe extern "C" fn(*mut ArrowArray)>,
    /// 所有データのポインター
    pub private_data: *mut c_void,
}

/// Arrow C Stream Interface の `struct ArrowArrayStream`
#[repr(C)]
#[derive(Debug)]
pub struct ArrowArrayStream {
    /// スキーマを取得するコールバック
    pub get_schema: Option<unsafe extern "C" fn(*mut ArrowArrayStream, *mut ArrowSchema) -> c_int>,
    /// 次のバッチを取得するコールバック。終端では `out->release = NULL` にして 0 を返す
    pub get_next: Option<unsafe extern "C" fn(*mut ArrowArrayStream, *mut ArrowArray) -> c_int>,
    /// 最後のエラー文字列を返すコールバック
    pub get_last_error: Option<unsafe extern "C" fn(*mut ArrowArrayStream) -> *const c_char>,
    /// ストリームを解放するコールバック。解放済みなら NULL
    pub release: Option<unsafe extern "C" fn(*mut ArrowArrayStream)>,
    /// 所有データのポインター
    pub private_data: *mut c_void,
}

impl ArrowArrayStream {
    /// 未初期化（解放済み）の空のストリーム
    pub const fn empty() -> Self {
        Self {
            get_schema: None,
            get_next: None,
            get_last_error: None,
            release: None,
            private_data: ptr::null_mut(),
        }
    }
}

/// スキーマの所有データ
struct SchemaPrivate {
    _name: CString,
    /// 子ポインター配列（構造体スキーマのみ使用）
    children_ptrs: Box<[*mut ArrowSchema]>,
    /// 子の `ArrowSchema` 本体。`release` で子の `release` を呼んでから解放する
    children_boxes: Vec<*mut ArrowSchema>,
}

/// 型付きバッファーの所有（ゼロコピー・適切な整列・ネイティブエンディアンを保つ）
enum OwnedBuffer {
    U8(Box<[u8]>),
    U16(Box<[u16]>),
    I32(Box<[i32]>),
    U64(Box<[u64]>),
    F64(Box<[f64]>),
}

impl OwnedBuffer {
    fn as_ptr(&self) -> *const c_void {
        match self {
            Self::U8(b) => typed_ptr(b),
            Self::U16(b) => typed_ptr(b),
            Self::I32(b) => typed_ptr(b),
            Self::U64(b) => typed_ptr(b),
            Self::F64(b) => typed_ptr(b),
        }
    }
}

/// 配列の所有データ
struct ArrayPrivate {
    _buffers_ptrs: Box<[*const c_void]>,
    _owned_buffers: Vec<OwnedBuffer>,
    children_ptrs: Box<[*mut ArrowArray]>,
    children_boxes: Vec<*mut ArrowArray>,
}

/// ストリームの所有データ
struct StreamPrivate {
    schema: Vec<(String, bool, DataType)>,
    batch: Option<Table>,
    last_error: Option<CString>,
}

fn format_str(ty: DataType) -> *const c_char {
    let bytes: &'static [u8] = match ty {
        DataType::Utf8 => b"u\0",
        DataType::Bool => b"b\0",
        DataType::UInt64 => b"L\0",
        DataType::UInt16 => b"S\0",
        DataType::UInt8 => b"C\0",
        DataType::Float64 => b"g\0",
    };
    bytes.as_ptr().cast()
}

fn to_cstring(text: &str) -> CString {
    // 仕様上、列名に NUL は現れないが、念のため NUL を除いて必ず安全に作る
    match CString::new(text) {
        Ok(s) => s,
        Err(_) => {
            let cleaned: Vec<u8> = text.bytes().filter(|&b| b != 0).collect();
            CString::new(cleaned).unwrap_or_default()
        }
    }
}

fn build_child_schema(name: &str, nullable: bool, ty: DataType) -> *mut ArrowSchema {
    let c_name = to_cstring(name);
    let name_ptr = c_name.as_ptr();
    let private = Box::new(SchemaPrivate {
        _name: c_name,
        children_ptrs: Box::new([]),
        children_boxes: Vec::new(),
    });
    Box::into_raw(Box::new(ArrowSchema {
        format: format_str(ty),
        name: name_ptr,
        metadata: ptr::null(),
        flags: if nullable { ARROW_FLAG_NULLABLE } else { 0 },
        n_children: 0,
        children: ptr::null_mut(),
        dictionary: ptr::null_mut(),
        release: Some(release_schema),
        private_data: Box::into_raw(private).cast(),
    }))
}

fn build_struct_schema(fields: &[(String, bool, DataType)]) -> ArrowSchema {
    let mut children_boxes = Vec::with_capacity(fields.len());
    let mut children_ptrs_vec = Vec::with_capacity(fields.len());
    for (name, nullable, ty) in fields {
        let child = build_child_schema(name, *nullable, *ty);
        children_boxes.push(child);
        children_ptrs_vec.push(child);
    }
    let mut children_ptrs = children_ptrs_vec.into_boxed_slice();
    let children = if children_ptrs.is_empty() {
        ptr::null_mut()
    } else {
        children_ptrs.as_mut_ptr()
    };
    let n_children = children_ptrs.len() as i64;
    let c_name = CString::default();
    let name_ptr = c_name.as_ptr();
    let private = Box::new(SchemaPrivate {
        _name: c_name,
        children_ptrs,
        children_boxes,
    });
    ArrowSchema {
        format: c"+s".as_ptr(),
        name: name_ptr,
        metadata: ptr::null(),
        flags: 0,
        n_children,
        children,
        dictionary: ptr::null_mut(),
        release: Some(release_schema),
        private_data: Box::into_raw(private).cast(),
    }
}

unsafe extern "C" fn release_schema(schema: *mut ArrowSchema) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if schema.is_null() {
            return;
        }
        // SAFETY: 呼び出し側が有効な ArrowSchema を渡す契約
        let target = unsafe { &mut *schema };
        if target.release.is_none() {
            return;
        }
        target.release = None;
        if !target.private_data.is_null() {
            // SAFETY: private_data は build_*_schema が Box::into_raw で作ったもの
            let private = unsafe { Box::from_raw(target.private_data.cast::<SchemaPrivate>()) };
            target.private_data = ptr::null_mut();
            for child in &private.children_boxes {
                // SAFETY: 各子ポインターは build_child_schema が Box::into_raw で作ったもの
                let child_ref = unsafe { &mut **child };
                if let Some(release) = child_ref.release {
                    unsafe { release(*child) };
                }
                drop(unsafe { Box::from_raw(*child) });
            }
            drop(private.children_ptrs);
        }
        target.children = ptr::null_mut();
        target.n_children = 0;
    }));
}

fn typed_ptr<T>(slice: &[T]) -> *const c_void {
    if slice.is_empty() {
        empty_data_ptr()
    } else {
        slice.as_ptr().cast()
    }
}

fn build_child_array(rows: usize, column: Column) -> *mut ArrowArray {
    let null_count = column.data.null_count() as i64;
    let mut owned_buffers: Vec<OwnedBuffer> = Vec::with_capacity(3);
    let mut ptrs: Vec<*const c_void> = Vec::with_capacity(3);

    let push_validity =
        |validity: Option<Vec<u8>>, owned: &mut Vec<OwnedBuffer>, ptrs: &mut Vec<*const c_void>| {
            if let Some(bitmap) = validity {
                let buf = OwnedBuffer::U8(bitmap.into_boxed_slice());
                ptrs.push(buf.as_ptr());
                owned.push(buf);
            } else {
                ptrs.push(ptr::null());
            }
        };

    let push_owned =
        |buf: OwnedBuffer, owned: &mut Vec<OwnedBuffer>, ptrs: &mut Vec<*const c_void>| {
            ptrs.push(buf.as_ptr());
            owned.push(buf);
        };

    match column.data {
        ColumnData::Utf8 {
            validity,
            offsets,
            data,
            ..
        } => {
            push_validity(validity, &mut owned_buffers, &mut ptrs);
            push_owned(
                OwnedBuffer::I32(offsets.into_boxed_slice()),
                &mut owned_buffers,
                &mut ptrs,
            );
            push_owned(
                OwnedBuffer::U8(data.into_boxed_slice()),
                &mut owned_buffers,
                &mut ptrs,
            );
        }
        ColumnData::Bool {
            validity, values, ..
        }
        | ColumnData::UInt8 {
            validity, values, ..
        } => {
            push_validity(validity, &mut owned_buffers, &mut ptrs);
            push_owned(
                OwnedBuffer::U8(values.into_boxed_slice()),
                &mut owned_buffers,
                &mut ptrs,
            );
        }
        ColumnData::UInt16 {
            validity, values, ..
        } => {
            push_validity(validity, &mut owned_buffers, &mut ptrs);
            push_owned(
                OwnedBuffer::U16(values.into_boxed_slice()),
                &mut owned_buffers,
                &mut ptrs,
            );
        }
        ColumnData::UInt64 {
            validity, values, ..
        } => {
            push_validity(validity, &mut owned_buffers, &mut ptrs);
            push_owned(
                OwnedBuffer::U64(values.into_boxed_slice()),
                &mut owned_buffers,
                &mut ptrs,
            );
        }
        ColumnData::Float64 {
            validity, values, ..
        } => {
            push_validity(validity, &mut owned_buffers, &mut ptrs);
            push_owned(
                OwnedBuffer::F64(values.into_boxed_slice()),
                &mut owned_buffers,
                &mut ptrs,
            );
        }
    }

    let n_buffers = ptrs.len() as i64;
    let mut buffers_ptrs = ptrs.into_boxed_slice();
    let buffers = buffers_ptrs.as_mut_ptr();
    let private = Box::new(ArrayPrivate {
        _buffers_ptrs: buffers_ptrs,
        _owned_buffers: owned_buffers,
        children_ptrs: Box::new([]),
        children_boxes: Vec::new(),
    });
    Box::into_raw(Box::new(ArrowArray {
        length: rows as i64,
        null_count,
        offset: 0,
        n_buffers,
        n_children: 0,
        buffers,
        children: ptr::null_mut(),
        dictionary: ptr::null_mut(),
        release: Some(release_array),
        private_data: Box::into_raw(private).cast(),
    }))
}

fn build_struct_array(table: Table) -> ArrowArray {
    let rows = table.rows;
    let mut children_boxes = Vec::with_capacity(table.columns.len());
    let mut children_ptrs_vec = Vec::with_capacity(table.columns.len());
    for column in table.columns {
        let child = build_child_array(rows, column);
        children_boxes.push(child);
        children_ptrs_vec.push(child);
    }
    let mut children_ptrs = children_ptrs_vec.into_boxed_slice();
    let children = if children_ptrs.is_empty() {
        ptr::null_mut()
    } else {
        children_ptrs.as_mut_ptr()
    };
    let n_children = children_ptrs.len() as i64;
    // Struct 配列のバッファーは 1 個（有効ビット列。欠損なしなので NULL）
    let mut buffers_ptrs: Box<[*const c_void]> = Box::new([ptr::null()]);
    let buffers = buffers_ptrs.as_mut_ptr();
    let private = Box::new(ArrayPrivate {
        _buffers_ptrs: buffers_ptrs,
        _owned_buffers: Vec::new(),
        children_ptrs,
        children_boxes,
    });
    ArrowArray {
        length: rows as i64,
        null_count: 0,
        offset: 0,
        n_buffers: 1,
        n_children,
        buffers,
        children,
        dictionary: ptr::null_mut(),
        release: Some(release_array),
        private_data: Box::into_raw(private).cast(),
    }
}

unsafe extern "C" fn release_array(array: *mut ArrowArray) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if array.is_null() {
            return;
        }
        // SAFETY: 呼び出し側が有効な ArrowArray を渡す契約
        let target = unsafe { &mut *array };
        if target.release.is_none() {
            return;
        }
        target.release = None;
        if !target.private_data.is_null() {
            // SAFETY: private_data は build_*_array が Box::into_raw で作ったもの
            let private = unsafe { Box::from_raw(target.private_data.cast::<ArrayPrivate>()) };
            target.private_data = ptr::null_mut();
            for child in &private.children_boxes {
                // SAFETY: 各子ポインターは build_child_array が Box::into_raw で作ったもの
                let child_ref = unsafe { &mut **child };
                if let Some(release) = child_ref.release {
                    unsafe { release(*child) };
                }
                drop(unsafe { Box::from_raw(*child) });
            }
            drop(private.children_ptrs);
        }
        target.buffers = ptr::null_mut();
        target.children = ptr::null_mut();
        target.n_buffers = 0;
        target.n_children = 0;
    }));
}

unsafe extern "C" fn stream_get_schema(
    stream: *mut ArrowArrayStream,
    out: *mut ArrowSchema,
) -> c_int {
    catch_unwind(AssertUnwindSafe(|| {
        if stream.is_null() || out.is_null() {
            return EINVAL;
        }
        // SAFETY: 呼び出し側が有効な ArrowArrayStream を渡す契約
        let s = unsafe { &mut *stream };
        if s.private_data.is_null() {
            return EINVAL;
        }
        // SAFETY: private_data は export_stream が Box::into_raw で作ったもの
        let state = unsafe { &mut *s.private_data.cast::<StreamPrivate>() };
        state.last_error = None;
        let schema = build_struct_schema(&state.schema);
        // SAFETY: out は NULL でなく書ける ArrowSchema
        unsafe { out.write_unaligned(schema) };
        0
    }))
    .unwrap_or(EINVAL)
}

unsafe extern "C" fn stream_get_next(stream: *mut ArrowArrayStream, out: *mut ArrowArray) -> c_int {
    catch_unwind(AssertUnwindSafe(|| {
        if stream.is_null() || out.is_null() {
            return EINVAL;
        }
        // SAFETY: 呼び出し側が有効な ArrowArrayStream を渡す契約
        let s = unsafe { &mut *stream };
        if s.private_data.is_null() {
            return EINVAL;
        }
        // SAFETY: private_data は export_stream が Box::into_raw で作ったもの
        let state = unsafe { &mut *s.private_data.cast::<StreamPrivate>() };
        state.last_error = None;
        let array = match state.batch.take() {
            Some(table) if table.rows > 0 => build_struct_array(table),
            _ => ArrowArray {
                length: 0,
                null_count: 0,
                offset: 0,
                n_buffers: 0,
                n_children: 0,
                buffers: ptr::null_mut(),
                children: ptr::null_mut(),
                dictionary: ptr::null_mut(),
                release: None,
                private_data: ptr::null_mut(),
            },
        };
        // SAFETY: out は NULL でなく書ける ArrowArray
        unsafe { out.write_unaligned(array) };
        0
    }))
    .unwrap_or(EINVAL)
}

unsafe extern "C" fn stream_get_last_error(stream: *mut ArrowArrayStream) -> *const c_char {
    catch_unwind(AssertUnwindSafe(|| {
        if stream.is_null() {
            return ptr::null();
        }
        // SAFETY: 呼び出し側が有効な ArrowArrayStream を渡す契約
        let s = unsafe { &*stream };
        if s.private_data.is_null() {
            return ptr::null();
        }
        // SAFETY: private_data は export_stream が Box::into_raw で作ったもの
        let state = unsafe { &*s.private_data.cast::<StreamPrivate>() };
        state
            .last_error
            .as_ref()
            .map_or(ptr::null(), |msg| msg.as_ptr())
    }))
    .unwrap_or(ptr::null())
}

unsafe extern "C" fn stream_release(stream: *mut ArrowArrayStream) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if stream.is_null() {
            return;
        }
        // SAFETY: 呼び出し側が有効な ArrowArrayStream を渡す契約
        let s = unsafe { &mut *stream };
        if s.release.is_none() {
            return;
        }
        s.release = None;
        s.get_schema = None;
        s.get_next = None;
        s.get_last_error = None;
        if !s.private_data.is_null() {
            // SAFETY: private_data は export_stream が Box::into_raw で作ったもの
            drop(unsafe { Box::from_raw(s.private_data.cast::<StreamPrivate>()) });
            s.private_data = ptr::null_mut();
        }
    }));
}

/// [`Table`] を Arrow C Stream Interface の [`ArrowArrayStream`] に変換する
pub(crate) fn export_stream(table: Table) -> ArrowArrayStream {
    let schema = table
        .columns
        .iter()
        .map(|col| (col.name.clone(), col.nullable, col.data.data_type()))
        .collect();
    let batch = if table.rows > 0 { Some(table) } else { None };
    let private = Box::new(StreamPrivate {
        schema,
        batch,
        last_error: None,
    });
    ArrowArrayStream {
        get_schema: Some(stream_get_schema),
        get_next: Some(stream_get_next),
        get_last_error: Some(stream_get_last_error),
        release: Some(stream_release),
        private_data: Box::into_raw(private).cast(),
    }
}
