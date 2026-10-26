pub trait Bounded {
    fn hit(&mut self) -> u32;
}
pub trait Shared {
    fn hit(&self) -> u32 {
        println!("Shared::hit\n{}", std::backtrace::Backtrace::force_capture());
        1
    }
}
pub trait Marker {}
pub struct Owned;
impl Marker for Owned {}
pub struct NoMarker;
pub struct S<A> {
    pub a: A,
}
impl<A> S<A> {
    pub fn new(a: A) -> Self {
        S { a }
    }
}
impl<A: Marker> Bounded for S<A> {
    fn hit(&mut self) -> u32 {
        println!("Bounded::hit\n{}", std::backtrace::Backtrace::force_capture());
        2
    }
}
impl Shared for S<Owned> {}

pub trait Viaderef {
    fn reach(&self) -> u32;
}
pub struct Inner;
impl Inner {
    pub fn reach(&self) -> u32 {
        println!("Inner::reach\n{}", std::backtrace::Backtrace::force_capture());
        3
    }
}
pub struct W<A> {
    pub inner: Inner,
    pub a: A,
}
impl<A> W<A> {
    pub fn new(a: A) -> Self {
        W { inner: Inner, a }
    }
}
impl<A: Marker> Viaderef for W<A> {
    fn reach(&self) -> u32 {
        println!("Viaderef::reach\n{}", std::backtrace::Backtrace::force_capture());
        4
    }
}
impl<A> std::ops::Deref for W<A> {
    type Target = Inner;
    fn deref(&self) -> &Inner {
        &self.inner
    }
}

// Round 2: competitors the enumeration missed; the rule now requires that m has one
// declaring trait in the corpus and that trait one impl.
pub struct S2<A> {
    pub a: A,
}
impl<A> S2<A> {
    pub fn new(a: A) -> Self {
        S2 { a }
    }
}
pub trait ByRef: Sized {
    fn take(self) -> u32 {
        println!("ByRef::take\n{}", std::backtrace::Backtrace::force_capture());
        5
    }
}
impl ByRef for &S2<Owned> {}
pub trait ByMut {
    fn take(&mut self) -> u32;
}
impl<A: Marker> ByMut for S2<A> {
    fn take(&mut self) -> u32 {
        println!("ByMut::take\n{}", std::backtrace::Backtrace::force_capture());
        6
    }
}

pub struct S3<A> {
    pub a: A,
}
impl<A> S3<A> {
    pub fn new(a: A) -> Self {
        S3 { a }
    }
}
pub trait Blanket {
    fn blk(&self) -> u32 {
        println!("Blanket::blk\n{}", std::backtrace::Backtrace::force_capture());
        7
    }
}
pub trait Gate {}
impl Gate for S3<Owned> {}
impl<Z: Gate> Blanket for Z {}
pub trait Direct {
    fn blk(&mut self) -> u32;
}
impl<A: Marker> Direct for S3<A> {
    fn blk(&mut self) -> u32 {
        println!("Direct::blk\n{}", std::backtrace::Backtrace::force_capture());
        8
    }
}

pub struct S4<A> {
    pub a: A,
}
impl<A> S4<A> {
    pub fn new(a: A) -> Self {
        S4 { a }
    }
}
pub trait Keyed<K> {
    fn keyed(&mut self) -> u32 {
        println!("Keyed::keyed\n{}", std::backtrace::Backtrace::force_capture());
        9
    }
}
impl<A: Marker> Keyed<u8> for S4<A> {
    fn keyed(&mut self) -> u32 {
        println!("Keyed<u8>::keyed\n{}", std::backtrace::Backtrace::force_capture());
        10
    }
}
impl Keyed<u16> for S4<NoMarker> {}
