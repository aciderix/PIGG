//! System.IO as the game's caches use it: files, memory, gzip, BinaryReader and BinaryWriter (little-endian, strings in
//! UTF-8 after their length on 7-bit groups).

use crate::coll::{List, ListV};
use crate::mem::*;
use crate::text::Str;
use std::cell::UnsafeCell;
use std::io::{BufReader, BufWriter, Read, Write};

enum Kind {
    FileIn(BufReader<std::fs::File>),
    FileOut(BufWriter<std::fs::File>),
    MemIn(Arr<u8>, usize),
    MemOut(Vec<u8>),
    GzIn(Box<flate2::read::GzDecoder<Pass>>),
    GzOut(Option<Box<flate2::write::GzEncoder<Pass>>>),
    Over(Stream),
}
pub struct StreamV {
    k: UnsafeCell<Kind>,
}
pub type Stream = Ref<StreamV>;
impl Body for StreamV {
    fn mark(&self, _r: &mut Region) {}
}
pub struct Pass(Stream);
impl Read for Pass {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(b)
    }
}
impl Write for Pass {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.write(b)?;
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
#[cold]
fn io<T>(r: std::io::Result<T>) -> T {
    r.unwrap_or_else(|e| throw("IOException", e.to_string()))
}
impl StreamV {
    fn of(k: Kind) -> Stream {
        Ref::new(StreamV { k: UnsafeCell::new(k) })
    }
    #[allow(clippy::mut_from_ref)]
    fn k(&self) -> &mut Kind {
        unsafe { &mut *self.k.get() }
    }
    pub fn OpenRead(p: &Str) -> Stream {
        Self::of(Kind::FileIn(BufReader::with_capacity(1 << 16, io(std::fs::File::open(p.get())))))
    }
    pub fn Create(p: &Str) -> Stream {
        Self::of(Kind::FileOut(BufWriter::with_capacity(1 << 16, io(std::fs::File::create(p.get())))))
    }
    pub fn mem() -> Stream {
        Self::of(Kind::MemOut(Vec::new()))
    }
    pub fn mem_of(a: &Arr<u8>) -> Stream {
        Self::of(Kind::MemIn(a.clone(), 0))
    }
    pub fn over(s: &Stream) -> Stream {
        Self::of(Kind::Over(s.clone()))
    }
    pub fn gz_in(s: &Stream) -> Stream {
        Self::of(Kind::GzIn(Box::new(flate2::read::GzDecoder::new(Pass(s.clone())))))
    }
    /// level: 0 Optimal, 1 Fastest
    pub fn gz_out(s: &Stream, level: i32) -> Stream {
        Self::of(Kind::GzOut(Some(Box::new(flate2::write::GzEncoder::new(Pass(s.clone()), flate2::Compression::new(if level == 1 { 1 } else { 6 }))))))
    }
    fn read(&self, b: &mut [u8]) -> std::io::Result<usize> {
        match self.k() {
            Kind::FileIn(f) => f.read(b),
            Kind::MemIn(a, at) => {
                let s = a.slice();
                let n = b.len().min(s.len() - *at);
                b[..n].copy_from_slice(&s[*at..*at + n]);
                *at += n;
                Ok(n)
            }
            Kind::GzIn(g) => g.read(b),
            Kind::Over(s) => s.read(b),
            _ => Err(std::io::Error::other("not readable")),
        }
    }
    fn write(&self, b: &[u8]) -> std::io::Result<()> {
        match self.k() {
            Kind::FileOut(f) => f.write_all(b),
            Kind::MemOut(v) => {
                v.extend_from_slice(b);
                Ok(())
            }
            Kind::GzOut(Some(g)) => g.write_all(b),
            Kind::Over(s) => s.write(b),
            _ => Err(std::io::Error::other("not writable")),
        }
    }
    pub fn ToArray(&self) -> Arr<u8> {
        match self.k() {
            Kind::MemOut(v) => Arr::from_vec(v.clone()),
            Kind::MemIn(a, _) => a.Clone_(),
            _ => throw("NotSupportedException", "ToArray"),
        }
    }
}
/// `using`: closed at the end of its block.
pub trait Dispose {
    fn Dispose(&self);
}
impl Dispose for Stream {
    fn Dispose(&self) {
        match self.k() {
            Kind::FileOut(f) => io(f.flush()),
            Kind::GzOut(g) => {
                if let Some(g) = g.take() {
                    io(g.finish());
                }
            }
            _ => {}
        }
    }
}
/// (nothing thrown over a panic on its way)
pub struct Using<T: Dispose>(pub T);
impl<T: Dispose> Drop for Using<T> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.0.Dispose()));
        } else {
            self.0.Dispose()
        }
    }
}

