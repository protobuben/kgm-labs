use kgm_labs::{load_points, to_pixel, HEIGHT, WIDTH, PATH};

fn main() {
    let points = load_points(PATH);
    println!("loaded {} points", points.len());

    let mut img = image::RgbImage::from_pixel(WIDTH, HEIGHT, image::Rgb([255, 255, 255]));
    points
        .iter()
        .for_each(|element| {
            let pixel = to_pixel(element.0, element.1);
            img.put_pixel(pixel.0, pixel.1, image::Rgb([0,0,0]));
        });
    img.save("out/lab2.png").expect("cannot save image");
}