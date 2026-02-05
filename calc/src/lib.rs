// build calculator functions//

//add two numbers//
pub fn add(a: f64, b: f64) -> f64 {
    a + b
}

// subtract two numbers//
pub fn subtract(a: f64, b: f64) -> f64 {
    a - b
}   

// multiply two numbers//
pub fn multiply(a: f64, b: f64) -> f64 {
    a * b 
}

// divide two numbers//
pub fn divide(a: f64, b: f64) -> f64 {
    if b == 0.0 {
        panic!("Cannot divide by zero");
    }
    a / b
}

