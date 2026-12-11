use std::cell::RefCell;
use std::f32::consts::TAU;

fn gen_samples(total_samples: usize, func: impl Fn(f32) -> f32) -> Vec<f32> {
    return (0..total_samples).map(|idx| func(idx as f32)).collect();
}

fn transform_samples(samples: &mut [f32], func: impl Fn(f32) -> f32) {
    for s in samples {
        *s = func(*s);
    }
}

fn scale_samples(samples: &mut [f32], func: impl Fn(f32) -> f32) {
    let scale_func = |x:f32| x * func(x);
    transform_samples(samples, scale_func);
}

fn scale_by(samples: &mut [f32], factor: f32) {
    let scale_by_func = |_| factor;
    scale_samples(samples, scale_by_func);
}
    

fn main() {
    let total_samples = 20;

    let rng = RefCell::new(fastrand::Rng::with_seed(42));
    let noise = |n: f32| rng.borrow_mut().f32() * n;

    let mut ramp = gen_samples(total_samples, |x| (noise(0.5) * x) + 1.0);
    println!("Raw ramp:    {:?}", ramp);

    transform_samples(&mut ramp, |x| x - 1.0);

    let step = TAU / total_samples as f32;
    let my_sin = |x: f32| (x * step).sin();
    scale_samples(&mut ramp, my_sin);

    scale_by(&mut ramp, 0.5);
    println!("Processed:   {:?}", ramp);
}
