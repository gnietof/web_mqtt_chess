use mqtt5_wasm::WasmMqttClient;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct ChessController {
    client: WasmMqttClient,
    prefix: String,
}

#[wasm_bindgen]
impl ChessController {
    #[wasm_bindgen(constructor)]
    pub fn new(client_id: &str, prefix: &str) -> Self {
        Self {
            client: WasmMqttClient::new(client_id.to_string()),
            prefix: prefix.to_string(),
        }
    }

    pub async fn connect(&self, ws_url: &str) -> Result<(), JsValue> {
        self.client.connect(ws_url).await
    }

    pub async fn subscribe_game(&self, callback: &js_sys::Function) -> Result<u16, JsValue> {
        let topic = format!("{}/update", self.prefix);
        self.client.subscribe_with_callback(&topic, callback.clone()).await
    }
}