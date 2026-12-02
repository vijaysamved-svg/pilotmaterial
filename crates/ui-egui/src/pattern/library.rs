use pilotmaterial_engine::core::PatternNodeKind;

use crate::PilotMaterialApp;

/// Add an FX-Map node of `kind` in the middle of the open FX-Map canvas
pub(crate) fn add(app: &mut PilotMaterialApp, kind: PatternNodeKind) {
    if let Some(mut editor) = app.pattern_editor.take() {
        editor.menu_at = (editor.pan + app.graph.view.size() * 0.5 / editor.zoom).to_pos2();
        editor.edit(app, pilotmaterial_engine::PatternEdit::Add { kind, at: editor.menu_at.into(), snap: app.ui.prefs.snap_to_grid }, false);
        app.pattern_editor = Some(editor);
    }
}
