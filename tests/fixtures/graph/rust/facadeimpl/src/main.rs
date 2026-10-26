mod competitors;
pub mod port {
    pub trait ReasonStore {
        fn create_reason(&mut self, x: u32) -> u32;
    }
    pub trait GoalStore {
        fn create_goal(&mut self, x: u32) -> u32;
    }
    pub trait ReasonStoreAdapter {
        fn raw_reason(&mut self, x: u32) -> u32;
    }
    pub mod canonical_store {
        pub struct Canon<A> {
            pub adapter: A,
        }
        impl<A> Canon<A> {
            pub fn new(adapter: A) -> Self {
                Canon { adapter }
            }
        }
        mod decision_facade {
            use super::super::{GoalStore, ReasonStore, ReasonStoreAdapter};
            use super::Canon;
            impl<A: ReasonStoreAdapter> ReasonStore for Canon<A> {
                fn create_reason(&mut self, x: u32) -> u32 {
                    println!("create_reason\n{}", std::backtrace::Backtrace::force_capture());
                    self.adapter.raw_reason(x)
                }
            }
            impl<A: ReasonStoreAdapter> GoalStore for Canon<A> {
                fn create_goal(&mut self, x: u32) -> u32 {
                    println!("create_goal\n{}", std::backtrace::Backtrace::force_capture());
                    x + 2
                }
            }
        }
    }
}
pub mod sqlite {
    pub struct Owned;
    impl crate::port::ReasonStoreAdapter for Owned {
        fn raw_reason(&mut self, x: u32) -> u32 {
            x + 1
        }
    }
}
fn main() {
    use port::canonical_store::Canon;
    use port::{GoalStore, ReasonStore};
    let mut store = Canon::new(sqlite::Owned);
    let r = store
        .create_reason(1);
    let g = store.create_goal(r);
    println!("{}", g);
    // A default method of another in-scope trait, reached at the &self probe, wins.
    use competitors::{Bounded, Shared};
    let mut s = competitors::S::new(competitors::Owned);
    let h = s
        .hit();
    // The bound fails; the call compiles through Deref to Inner's inherent method.
    use competitors::Viaderef;
    let w = competitors::W::new(competitors::NoMarker);
    let k = w
        .reach();
    let _ = (&mut s, h, k);
    // Round 2: a reference-self impl, a blanket default and a second instantiation.
    use competitors::{Blanket, ByMut, ByRef, Direct, Keyed};
    let mut s2 = competitors::S2::new(competitors::Owned);
    let t = s2
        .take();
    let mut s3 = competitors::S3::new(competitors::Owned);
    let b = s3
        .blk();
    let mut s4 = competitors::S4::new(competitors::NoMarker);
    let q = s4
        .keyed();
    let _ = (&mut s2, &mut s3, &mut s4, t, b, q);
}
