use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
use std::task::{Context, Poll, Wake, Waker};
use std::time::{Duration, Instant};
use futures_util::{Stream, StreamExt};
#[path = "__ATOMIC_WAKER_PATH__"]
mod atomic_waker;

#[test]
fn futures_flatten_unordered() {
    let mut stream = Box::pin(futures_util::stream::iter(vec![futures_util::stream::iter(vec![1u8,2]), futures_util::stream::iter(vec![3u8,4])]).flatten_unordered(2usize));
    let mut cx = Context::from_waker(futures_util::task::noop_waker_ref());
    let mut out = Vec::new();
    for _ in 0..1000 {
        match stream.as_mut().poll_next(&mut cx) {
            Poll::Ready(Some(v)) => out.push(v),
            Poll::Ready(None) => {out.sort_unstable();assert_eq!(out,vec![1,2,3,4]);return;},
            Poll::Pending => std::thread::yield_now(),
        }
    }
    panic!("flatten did not terminate");
}
struct CountWake(AtomicUsize);
impl Wake for CountWake {
    fn wake(self: Arc<Self>) {self.0.fetch_add(1, Ordering::SeqCst);}
    fn wake_by_ref(self: &Arc<Self>) {self.0.fetch_add(1, Ordering::SeqCst);}
}
#[test]
fn atomic_waker_register_take_wake() {
    let x = Arc::new(CountWake(AtomicUsize::new(0)));
    let w = Waker::from(x.clone());
    let a = atomic_waker::AtomicWaker::new();
    a.wake(); assert_eq!(x.0.load(Ordering::SeqCst),0);
    a.register(&w); assert!(a.take().is_some()); assert!(a.take().is_none());
    a.register(&w); a.wake(); assert_eq!(x.0.load(Ordering::SeqCst),1);
    a.wake(); assert_eq!(x.0.load(Ordering::SeqCst),1);
    for _ in 0..256 { a.register(&w); a.wake(); }
    assert_eq!(x.0.load(Ordering::SeqCst),257);
    // Register/wake race: no panic or corruption; a final registration remains usable.
    let a=Arc::new(a); let b=a.clone();
    let t=std::thread::spawn(move || {for _ in 0..1024 {b.wake();std::thread::yield_now();}});
    for _ in 0..1024 {a.register(&w);std::thread::yield_now();}
    t.join().unwrap(); let before=x.0.load(Ordering::SeqCst);a.register(&w);a.wake();assert_eq!(x.0.load(Ordering::SeqCst),before+1);
}
#[test]
fn futures_timer_delay() {
    let x = Arc::new(CountWake(AtomicUsize::new(0)));
    let w = Waker::from(x.clone()); let mut cx=Context::from_waker(&w);
    let mut delay=Box::pin(futures_timer::Delay::new(Duration::from_millis(10)));
    let start=Instant::now();
    while start.elapsed()<Duration::from_secs(3) {
        if let Poll::Ready(())=Pin::as_mut(&mut delay).poll(&mut cx) {return;}
        std::thread::sleep(Duration::from_millis(1));
    }
    panic!("timer did not resolve");
}
