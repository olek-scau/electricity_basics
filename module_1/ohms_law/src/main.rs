use plotters::prelude::*;

fn ohms_law(resistance: f64, current: f64) -> f64 {
    resistance * current
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Simulate voltage for a range of currents
    let resistances = vec![10.0, 20.0, 30.0]; // Ohms
    let currents = (1..=100).map(|i| i as f64 / 100.0).collect::<Vec<f64>>(); // 0.01 to 1.0 A

    // Set up plot
    let root = BitMapBackend::new("ohms_law.png", (800, 600)).into_drawing_area();
    root.fill(&WHITE)?;
    let mut chart = ChartBuilder::on(&root)
        .caption("Ohm's Law: Voltage vs Current", ("sans-serif", 40))
        .x_label_area_size(40)
        .y_label_area_size(40)
        .build_cartesian_2d(0.0..1.0, 0.0..30.0)?;

    chart.configure_mesh()
        .x_desc("Current (A)")
        .y_desc("Voltage (V)")
        .draw()?;

    // Plot voltage for each resistance
    for (idx, r) in resistances.iter().enumerate() {
        let points: Vec<(f64, f64)> = currents.iter().map(|i| (*i, ohms_law(*r, *i))).collect();
        let series_color = Palette99::pick(idx); // Store color for this index
        chart.draw_series(LineSeries::new(points, &series_color))?
            .label(format!("R = {} Ω", r))
            .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], &series_color));
    }

    chart.configure_series_labels().border_style(&BLACK).draw()?;
    Ok(())
}
