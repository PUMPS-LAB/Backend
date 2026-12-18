mod config;
mod database;
mod mqtt;
mod telemetry;

use config::Config;
use database::insert_telemetry;
use mqtt::create_mqtt_client;
use telemetry::Telemetry;

use rumqttc::{Event, Incoming, QoS};
use sqlx::PgPool;

#[tokio::main] //- async allows asynchronous operations.
//- tokio provides the asynchronous runtime that runs those operations.
async fn main() {
    let config = Config::new();
    // Connect to PostgreSQL
    let db_pool = PgPool::connect(&config.database_url)
        .await
        .expect("Failed to connect to PostgreSQL");

    println!("Connected to PostgreSQL successfully.");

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
                //The MQTT event is coming , and it's a publicaation containing a message .
                //A message was received → process the message.
                let raw_message = String::from_utf8_lossy(&message.payload);

                println!("Topic: {}", message.topic);
                println!("Raw message: {:?}", raw_message);

                match serde_json::from_slice::<Telemetry>(&message.payload) {
                    Ok(telemetry) => {
                        println!("Received telemetry:");
                        println!("{:#?}", telemetry);
                        match insert_telemetry(&db_pool, &telemetry).await {
                            Ok(()) => {
                                println!("Telemetry saved to PostgreSQL.");
                            }
                            Err(error) => {
                                eprintln!("Failed to save telemetry: {}", error);
                            }
                        }
                    }

                    Err(error) => {
                        eprintln!("Invalid telemetry: {}", error);
                    }
                }
            }

            Ok(_) => {}
            //Another MQTT event → ignore it with Ok(_).
            Err(error) => {
                eprintln!("MQTT error: {}", error);
            }
        }
    }
}
