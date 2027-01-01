// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! One input of the worker: the reader of a flow, with the block of the pass.
//!
//! Why a separate file: worker.rs is the audio loop and has the limit of one file; the inputs of the strips, their
//! second inputs, the returns, the talk and the feeds are all of this one kind.

use std::time::{Duration, Instant};
use wbs_rackio::HeldReader;

/// One input of the worker. The opener has the name of its flow.
pub(crate) struct Input {
    pub(crate) reader: Option<HeldReader>,
    /// The reader holds the block of this pass.
    pub(crate) has_block: bool,
    /// The opener thread opens the flow now.
    pub(crate) is_waiting: bool,
    /// The last head that the reader saw, and the time when it last moved.
    pub(crate) head: Option<usize>,
    pub(crate) moved: Instant,
}

impl Input {
    /// Makes an input that is not open.
    pub(crate) fn new(now: Instant) -> Input {
        Input { reader: None, has_block: false, is_waiting: false, head: None, moved: now }
    }
    /// Takes an opened reader, and gives the one before it back.
    pub(crate) fn hold(&mut self, reader: HeldReader, now: Instant) -> Option<HeldReader> {
        (self.has_block, self.head, self.moved) = (false, None, now);
        self.reader.replace(reader)
    }
    /// Lets the reader go when its writer closed the flow or made it again (for example, a rack module made its output
    /// again at another width).
    pub(crate) fn give_up_replaced(&mut self) -> Option<HeldReader> {
        self.has_block = false;
        self.reader.take_if(|reader| reader.is_let_go())
    }
    /// Tells if the flow is open and moved in the last 300 milliseconds.
    ///
    /// Why: the worker does not wait for a module that stopped. The insert then passes the dry signal.
    pub(crate) fn alive(&mut self, now: Instant) -> bool {
        let Some(reader) = &self.reader else { return false };
        let head = reader.head();
        if head != self.head {
            self.head = head;
            self.moved = now;
        }
        head.is_some() && now.saturating_duration_since(self.moved) < Duration::from_millis(300)
    }
    /// Gives the number of new frames (at most `MAXIMUM_BLOCK`). When the reader is too far behind, it jumps ahead.
    ///
    /// Why: the worker reads only what came since the last block.
    pub(crate) fn available(&mut self) -> usize {
        self.reader.as_mut().and_then(HeldReader::available).unwrap_or(0)
    }
    /// Reads the new frames of each channel, at most `frame_count`, with silence up to `frame_count` (no channels when
    /// the flow is not open or was made again). Why: the worker mixes one block at a time.
    pub(crate) fn take(&mut self, frame_count: usize) -> &[Vec<f32>] {
        let available_frames = self.available().min(frame_count);
        // Do not read a flow that the engine made again after it opened. A read of the old (closed) flow makes its
        // files again at the old size under the new writer (a rack module that makes its output again: SIGBUS in its
        // worker). The check is immediately before the read, so that the time window is as small as possible.
        self.has_block = self.reader.as_ref().is_some_and(|reader| !reader.is_let_go());
        match &mut self.reader {
            Some(reader) if self.has_block => reader.read(available_frames, frame_count),
            _ => &[],
        }
    }
    /// Gives the block of this pass, or `silence` while the opener thread opens the flow (no channels: no flow).
    ///
    /// Why: the gains of a source that its writer makes again go on with their ramp, and its inserts go on.
    pub(crate) fn block_or<'block>(&'block self, silence: &'block [Vec<f32>]) -> &'block [Vec<f32>] {
        match self.block() {
            [] if self.is_waiting => silence,
            block => block,
        }
    }
    /// Gives the block of this pass (no channels: none).
    pub(crate) fn block(&self) -> &[Vec<f32>] {
        self.reader.as_ref().filter(|_| self.has_block).map_or(&[], HeldReader::block)
    }
}
