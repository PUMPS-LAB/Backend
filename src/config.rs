pub struct Config {
    pub mqtt_host: String,
    pub mqtt_port: u16,
    pub mqtt_username: String,
    pub mqtt_password: String,
    pub database_url: String,
}

impl Config {
    pub fn new() -> Self {
        dotenvy::dotenv().ok(); //charge automatiquement le fichier .env

        Self {
            mqtt_host: String::from("localhost"),
            mqtt_port: 1883,
            mqtt_username: std::env::var("MQTT_USERNAME").expect("MQTT_USERNAME missing"),
            mqtt_password: std::env::var("MQTT_PASSWORD").expect("MQTT_PASSWORD missing"),
            database_url: std::env::var("DATABASE_URL").expect("DATABASE_URL missing"),
        }
    }
}
