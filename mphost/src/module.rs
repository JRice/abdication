//! Finding the multi/poly native VST3 bundle and loading its module and factory.

use crate::strings::{from_c, guid_hex};
use crate::Result;
use libloading::Library;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use vst3::Steinberg::*;
use vst3::{ComPtr, Interface};

/// The category of a VST3 class that is an instrument or effect (`kVstAudioEffectClass`).
pub const AUDIO_MODULE_CLASS: &str = "Audio Module Class";

/// Where VST3 bundles live for all users and for the current one.
fn vst3_folders() -> Vec<PathBuf> {
    let common = std::env::var_os("CommonProgramFiles").map(PathBuf::from);
    let local = std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Programs").join("Common"));
    [common, local].into_iter().flatten().map(|p| p.join("VST3")).collect()
}

fn is_multipoly(path: &Path) -> bool {
    let name = path.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    name.ends_with(".vst3") && name.contains("multi") && name.contains("poly")
}

/// Looks through the VST3 folders (a few levels deep, not into bundles) for multi/poly native.
pub fn find_multipoly() -> Option<PathBuf> {
    fn search(folder: &Path, depth: usize) -> Option<PathBuf> {
        let entries = std::fs::read_dir(folder).ok()?;
        let mut subfolders = Vec::new();
        for path in entries.flatten().map(|e| e.path()) {
            if is_multipoly(&path) {
                return Some(path);
            }
            let is_bundle = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("vst3"));
            if path.is_dir() && !is_bundle {
                subfolders.push(path);
            }
        }
        (depth > 0).then(|| subfolders.iter().find_map(|f| search(f, depth - 1))).flatten()
    }
    vst3_folders().iter().find_map(|folder| search(folder, 3))
}

/// The binary inside a bundle (or the path itself, if it is already a file).
fn binary_in(bundle: &Path) -> Result<PathBuf> {
    if bundle.is_file() {
        return Ok(bundle.to_path_buf());
    }
    let arch = if cfg!(windows) { "x86_64-win" } else { "x86_64-linux" };
    let folder = bundle.join("Contents").join(arch);
    let suffix = if cfg!(windows) { "vst3" } else { "so" };
    std::fs::read_dir(&folder)
        .map_err(|e| format!("can't read {}: {e}", folder.display()))?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case(suffix)))
        .ok_or_else(|| format!("no .{suffix} binary in {}", folder.display()).into())
}

pub struct ClassEntry {
    pub cid: TUID,
    pub category: String,
    pub name: String,
}

impl ClassEntry {
    pub fn describe(&self) -> String {
        format!("\"{}\"  category \"{}\"  cid {}", self.name, self.category, guid_hex(&self.cid))
    }
}

/// A loaded VST3 module. The factory is released, and the module told to exit, before the
/// library is unloaded.
pub struct Module {
    pub binary: PathBuf,
    factory: Option<ComPtr<IPluginFactory>>,
    library: Library,
}

impl Module {
    pub fn load(bundle: &Path) -> Result<Self> {
        let binary = binary_in(bundle)?;
        unsafe {
            let library = Library::new(&binary)?;
            if cfg!(windows) {
                if let Ok(init) = library.get::<unsafe extern "system" fn() -> bool>("InitDll") {
                    if !init() {
                        return Err("the module's InitDll refused to start".into());
                    }
                }
            }
            let get_factory = library.get::<unsafe extern "system" fn() -> *mut c_void>("GetPluginFactory")?;
            let factory = ComPtr::from_raw(get_factory() as *mut IPluginFactory).ok_or("GetPluginFactory returned nothing")?;
            Ok(Self { binary, factory: Some(factory), library })
        }
    }

    fn factory(&self) -> &ComPtr<IPluginFactory> {
        self.factory.as_ref().expect("the factory lives until drop")
    }

    pub fn vendor(&self) -> String {
        let mut info: PFactoryInfo = unsafe { std::mem::zeroed() };
        unsafe { self.factory().getFactoryInfo(&mut info) };
        format!("{} ({})", from_c(&info.vendor), from_c(&info.url))
    }

    pub fn classes(&self) -> Vec<ClassEntry> {
        let factory = self.factory();
        (0..unsafe { factory.countClasses() })
            .filter_map(|i| {
                let mut info: PClassInfo = unsafe { std::mem::zeroed() };
                (unsafe { factory.getClassInfo(i, &mut info) } == kResultOk).then(|| ClassEntry {
                    cid: info.cid,
                    category: from_c(&info.category),
                    name: from_c(&info.name),
                })
            })
            .collect()
    }

    /// Creates an instance of class `cid` as interface `I`.
    pub fn create<I: Interface>(&self, cid: &TUID) -> Option<ComPtr<I>> {
        let mut object: *mut c_void = std::ptr::null_mut();
        let result = unsafe { self.factory().createInstance(cid.as_ptr(), I::IID.as_ptr() as FIDString, &mut object) };
        (result == kResultOk).then(|| unsafe { ComPtr::from_raw(object as *mut I) }).flatten()
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        self.factory.take();
        if cfg!(windows) {
            unsafe {
                if let Ok(exit) = self.library.get::<unsafe extern "system" fn() -> bool>("ExitDll") {
                    exit();
                }
            }
        }
    }
}
