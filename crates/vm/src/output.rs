//! PHP output instruction handlers, separate from dispatch.

use std::rc::Rc;

use phera_bytecode::Reg;
use phera_extension_api::{LocalFuture, NativeError, OutputDiagnostics, RequestState};
use phera_value::{Value, to_php_string};

use crate::web_output::{ResponseOutput, WebOutputFactory};
use crate::{OutputSink, Vm, diagnostics::SourceLocation, output_buffer::Buffers};

impl Vm {
    #[cold]
    pub(super) fn drain_output_diagnostics(&mut self) -> LocalFuture<'_, OutputDiagnostics> {
        Box::pin(async move {
            use crate::request_end::ScriptEnd;

            match self.drain_error_handlers().await {
                Ok(()) => OutputDiagnostics::Ready,
                Err(error) if ScriptEnd::of(&error) == ScriptEnd::Fatal => {
                    OutputDiagnostics::Stop(error)
                }
                Err(error) => OutputDiagnostics::WriteThenUnwind(error),
            }
        })
    }

    /// Whether PHP code can run before `echo` writes: `__toString()`, or an
    /// error handler for the warning about an array or NAN.
    pub(crate) fn echo_runs_code(&self, source: Reg) -> bool {
        match &*self.operand(source) {
            Value::Object(_) | Value::Array(_) => true,
            Value::Double(number) => number.get().is_nan(),
            _ => false,
        }
    }

    /// `echo $array`: an error handler hears about the conversion before
    /// `Array` is written. PHP writes it even when the handler throws.
    pub(crate) async fn echo_converted(&mut self, source: Reg) -> Result<(), NativeError> {
        let value = self.get(source);
        let text = self.stringify_value(&value).await?;
        let mut thrown = None;
        if !self.error_handlers.pending.is_empty() {
            match self.drain_output_diagnostics().await {
                OutputDiagnostics::Ready => {}
                OutputDiagnostics::WriteThenUnwind(error) => thrown = Some(error),
                OutputDiagnostics::Stop(error) => return Err(error),
            }
        }
        self.out(text.as_bytes());
        if self.output_writer.buffers.memory_exceeded {
            self.output_writer.buffers.memory_exceeded = false;
            return Err(self.memory_error());
        }
        thrown.map_or(Ok(()), Err)
    }

    /// Implements PHP Echo semantics outside the dispatch loop.
    pub(crate) fn echo_value(&mut self, source: Reg) -> Result<(), NativeError> {
        // An interned string lives for the whole process, so its bytes go
        // straight to the output without a copy or a reference count.
        let text = match &*self.operand(source) {
            Value::InternedStr(text) => Some(EchoText::Static(text.as_bytes())),
            Value::String(text) => Some(EchoText::Shared(text.clone())),
            _ => None,
        };
        if let Some(text) = text {
            if self.diagnostic_reporter.has_pending() {
                self.flush_operator_diagnostics();
            }
            match text {
                EchoText::Static(bytes) => self.out(bytes),
                EchoText::Shared(text) => self.out(text.as_bytes()),
            }
            if self.output_writer.buffers.memory_exceeded {
                self.output_writer.buffers.memory_exceeded = false;
                return Err(self.memory_error());
            }
            return Ok(());
        }
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        let text = to_php_string(&diagnostics.vm.operand(source), &mut diagnostics.buffer)?;
        drop(diagnostics);
        self.out(text.as_bytes());
        if self.output_writer.buffers.memory_exceeded {
            self.output_writer.buffers.memory_exceeded = false;
            return Err(self.memory_error());
        }
        Ok(())
    }
}

/// The output state that decides whether `echo` in the Tier-2 loop may
/// collect its output, read by the interpreter loop when it enters Tier 2
/// (not on every batch: most batches never enter it).
#[derive(Clone, Copy)]
pub(crate) struct EchoGate<'a> {
    pub(crate) reporter: &'a crate::diagnostic_reporter::DiagnosticReporter,
    pub(crate) output: &'a Output,
}

impl EchoGate<'_> {
    /// Whether `echo` in the Tier-2 loop may collect its output and leave
    /// it to [`Vm::write_fast_echo`] when the loop hands back: true when
    /// writing the bytes later, in one piece, is the same as writing each
    /// now. That holds for a buffer of `ob_start()` without a chunk size
    /// (its callback runs when the buffer is flushed, not on a write) and
    /// for output that has started and is not flushed on every write. No
    /// operator diagnostic may be waiting to be written first, and no
    /// debugger may be capturing the output.
    pub(crate) fn allows(self) -> bool {
        let output = self.output;
        if self.reporter.has_pending() || output.debugger.is_some() {
            return false;
        }
        if output.buffers.len() > 0 {
            return output.buffers.writes_plainly();
        }
        output.origin.is_some() && !output.implicit_flush && !output.flushes_writes()
    }
}

