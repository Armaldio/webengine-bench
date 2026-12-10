//! Zero-copy frame sharing: Servo renders into a GL texture owned by its (EGL) context; the host's window uses a GLX
//! context. The texture is wrapped in an `EGLImage` (`EGL_KHR_gl_texture_2D_image`) and bound in the GLX context with
//! `glEGLImageTargetTexture2DOES` (`GL_OES_EGL_image`), so the GPU frame never goes through the CPU.
//! (First attempt used glEGLImageTargetTexture2DOES across the two contexts: it segfaults in libgallium. Now: dma-buf export
//! on the EGL side, GL_EXT_memory_object_fd import on the GLX side.)
//! EXPERIMENTAL, opt-in (SERVOHOST_ZEROCOPY=1): on Mesa (radeonsi) the EGLImage created on Servo's EGL display is not
//! importable from the GLX context (different DRI screen): glEGLImageTargetTexture2DOES segfaults inside libgallium.
//! A dma-buf export/import (EGL_MESA_image_dma_buf_export + GL_EXT_memory_object_fd) would be the next thing to try.

use std::cell::Cell;
use std::ffi::{c_void, CStr};

use glow::HasContext;

type EglGetCurrentDisplay = unsafe extern "C" fn() -> *mut c_void;
type EglGetCurrentContext = unsafe extern "C" fn() -> *mut c_void;
type EglGetProcAddress = unsafe extern "C" fn(*const std::ffi::c_char) -> *mut c_void;
type EglCreateImage = unsafe extern "C" fn(*mut c_void, *mut c_void, u32, *mut c_void, *const i32) -> *mut c_void;
type EglDestroyImage = unsafe extern "C" fn(*mut c_void, *mut c_void) -> u32;

const EGL_GL_TEXTURE_2D: u32 = 0x30B1;
const EGL_GL_RENDERBUFFER: u32 = 0x30B9;
const EGL_NONE: i32 = 0x3038;

pub struct DmaBuf {
    pub fd: i32,
    pub size: u64,
    pub w: u32,
    pub h: u32,
    pub fourcc: u32,
    pub modifier: u64,
    pub offset: i32,
    pub stride: i32,
}

type ExportQuery = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut i32, *mut i32, *mut u64) -> u32;
type ExportFd = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut i32, *mut i32, *mut i32) -> u32;

pub struct ZeroCopy {
    export_query: ExportQuery,
    export_fd: ExportFd,
    known: std::cell::RefCell<std::collections::HashSet<u64>>,
    get_display: EglGetCurrentDisplay,
    get_context: EglGetCurrentContext,
    create_image: EglCreateImage,
    destroy_image: EglDestroyImage,
    /// (GL object name, width, height) the cached image was made from, and the image
    cached: Cell<(u32, u32, u32, usize)>,
    failed: Cell<bool>,
}

impl ZeroCopy {
    pub fn new() -> Option<Self> {
        if std::env::var_os("SERVOHOST_ZEROCOPY").is_none() {
            return None;
        }
        unsafe {
            let lib = libc::dlopen(c"libEGL.so.1".as_ptr(), libc::RTLD_NOW | libc::RTLD_NOLOAD);
            let lib = if lib.is_null() { libc::dlopen(c"libEGL.so.1".as_ptr(), libc::RTLD_NOW) } else { lib };
            if lib.is_null() { return None; }
            let sym = |n: &CStr| libc::dlsym(lib, n.as_ptr());
            let gpa = sym(c"eglGetProcAddress");
            if gpa.is_null() { return None; }
            let gpa: EglGetProcAddress = std::mem::transmute(gpa);
            let create = gpa(c"eglCreateImageKHR".as_ptr());
            let destroy = gpa(c"eglDestroyImageKHR".as_ptr());
            let (d, c) = (sym(c"eglGetCurrentDisplay"), sym(c"eglGetCurrentContext"));
            let (eq, ef) = (gpa(c"eglExportDMABUFImageQueryMESA".as_ptr()), gpa(c"eglExportDMABUFImageMESA".as_ptr()));
            if eq.is_null() || ef.is_null() { return None; }
            if create.is_null() || destroy.is_null() || d.is_null() || c.is_null() { return None; }
            Some(ZeroCopy {
                export_query: std::mem::transmute(eq),
                export_fd: std::mem::transmute(ef),
                known: Default::default(),
                get_display: std::mem::transmute(d),
                get_context: std::mem::transmute(c),
                create_image: std::mem::transmute(create),
                destroy_image: std::mem::transmute(destroy),
                cached: Cell::new((0, 0, 0, 0)),
                failed: Cell::new(false),
            })
        }
    }

