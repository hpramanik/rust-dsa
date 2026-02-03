/// Linear Regression - Gradient Descent Implementation
/// Fits a line y = mx + b to data points by minimizing mean squared error

fn main() {
    // Sample data: hours studied vs test scores
    let x = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let y = vec![2.5, 3.5, 4.5, 5.5, 6.5, 7.5, 8.5, 9.5];

    let (slope, intercept) = linear_regression(&x, &y, 0.01, 1000);
    
    println!("Linear Regression Results:");
    println!("Slope (m): {:.4}", slope);
    println!("Intercept (b): {:.4}", intercept);
    println!("Equation: y = {:.4}x + {:.4}", slope, intercept);
    
    // Test predictions
    let test_x = 5.5;
    let prediction = slope * test_x + intercept;
    println!("\nPrediction for x={}: y={:.4}", test_x, prediction);
}

/// Trains linear regression model using gradient descent
fn linear_regression(x: &[f64], y: &[f64], learning_rate: f64, epochs: usize) -> (f64, f64) {
    let mut m = 0.0; // slope
    let mut b = 0.0; // intercept
    let n = x.len() as f64;

    for epoch in 0..epochs {
        // Forward pass: compute predictions
        let predictions: Vec<f64> = x.iter().map(|xi| m * xi + b).collect();
        
        // Compute gradients
        let dm: f64 = (-2.0 / n) * x.iter()
            .zip(y.iter())
            .zip(predictions.iter())
            .map(|((xi, yi), pred)| xi * (yi - pred))
            .sum::<f64>();
        
        let db: f64 = (-2.0 / n) * y.iter()
            .zip(predictions.iter())
            .map(|(yi, pred)| yi - pred)
            .sum::<f64>();

        // Update parameters
        m -= learning_rate * dm;
        b -= learning_rate * db;

        // Print loss every 200 epochs
        if epoch % 200 == 0 {
            let mse = mean_squared_error(y, &predictions);
            println!("Epoch {}: MSE = {:.6}", epoch, mse);
        }
    }

    (m, b)
}

/// Computes Mean Squared Error
fn mean_squared_error(actual: &[f64], predicted: &[f64]) -> f64 {
    actual.iter()
        .zip(predicted.iter())
        .map(|(a, p)| (a - p).powi(2))
        .sum::<f64>() / actual.len() as f64
}

/// R-squared score (coefficient of determination)
#[allow(dead_code)]
fn r_squared(y_actual: &[f64], y_predicted: &[f64]) -> f64 {
    let mean_y = y_actual.iter().sum::<f64>() / y_actual.len() as f64;
    
    let ss_res: f64 = y_actual.iter()
        .zip(y_predicted.iter())
        .map(|(a, p)| (a - p).powi(2))
        .sum();
    
    let ss_tot: f64 = y_actual.iter()
        .map(|a| (a - mean_y).powi(2))
        .sum();
    
    1.0 - (ss_res / ss_tot)
}

/// Multiple Linear Regression using matrix operations (simplified)
#[allow(dead_code)]
fn multiple_linear_regression(x_matrix: &[Vec<f64>], y: &[f64], lr: f64, epochs: usize) -> Vec<f64> {
    let n_features = x_matrix[0].len();
    let mut weights = vec![0.0; n_features];
    let mut bias = 0.0;
    let n = x_matrix.len() as f64;

    for _ in 0..epochs {
        for (i, xi) in x_matrix.iter().enumerate() {
            let prediction: f64 = xi.iter().zip(&weights).map(|(x, w)| x * w).sum::<f64>() + bias;
            let error = y[i] - prediction;
            
            for (j, xij) in xi.iter().enumerate() {
                weights[j] += lr * error * xij / n;
            }
            bias += lr * error / n;
        }
    }

    let mut result = weights;
    result.push(bias);
    result
}
