//! An explicit heap method is visible in compare()'s trace. A foreach
//! advance invokes the comparator directly, without a call to next().

use phera_extension_api::value::Shared;

use phera_extension_api::{Context, NativeError, Object, Value};

use super::{
    Entry, PRIORITY_QUEUE,
    sift::{self, Change},
};

pub(super) enum Method<'a> {
    Insert(Entry),
    Extract,
    Next,
    Unserialize(Entry, &'a [Value]),
}

impl Method<'_> {
    fn change(self) -> Change {
        match self {
            Self::Insert(entry) | Self::Unserialize(entry, _) => Change::Insert(entry),
            Self::Extract | Self::Next => Change::Remove,
        }
    }

    fn frame(&self, queue: bool) -> (&'static str, Vec<Value>) {
        match (self, queue) {
            (Self::Insert(entry), _) => match &entry.priority {
                Some(priority) => (
                    "SplPriorityQueue->insert",
                    vec![entry.data.clone(), priority.clone()],
                ),
                None => ("SplHeap->insert", vec![entry.data.clone()]),
            },
            (Self::Extract, true) => ("SplPriorityQueue->extract", Vec::new()),
            (Self::Extract, false) => ("SplHeap->extract", Vec::new()),
            (Self::Next, true) => ("SplPriorityQueue->next", Vec::new()),
            (Self::Next, false) => ("SplHeap->next", Vec::new()),
            (Self::Unserialize(_, args), true) => {
                ("SplPriorityQueue->__unserialize", args.to_vec())
            }
            (Self::Unserialize(_, args), false) => ("SplHeap->__unserialize", args.to_vec()),
        }
    }

    pub(super) async fn apply(
        self,
        context: &mut dyn Context,
        object: &Shared<Object>,
    ) -> Result<Option<Entry>, NativeError> {
        if !context.is_user_method(object, "compare") {
            return sift::apply_native(context, object, self.change());
        }
        let (name, args) = self.frame(object.class.is_instance_of(PRIORITY_QUEUE));
        context.push_callback_frame(name, Some(object.clone()), args);
        let result = sift::apply_user(context, object, self.change()).await;
        context.pop_callback_frame();
        result
    }
}