pub struct BinaryReaderV {
    s: Stream,
    b: UnsafeCell<(Box<[u8]>, usize, usize)>,
}
pub type BinaryReader = Ref<BinaryReaderV>;
impl Body for BinaryReaderV {
    fn mark(&self, _r: &mut Region) {}
}
macro_rules! reads { ($($n:ident $t:ty),*) => { $(
    #[inline]
    pub fn $n(&self) -> $t { const N: usize = std::mem::size_of::<$t>(); let mut b = [0u8; N]; self.get(&mut b); <$t>::from_le_bytes(b) }
)* } }
impl BinaryReaderV {
    pub fn new(s: &Stream) -> BinaryReader {
        Ref::new(BinaryReaderV { s: s.clone(), b: UnsafeCell::new((vec![0u8; 1 << 16].into_boxed_slice(), 0, 0)) })
    }
    #[inline]
    fn get(&self, out: &mut [u8]) {
        let (b, at, n) = unsafe { &mut *self.b.get() };
        if out.len() <= *n - *at {
            out.copy_from_slice(&b[*at..*at + out.len()]);
            *at += out.len();
            return;
        }
        let mut done = 0;
        while done < out.len() {
            if *at == *n {
                *at = 0;
                *n = io(self.s.read(b));
                if *n == 0 {
                    throw("EndOfStreamException", "Unable to read beyond the end of the stream.")
                }
            }
            let k = (out.len() - done).min(*n - *at);
            out[done..done + k].copy_from_slice(&b[*at..*at + k]);
            *at += k;
            done += k
        }
    }
    reads!(ReadByte u8, ReadInt16 i16, ReadUInt16 u16, ReadInt32 i32, ReadUInt32 u32, ReadInt64 i64, ReadUInt64 u64, ReadSingle f32, ReadDouble f64);
    pub fn ReadBoolean(&self) -> bool {
        self.ReadByte() != 0
    }
    /// (fewer at the end of the stream, as .NET's)
    pub fn ReadBytes(&self, n: i32) -> Arr<u8> {
        let mut v = Vec::with_capacity(n.clamp(0, 1 << 24) as usize);
        let (b, at, have) = unsafe { &mut *self.b.get() };
        while v.len() < n as usize {
            if *at == *have {
                *at = 0;
                *have = io(self.s.read(b));
                if *have == 0 {
                    break;
                }
            }
            let k = (n as usize - v.len()).min(*have - *at);
            v.extend_from_slice(&b[*at..*at + k]);
            *at += k
        }
        Arr::from_vec(v)
    }
    pub fn ReadString(&self) -> Str {
        let (mut n, mut shift) = (0usize, 0);
        loop {
            let b = self.ReadByte();
            n |= ((b & 127) as usize) << shift;
            if b & 128 == 0 {
                break;
            }
            shift += 7;
            if shift > 28 {
                throw("FormatException", "string length")
            }
        }
        let mut v = vec![0u8; n];
        self.get(&mut v);
        Str::new(&String::from_utf8_lossy(&v))
    }
}
impl Dispose for BinaryReader {
    fn Dispose(&self) {
        self.s.Dispose()
    }
}

