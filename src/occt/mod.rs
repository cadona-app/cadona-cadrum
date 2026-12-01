mod compound;
pub mod edge;
pub mod face;
// cxx bridge to the OCCT wrapper; the file lives at src/ffi.rs next to
// src/ffi.h / src/ffi.cpp, mounted here to stay crate-internal.
#[path = "../ffi.rs"]
mod ffi;
pub use ffi::CancellationToken;
pub use ffi::{BoundaryEdge, BoundaryEndpointOrder, BoundaryTolerances, BoundaryVertex, PlanarBoundaryFace, PlanarShellData};
pub mod io;
pub mod profile;
pub mod solid;
mod tessellation;
#[cfg(feature = "test-support")]
#[doc(hidden)]
pub mod test_support;
