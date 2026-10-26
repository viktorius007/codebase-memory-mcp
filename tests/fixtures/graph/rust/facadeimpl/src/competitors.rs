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
