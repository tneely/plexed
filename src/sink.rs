use std::sync::Arc;

use crate::{internal::State, Frame};

/// An error returned from the `recv` method.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum RecvError {
    /// The [`Sink`] lagged too far behind and some messages were dropped.
    /// The value is the number of skipped messages.
    /// The [`Sink`]'s position is updated to the oldest available message.
    Lagged(u64),
    /// The channel is empty and all `Source` handles have been dropped.
    Closed,
}

/// An error returned from the `try_recv` method.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum TryRecvError {
    /// The [`Sink`] lagged too far behind and some messages were dropped.
    /// The value is the number of skipped messages.
    /// The [`Sink`]'s position is updated to the oldest available message.
    Lagged(u64),
    /// The channel is empty and all [`Source`] handles have been dropped.
    Closed,
    /// The channel is empty. There are still active [`Sink`] handles,
    /// so the data may yet become available.
    Empty
}

pub struct Sink<T> {
    state: Arc<State<T>>,
    next_seq: usize,
}

impl <T> Sink<T> {
    pub(crate) fn new(state: Arc<State<T>>) -> Self {
        Self { state, next_seq: 0 }
    }
    
    pub async fn recv(&self) -> Result<Frame<T>, RecvError> {
        Ok(())
    }
    
    pub fn try_recv(&self, payload: T) -> Result<Frame<T>, TryRecvError> {
        Ok(())
    }
}