impl Vm {
    /// Writes what `echo` collected in the Tier-2 loop.
    #[cold]
    #[inline(never)]
    pub(crate) fn write_fast_echo(&mut self) {
        let Some(fast_stack) = self.fast_stack.as_deref_mut() else {
            return;
        };
        let bytes = std::mem::take(&mut fast_stack.scratch.echo);
        self.out(&bytes);
        if let Some(fast_stack) = self.fast_stack.as_deref_mut() {
            // Keep the allocation for the next run.
            let mut bytes = bytes;
            bytes.clear();
            fast_stack.scratch.echo = bytes;
        }
    }
}

/// The bytes of a string operand of `echo`, held without copying them.
enum EchoText {
    Static(&'static [u8]),
    Shared(phera_value::PhpString),
}

/// Output forwarding is separate from the public capture buffer required by embedders.
pub(crate) struct Output {
    destination: Destination,
    pub(crate) factory: Option<Rc<dyn WebOutputFactory>>,
    pub(crate) response_pending: bool,
    pub(crate) buffers: Buffers,
    implicit_flush: bool,
    prepare_headers: Option<fn(&mut RequestState)>,
    set_error_status: Option<fn(&mut RequestState)>,
    web: bool,
    pub(crate) web_diagnostics: Option<crate::diagnostic_output::WebDiagnostics>,
    pub(crate) origin: Option<SourceLocation>,
    queued_origin: Option<SourceLocation>,
    pub(crate) chunk_caller: Option<&'static str>,
    queued: Vec<u8>,
    pub(crate) debugger: Option<std::rc::Rc<crate::debugger::Streams>>,
}

enum Destination {
    Capture,
    Implicit,
    Terminal(Box<dyn OutputSink>),
    Web(ResponseOutput),
}

impl Output {
    /// Where the first write that committed the response headers was.
    pub(crate) fn committed_at(&self) -> Option<(&str, usize)> {
        let origin = self.origin.as_ref()?;
        Some((&origin.file, origin.line))
    }

    pub(crate) fn new() -> Self {
        Self {
            destination: Destination::Capture,
            factory: None,
            response_pending: false,
            buffers: Buffers::default(),
            implicit_flush: false,
            prepare_headers: None,
            set_error_status: None,
            web: false,
            web_diagnostics: None,
            origin: None,
            queued_origin: None,
            chunk_caller: None,
            queued: Vec::new(),
            debugger: None,
        }
    }

    pub(crate) fn set_sink(&mut self, sink: Box<dyn OutputSink>) {
        self.destination = Destination::Terminal(sink);
    }

    pub(crate) fn set_response(&mut self, response: ResponseOutput) {
        self.destination = Destination::Web(response);
    }

    pub(crate) fn response(&self) -> Option<&ResponseOutput> {
        match &self.destination {
            Destination::Web(response) => Some(response),
            _ => None,
        }
    }

    pub(crate) fn response_mut(&mut self) -> Option<&mut ResponseOutput> {
        match &mut self.destination {
            Destination::Web(response) => Some(response),
            _ => None,
        }
    }

    pub(crate) fn set_implicit_flush(&mut self, enable: bool) {
        self.implicit_flush = enable;
        if matches!(
            self.destination,
            Destination::Capture | Destination::Implicit
        ) {
            self.destination = if enable && self.factory.is_some() {
                Destination::Implicit
            } else {
                Destination::Capture
            };
        }
    }

    pub(crate) fn set_factory(&mut self, factory: Rc<dyn WebOutputFactory>) {
        self.factory = Some(factory);
        if self.implicit_flush {
            self.set_implicit_flush(true);
        }
    }

    pub(crate) fn flushes_writes(&self) -> bool {
        match &self.destination {
            Destination::Implicit => true,
            Destination::Web(response) => {
                !response.is_ended() && (self.implicit_flush || response.is_streaming())
            }
            _ => false,
        }
    }

    /// Forward first, then retain the bytes, matching the existing sink observation order.
    fn write(&mut self, captured: &mut Vec<u8>, pending_callbacks: &mut bool, bytes: &[u8]) {
        if self
            .debugger
            .as_ref()
            .is_some_and(|debugger| !debugger.buffer(crate::debugger::Stream::Stdout, bytes))
        {
            return;
        }
        match &mut self.destination {
            Destination::Capture => {}
            Destination::Terminal(sink) => {
                sink.write(bytes);
                if self.implicit_flush {
                    sink.flush();
                }
            }
            Destination::Web(response) if response.is_ended() => return,
            Destination::Web(response) if !response.is_streaming() && !self.implicit_flush => {}
            Destination::Implicit | Destination::Web(_) => {
                self.response_pending = true;
                *pending_callbacks = true;
            }
        }
        captured.extend_from_slice(bytes);
    }
}

impl Vm {
    /// Configures the response preparation step before the first web output.
    pub fn prepare_web_headers_with(
        &mut self,
        prepare: fn(&mut RequestState),
        set_error_status: fn(&mut RequestState),
    ) {
        self.output_writer.prepare_headers = Some(prepare);
        self.output_writer.set_error_status = Some(set_error_status);
        self.output_writer.web = true;
    }

    pub(crate) fn set_hidden_fatal_status(&mut self) {
        if self.output_writer.web && !self.display_errors_enabled() {
            self.set_unsent_error_status();
        }
    }

