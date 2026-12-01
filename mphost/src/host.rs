//! The host-side COM objects a VST3 plugin expects: the host application (which also
//! allocates messages and attribute lists for component↔controller talk), a memory stream
//! for saved state, a component handler that records edits made in the plugin's own panel,
//! and a plug frame that passes the editor's resize requests on to our window.

use crate::strings::{from_utf16, write_utf16};
use std::collections::HashMap;
use std::ffi::{c_void, CStr, CString};
use std::io::{Cursor, Read, Seek, SeekFrom, Write};
use std::ptr::{null, null_mut};
use std::sync::mpsc::Sender;
use std::sync::Mutex;
use std::time::Instant;
use vst3::Steinberg::Vst::IAttributeList_::AttrID;
use vst3::Steinberg::Vst::*;
use vst3::Steinberg::IBStream_::IStreamSeekMode_::{kIBSeekCur, kIBSeekEnd, kIBSeekSet};
use vst3::Steinberg::*;
use vst3::{Class, ComPtr, ComWrapper, Interface};

const HOST_NAME: &str = "multipoly-probe";

/// Hands out a fresh COM object of class `C` as interface `I`, for a `createInstance`.
unsafe fn hand_out<C, I>(object: C, out: *mut *mut c_void) -> tresult
where
    C: Class + 'static,
    I: Interface,
    C::Interfaces: vst3::com_scrape_types::MakeHeader<C, ComWrapper<C>>,
{
    match ComWrapper::new(object).to_com_ptr::<I>() {
        Some(ptr) => {
            *out = ptr.into_raw() as *mut c_void;
            kResultOk
        }
        None => {
            *out = null_mut();
            kNoInterface
        }
    }
}

// ---- Host application -------------------------------------------------------------------

pub struct Host;

impl Class for Host {
    type Interfaces = (IHostApplication,);
}

impl IHostApplicationTrait for Host {
    unsafe fn getName(&self, name: *mut String128) -> tresult {
        write_utf16(&mut *name, HOST_NAME);
        kResultOk
    }

    unsafe fn createInstance(&self, cid: *mut TUID, _iid: *mut TUID, obj: *mut *mut c_void) -> tresult {
        let class = crate::strings::guid_bytes(&*cid);
        if class == IMessage::IID {
            hand_out::<_, IMessage>(HostMessage::default(), obj)
        } else if class == IAttributeList::IID {
            hand_out::<_, IAttributeList>(AttributeList::default(), obj)
        } else {
            *obj = null_mut();
            kNoInterface
        }
    }
}

// ---- Messages and attribute lists ---------------------------------------------------------

pub struct HostMessage {
    id: Mutex<Option<CString>>,
    attributes: ComPtr<IAttributeList>,
}

impl Default for HostMessage {
    fn default() -> Self {
        let attributes = ComWrapper::new(AttributeList::default())
            .to_com_ptr::<IAttributeList>()
            .expect("AttributeList implements IAttributeList");
        Self { id: Mutex::new(None), attributes }
    }
}

impl Class for HostMessage {
    type Interfaces = (IMessage,);
}

impl IMessageTrait for HostMessage {
    unsafe fn getMessageID(&self) -> FIDString {
        self.id.lock().unwrap().as_ref().map_or(null(), |id| id.as_ptr())
    }

    unsafe fn setMessageID(&self, id: FIDString) {
        *self.id.lock().unwrap() = (!id.is_null()).then(|| CStr::from_ptr(id).to_owned());
    }

    /// Like the SDK's HostMessage, the list is lent, not reference-counted for the caller.
    unsafe fn getAttributes(&self) -> *mut IAttributeList {
        self.attributes.as_ptr()
    }
}

enum Attribute {
    Int(i64),
    Float(f64),
    Text(Vec<u16>),
    Binary(Vec<u8>),
}

#[derive(Default)]
pub struct AttributeList {
    values: Mutex<HashMap<String, Attribute>>,
}

