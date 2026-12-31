//! What a route needs to know of one body to place it (Compiler → 14. Keys and the route graph → Part skeletons).

mod bodies;
mod model;
mod names;
mod print;
mod shape;
mod uses;

pub use model::{
    Bound, BoundKind, Handed, Insert, Inserted, Passed, ShapePart, ShapeUse, SkeletonKind,
    SkeletonShape, Step, StepKind, UseCallee,
};
pub use print::print_shape;
pub use shape::shape_of;
