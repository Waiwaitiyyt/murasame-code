// Compare two captures of the same viewport. Never scale or align them.
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let a = image::open(&args[0]).unwrap().to_rgb8();
    let b = image::open(&args[1]).unwrap().to_rgb8();
    assert_eq!(a.dimensions(), b.dimensions());
    let mut total = 0u64;
    let mut exact = 0;
    let mut close = 0;
    let mut bad = 0;
    for (x, y) in a.pixels().zip(b.pixels()) {
        let mut max = 0;
        for c in 0..3 {
            let d = x[c].abs_diff(y[c]);
            total += u64::from(d);
            max = max.max(d);
        }
        if max == 0 {
            exact += 1;
        }
        if max <= 8 {
            close += 1;
        }
        if max > 32 {
            bad += 1;
        }
    }
    let count = (a.width() * a.height()) as f64;
    println!(
        "{}   RGB MAE {:.2} / 255   exact {:.2}%   max delta <= 8: {:.2}%   >32: {:.2}%",
        args[1],
        total as f64 / count / 3.,
        100. * exact as f64 / count,
        100. * close as f64 / count,
        100. * bad as f64 / count
    );
}
