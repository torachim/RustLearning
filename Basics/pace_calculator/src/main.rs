use std::time::Duration;

fn calculate_pace(distance: f64, time: Duration) -> Duration {
    let distance_km: f64 = distance / 1000.0;
    time.div_f64(distance_km)
}

fn main() {
    let results = [
        (3_000.0, Duration::from_secs_f64(16.0 * 60.0 + 32.0)),
        (5_000.0, Duration::from_secs_f64(20.0 * 60.0 + 13.0)),
        (10_000.0, Duration::from_secs_f64(42.0 * 60.0 + 7.0)), 
        (1_500.0, Duration::from_secs_f64(4.0 * 60.0 + 51.0)), 
        (800.0, Duration::from_secs_f64(1.0 * 60.0 + 58.0))
        ];
    
    let mut run_number = 1;
    for result in results {
        let pace = calculate_pace(result.0, result.1);
        let distance = result.0;
        let duration = result.1;
        println!("Run: {run_number}; Distance: {distance}m, Time: {duration:?}, Pace: {pace:?} per km");
        run_number += 1;
    }
}
