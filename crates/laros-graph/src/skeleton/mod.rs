//! What a route needs to know of one body to place it (Compiler → 14. Keys and the route graph → Part skeletons).

mod adding;
mod args;
mod awaits;
mod bodies;
mod cut;
mod keys;
mod model;
mod names;
mod print;
mod reasons;
mod shape;
mod stands;
mod uses;

pub use args::UseArg;
pub use keys::{Hole, PartSkeleton, ReadSite, SkeletonPart, skeleton_of};
pub use model::{
    Bound, BoundKind, Handed, Insert, Inserted, Passed, ShapePart, ShapeUse, SkeletonKind,
    SkeletonShape, Step, StepKind, UseCallee,
};
pub use print::{print_keys, print_shape};
pub use reasons::OwnReason;
pub use shape::shape_of;
