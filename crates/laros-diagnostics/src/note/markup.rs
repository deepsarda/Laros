//! The notes of the H area: markup that a browser builds in another way than it's written.
//!
//! One link of the chain `note/mod.rs` calls `define_notes!` through: this file's notes are
//! appended to the ones before them and handed to the next macro named.

macro_rules! markup_notes {
    ($next:ident $(, $rest:ident)* ; $($notes:tt)*) => {
        $next! {
            $($rest),* ;
            $($notes)*
            // What doesn't fit, at the start of a sentence.

            /// The tag that the error is at.
            ThisElement => "This `<«0»>`",
            /// The value of an `@{ }`.
            ThisInsertedValue => "This value",
            /// The component `«1»` is what the error is at. `«0»` is a note below: a tag or a text.
            StartsWith => "The «0» that `«1»` starts with",
            /// The same, deeper in the component.
            Holds => "The «0» in `«1»`",
            /// The same, from the component `«2»` that this one shows.
            GetsFrom => "The «0» that `«1»` gets from `«2»`",

            Element => "`<«0»>`",
            AText => "text",

            // The same in the middle of a sentence.

            TheElement => "the `<«0»>`",
            TheText => "the text",
            TheValue => "the value",

            // The element that can't hold it.

            AroundIt => "the `<«0»>` around it",
            /// The markup stands somewhere else in the body, in a constant or between the tags of a component.
            ThatShowsIt => "the `<«0»>` that it's shown in",
            /// It's written in the component `«1»`, which shows there what it's handed.
            PutsItIn => "the `<«0»>` that `«1»` puts it in",
            /// The element `«0»` in the component `«1»`.
            TheElementIn => "the `<«0»>` in `«1»`",

            // What a browser does about it.

            EndsTheOuterOne => "ends that one too early",
            LeavesOutItsTag => "leaves out its tag",
            HidesIt => "doesn't show it",
        }
    };
}
