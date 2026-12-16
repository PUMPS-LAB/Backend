
mod config;
mod mqtt;
mod telemetry;

use config::Config;
use mqtt::create_mqtt_client;
use telemetry::Telemetry;

use rumqttc::{Event, Incoming, QoS};

#[tokio::main]
async fn main() {
    let config = Config::new();

    let (client, mut eventloop) = create_mqtt_client(&config);

    println!("PUMP Backend starting...");

    client
        .subscribe("v1/pumps/+/telemetry", QoS::AtLeastOnce)
        .await
        .expect("Failed to subscribe");

    println!("Waiting for telemetry...");

    loop {
        match eventloop.poll().await {
            Ok(Event::Incoming(Incoming::Publish(message))) => {
            let raw_message = String::from_utf8_lossy(&message.payload);

            println!("Topic: {}", message.topic);
            println!("Raw message: {:?}", raw_message);

                match serde_json::from_slice::<Telemetry>(&message.payload) {
                    Ok(telemetry) => {
                        println!("Received telemetry:");
                        println!("{:#?}", telemetry);
                    }

                    Err(error) => {
                        eprintln!("Invalid telemetry: {}", error);
                    }
                }
            }

            Ok(_) => {}

            Err(error) => {
                eprintln!("MQTT error: {}", error);
            }
        }
    }
}
