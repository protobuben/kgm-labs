use kgm_labs::{HEIGHT, PATH, WIDTH, load_points, to_pixel};

type Pt = (i64, i64);

// vector p->q and point r, -> orientation. orient(p,q,r)>0 = r is to the left of p->q
// formula is derived from outer(wedge) product
fn orient((px, py): Pt, (qx, qy): Pt, (rx, ry): Pt) -> i64 {
    (qx - px) * (ry - py) - (qy - py) * (rx - px)
}

fn filter_outer_ptss(a: Pt, b: Pt, pts: &[Pt]) -> Vec<Pt> {
    pts.iter()
        .filter(|p: &&Pt| orient(a, b, **p) > 0)
        .copied()
        .collect::<Vec<Pt>>()
}

fn hull_side(a: Pt, b: Pt, pts: &[Pt]) -> Vec<Pt> {
    if pts.is_empty() {
        return vec![];
    }
    let c = pts
        .iter()
        .max_by_key(|p: &&Pt| orient(a, b, **p))
        .copied()
        .unwrap();
    let ac_pts = filter_outer_ptss(a, c, pts);
    let cb_pts = filter_outer_ptss(c, b, pts);
    let left = hull_side(a, c, &ac_pts);
    let right = hull_side(c, b, &cb_pts);
    let mut out = left;
    out.push(c);
    out.extend(right);
    out
}

fn main() {
    let points = load_points(PATH);
    println!("loaded {} points", points.len());
    let pts: Vec<Pt> = points.iter().map(|&(x, y)| (x as i64, y as i64)).collect();

    let far_left = pts.iter().min().copied().unwrap();
    let far_right = pts.iter().max().copied().unwrap();
    let top = filter_outer_ptss(far_left, far_right, &pts);
    let bottom = filter_outer_ptss(far_right, far_left, &pts);

    let mut hull = vec![far_left];
    hull.extend(hull_side(far_left, far_right, &top));
    hull.push(far_right);
    hull.extend(hull_side(far_right, far_left, &bottom));

    let collected = hull
        .iter()
        .map(|(x, y)| format!("{x} {y}"))
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write("out/lab3_hull.txt", collected).expect("cannot write hull");

    let mut img = image::RgbImage::from_pixel(WIDTH, HEIGHT, image::Rgb([255, 255, 255]));
    points.iter().for_each(|(x, y)| {
        let (px, py) = to_pixel(*x, *y);
        img.put_pixel(px, py, image::Rgb([230, 230, 230]));
    });

    for ((px, py), (qx, qy)) in hull.iter().zip(hull.iter().cycle().skip(1)) {
        let (pixel_px, pixel_py) = to_pixel(*px as u32, *py as u32);
        let (pixel_qx, pixel_qy) = to_pixel(*qx as u32, *qy as u32);
        imageproc::drawing::draw_line_segment_mut(
            &mut img,
            (pixel_px as f32, pixel_py as f32),
            (pixel_qx as f32, pixel_qy as f32),
            image::Rgb([0, 0, 255]),
        );
    }
    img.save("out/lab3.png").expect("cannot save image");
}
