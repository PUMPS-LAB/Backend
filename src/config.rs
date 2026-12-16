pub struct Config {  //pub pour que les champs soient accessibles depuis d'autres modules
    pub mqtt_host: String, //pub pour que les champs soient accessibles depuis d'autres modules
    pub mqtt_port: u16,
}
impl Config {
    pub fn new() -> Self {
        Self {
            mqtt_host: String::from("localhost"),
            mqtt_port: 1883,
        }
    }
}