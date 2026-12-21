// Pspsps Host: the name and venue settings this fork builds in, applied the same way
// as a custom client's custom.txt, without the signature RustDesk's own key needs.

use serde_json::{json, Value};
use std::collections::HashMap;

pub const APP_NAME: &str = "PspspsHost";

// Locked on every machine: techs reach machines by IP on the venue network, get in
// with the machine's password or after someone there clicks Accept, and nobody at
// the machine can switch any of that off from the settings page.
fn locked_settings() -> Value {
    let mut settings = json!({
        "direct-server": "Y",
        "approve-mode": "password-click",
        "verification-method": "use-permanent-password",
        "allow-remote-config-modification": "Y",
        "enable-check-update": "N",
        "allow-auto-update": "N",
        "hide-network-settings": "Y",
        "hide-server-settings": "Y",
        "hide-proxy-settings": "Y",
        "hide-websocket-settings": "Y",
    });
    // The venue's own ID server, once IT runs one. Set as repository variables
    // PSPSPS_ID_SERVER and PSPSPS_SERVER_KEY; without them RustDesk's defaults stay.
    if let Some(server) = option_env!("PSPSPS_ID_SERVER").filter(|s| !s.trim().is_empty()) {
        settings["custom-rendezvous-server"] = json!(server.trim());
        settings["key"] = json!(option_env!("PSPSPS_SERVER_KEY").unwrap_or_default().trim());
    }
    settings
}

pub fn load_built_in_config() {
    let config = json!({
        "app-name": APP_NAME,
        "override-settings": locked_settings(),
    });
    match serde_json::from_value::<HashMap<String, Value>>(config) {
        Ok(data) => crate::common::apply_custom_client_config(data),
        Err(err) => hbb_common::log::error!("Failed to load the Pspsps Host settings: {err}"),
    }
}
