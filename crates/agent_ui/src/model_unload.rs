//! Frees the memory of locally loaded models once no open thread needs them.

use std::time::Duration;

use gpui::{App, AsyncApp, Global, Task};
use language_model::LanguageModelRegistry;
use workspace::MultiWorkspace;

use crate::AgentPanel;

/// Long enough to close and reopen the panel without loading the model again.
pub(crate) const UNLOAD_DELAY: Duration = Duration::from_secs(30);

struct PendingUnload {
    _task: Task<()>,
}

impl Global for PendingUnload {}

pub(crate) fn init(cx: &mut App) {
    cx.observe_new(|_: &mut agent::Thread, _, cx| {
        cx.on_release(|_, cx| schedule_unload(cx)).detach();
    })
    .detach();
}

/// Unloads the models no open thread uses after [`UNLOAD_DELAY`], or once the
/// running threads finish if that takes longer.
pub(crate) fn schedule_unload(cx: &mut App) {
    let task = cx.spawn(async move |cx: &mut AsyncApp| {
        loop {
            cx.background_executor().timer(UNLOAD_DELAY).await;
            if cx.update(unload_unused_models) {
                break;
            }
        }
    });
    cx.set_global(PendingUnload { _task: task });
}

/// Returns false, without unloading anything, while a thread is running: it
/// may be about to send its next request, also from a closed panel.
fn unload_unused_models(cx: &mut App) -> bool {
    let mut in_use = Vec::new();
    for window in cx.windows() {
        let Some(multi_workspace) = window
            .downcast::<MultiWorkspace>()
            .and_then(|window| window.read(cx).ok())
        else {
            continue;
        };
        for workspace in multi_workspace.workspaces() {
            let Some(panel) = workspace.read(cx).panel::<AgentPanel>(cx) else {
                continue;
            };
            let panel_is_open = AgentPanel::is_visible(workspace, cx);
            for conversation_view in panel.read(cx).conversation_views() {
                let Some(thread) = conversation_view.read(cx).as_native_thread(cx) else {
                    continue;
                };
                let thread = thread.read(cx);
                if !thread.is_turn_complete() {
                    return false;
                }
                // Closing a thread opens an empty one with the same model.
                if panel_is_open && !thread.is_empty() {
                    in_use.extend(thread.model().cloned());
                }
            }
        }
    }

    for provider in LanguageModelRegistry::read_global(cx).providers() {
        provider.unload_models(&in_use, cx);
    }
    true
}
