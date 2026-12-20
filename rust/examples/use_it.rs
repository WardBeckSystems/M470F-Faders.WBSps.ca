// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
use wbs_faders::{fader_gain, pan_law, sensitivity_to_gain, Strip};

fn main() {
    // the laws of one strip
    let (left, right) = pan_law(0.0);
    let gain = sensitivity_to_gain(6.0) * fader_gain(-10.0);
    println!("SENS +6, fader -10, pan centre: left {:.3}, right {:.3}", gain * left, gain * right);
    // a strip with its defaults: the gain to each bus (master L R, SUB 1-8, auxiliary 1-4)
    let strip = Strip::new();
    println!("{:?}", strip.coefficients());
}
