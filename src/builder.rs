use std::sync::Arc;

use crate::{internal::State, sink::Sink, source::Source, OverflowSink};

pub struct PlexedBuilder<T> {
    capacity: usize,
    overflow_sink: Option<Box<dyn OverflowSink<T>>>
}

impl <T> PlexedBuilder<T> {
    fn new(capacity: usize) -> Self {
        Self { capacity, overflow_sink: None }
    }
    
    fn overflow_sink(mut self, overflow_sink: Box<dyn OverflowSink<T>>) -> Self {
        self.overflow_sink = Some(overflow_sink);
        self
    }
    
    fn build(self) -> (Source<T>, Sink<T>) {
        let state = Arc::new(State {
            overflow_sink: self.overflow_sink,
        });
        
        let source = Source::new(state.clone());
        let sink = Sink::new(state);
        
        (source, sink)
    }
}
