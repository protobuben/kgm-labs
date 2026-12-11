pub const WIDTH: u32 = 960;
pub const HEIGHT: u32 = 540;
pub const PATH: &str = "data/DS2.txt";

pub fn load_points(path: &str) -> Vec<(u32, u32)> {
    std::fs::read_to_string(path)
        .expect("cannot read dataset")
        .lines()
        .map(|line| {
            let mut it = line.split_whitespace();
            let x = it.next().unwrap().parse::<u32>().unwrap();
            let y = it.next().unwrap().parse::<u32>().unwrap();
            (x, y)
        })
        .collect()
}

pub fn to_pixel(x: u32, y: u32) -> (u32, u32) {
    (x, HEIGHT - 1 - y)
}

// #[cfg(test)]
// mod tests {
//     use super::*;
// 
//     #[test]
//     fn loads_datasets() {
//         let points = load_points(PATH);
//         assert_eq!(points.len(), 39706);
//         assert_eq!(points[0], (568, 33));
//     }
// }
