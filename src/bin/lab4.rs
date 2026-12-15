use kgm_labs::{HEIGHT, PATH, WIDTH, load_points, to_pixel};

fn main() {
    let points = load_points(PATH);
    println!("loaded {} points", points.len());

    let mut img = image::RgbImage::from_pixel(WIDTH, HEIGHT, image::Rgb([255, 255, 255]));
    points.iter().for_each(|(x, y)| {
        let (px, py) = to_pixel(*x, *y);
        img.put_pixel(px, py, image::Rgb([230, 230, 230]));
    });

    let mut grid = vec![-1i32; (WIDTH * HEIGHT) as usize];
    let idx = |(x, y): (u32, u32)| (y * WIDTH + x) as usize;

    points.iter().map(|&pt| idx(pt)).for_each(|i| grid[i] = 0);

    let mut label = 0;
    for &(x, y) in &points {
        if grid[idx((x, y))] != 0 {
            continue;
        }
        label += 1;
        grid[idx((x, y))] = label;

        let mut front = vec![(x, y)];
        while !front.is_empty() {
            let mut next = Vec::new();
            for &(x, y) in &front {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx < 0 || ny < 0 || nx >= WIDTH as i32 || ny >= HEIGHT as i32 {
                        continue;
                    }

                    let i = idx((nx as u32, ny as u32));
                    if grid[i] != 0 {
                        continue;
                    }

                    grid[i] = label;
                    next.push((nx as u32, ny as u32));
                }
            }
            front = next;
        }
    }

    let mut acc = vec![(0u64, 0u64, 0u64); label as usize];
    points.iter().for_each(|&(x, y)| {
        let lbl = grid[idx((x, y))] - 1;
        acc[lbl as usize].0 += x as u64; // x accumulated
        acc[lbl as usize].1 += y as u64; // y accumulated
        acc[lbl as usize].2 += 1; // accumulator
    });
    let centers = acc
        .iter()
        .map(|&(x, y, n)| (x as f64 / n as f64, y as f64 / n as f64))
        .collect::<Vec<_>>();

    let dist2 = |(x, y): (u32, u32), (ox, oy): (f64, f64)| {
        let d1 = ox - x as f64;
        let d2 = oy - y as f64;
        d1 * d1 + d2 * d2
    };
    let nearest_center = |x: u32, y: u32| {
        centers
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| dist2((x, y), **a).total_cmp(&dist2((x, y), **b)))
            .unwrap()
            .0
    };

    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let k = nearest_center(x, y);
            let near = centers[k];
            let on_boarder = centers.iter().enumerate().any(|(j, &c)| {
                let d1 = dist2((x, y), near);
                let d2 = dist2((x, y), c);
                let d_centers = (near.0 - c.0).abs().max((near.1 - c.1).abs());
                j != k && (d2 - d1) / (2f64 * d_centers) <= 0.5
            });

            if on_boarder {
                let (px, py) = to_pixel(x, y);
                img.put_pixel(px, py, image::Rgb([0, 0, 0]));
            }
        }
    }

    for &(cx, cy) in &centers {
        let (px, py) = to_pixel(cx.round() as u32, cy.round() as u32);
        imageproc::drawing::draw_filled_circle_mut(
            &mut img,
            (px as i32, py as i32),
            2,
            image::Rgb([255, 0, 0]),
        );
    }

    img.save("out/lab4.png").expect("cannot save image");
}