impl AttributeList {
    unsafe fn set(&self, id: AttrID, value: Attribute) -> tresult {
        if id.is_null() {
            return kInvalidArgument;
        }
        let key = CStr::from_ptr(id).to_string_lossy().into_owned();
        self.values.lock().unwrap().insert(key, value);
        kResultOk
    }

    /// Runs `read` on the attribute named `id`, or answers kResultFalse when it isn't there.
    unsafe fn with(&self, id: AttrID, read: impl FnOnce(&Attribute) -> bool) -> tresult {
        if id.is_null() {
            return kInvalidArgument;
        }
        let key = CStr::from_ptr(id).to_string_lossy();
        match self.values.lock().unwrap().get(key.as_ref()) {
            Some(value) if read(value) => kResultOk,
            _ => kResultFalse,
        }
    }
}

impl Class for AttributeList {
    type Interfaces = (IAttributeList,);
}

impl IAttributeListTrait for AttributeList {
    unsafe fn setInt(&self, id: AttrID, value: int64) -> tresult {
        self.set(id, Attribute::Int(value))
    }

    unsafe fn getInt(&self, id: AttrID, value: *mut int64) -> tresult {
        self.with(id, |a| match a {
            Attribute::Int(v) => {
                *value = *v;
                true
            }
            _ => false,
        })
    }

    unsafe fn setFloat(&self, id: AttrID, value: f64) -> tresult {
        self.set(id, Attribute::Float(value))
    }

    unsafe fn getFloat(&self, id: AttrID, value: *mut f64) -> tresult {
        self.with(id, |a| match a {
            Attribute::Float(v) => {
                *value = *v;
                true
            }
            _ => false,
        })
    }

    unsafe fn setString(&self, id: AttrID, string: *const TChar) -> tresult {
        if string.is_null() {
            return kInvalidArgument;
        }
        let length = (0..).take_while(|&i| *string.add(i) != 0).count();
        self.set(id, Attribute::Text(std::slice::from_raw_parts(string, length).to_vec()))
    }

    unsafe fn getString(&self, id: AttrID, string: *mut TChar, size_in_bytes: uint32) -> tresult {
        let room = size_in_bytes as usize / 2;
        self.with(id, |a| match a {
            Attribute::Text(text) if room > 0 => {
                let buffer = std::slice::from_raw_parts_mut(string, room);
                write_utf16(buffer, &from_utf16(text));
                true
            }
            _ => false,
        })
    }

    unsafe fn setBinary(&self, id: AttrID, data: *const c_void, size_in_bytes: uint32) -> tresult {
        let bytes = if data.is_null() { Vec::new() } else { std::slice::from_raw_parts(data as *const u8, size_in_bytes as usize).to_vec() };
        self.set(id, Attribute::Binary(bytes))
    }

    /// The pointer stays valid until the attribute is replaced, as the SDK's list promises.
    unsafe fn getBinary(&self, id: AttrID, data: *mut *const c_void, size_in_bytes: *mut uint32) -> tresult {
        self.with(id, |a| match a {
            Attribute::Binary(bytes) => {
                *data = bytes.as_ptr() as *const c_void;
                *size_in_bytes = bytes.len() as uint32;
                true
            }
            _ => false,
        })
    }
}

// ---- Memory stream ----------------------------------------------------------------------

/// A growable in-memory IBStream, for getState/setState.
#[derive(Default)]
pub struct MemoryStream(Mutex<Cursor<Vec<u8>>>);

impl MemoryStream {
    pub fn holding(bytes: Vec<u8>) -> Self {
        Self(Mutex::new(Cursor::new(bytes)))
    }

    pub fn bytes(&self) -> Vec<u8> {
        self.0.lock().unwrap().get_ref().clone()
    }
}

impl Class for MemoryStream {
    type Interfaces = (IBStream,);
}

