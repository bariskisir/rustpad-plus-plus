use crate::state::Pad;
use gpui_kit::Context;

impl Pad {
    pub(crate) fn track_startup_telemetry(&self, cx: &mut Context<Self>) {
        let enabled = self.settings.telemetry_enabled;
        let locale = self.settings.locale().code().to_string();
        let proxy = self.settings.proxy.clone();
        cx.spawn(async move |_, cx| {
            cx.background_executor()
                .spawn(async move {
                    let _ = crate::telemetry::track_startup(enabled, &locale, &proxy);
                })
                .await;
        })
        .detach();
    }
}
