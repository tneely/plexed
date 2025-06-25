use std::sync::Arc;

use crate::internal::State;

/// An error returned from the `send` method.
#[derive(Debug, PartialEq, Eq)]
pub enum SendError<T> {
    /// All [`Sink`] handles have been dropped, so the message cannot be received.
    Closed(T),
}

/// An error returned from the `try_send` method.
#[derive(Debug, PartialEq, Eq)]
pub enum TrySendError<T> {
    /// The channel's buffer is full.
    Full(T),
    /// All [`Sink`] handles have been dropped.
    Closed(T),
}

pub struct Source<T> {
    state: Arc<State<T>>,
}

impl <T> Source<T> {
    pub(crate) fn new(state: Arc<State<T>>) -> Self {
        Self { state }
    }
    
    pub fn send(&self, payload: T) -> Result<(), SendError<T>> {
        Ok(())
    }
    
    pub fn try_send(&self, payload: T) -> Result<(), TrySendError<T>> {
        Ok(())
    }
}
