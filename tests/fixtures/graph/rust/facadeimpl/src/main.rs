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
}