    pub(super) fn set_unsent_error_status(&mut self) {
        if self.output_writer.origin.is_none()
            && let Some(set_status) = self.output_writer.set_error_status
        {
            set_status(&mut self.state);
        }
    }

    fn prepare_response_headers(&mut self) {
        if let Some(prepare) = self.output_writer.prepare_headers.take() {
            prepare(&mut self.state);
        }
    }

    /// Sends bytes written by a PHP script through its request output.
    pub fn out(&mut self, bytes: &[u8]) {
        self.out_below(self.output_writer.buffers.len(), bytes);
    }

    pub(crate) fn out_below(&mut self, depth: usize, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        if depth != 0 && self.output_writer.buffers.write(depth, bytes) {
            self.pending_callbacks |= self.output_writer.buffers.pending.is_some();
            return;
        }
        if self.output_writer.origin.is_none() {
            self.begin_output(bytes);
        } else {
            self.write_output(bytes);
        }
    }

    fn write_output(&mut self, bytes: &[u8]) {
        self.output_writer
            .write(&mut self.output, &mut self.pending_callbacks, bytes);
    }

    #[cold]
    fn begin_output(&mut self, bytes: &[u8]) {
        if self.request_callbacks.output.has_headers() {
            if self.output_writer.queued_origin.is_none() {
                self.output_writer.queued_origin = Some(self.location());
                self.pending_callbacks = true;
            }
            self.output_writer.queued.extend_from_slice(bytes);
        } else {
            self.prepare_response_headers();
            self.output_writer.origin = Some(self.location());
            self.write_output(bytes);
        }
    }

    pub(crate) fn output_pending(&self) -> bool {
        self.headers_pending()
            || self.output_writer.buffers.pending.is_some()
            || self.output_writer.response_pending
    }

    pub(crate) fn headers_pending(&self) -> bool {
        self.output_writer.queued_origin.is_some()
    }

    pub(crate) async fn flush_transport(&mut self) -> Result<(), NativeError> {
        self.commit_response_headers().await?;
        if let Destination::Terminal(sink) = &mut self.output_writer.destination {
            sink.flush();
        }
        self.flush_response_body().await
    }

    pub(crate) async fn commit_response_headers(&mut self) -> Result<(), NativeError> {
        if self.output_writer.web && self.output_writer.origin.is_none() {
            if self.output_writer.queued_origin.is_none() {
                self.output_writer.queued_origin = Some(SourceLocation {
                    file: String::new(),
                    line: 0,
                });
            }
            self.finish_headers().await?;
        }
        Ok(())
    }

    pub(crate) async fn finish_headers(&mut self) -> Result<(), NativeError> {
        self.finish_headers_at::<false>().await
    }

    pub(crate) async fn finish_request_headers(&mut self) {
        if let Err(error) = self.finish_headers_at::<true>().await {
            self.unwind(error);
        }
    }

    async fn finish_headers_at<const REQUEST_END: bool>(&mut self) -> Result<(), NativeError> {
        self.prepare_response_headers();
        let origin = self.output_writer.queued_origin.take();
        self.refresh_pending_callbacks();
        let bytes = std::mem::take(&mut self.output_writer.queued);
        if matches!(
            self.request_callbacks.output,
            crate::request_callbacks::OutputCallbacks::None
        ) {
            self.publish_output(origin, &bytes);
            return Ok(());
        }
        let callbacks = std::mem::take(&mut self.request_callbacks.output);
        let (headers, finalizer) = callbacks.into_callbacks();
        if let Some(finalizer) = finalizer {
            self.request_callbacks.output.set_finalizer(finalizer);
        }
        let result = match headers {
            Some(callback) => self
                .invoke_resolved_callable(callback, [])
                .await
                .map(|_| ()),
            None => Ok(()),
        };
        self.publish_output(origin, &bytes);
        if !REQUEST_END {
            return result;
        }
        if let Err(error) = result {
            self.unwind(error);
        }
        let (_, finalizer) = std::mem::take(&mut self.request_callbacks.output).into_callbacks();
        if let Some(finalizer) = finalizer
            && let Err(error) = finalizer(self, Vec::new()).await
        {
            self.report_uncaught(error).await;
        }
        Ok(())
    }

    fn publish_output(&mut self, origin: Option<SourceLocation>, bytes: &[u8]) {
        if self.output_writer.origin.is_none() || origin.is_some() {
            self.output_writer.origin = origin.or_else(|| Some(self.location()));
        }
        if !bytes.is_empty() {
            self.write_output(bytes);
        }
    }
}

/// A fork writes to the sink its request gives it; the buffers are the
/// snapshot's, emptied (see `crate::output_buffer`).
impl crate::snapshot::ForkCopy for Output {
    fn fork_copy(&self, fork: &mut phera_value::Fork<'_>) -> Self {
        Output {
            buffers: self.buffers.fork_copy(fork),
            implicit_flush: self.implicit_flush,
            prepare_headers: self.prepare_headers,
            set_error_status: self.set_error_status,
            web: self.web,
            ..Output::new()
        }
    }
}