impl IBStreamTrait for MemoryStream {
    unsafe fn read(&self, buffer: *mut c_void, num_bytes: int32, num_bytes_read: *mut int32) -> tresult {
        if buffer.is_null() || num_bytes < 0 {
            return kInvalidArgument;
        }
        let target = std::slice::from_raw_parts_mut(buffer as *mut u8, num_bytes as usize);
        let count = self.0.lock().unwrap().read(target).unwrap_or(0);
        if !num_bytes_read.is_null() {
            *num_bytes_read = count as int32;
        }
        kResultOk
    }

    unsafe fn write(&self, buffer: *mut c_void, num_bytes: int32, num_bytes_written: *mut int32) -> tresult {
        if buffer.is_null() || num_bytes < 0 {
            return kInvalidArgument;
        }
        let source = std::slice::from_raw_parts(buffer as *const u8, num_bytes as usize);
        let count = self.0.lock().unwrap().write(source).unwrap_or(0);
        if !num_bytes_written.is_null() {
            *num_bytes_written = count as int32;
        }
        kResultOk
    }

    unsafe fn seek(&self, pos: int64, mode: int32, result: *mut int64) -> tresult {
        let target = match mode as i64 {
            m if m == kIBSeekSet as i64 => SeekFrom::Start(pos.max(0) as u64),
            m if m == kIBSeekCur as i64 => SeekFrom::Current(pos),
            m if m == kIBSeekEnd as i64 => SeekFrom::End(pos),
            _ => return kInvalidArgument,
        };
        match self.0.lock().unwrap().seek(target) {
            Ok(at) => {
                if !result.is_null() {
                    *result = at as int64;
                }
                kResultOk
            }
            Err(_) => kInvalidArgument,
        }
    }

    unsafe fn tell(&self, pos: *mut int64) -> tresult {
        if pos.is_null() {
            return kInvalidArgument;
        }
        *pos = self.0.lock().unwrap().position() as int64;
        kResultOk
    }
}

// ---- Component handler ------------------------------------------------------------------

/// What the plugin's own panel told the host, in order.
#[derive(Debug, Clone, Copy)]
pub enum Edit {
    Begin(ParamID),
    Perform(ParamID, ParamValue),
    End(ParamID),
    Restart(int32),
}

/// Records every edit Korg's panel reports, for the snapshot log.
pub struct Handler(Sender<(Instant, Edit)>);

impl Handler {
    pub fn new(edits: Sender<(Instant, Edit)>) -> Self {
        Self(edits)
    }

    fn record(&self, edit: Edit) -> tresult {
        let _ = self.0.send((Instant::now(), edit));
        kResultOk
    }
}

impl Class for Handler {
    type Interfaces = (IComponentHandler,);
}

impl IComponentHandlerTrait for Handler {
    unsafe fn beginEdit(&self, id: ParamID) -> tresult {
        self.record(Edit::Begin(id))
    }

    unsafe fn performEdit(&self, id: ParamID, value: ParamValue) -> tresult {
        self.record(Edit::Perform(id, value))
    }

    unsafe fn endEdit(&self, id: ParamID) -> tresult {
        self.record(Edit::End(id))
    }

    unsafe fn restartComponent(&self, flags: int32) -> tresult {
        self.record(Edit::Restart(flags))
    }
}

// ---- Plug frame -------------------------------------------------------------------------

/// Passes the editor's resize requests to whoever owns the window.
pub struct Frame(Box<dyn Fn(i32, i32)>);

impl Frame {
    pub fn new(resize: impl Fn(i32, i32) + 'static) -> Self {
        Self(Box::new(resize))
    }
}

impl Class for Frame {
    type Interfaces = (IPlugFrame,);
}

impl IPlugFrameTrait for Frame {
    unsafe fn resizeView(&self, _view: *mut IPlugView, new_size: *mut ViewRect) -> tresult {
        if new_size.is_null() {
            return kInvalidArgument;
        }
        let rect = &*new_size;
        (self.0)(rect.right - rect.left, rect.bottom - rect.top);
        kResultOk
    }
}
