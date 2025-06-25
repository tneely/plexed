use crate::OverflowSink;

pub(crate) struct State<T> {
    pub(crate) overflow_sink: Option<Box<dyn OverflowSink<T>>>
}
