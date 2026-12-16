use rumqttc::{AsyncClient, EventLoop, MqttOptions};
use crate::config::Config;

pub fn create_mqtt_client(config: &Config) -> (AsyncClient, EventLoop) {
    let options = MqttOptions::new(
        "pump-backend",
        config.mqtt_host.clone(),
        config.mqtt_port,
    );

    AsyncClient::new(options, 10)
}