    /// With Servo's context current and its framebuffer bound: returns a key identifying the frame buffer and, the first
    /// time that buffer is seen, a dma-buf for it. None = use the CPU read-back.
    pub fn export(&self, gl: &glow::Context, w: u32, h: u32) -> Option<(u64, Option<DmaBuf>)> {
        if self.failed.get() { return None; }
        unsafe {
            let ty = gl.get_framebuffer_attachment_parameter_i32(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE) as u32;
            let name = gl.get_framebuffer_attachment_parameter_i32(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::FRAMEBUFFER_ATTACHMENT_OBJECT_NAME) as u32;
            if name == 0 { return None; }
            let key = ((name as u64) << 40) ^ ((w as u64) << 20) ^ h as u64 ^ ((ty as u64) << 56);
            gl.finish();
            if self.known.borrow().contains(&key) { return Some((key, None)); }
            let (target, buf) = match ty {
                glow::TEXTURE => (EGL_GL_TEXTURE_2D, name),
                glow::RENDERBUFFER => (EGL_GL_RENDERBUFFER, name),
                _ => return None,
            };
            let dpy = (self.get_display)();
            let ctx = (self.get_context)();
            if dpy.is_null() || ctx.is_null() { self.failed.set(true); return None; }
            let attribs = [EGL_NONE];
            let img = (self.create_image)(dpy, ctx, target, buf as usize as *mut c_void, attribs.as_ptr());
            if img.is_null() { eprintln!("servohost: eglCreateImage failed"); self.failed.set(true); return None; }
            let (mut fourcc, mut planes, mut modifier) = (0i32, 0i32, 0u64);
            let ok = (self.export_query)(dpy, img, &mut fourcc, &mut planes, &mut modifier) != 0;
            if !ok || planes != 1 {
                eprintln!("servohost: dma-buf export query failed (ok={ok}, planes={planes}); using CPU read-back");
                (self.destroy_image)(dpy, img); self.failed.set(true); return None;
            }
            let (mut fd, mut stride, mut offset) = (-1i32, 0i32, 0i32);
            let ok = (self.export_fd)(dpy, img, &mut fd, &mut stride, &mut offset) != 0;
            (self.destroy_image)(dpy, img);
            if !ok || fd < 0 { eprintln!("servohost: dma-buf export failed; using CPU read-back"); self.failed.set(true); return None; }
            let size = libc::lseek(fd, 0, libc::SEEK_END);
            libc::lseek(fd, 0, libc::SEEK_SET);
            eprintln!("servohost: dma-buf export {w}x{h} fourcc 0x{fourcc:x} modifier 0x{modifier:x} stride {stride} offset {offset} size {size}");
            self.known.borrow_mut().insert(key);
            Some((key, Some(DmaBuf { fd, size: size.max(0) as u64, w, h, fourcc: fourcc as u32, modifier, offset, stride })))
        }
    }

    pub fn disable(&self) { self.failed.set(true); }
}

/// GLX-side import (GL_EXT_memory_object_fd): a texture backed by the dma-buf.
pub struct Importer {
    create_mem: unsafe extern "system" fn(i32, *mut u32),
    import_fd: unsafe extern "system" fn(u32, u64, u32, i32),
    tex_storage: unsafe extern "system" fn(u32, i32, u32, i32, i32, u32, u64),
    delete_mem: unsafe extern "system" fn(i32, *const u32),
}
impl Importer {
    pub fn load(get: impl Fn(&str) -> Option<*const c_void>) -> Option<Self> {
        unsafe {
            Some(Importer {
                create_mem: std::mem::transmute(get("glCreateMemoryObjectsEXT")?),
                import_fd: std::mem::transmute(get("glImportMemoryFdEXT")?),
                tex_storage: std::mem::transmute(get("glTexStorageMem2DEXT")?),
                delete_mem: std::mem::transmute(get("glDeleteMemoryObjectsEXT")?),
            })
        }
    }
    /// Make `tex` (currently bound to GL_TEXTURE_2D) a view of the dma-buf. Takes ownership of the fd.
    pub unsafe fn import(&self, gl: &glow::Context, d: &DmaBuf) -> bool {
        const HANDLE_FD: u32 = 0x9586;
        let mut mem = 0u32;
        (self.create_mem)(1, &mut mem);
        (self.import_fd)(mem, d.size, HANDLE_FD, d.fd);
        // 0x9580 TEXTURE_TILING_EXT: 0x9584 optimal / 0x9585 linear
        gl.tex_parameter_i32(glow::TEXTURE_2D, 0x9580, if std::env::var_os("SERVOHOST_TILING_OPTIMAL").is_some() { 0x9584 } else { 0x9585 });
        (self.tex_storage)(glow::TEXTURE_2D, 1, glow::RGBA8, d.w as i32, d.h as i32, mem, d.offset as u64);
        (self.delete_mem)(1, &mem);
        gl.get_error() == 0
    }
}
