use prometheus_exporter::prometheus::{GaugeVec, register_gauge_vec};
use reqwest::Client;
use stable_eyre::eyre::Result;
use std::env;

mod metar;
use metar::fetch_metars;

#[tokio::main]
async fn main() -> Result<()> {
    stable_eyre::install()?;
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    let icao_ids_raw = env::var("ICAO_ID").expect("ICAO_ID environment variable must be set");
    let icao_ids: Vec<&str> = icao_ids_raw.split(',').map(str::trim).collect();

    let client = Client::new();

    let binding = "0.0.0.0:9100".parse().unwrap();
    let exporter = prometheus_exporter::start(binding)?;

    let temp_gauge: GaugeVec = register_gauge_vec!(
        "metar_temperature_celsius",
        "Air temperature in Celsius",
        &["icao"]
    )?;
    let dewp_gauge: GaugeVec = register_gauge_vec!(
        "metar_dewpoint_celsius",
        "Dew point temperature in Celsius",
        &["icao"]
    )?;
    let wdir_gauge: GaugeVec = register_gauge_vec!(
        "metar_wind_direction_degrees",
        "Wind direction in degrees",
        &["icao"]
    )?;
    let wspd_gauge: GaugeVec =
        register_gauge_vec!("metar_wind_speed_knots", "Wind speed in knots", &["icao"])?;

    let altim: GaugeVec = register_gauge_vec!(
        "metar_altimeter",
        "Altimeter in hPa (hectopascals)",
        &["icao"]
    )?;

    let receipt: GaugeVec = register_gauge_vec!(
        "metar_receipt_timestamp",
        "Timestamp of the last METAR receipt",
        &["icao"]
    )?;

    let obstime: GaugeVec = register_gauge_vec!(
        "metar_obstime_timestamp",
        "Timestamp of the last METAR observation",
        &["icao"]
    )?;

    loop {
        // Block until Prometheus scrapes us, then hold the guard while we update.
        // block_in_place lets us call this blocking API from inside an async context.
        let guard = tokio::task::block_in_place(|| exporter.wait_request());
        tracing::info!("Attempting to fetch METAR data");

        match fetch_metars(&client, &icao_ids).await {
            Ok(metars) => {
                for metar in &metars {
                    let icao = metar.icao_id.as_str();
                    tracing::debug!(?metar, ?icao, "Fetched METAR data");
                    temp_gauge.with_label_values(&[icao]).set(metar.temp as f64);
                    dewp_gauge.with_label_values(&[icao]).set(metar.dewp as f64);
                    wdir_gauge.with_label_values(&[icao]).set(metar.wdir as f64);
                    wspd_gauge.with_label_values(&[icao]).set(metar.wspd as f64);
                    altim.with_label_values(&[icao]).set(metar.altim as f64);
                    receipt
                        .with_label_values(&[icao])
                        .set(metar.receipt_time.timestamp() as f64);
                    obstime
                        .with_label_values(&[icao])
                        .set(metar.obs_time.timestamp() as f64);
                }
            }
            Err(e) => {
                tracing::error!("error fetching METAR data: {e:#}");
            }
        }

        drop(guard);
    }
}
