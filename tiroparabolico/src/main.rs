use plotly::{Plot, Scatter};
use plotly::common::{Mode, Title};
use plotly::layout::{Axis, Layout};
const G:f64 = -9.81; // gravity acceleration in m/s^2
const N:usize = 1000; // number of points to calculate

fn main() {
    let mut v0 = String::new();
    let mut angle_deg =String::new();
    let angle_rad:f64;
    let t_flight:f64;
    let mut y0 = String::new();
    let mut x0 = String::new();
    let mut mass = String::new();
    let xmax: f64;
    let tmax: f64;
    let ymax: f64;
    let discriminant:f64;
    let mut posx: Vec<f64> = Vec::new(); // array to store positions
    let mut posy: Vec<f64> = Vec::new(); // array to store positions
    let mut time: Vec<f64> = Vec::new(); // array to store time values
    //let mut pos: Vec<[f64; 2]> = vec![[0.0, 0.0]; N];


    println!("This is a program to calculate the parabolic \n");
    println!("trajectory of a projectile");
    println!("You will be asked to provide some initial values\n");
    println!("to calculate the trajectory\n");
    println!("Let's begin...............\n");

    println!("Enter the mass of the projectile (kg): ");
    std::io::stdin()
        .read_line(&mut mass)
        .expect("Failed to read line");
    let mass: f64 = mass.trim().parse().expect("Please type a number!");
    println!("Mass: {:.2} kg", mass);
    if mass <= 0.0 {
        println!("Mass must be a positive number.");
        return;
    }
    println!("Enter the initial velocity (m/s): ");
    std::io::stdin()
        .read_line(&mut v0)
        .expect("Failed to read line");
    let v0: f64 = v0.trim().parse().expect("Please type a number!");
   // println!("Initial velocity: {:.2} m/s", v0);
    println!("Enter the launch angle (degrees): ");
    std::io::stdin()
        .read_line(&mut angle_deg)
        .expect("Failed to read line");
    let angle_deg: f64 = angle_deg.trim().parse().expect("Please type a number!");
   // println!("Launch angle: {:.2} degrees", angle_deg);
    println!("Enter the initial horizontal position (m): ");
    std::io::stdin()
        .read_line(&mut x0)
        .expect("Failed to read line");
    let x0: f64 = x0.trim().parse().expect("Please type a number!");
   // println!("Initial horizontal position: {:.2} m", x0);
    println!("Enter the initial vertical position (m): ");
    std::io::stdin()
        .read_line(&mut y0)
        .expect("Failed to read line");
    let y0: f64 = y0.trim().parse().expect("Please type a number!");
   // println!("Initial vertical position: {:.2} m", y0);

    angle_rad = deg_to_rad(&angle_deg);
   // println!("Angle in radians: {:.2} rad", angle_rad);
    discriminant = v0.powi(2) * angle_rad.sin().powi(2) - 2.0 * G * y0;
   // println!("Discriminant: {:.2}", discriminant);
    if discriminant < 0.0 {
        println!("The projectile will not reach the ground with the given parameters.");
        return;
    }
    t_flight = flight_time(v0, angle_rad, discriminant);
   // println!("Flight time: {:.2} s", t_flight);
    position_at_time(&v0, &angle_rad, &x0, &y0, &t_flight, &mut posx, &mut posy, &mut time);

   // for i in 0..N {
   //     println!("Position at t={:.2} s: x = {:.2} m, y = {:.2} m",
   //              t_flight * (i as f64) / ((N -1) as f64),
   //              posx.get(i).unwrap(),
   //              posy.get(i).unwrap());
   // }
    tmax = t_max_height(&v0, &angle_rad);
    println!("Time to reach maximum height: {:.2} s", tmax);
    ymax = max_height(&v0, &angle_rad, &y0);
    println!("Maximum height: {:.2} m", ymax);
    xmax = max_distance(&v0, &angle_rad, &x0, &t_flight);
    println!("Maximum horizontal distance: {:.2} m", xmax);

    // Plotting the trajectory
    plot_trajectory(&mut posx, &mut posy);
    plot_trajectory_x_axis(&mut posx, &mut time);
    plot_trajectory_y_axis(&mut posy, &mut time);

}

fn deg_to_rad(deg: &f64) -> f64 {
    return deg * std::f64::consts::PI / 180.0;
}

fn flight_time(v0:f64, angle_rad:f64, discriminant:f64) -> f64 {
   return (-v0 * angle_rad.sin() - discriminant.sqrt())/G;

}

fn t_max_height(v0: &f64, angle_rad: &f64) -> f64 {
    return v0 * angle_rad.sin() / -G;
}

fn max_height(v0: &f64, angle_rad: &f64, y0: &f64) -> f64 {
    let t_max = t_max_height(&v0, &angle_rad);
    return y0 + v0 * angle_rad.sin() * t_max + 0.5 * G * t_max.powi(2);
}

fn max_distance(v0: &f64, angle_rad: &f64, x0: &f64, flight_time: &f64) -> f64 {
    return x0 + v0 * angle_rad.cos() * flight_time;
}

fn position_at_time(v0: &f64, angle_rad: &f64, x0: &f64, y0: &f64, t: &f64, posx: &mut Vec<f64>, posy: &mut Vec<f64>, time: &mut Vec<f64>) {
    for i in 0..N {
        let t = t * (i as f64) / ((N -1) as f64);
        let x = x0 + v0 * angle_rad.cos() * t;
        let y = y0 + v0 * angle_rad.sin() * t + 0.5 * G * t.powi(2);
        posx.push(x);
        posy.push(y);
        time.push(t);
    }
}

fn plot_trajectory(posx: &mut Vec<f64>, posy: &mut Vec<f64>) {
    let copyposx = posx.clone();
    let copyposy = posy.clone();

    let trace = Scatter::new(copyposx, copyposy).mode(Mode::Markers);
    let layout = Layout::new().x_axis(Axis::new().title(Title::from("X position (m)")))
        .y_axis(Axis::new().title(Title::from("Y position (m)")))
        .title(Title::from("Projectile Trajectory"));

    let mut plot = Plot::new();
    plot.add_trace(trace);
    plot.set_layout(layout);
    plot.show();

}

fn plot_trajectory_x_axis(posx: &mut Vec<f64>, time: &mut Vec<f64>) {
    let copyposx = posx.clone();
    let copytime = time.clone();

    let trace = Scatter::new(copytime, copyposx).mode(Mode::Markers);
    let layout = Layout::new().x_axis(Axis::new().title(Title::from("Time (s)")))
        .y_axis(Axis::new().title(Title::from("X Position (m)")))
        .title(Title::from("X Position vs Time"));
    
    let mut plot = Plot::new();
    plot.add_trace(trace);
    plot.set_layout(layout);
    plot.show();

}
fn plot_trajectory_y_axis(posy: &mut Vec<f64>, time: &mut Vec<f64>) {
    let copyposy = posy.clone();
    let copytime = time.clone();

    let trace = Scatter::new(copytime, copyposy).mode(Mode::Markers);
    let layout = Layout::new().x_axis(Axis::new().title(Title::from("Time (s)")))
        .y_axis(Axis::new().title(Title::from("X Position (m)")))
        .title(Title::from("Y Position vs Time"));
    
    let mut plot = Plot::new();
    plot.add_trace(trace);
    plot.set_layout(layout);
    plot.show();

}