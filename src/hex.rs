use std::f32::consts::PI;

use imageproc::point::Point;
use itertools::Itertools;

const ROOT3: f32 = 1.7320508;

pub fn xy_to_axial(x: f32, y: f32, size: f32) -> (f32, f32){
    let q = ROOT3 * (x as f32) / 3. -      (y as f32) / 3.;
    let r =                          2. * (y as f32) / 3.;
    (q / size, r / size)
}

pub fn round_axial(q: f32, r: f32) -> (f32, f32){
    let s = -q -r;

    let q_round = q.round();
    let r_round = r.round();
    let s_round = s.round();

    let q_diff =  f32::abs(q - q_round);
    let r_diff =  f32::abs(r - r_round);
    let s_diff =  f32::abs(s - s_round);

    let (mut q,mut r, s) = (q_round, r_round, s_round);

    if q_diff > r_diff && q_diff > s_diff{
        q = -r-s
    } else if r_diff > s_diff{
        r = -q-s
    } 
    // else{
    //     s = -q-r
    // }
    (q, r)
}
pub fn axial_to_xy(q: f32, r: f32, size: f32) -> (f32, f32){
    let x = ROOT3 * q + ROOT3 * r / 2.;
    let y =                3. * r / 2.;
    (x * size, y * size)
}

pub fn nearest_center(x: f32, y: f32, size: f32) -> (f32, f32){
    let (q,r) = xy_to_axial(x, y, size);
    let (q, r) = round_axial(q, r);
    axial_to_xy(q, r, size)
}

pub fn hexagon(r: f32) -> [Point<i32>; 6]{
    (0..6).map(|i| {
        let angle = i as f32 * PI / 3.;
        Point::new(
            (r * f32::sin(angle)).round() as i32,
            (r * f32::cos(angle)).round() as i32,
        ) 
    }).collect_array().unwrap()
}