use sqlx::PgPool;

use crate::telemetry::Telemetry;

pub async fn insert_telemetry(pool: &PgPool, telemetry: &Telemetry) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO telemetry (
            schema_version,
            pump_id,
            boot_id,
            seq,
            state,
            vib_x_g,
            vib_y_g,
            vib_z_g,
            current_rms_a,
            temp_c,
            quality
        )
        VALUES (
            $1, $2, $3, $4::numeric, $5, $6, $7, $8, $9, $10, $11
        )
        ON CONFLICT (pump_id, boot_id, seq) DO NOTHING
        "#,
    )
    .bind(i16::from(telemetry.schema_version))
    .bind(&telemetry.pump_id)
    .bind(&telemetry.boot_id)
    .bind(telemetry.seq.to_string())
    .bind(&telemetry.state)
    .bind(telemetry.vib_rms_g[0])
    .bind(telemetry.vib_rms_g[1])
    .bind(telemetry.vib_rms_g[2])
    .bind(telemetry.current_rms_a)
    .bind(telemetry.temp_c)
    .bind(&telemetry.quality)
    .execute(pool)
    .await?;

    Ok(())
}
