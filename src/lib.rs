pub mod builder;
pub mod sink;
pub mod source;
mod internal;

pub struct Frame<T> {
    payload: std::sync::Arc<T>,
    // TODO: Stats and stuff
}

pub trait OverflowSink<T> {
    fn discard(&self, val: Frame<T>);
}
