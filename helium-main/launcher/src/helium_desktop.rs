//! Controls for the Helium desktop distribution.
use super::*;
use std::sync::atomic::{AtomicI32, Ordering};

static EXIT_ACTION: AtomicI32 = AtomicI32::new(0);
pub(crate) fn exit_action() -> i32 {
    EXIT_ACTION.load(Ordering::Relaxed)
}

impl Launcher {
    pub(super) fn open_wardrove(&self) {
        if let Some(entry) = std::env::var_os("HELIUM_LAUNCHER_ENTRY") {
            if let Err(e) = std::process::Command::new(entry).arg("--skins").spawn() {
                crate::glass_toast::say(e.to_string());
            }
        }
    }
    pub(super) fn launcher_check(&mut self, cx: &mut Context<Self>) {
        if self.desktop_updating {
            return;
        }
        let Some(entry) = std::env::var_os("HELIUM_LAUNCHER_ENTRY") else {
            return;
        };
        self.desktop_updating = true;
        crate::glass_toast::say(tr("Checking for a launcher update…").to_string());
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let result = std::process::Command::new(entry)
                .arg("--helium-update-launcher")
                .output()
                .map_err(|e| e.to_string())
                .and_then(|r| {
                    if !r.status.success() {
                        return Err(tr(
                            "Launcher update failed. Check your connection and try again.",
                        )
                        .to_string());
                    }
                    Ok(String::from_utf8_lossy(&r.stdout).lines().last() == Some("updated"))
                });
            let _ = tx.send(Msg::DesktopUpdate(result));
        });
        cx.notify();
    }
    pub(super) fn desktop_busy(&self) -> bool {
        self.client.is_some()
            || self.preparing
            || self.starting_client.is_some()
            || self.pack_busy
            || !self.auth_busy.is_empty()
    }
    pub(super) fn restart_launcher(cx: &mut Context<Self>) {
        EXIT_ACTION.store(75, Ordering::Relaxed);
        cx.quit();
    }
    pub(super) fn uninstall_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        button("uninstall-helium","Uninstall Helium and delete data…",Kind::Secondary,&self.theme)
            .on_click(cx.listener(|this, _: &ClickEvent,window,cx| {
                if this.desktop_busy() || this.desktop_updating {
                    crate::glass_toast::say(tr("Close the game and wait for active launcher tasks to finish.").to_string());
                    return;
                }
                let answer=window.prompt(gpui::PromptLevel::Warning,tr("Uninstall Helium Client?"),
                    Some(tr("Permanently delete Helium worlds, instances, saved accounts, skins, settings and caches on this device. Shared Minecraft installations are kept.")),
                    &[tr("Cancel"),tr("Uninstall and delete data")],cx);
                cx.spawn(async move |this,cx|{
                    if matches!(answer.await,Ok(1)) {
                        let _=this.update(cx,|this,cx|{
                            if !this.desktop_busy() && !this.desktop_updating {
                                EXIT_ACTION.store(76,Ordering::Relaxed);cx.quit();
                            }
                        });
                    }
                }).detach();
            }))
    }
}
