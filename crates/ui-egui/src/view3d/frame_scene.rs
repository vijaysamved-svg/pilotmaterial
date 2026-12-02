use std::sync::Arc;

use pilotmaterial_engine::View3d;
use pilotmaterial_render::Scene;

/// Geometry and camera retained with the pixels they produced
pub(super) struct FrameScene {
    pub scene: Arc<Scene>,
    pub view: View3d,
    pub label: String,
}
