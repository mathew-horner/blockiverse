#![allow(unused)]
use noise::utils::NoiseMap;

pub fn debug_noise_map(noise_map: &NoiseMap) {
    let (width, height) = noise_map.size();
    for x in 0..width {
        for y in 0..height {
            let value = noise_map.get_value(x, y);
            if value >= 0.0 {
                print!("+");
            }
            print!("{:.2} ", value);
        }
        println!();
    }
}
