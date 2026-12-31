//! What a route needs to know of one body to place it (Compiler → 14. Keys and the route graph → Part skeletons).

mod model;
mod names;
mod print;
mod shape;

pub use model::{
    Bound, BoundKind, Insert, Inserted, ShapePart, SkeletonKind, SkeletonShape, Step, StepKind,
};
pub use print::print_shape;
pub use shape::shape_of;
