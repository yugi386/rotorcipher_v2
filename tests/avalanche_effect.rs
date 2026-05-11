use rotorcypher::avalanche::{
    AvalancheReportConfig, DEFAULT_REPORT_PATH, DEFAULT_TRIALS, write_markdown_report,
};
use std::env;
use std::path::PathBuf;

#[test]
#[ignore = "expensive Argon2id experiment that writes the Markdown report"]
fn generate_avalanche_effect_report() -> Result<(), Box<dyn std::error::Error>> {
    let trials = env::var("ROTORCIPHER_AVALANCHE_TRIALS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(DEFAULT_TRIALS);

    let output_path = env::var("ROTORCIPHER_AVALANCHE_REPORT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(DEFAULT_REPORT_PATH));

    let config = AvalancheReportConfig {
        trials,
        output_path,
        ..AvalancheReportConfig::default()
    };

    let summary = write_markdown_report(&config)?;

    println!("Report written to {}", summary.output_path.display());
    println!(
        "Output avalanche mean: {:.4}% (min {:.4}%, max {:.4}%)",
        summary.output_diff_percent.mean,
        summary.output_diff_percent.min,
        summary.output_diff_percent.max
    );
    println!(
        "Rotor-state avalanche mean: {:.4}%",
        summary.global_rotor_data_diff_percent.mean
    );

    assert_eq!(summary.trials, trials);
    assert!(
        (45.0..=55.0).contains(&summary.output_diff_percent.mean),
        "final SHAKE256 output avalanche mean outside expected band: {:.4}%",
        summary.output_diff_percent.mean
    );
    assert!(
        (45.0..=55.0).contains(&summary.global_rotor_data_diff_percent.mean),
        "rotor data avalanche mean outside expected band: {:.4}%",
        summary.global_rotor_data_diff_percent.mean
    );

    Ok(())
}
