//! Host-independent native NURBS objects and CPU rendering.
#![forbid(unsafe_code)]
pub use craft_nurbs_math::nurbs;
pub use craft_nurbs_math::{ControlPoint, CurveSample, SamplingOptions, NurbsCurve, NurbsError, NurbsPath, NurbsPaste, PasteAnchor, PasteMode};
pub use craft_nurbs_color as color;
pub use craft_nurbs_geom as geom;
pub use craft_nurbs_pathops as pathops;
pub mod areas;
pub mod bands;
pub mod colored;
pub mod curve_file;
pub mod model;
pub mod prepare;
pub mod raster;
pub mod raster_parallel;
pub mod region;
pub mod sdf_meta;
pub use model::{NodeId, MeshQuad, LineCap, LineJoin};
pub use curve_file::{CurveFile, CurveFileError, CurveRecord, DebrisBinding, DebrisDisplay, DebrisPhase};
