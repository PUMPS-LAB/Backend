use rumqttc::{AsyncClient, EventLoop, MqttOptions};
use crate::config::Config; //crate est le module racine du projet .

//La fonction retourne un tuple
pub fn create_mqtt_client(config: &Config) -> (AsyncClient, EventLoop) { //&Config = référence vers une structure Config.On emprunte la configuration au lieu de la copier.
    //fonction constructeur new().
    let mut options = MqttOptions::new(
        "pump-backend",
        config.mqtt_host.clone(),
        config.mqtt_port,
    );
    options.set_credentials(
        config.mqtt_username.clone(),
        config.mqtt_password.clone(),
    );
    AsyncClient::new(options, 10) // 10 C'est la taille maximale de la file d'attente interne des requêtes MQTT.
//fabrique simultanément le client MQTT et sa boucle d'événements, puis te renvoie les deux dans un tuple.
}