pub struct BinaryWriterV {
    s: Stream,
    b: UnsafeCell<Vec<u8>>,
}
pub type BinaryWriter = Ref<BinaryWriterV>;
impl Body for BinaryWriterV {
    fn mark(&self, _r: &mut Region) {}
}
impl BinaryWriterV {
    pub fn new(s: &Stream) -> BinaryWriter {
        Ref::new(BinaryWriterV { s: s.clone(), b: UnsafeCell::new(Vec::with_capacity(1 << 16)) })
    }
    #[inline]
    pub fn put(&self, x: &[u8]) {
        let b = unsafe { &mut *self.b.get() };
        if b.len() + x.len() > 1 << 16 {
            self.Flush()
        }
        b.extend_from_slice(x)
    }
    pub fn Flush(&self) {
        let b = unsafe { &mut *self.b.get() };
        if !b.is_empty() {
            io(self.s.write(b));
            b.clear()
        }
    }
    pub fn Write<T: Bytes>(&self, x: T) {
        x.put(self)
    }
    pub fn Write_bytes(&self, a: &Arr<u8>) {
        self.put(a.slice())
    }
    pub fn Write_str(&self, s: &Str) {
        let b = s.get().as_bytes();
        let mut n = b.len();
        loop {
            if n < 128 {
                self.put(&[n as u8]);
                break;
            }
            self.put(&[(n & 127) as u8 | 128]);
            n >>= 7
        }
        self.put(b)
    }
}
impl Dispose for BinaryWriter {
    fn Dispose(&self) {
        self.Flush();
        self.s.Dispose()
    }
}
pub trait Bytes {
    fn put(self, w: &BinaryWriterV);
}
macro_rules! bytes { ($($t:ty),*) => { $(impl Bytes for $t { #[inline] fn put(self, w: &BinaryWriterV) { w.put(&self.to_le_bytes()) } })* } }
bytes!(u8, i8, i16, u16, i32, u32, i64, u64, f32, f64);
impl Bytes for bool {
    fn put(self, w: &BinaryWriterV) {
        w.put(&[self as u8])
    }
}

// ------------------------------------------------------------------ files

pub mod file {
    use super::*;
    pub fn Exists(p: &Str) -> bool {
        !p.is_null() && std::path::Path::new(p.get()).is_file()
    }
    pub fn Delete(p: &Str) {
        if Exists(p) {
            io(std::fs::remove_file(p.get()))
        }
    }
    pub fn Move(a: &Str, b: &Str, over: bool) {
        if !over && Exists(b) {
            throw("IOException", "The file already exists.")
        }
        io(std::fs::rename(a.get(), b.get()))
    }
    pub fn ReadAllBytes(p: &Str) -> Arr<u8> {
        Arr::from_vec(io(std::fs::read(p.get())))
    }
    pub fn WriteAllBytes(p: &Str, a: &Arr<u8>) {
        io(std::fs::write(p.get(), a.slice()))
    }
    pub fn CreateDirectory(p: &Str) {
        io(std::fs::create_dir_all(p.get()))
    }
    /// SetLastWriteTimeUtc(p, DateTime.UtcNow)
    pub fn Touch(p: &Str) {
        let f = io(std::fs::File::options().append(true).open(p.get()));
        io(f.set_modified(std::time::SystemTime::now()))
    }
    pub fn Combine(a: &Str, b: &Str) -> Str {
        if b.get().starts_with('/') || a.get().is_empty() {
            return b.clone();
        }
        Str::new(&format!("{}{}{}", a.get(), if a.get().ends_with('/') { "" } else { "/" }, b.get()))
    }
    pub fn GetFileName(p: &Str) -> Str {
        if p.is_null() {
            return Str::NULL;
        }
        Str::new(p.get().rsplit('/').next().unwrap_or(""))
    }
    /// The files of a folder with this ending, the last written first.
    pub fn newest(dir: &Str, end: &str) -> List<Str> {
        let mut v: Vec<(std::time::SystemTime, String)> = io(std::fs::read_dir(dir.get()))
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(end) && e.path().is_file())
            .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path().to_string_lossy().into_owned())))
            .collect();
        v.sort_by(|a, b| b.0.cmp(&a.0));
        ListV::from_vec(v.into_iter().map(|x| Str::new(&x.1)).collect())
    }
}
